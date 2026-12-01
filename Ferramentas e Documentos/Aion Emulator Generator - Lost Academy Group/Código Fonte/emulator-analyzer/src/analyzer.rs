use crate::java_ast::{JavaFileAst, parse_java_source};
use crate::protocol_index::{
    CryptConstants, RegisteredPacket, parse_client_packet_factory, parse_crypt_java,
    parse_server_packet_opcodes,
};
use crate::static_data_index::{StaticDataInventory, parse_maven_pom, scan_static_data};
use chrono::{DateTime, Utc};
use eg_core::{
    EgError, EgResult, Severity, TaskCancellation, TaskHandle, validate_existing_dir,
};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MavenProjectInfo {
    pub pom_found: bool,
    pub group_id: String,
    pub artifact_id: String,
    pub version: String,
    pub java_release: String,
    pub final_name: String,
    pub dependencies: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EmulatorComponentMetrics {
    pub core_java_files: usize,
    pub handler_java_files: usize,
    pub total_classes: usize,
    pub total_interfaces: usize,
    pub total_enums: usize,
    pub total_records: usize,
    pub total_methods: usize,
    pub cm_packet_files: usize,
    pub sm_packet_files: usize,
    pub registered_cm_opcodes: usize,
    pub registered_sm_opcodes: usize,
    pub commented_cm_opcodes: usize,
    pub commented_sm_opcodes: usize,
    pub ai_handlers: usize,
    pub quest_handlers: usize,
    pub instance_handlers: usize,
    pub config_files: usize,
    pub uses_java25_compact_main: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum CodeIssueKind {
    SyntaxError,
    EmptyMethod,
    StubOrTodo,
    UnregisteredPacket,
    MissingPacketClass,
    BrokenInternalImport,
    UnannotatedHandler,
    MissingStaticDataImport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmulatorCodeIssue {
    pub kind: CodeIssueKind,
    pub severity: Severity,
    pub file: String,
    pub line: usize,
    pub symbol: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmulatorAnalysisReport {
    pub emulator_root: String,
    pub analyzed_at: DateTime<Utc>,
    pub maven: MavenProjectInfo,
    pub metrics: EmulatorComponentMetrics,
    pub package_counts: BTreeMap<String, usize>,
    pub crypt: CryptConstants,
    pub cm_packets: Vec<RegisteredPacket>,
    pub sm_packets: Vec<RegisteredPacket>,
    pub cm_packet_io: BTreeMap<String, Vec<String>>,
    pub sm_packet_io: BTreeMap<String, Vec<String>>,
    pub static_data: StaticDataInventory,
    pub issues: Vec<EmulatorCodeIssue>,
    pub all_type_fqns_count: usize,
    pub config_files: Vec<String>,
}

pub struct EmulatorAnalyzer {
    max_threads: usize,
}

impl EmulatorAnalyzer {
    pub fn new(max_threads: usize) -> Self {
        Self {
            max_threads: max_threads.clamp(1, 32),
        }
    }

    pub fn analyze(
        &self,
        emulator_root: &Path,
        task: Option<&TaskHandle>,
        cancel: Option<&TaskCancellation>,
    ) -> EgResult<EmulatorAnalysisReport> {
        let root = validate_existing_dir(emulator_root)?;

        if let Some(t) = task {
            t.update(
                "Lendo pom.xml e static_data.xml",
                0,
                100,
                0,
                0,
                "Inspecionando metadados Maven Java 25 e static_data...",
            );
        }

        let maven = parse_maven_pom(&root);
        let static_data = scan_static_data(&root);

        // Collect all .java files from src/ and data/handlers/ (plus config files)
        let mut java_paths: Vec<PathBuf> = Vec::new();
        for sub in ["src", r"data\handlers", r"data\scripts"] {
            let dir = root.join(sub);
            if dir.is_dir() {
                for entry in WalkDir::new(&dir).into_iter().flatten() {
                    if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                        return Err(EgError::Cancelled);
                    }
                    if entry.file_type().is_file()
                        && entry
                            .path()
                            .extension()
                            .and_then(|e| e.to_str())
                            .map(|e| e.eq_ignore_ascii_case("java"))
                            .unwrap_or(false)
                    {
                        java_paths.push(entry.into_path());
                    }
                }
            }
        }

        let mut config_files = Vec::new();
        let cfg_dir = root.join("config");
        if cfg_dir.is_dir() {
            for entry in WalkDir::new(&cfg_dir).into_iter().flatten() {
                if entry.file_type().is_file() {
                    let rel = entry
                        .path()
                        .strip_prefix(&root)
                        .unwrap_or(entry.path())
                        .to_string_lossy()
                        .replace('\\', "/");
                    config_files.push(rel);
                }
            }
            config_files.sort();
        }

        let total_java = java_paths.len();
        if let Some(t) = task {
            t.update(
                "Analisando AST Java 25 (tree-sitter-java)",
                10,
                total_java.max(100),
                0,
                0,
                format!("Executando parser sintático/semântico em {total_java} arquivos .java..."),
            );
        }

        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(self.max_threads)
            .build()
            .map_err(|e| EgError::EmulatorAnalysis(format!("Pool paralelo: {e}")))?;

        let parsed_files: Vec<JavaFileAst> = pool.install(|| {
            java_paths
                .par_iter()
                .filter_map(|p| {
                    if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                        return None;
                    }
                    let rel = p
                        .strip_prefix(&root)
                        .unwrap_or(p)
                        .to_string_lossy()
                        .replace('\\', "/");
                    let src = std::fs::read_to_string(p).ok()?;
                    parse_java_source(&rel, &src).ok()
                })
                .collect()
        });

        if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
            return Err(EgError::Cancelled);
        }

        // Parse protocol registries & Crypt.java
        let cm_factory_path = root.join(
            r"src\com\aionemu\gameserver\network\aion\AionClientPacketFactory.java",
        );
        let sm_opcodes_path = root.join(
            r"src\com\aionemu\gameserver\network\aion\ServerPacketsOpcodes.java",
        );
        let crypt_path = root.join(r"src\com\aionemu\gameserver\network\Crypt.java");

        let cm_packets = std::fs::read_to_string(&cm_factory_path)
            .map(|s| parse_client_packet_factory(&s))
            .unwrap_or_default();
        let sm_packets = std::fs::read_to_string(&sm_opcodes_path)
            .map(|s| parse_server_packet_opcodes(&s))
            .unwrap_or_default();
        let crypt = std::fs::read_to_string(&crypt_path)
            .map(|s| parse_crypt_java(&s))
            .unwrap_or_default();

        // Build global FQN & packet registries for semantic cross-checks
        let mut all_fqns: HashSet<String> = HashSet::new();
        let mut cm_disk_classes: HashSet<String> = HashSet::new();
        let mut sm_disk_classes: HashSet<String> = HashSet::new();
        let mut package_counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut cm_packet_io: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut sm_packet_io: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut metrics = EmulatorComponentMetrics {
            config_files: config_files.len(),
            registered_cm_opcodes: cm_packets.iter().filter(|p| !p.commented_out).count(),
            registered_sm_opcodes: sm_packets.iter().filter(|p| !p.commented_out).count(),
            commented_cm_opcodes: cm_packets.iter().filter(|p| p.commented_out).count(),
            commented_sm_opcodes: sm_packets.iter().filter(|p| p.commented_out).count(),
            ..Default::default()
        };

        for ast in &parsed_files {
            if ast.relative_path.starts_with("src/") {
                metrics.core_java_files += 1;
            } else {
                metrics.handler_java_files += 1;
            }
            if ast.uses_compact_main {
                metrics.uses_java25_compact_main = true;
            }
            if ast.relative_path.contains("/handlers/ai/") {
                metrics.ai_handlers += 1;
            } else if ast.relative_path.contains("/handlers/quest/") {
                metrics.quest_handlers += 1;
            } else if ast.relative_path.contains("/handlers/instance/") {
                metrics.instance_handlers += 1;
            }

            if let Some(ref pkg) = ast.package_name {
                let top_pkg = pkg.split('.').take(4).collect::<Vec<_>>().join(".");
                *package_counts.entry(top_pkg).or_insert(0) += 1;
            }

            for ty in &ast.types {
                match ty.kind.as_str() {
                    "class" => metrics.total_classes += 1,
                    "interface" => metrics.total_interfaces += 1,
                    "enum" => metrics.total_enums += 1,
                    "record" => metrics.total_records += 1,
                    _ => {}
                }
                metrics.total_methods += ty.methods.len();
                if let Some(ref pkg) = ast.package_name {
                    all_fqns.insert(format!("{pkg}.{}", ty.name));
                }
                if ast.relative_path.contains("/clientpackets/") && ty.name.starts_with("CM_") {
                    metrics.cm_packet_files += 1;
                    cm_disk_classes.insert(ty.name.clone());
                    if let Some(rm) = ty.methods.iter().find(|m| m.name == "readImpl") {
                        cm_packet_io.insert(
                            ty.name.clone(),
                            rm.io_calls.iter().map(|c| c.method.clone()).collect(),
                        );
                    }
                } else if ast.relative_path.contains("/serverpackets/") && ty.name.starts_with("SM_")
                {
                    metrics.sm_packet_files += 1;
                    sm_disk_classes.insert(ty.name.clone());
                    if let Some(wm) = ty.methods.iter().find(|m| m.name == "writeImpl") {
                        sm_packet_io.insert(
                            ty.name.clone(),
                            wm.io_calls.iter().map(|c| c.method.clone()).collect(),
                        );
                    }
                }
            }
        }

        // Semantic Audit: collect issues without flooding memory
        let mut issues = Vec::new();
        let reg_cm_names: HashSet<&str> = cm_packets
            .iter()
            .filter(|p| !p.commented_out)
            .map(|p| p.class_name.as_str())
            .collect();
        let reg_sm_names: HashSet<&str> = sm_packets
            .iter()
            .filter(|p| !p.commented_out)
            .map(|p| p.class_name.as_str())
            .collect();

        // 1. Unregistered CM / SM classes present on disk
        for cls in &cm_disk_classes {
            if !reg_cm_names.contains(cls.as_str()) {
                issues.push(EmulatorCodeIssue {
                    kind: CodeIssueKind::UnregisteredPacket,
                    severity: Severity::Medium,
                    file: format!("src/com/aionemu/gameserver/network/aion/clientpackets/{cls}.java"),
                    line: 1,
                    symbol: cls.clone(),
                    message: format!(
                        "Pacote cliente '{cls}' existe em disco mas não está registrado em AionClientPacketFactory.java"
                    ),
                });
            }
        }
        for cls in &sm_disk_classes {
            if !reg_sm_names.contains(cls.as_str()) {
                issues.push(EmulatorCodeIssue {
                    kind: CodeIssueKind::UnregisteredPacket,
                    severity: Severity::Low,
                    file: format!("src/com/aionemu/gameserver/network/aion/serverpackets/{cls}.java"),
                    line: 1,
                    symbol: cls.clone(),
                    message: format!(
                        "Pacote servidor '{cls}' existe em disco mas não está registrado em ServerPacketsOpcodes.java"
                    ),
                });
            }
        }

        // 2. Registered opcodes whose class file is missing
        for p in cm_packets.iter().filter(|p| !p.commented_out) {
            if !cm_disk_classes.contains(&p.class_name) {
                issues.push(EmulatorCodeIssue {
                    kind: CodeIssueKind::MissingPacketClass,
                    severity: Severity::Critical,
                    file: "src/com/aionemu/gameserver/network/aion/AionClientPacketFactory.java"
                        .to_string(),
                    line: p.source_line,
                    symbol: p.class_name.clone(),
                    message: format!(
                        "Opcode CM 0x{:04X} ({}) referencia classe '{}' não encontrada em clientpackets/",
                        p.opcode, p.opcode, p.class_name
                    ),
                });
            }
        }
        for p in sm_packets.iter().filter(|p| !p.commented_out) {
            if !sm_disk_classes.contains(&p.class_name) {
                issues.push(EmulatorCodeIssue {
                    kind: CodeIssueKind::MissingPacketClass,
                    severity: Severity::Critical,
                    file: "src/com/aionemu/gameserver/network/aion/ServerPacketsOpcodes.java"
                        .to_string(),
                    line: p.source_line,
                    symbol: p.class_name.clone(),
                    message: format!(
                        "Opcode SM 0x{:04X} ({}) referencia classe '{}' não encontrada em serverpackets/",
                        p.opcode, p.opcode, p.class_name
                    ),
                });
            }
        }

        // 3. Missing static_data.xml imports
        for missing in &static_data.missing_imports {
            issues.push(EmulatorCodeIssue {
                kind: CodeIssueKind::MissingStaticDataImport,
                severity: Severity::High,
                file: "data/static_data/static_data.xml".to_string(),
                line: 1,
                symbol: missing.clone(),
                message: format!("Import '{missing}' declarado em static_data.xml não existe em disco"),
            });
        }

        // 4. Per-file AST findings (syntax errors, broken internal gameserver imports, empty packet handlers, TODOs, unannotated AI/Instance handlers)
        let mut todo_capped = 0usize;
        let mut empty_capped = 0usize;
        for ast in &parsed_files {
            if ast.syntax_error_count > 0 {
                issues.push(EmulatorCodeIssue {
                    kind: CodeIssueKind::SyntaxError,
                    severity: Severity::High,
                    file: ast.relative_path.clone(),
                    line: 1,
                    symbol: ast.relative_path.clone(),
                    message: format!(
                        "Parser AST Java 25 detectou {} nó(s) de erro sintático",
                        ast.syntax_error_count
                    ),
                });
            }

            // Internal gameserver import check (skip wildcards and inner classes)
            for imp in &ast.imports {
                if imp.starts_with("com.aionemu.gameserver.")
                    && !imp.ends_with(".*")
                    && !all_fqns.contains(imp)
                {
                    // Allow static member or nested class imports (e.g. AionConnection.State)
                    let parent_fqn = imp.rsplit_once('.').map(|(p, _)| p).unwrap_or("");
                    if !all_fqns.contains(parent_fqn) {
                        issues.push(EmulatorCodeIssue {
                            kind: CodeIssueKind::BrokenInternalImport,
                            severity: Severity::High,
                            file: ast.relative_path.clone(),
                            line: 1,
                            symbol: imp.clone(),
                            message: format!("Import interno '{imp}' não resolvido nos fontes analisados"),
                        });
                    }
                }
            }

            for ty in &ast.types {
                // Check AI / Instance handler annotations
                if ast.relative_path.contains("/handlers/ai/")
                    && !ty.name.starts_with("Abstract")
                    && !ty.annotations.iter().any(|a| a.starts_with("@AIName"))
                {
                    issues.push(EmulatorCodeIssue {
                        kind: CodeIssueKind::UnannotatedHandler,
                        severity: Severity::Medium,
                        file: ast.relative_path.clone(),
                        line: ty.start_line,
                        symbol: ty.name.clone(),
                        message: format!(
                            "Handler AI '{}' em data/handlers/ai/ sem anotação @AIName",
                            ty.name
                        ),
                    });
                }

                for m in &ty.methods {
                    if m.is_empty_body
                        && matches!(m.name.as_str(), "runImpl" | "writeImpl" | "onDialogEvent")
                        && empty_capped < 300
                    {
                        empty_capped += 1;
                        issues.push(EmulatorCodeIssue {
                            kind: CodeIssueKind::EmptyMethod,
                            severity: Severity::Medium,
                            file: ast.relative_path.clone(),
                            line: m.start_line,
                            symbol: format!("{}.{}", ty.name, m.name),
                            message: format!("Método crítico '{}' está vazio ou somente comentado", m.name),
                        });
                    } else if m.is_stub && empty_capped < 300 {
                        empty_capped += 1;
                        issues.push(EmulatorCodeIssue {
                            kind: CodeIssueKind::StubOrTodo,
                            severity: Severity::Medium,
                            file: ast.relative_path.clone(),
                            line: m.start_line,
                            symbol: format!("{}.{}", ty.name, m.name),
                            message: format!("Método '{}' contém implementação provisória/stub", m.name),
                        });
                    }
                }
            }

            for todo in &ast.todos {
                if todo_capped < 250 {
                    todo_capped += 1;
                    issues.push(EmulatorCodeIssue {
                        kind: CodeIssueKind::StubOrTodo,
                        severity: Severity::Informational,
                        file: ast.relative_path.clone(),
                        line: todo.line,
                        symbol: "TODO".to_string(),
                        message: todo.text.clone(),
                    });
                }
            }
        }

        if let Some(t) = task {
            t.update(
                "Auditoria do emulador concluída",
                total_java.max(100),
                total_java.max(100),
                0,
                issues.len(),
                format!(
                    "{} classes, {} CM, {} SM, {} achados semânticos",
                    metrics.total_classes,
                    metrics.registered_cm_opcodes,
                    metrics.registered_sm_opcodes,
                    issues.len()
                ),
            );
        }

        Ok(EmulatorAnalysisReport {
            emulator_root: root.display().to_string(),
            analyzed_at: Utc::now(),
            maven,
            metrics,
            package_counts,
            crypt,
            cm_packets,
            sm_packets,
            cm_packet_io,
            sm_packet_io,
            static_data,
            issues,
            all_type_fqns_count: all_fqns.len(),
            config_files,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn analyzes_mini_java25_emulator_and_detects_issues() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("src/com/aionemu/gameserver/network/aion/clientpackets")).unwrap();
        std::fs::create_dir_all(root.join("data/static_data")).unwrap();

        std::fs::write(
            root.join("pom.xml"),
            r#"<project><groupId>com.aionemu</groupId><artifactId>test-gs</artifactId><version>5.0.0</version><properties><maven.compiler.release>25</maven.compiler.release></properties></project>"#,
        ).unwrap();
        std::fs::write(
            root.join("data/static_data/static_data.xml"),
            r#"<static_data><import file="missing_items.xml"/></static_data>"#,
        ).unwrap();
        std::fs::write(
            root.join("src/com/aionemu/gameserver/network/aion/AionClientPacketFactory.java"),
            r#"package com.aionemu.gameserver.network.aion;
public class AionClientPacketFactory {
    static {
        packets[0] = new PacketInfo<>(CM_PING.class, State.IN_GAME); // [C_ALIVE]
        packets[1] = new PacketInfo<>(CM_MISSING.class, State.IN_GAME);
    }
}"#,
        ).unwrap();
        std::fs::write(
            root.join("src/com/aionemu/gameserver/network/aion/clientpackets/CM_PING.java"),
            r#"package com.aionemu.gameserver.network.aion.clientpackets;
public class CM_PING {
    protected void readImpl() { readD(); }
    protected void runImpl() { }
}"#,
        ).unwrap();
        std::fs::write(
            root.join("src/com/aionemu/gameserver/network/aion/clientpackets/CM_ORPHAN.java"),
            r#"package com.aionemu.gameserver.network.aion.clientpackets;
public class CM_ORPHAN { }"#,
        ).unwrap();

        let analyzer = EmulatorAnalyzer::new(2);
        let report = analyzer.analyze(root, None, None).unwrap();
        assert_eq!(report.maven.java_release, "25");
        assert_eq!(report.metrics.registered_cm_opcodes, 2);
        assert!(report.issues.iter().any(|i| i.kind == CodeIssueKind::MissingPacketClass && i.symbol == "CM_MISSING"));
        assert!(report.issues.iter().any(|i| i.kind == CodeIssueKind::UnregisteredPacket && i.symbol == "CM_ORPHAN"));
        assert!(report.issues.iter().any(|i| i.kind == CodeIssueKind::EmptyMethod && i.symbol == "CM_PING.runImpl"));
        assert!(report.issues.iter().any(|i| i.kind == CodeIssueKind::MissingStaticDataImport));
    }
}
