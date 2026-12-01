use crate::java_ast::{JavaFileAst, PacketIoCall, parse_java_source};
use crate::protocol_index::{
    CryptConstants, OpcodeStateCollision, RegisteredPacket, detect_active_client_dispatcher,
    parse_client_packet_factory, parse_crypt_java, parse_packet_handler_factory,
    parse_server_packet_opcodes,
};
use crate::static_data_index::{StaticDataInventory, parse_maven_pom, scan_static_data};
use chrono::{DateTime, Utc};
use eg_core::{
    DiagnosticCertainty, EgError, EgResult, Severity, TaskCancellation, TaskHandle,
    validate_existing_dir,
};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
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
    #[serde(default)]
    pub total_annotations: usize,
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
    #[serde(default)]
    pub jep513_flexible_constructors: usize,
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
    OpcodeStateCollision,
    UnresolvedOpcodeConstant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmulatorCodeIssue {
    pub kind: CodeIssueKind,
    pub severity: Severity,
    #[serde(default)]
    pub certainty: DiagnosticCertainty,
    pub file: String,
    pub line: usize,
    pub symbol: String,
    pub message: String,
}

/// Complete AST-level architectural profile of a Client (CM/C) or Server (SM/S) packet class.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PacketCodeProfile {
    pub class_name: String,
    pub direction: String, // "C->S" or "S->C"
    pub relative_path: String,
    pub superclass: Option<String>,
    pub is_abstract: bool,
    pub has_explicit_super_opcode: bool,
    pub io_calls: Vec<PacketIoCall>,
    pub delegates_io_helper: bool,
    pub min_fixed_bytes: usize,
    pub max_fixed_bytes: Option<usize>,
    pub services_called: Vec<String>,
    pub sent_packets: Vec<String>,
    pub validations: Vec<String>,
    /// All emulator classes (CM packets, Services, Controllers, AI/Quest handlers) that instantiate/send this SM packet
    pub callers: Vec<String>,
    pub doc_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmulatorAnalysisReport {
    pub emulator_root: String,
    pub analyzed_at: DateTime<Utc>,
    pub maven: MavenProjectInfo,
    pub metrics: EmulatorComponentMetrics,
    pub package_counts: BTreeMap<String, usize>,
    pub crypt: CryptConstants,
    #[serde(default)]
    pub active_client_dispatcher: String,
    #[serde(default)]
    pub opcode_collisions: Vec<OpcodeStateCollision>,
    pub cm_packets: Vec<RegisteredPacket>,
    pub sm_packets: Vec<RegisteredPacket>,
    pub cm_packet_io: BTreeMap<String, Vec<String>>,
    pub sm_packet_io: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub packet_profiles: BTreeMap<String, PacketCodeProfile>,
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

        // Build complete symbol tables BEFORE parsing dispatchers so constant references
        // like `CM_USER_CLASSIC_HAIRSTYLE.REGISTER` resolve accurately!
        let mut all_fqns: HashSet<String> = HashSet::new();
        let mut all_static_fqns: HashSet<String> = HashSet::new();
        let mut class_constants: HashMap<String, BTreeMap<String, i64>> = HashMap::new();
        let mut superclass_map: HashMap<String, String> = HashMap::new();
        let mut type_abstract_map: HashMap<String, bool> = HashMap::new();
        let mut sm_callers_map: HashMap<String, Vec<String>> = HashMap::new();
        let mut package_counts: BTreeMap<String, usize> = BTreeMap::new();

        for ast in &parsed_files {
            if let Some(ref pkg) = ast.package_name {
                let top_pkg = pkg.split('.').take(4).collect::<Vec<_>>().join(".");
                *package_counts.entry(top_pkg).or_insert(0) += 1;
            }
            for ty in &ast.types {
                if let Some(ref pkg) = ast.package_name {
                    let fqn = format!("{pkg}.{}", ty.qualified_in_package);
                    all_fqns.insert(fqn.clone());
                    for mem in &ty.static_members {
                        all_static_fqns.insert(format!("{fqn}.{mem}"));
                    }
                    for ec in &ty.enum_constants {
                        all_static_fqns.insert(format!("{fqn}.{ec}"));
                    }
                }
                if !ty.static_int_constants.is_empty() {
                    class_constants
                        .entry(ty.name.clone())
                        .or_default()
                        .extend(ty.static_int_constants.clone());
                }
                if let Some(ref sc) = ty.superclass {
                    superclass_map.insert(ty.name.clone(), sc.clone());
                }
                type_abstract_map.insert(ty.name.clone(), ty.is_abstract);

                // Track every caller of SM_* / S_* packets across the entire codebase!
                for sent in &ty.sent_packets_all {
                    let entry = sm_callers_map.entry(sent.clone()).or_default();
                    let caller_label = format!("{} ({})", ty.name, ast.relative_path);
                    if !entry.contains(&caller_label) {
                        entry.push(caller_label);
                    }
                }
            }
        }

        // Discover active client packet dispatcher via AionConnection.java (EGM R1!)
        let aion_conn_path =
            root.join(r"src\com\aionemu\gameserver\network\aion\AionConnection.java");
        let aion_conn_src = std::fs::read_to_string(&aion_conn_path).ok();
        let crypt_path = root.join(r"src\com\aionemu\gameserver\network\Crypt.java");
        let handler_path =
            root.join(r"src\com\aionemu\gameserver\network\aion\AionPacketHandler.java");
        let mut crypt = std::fs::read_to_string(&crypt_path)
            .map(|s| parse_crypt_java(&s))
            .unwrap_or_default();
        if crypt.client_opcode_xor.is_none() {
            if let Ok(hs) = std::fs::read_to_string(&handler_path) {
                let fallback = parse_crypt_java(&hs);
                if crypt.client_opcode_xor.is_none() {
                    crypt.client_opcode_xor = fallback.client_opcode_xor;
                }
                if crypt.client_opcode_offset.is_none() {
                    crypt.client_opcode_offset = fallback.client_opcode_offset;
                }
            }
        }

        let preferred_rel = detect_active_client_dispatcher(aion_conn_src.as_deref());
        let preferred_abs = root.join(preferred_rel.replace('/', "\\"));
        let legacy_rel = "src/com/aionemu/gameserver/network/aion/AionClientPacketFactory.java";
        let legacy_abs = root.join(legacy_rel.replace('/', "\\"));

        let (active_client_dispatcher, cm_packets, opcode_collisions, unresolved_constants) =
            if preferred_abs.is_file() && preferred_rel.ends_with("AionPacketHandlerFactory.java") {
                let src = std::fs::read_to_string(&preferred_abs).unwrap_or_default();
                let (pkts, colls, unres) =
                    parse_packet_handler_factory(&src, &crypt, &class_constants, preferred_rel);
                (preferred_rel.to_string(), pkts, colls, unres)
            } else if legacy_abs.is_file() {
                let src = std::fs::read_to_string(&legacy_abs).unwrap_or_default();
                let pkts = parse_client_packet_factory(&src);
                (legacy_rel.to_string(), pkts, Vec::new(), Vec::new())
            } else {
                (preferred_rel.to_string(), Vec::new(), Vec::new(), Vec::new())
            };

        let sm_opcodes_path = root.join(
            r"src\com\aionemu\gameserver\network\aion\ServerPacketsOpcodes.java",
        );
        let sm_packets = std::fs::read_to_string(&sm_opcodes_path)
            .map(|s| parse_server_packet_opcodes(&s))
            .unwrap_or_default();

        // Collect all packet classes by real superclass hierarchy (NOT just SM_ prefix!)
        let mut cm_disk_classes: HashMap<String, String> = HashMap::new();
        let mut sm_disk_classes: HashMap<String, String> = HashMap::new();
        let mut cm_packet_io: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut sm_packet_io: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut packet_profiles: BTreeMap<String, PacketCodeProfile> = BTreeMap::new();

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
            if ast.uses_jep513_flexible_constructor {
                metrics.jep513_flexible_constructors += 1;
            }
            if ast.relative_path.contains("/handlers/ai/") {
                metrics.ai_handlers += 1;
            } else if ast.relative_path.contains("/handlers/quest/") {
                metrics.quest_handlers += 1;
            } else if ast.relative_path.contains("/handlers/instance/") {
                metrics.instance_handlers += 1;
            }

            for ty in &ast.types {
                match ty.kind.as_str() {
                    "class" => metrics.total_classes += 1,
                    "interface" => metrics.total_interfaces += 1,
                    "enum" => metrics.total_enums += 1,
                    "record" => metrics.total_records += 1,
                    "annotation" => metrics.total_annotations += 1,
                    _ => {}
                }
                metrics.total_methods += ty.methods.len();

                // Only evaluate top-level packet classes (avoid inner helper classes inside packets)
                if ty.qualified_in_package.contains('.') {
                    continue;
                }

                let is_cm = is_descendant_of(&ty.name, "AionClientPacket", &superclass_map)
                    || (ast.relative_path.contains("/clientpackets/")
                        && (ty.name.starts_with("CM_") || ty.name.starts_with("C_")));
                let is_sm = is_descendant_of(&ty.name, "AionServerPacket", &superclass_map)
                    || (ast.relative_path.contains("/serverpackets/")
                        && (ty.name.starts_with("SM_") || ty.name.starts_with("S_")));

                if is_cm && ty.name != "AionClientPacket" {
                    metrics.cm_packet_files += 1;
                    cm_disk_classes.insert(ty.name.clone(), ast.relative_path.clone());
                    let read_m = ty.methods.iter().find(|m| m.name == "readImpl");
                    let run_m = ty.methods.iter().find(|m| m.name == "runImpl");
                    let io_calls = read_m.map(|m| m.io_calls.clone()).unwrap_or_default();
                    let delegates = read_m.map(|m| m.delegates_io_helper).unwrap_or(false);
                    let (min_b, max_b) = compute_io_byte_bounds(&io_calls, delegates);
                    cm_packet_io.insert(
                        ty.name.clone(),
                        io_calls.iter().map(|c| c.method.clone()).collect(),
                    );
                    packet_profiles.insert(
                        ty.name.clone(),
                        PacketCodeProfile {
                            class_name: ty.name.clone(),
                            direction: "C->S".into(),
                            relative_path: ast.relative_path.clone(),
                            superclass: ty.superclass.clone(),
                            is_abstract: ty.is_abstract,
                            has_explicit_super_opcode: ty.super_opcode_arg.is_some(),
                            io_calls,
                            delegates_io_helper: delegates,
                            min_fixed_bytes: min_b,
                            max_fixed_bytes: max_b,
                            services_called: run_m.map(|m| m.services_called.clone()).unwrap_or_default(),
                            sent_packets: ty.sent_packets_all.clone(),
                            validations: run_m.map(|m| m.validations.clone()).unwrap_or_default(),
                            callers: Vec::new(),
                            doc_summary: ty.doc_summary.clone(),
                        },
                    );
                } else if is_sm && ty.name != "AionServerPacket" {
                    metrics.sm_packet_files += 1;
                    sm_disk_classes.insert(ty.name.clone(), ast.relative_path.clone());
                    let write_m = ty.methods.iter().find(|m| m.name == "writeImpl");
                    let io_calls = write_m.map(|m| m.io_calls.clone()).unwrap_or_default();
                    let delegates = write_m.map(|m| m.delegates_io_helper).unwrap_or(false);
                    let (min_b, max_b) = compute_io_byte_bounds(&io_calls, delegates);
                    sm_packet_io.insert(
                        ty.name.clone(),
                        io_calls.iter().map(|c| c.method.clone()).collect(),
                    );
                    let mut callers = sm_callers_map.get(&ty.name).cloned().unwrap_or_default();
                    callers.sort();
                    callers.truncate(40);
                    packet_profiles.insert(
                        ty.name.clone(),
                        PacketCodeProfile {
                            class_name: ty.name.clone(),
                            direction: "S->C".into(),
                            relative_path: ast.relative_path.clone(),
                            superclass: ty.superclass.clone(),
                            is_abstract: ty.is_abstract,
                            has_explicit_super_opcode: ty.super_opcode_arg.is_some(),
                            io_calls,
                            delegates_io_helper: delegates,
                            min_fixed_bytes: min_b,
                            max_fixed_bytes: max_b,
                            services_called: write_m.map(|m| m.services_called.clone()).unwrap_or_default(),
                            sent_packets: Vec::new(),
                            validations: write_m.map(|m| m.validations.clone()).unwrap_or_default(),
                            callers,
                            doc_summary: ty.doc_summary.clone(),
                        },
                    );
                }
            }
        }

        // Semantic Audit with strict anti-false-positive rules (Section 3 & EGM R1/R2)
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

        // 0. Genuine same-state wire opcode collisions in active dispatcher
        for col in &opcode_collisions {
            issues.push(EmulatorCodeIssue {
                kind: CodeIssueKind::OpcodeStateCollision,
                severity: Severity::High,
                certainty: DiagnosticCertainty::ConfirmedIncompatible,
                file: active_client_dispatcher.clone(),
                line: col.later_line,
                symbol: format!("{} vs {}", col.earlier_class, col.later_class),
                message: format!(
                    "Colisão no estado {}: wire 0x{:04X} registrado em {} (linha {}) é sobrescrito por {} (linha {})",
                    col.state, col.wire_opcode, col.earlier_class, col.earlier_line, col.later_class, col.later_line
                ),
            });
        }
        for (line_no, expr) in &unresolved_constants {
            issues.push(EmulatorCodeIssue {
                kind: CodeIssueKind::UnresolvedOpcodeConstant,
                severity: Severity::Low,
                certainty: DiagnosticCertainty::UnknownInsufficientEvidence,
                file: active_client_dispatcher.clone(),
                line: *line_no,
                symbol: expr.clone(),
                message: format!("Constante de opcode não resolvida estaticamente: {expr}"),
            });
        }

        // 1. Unregistered concrete CM / SM classes (skipping abstract bases, super(opCode), and inherited SM opcodes!)
        for (cls, rel_path) in &cm_disk_classes {
            if type_abstract_map.get(cls).copied().unwrap_or(false) {
                continue;
            }
            if !reg_cm_names.contains(cls.as_str()) {
                issues.push(EmulatorCodeIssue {
                    kind: CodeIssueKind::UnregisteredPacket,
                    severity: Severity::Informational,
                    certainty: DiagnosticCertainty::NotFoundInSource,
                    file: rel_path.clone(),
                    line: 1,
                    symbol: cls.clone(),
                    message: format!(
                        "Pacote cliente '{cls}' existe em disco mas não possui registro ativo em {active_client_dispatcher} (pode ser legado/desativado no Classic 5.0)"
                    ),
                });
            }
        }
        for (cls, rel_path) in &sm_disk_classes {
            if type_abstract_map.get(cls).copied().unwrap_or(false) {
                continue;
            }
            let has_explicit_super = packet_profiles
                .get(cls)
                .map(|p| p.has_explicit_super_opcode)
                .unwrap_or(false);
            if has_explicit_super {
                continue;
            }
            // ServerPacketsOpcodes.getOpcode walks full superclass chain (EGM R2 / P1-6)!
            if !reg_sm_names.contains(cls.as_str())
                && !has_registered_ancestor(cls, &reg_sm_names, &superclass_map)
            {
                issues.push(EmulatorCodeIssue {
                    kind: CodeIssueKind::UnregisteredPacket,
                    severity: Severity::Informational,
                    certainty: DiagnosticCertainty::NotFoundInSource,
                    file: rel_path.clone(),
                    line: 1,
                    symbol: cls.clone(),
                    message: format!(
                        "Pacote servidor '{cls}' existe em disco sem registro direto ou herdado em ServerPacketsOpcodes.java (pode ser legado)"
                    ),
                });
            }
        }

        // 2. Registered opcodes whose class file is genuinely missing (checked across ALL disk classes!)
        let all_simple_names: HashSet<&str> = parsed_files
            .iter()
            .flat_map(|a| a.types.iter().map(|t| t.name.as_str()))
            .collect();
        for p in cm_packets.iter().filter(|p| !p.commented_out) {
            if !cm_disk_classes.contains_key(&p.class_name)
                && !all_simple_names.contains(p.class_name.as_str())
            {
                issues.push(EmulatorCodeIssue {
                    kind: CodeIssueKind::MissingPacketClass,
                    severity: Severity::Critical,
                    certainty: DiagnosticCertainty::ConfirmedIncompatible,
                    file: p.source_file.clone(),
                    line: p.source_line,
                    symbol: p.class_name.clone(),
                    message: format!(
                        "Opcode CM 0x{:04X} referencia classe '{}' não encontrada no código-fonte",
                        p.opcode, p.class_name
                    ),
                });
            }
        }
        for p in sm_packets.iter().filter(|p| !p.commented_out) {
            if !sm_disk_classes.contains_key(&p.class_name)
                && !all_simple_names.contains(p.class_name.as_str())
            {
                issues.push(EmulatorCodeIssue {
                    kind: CodeIssueKind::MissingPacketClass,
                    severity: Severity::Critical,
                    certainty: DiagnosticCertainty::ConfirmedIncompatible,
                    file: p.source_file.clone(),
                    line: p.source_line,
                    symbol: p.class_name.clone(),
                    message: format!(
                        "Opcode SM 0x{:04X} referencia classe '{}' não encontrada no código-fonte",
                        p.opcode, p.class_name
                    ),
                });
            }
        }

        // 3. Missing static_data.xml imports
        for missing in &static_data.missing_imports {
            issues.push(EmulatorCodeIssue {
                kind: CodeIssueKind::MissingStaticDataImport,
                severity: Severity::High,
                certainty: DiagnosticCertainty::ConfirmedIncompatible,
                file: "data/static_data/static_data.xml".to_string(),
                line: 1,
                symbol: missing.clone(),
                message: format!("Import '{missing}' declarado em static_data.xml não existe em disco"),
            });
        }

        // 4. Per-file AST findings (strictly filtered against false positives!)
        let mut todo_capped = 0usize;
        let mut empty_capped = 0usize;
        for ast in &parsed_files {
            if ast.syntax_error_count > 0 {
                issues.push(EmulatorCodeIssue {
                    kind: CodeIssueKind::SyntaxError,
                    severity: Severity::High,
                    certainty: DiagnosticCertainty::Probable,
                    file: ast.relative_path.clone(),
                    line: 1,
                    symbol: ast.relative_path.clone(),
                    message: format!(
                        "Parser AST Java 25 detectou {} nó(s) de erro sintático",
                        ast.syntax_error_count
                    ),
                });
            }

            // Internal gameserver import check (resolving classes, @interface, records, nested types)
            for imp in &ast.imports {
                if imp.starts_with("com.aionemu.gameserver.")
                    && !imp.ends_with(".*")
                    && !resolve_internal_fqn(imp, &all_fqns, &all_static_fqns, false)
                {
                    issues.push(EmulatorCodeIssue {
                        kind: CodeIssueKind::BrokenInternalImport,
                        severity: Severity::High,
                        certainty: DiagnosticCertainty::ConfirmedIncompatible,
                        file: ast.relative_path.clone(),
                        line: 1,
                        symbol: imp.clone(),
                        message: format!("Import interno '{imp}' não resolvido nos fontes analisados"),
                    });
                }
            }
            for simp in &ast.static_imports {
                if simp.starts_with("com.aionemu.gameserver.")
                    && !simp.ends_with(".*")
                    && !resolve_internal_fqn(simp, &all_fqns, &all_static_fqns, true)
                {
                    issues.push(EmulatorCodeIssue {
                        kind: CodeIssueKind::BrokenInternalImport,
                        severity: Severity::Medium,
                        certainty: DiagnosticCertainty::Probable,
                        file: ast.relative_path.clone(),
                        line: 1,
                        symbol: simp.clone(),
                        message: format!(
                            "Import estático interno '{simp}' não localizado nos símbolos analisados"
                        ),
                    });
                }
            }

            for ty in &ast.types {
                if ty.qualified_in_package.contains('.') {
                    continue;
                }
                // Check concrete AI handlers only (skip abstract base classes & GeneralNpcAI base)
                if ast.relative_path.contains("/handlers/ai/")
                    && !ty.is_abstract
                    && !ty.name.starts_with("Abstract")
                    && !ty.name.ends_with("BaseAI")
                    && ty.name != "SiegeNpcAI"
                    && !ty.annotations.iter().any(|a| a.starts_with("@AIName"))
                {
                    issues.push(EmulatorCodeIssue {
                        kind: CodeIssueKind::UnannotatedHandler,
                        severity: Severity::Low,
                        certainty: DiagnosticCertainty::Probable,
                        file: ast.relative_path.clone(),
                        line: ty.start_line,
                        symbol: ty.name.clone(),
                        message: format!(
                            "Handler AI concreto '{}' em data/handlers/ai/ sem anotação @AIName (verifique se é classe base estendida por outros handlers)",
                            ty.name
                        ),
                    });
                }

                // Skip base packet/abstract classes and documented telemetry/ACK no-ops
                let is_intentional_noop = is_documented_noop_packet(&ty.name, &ty.doc_summary);
                for m in &ty.methods {
                    if m.is_empty_body
                        && !m.is_abstract
                        && !ty.is_abstract
                        && !is_intentional_noop
                        && matches!(m.name.as_str(), "runImpl" | "writeImpl" | "onDialogEvent")
                        && empty_capped < 150
                    {
                        empty_capped += 1;
                        issues.push(EmulatorCodeIssue {
                            kind: CodeIssueKind::EmptyMethod,
                            severity: Severity::Low,
                            certainty: DiagnosticCertainty::Probable,
                            file: ast.relative_path.clone(),
                            line: m.start_line,
                            symbol: format!("{}.{}", ty.name, m.name),
                            message: format!(
                                "Método '{}' está vazio ou somente comentado (confirme se o pacote é propositalmente sem ação)",
                                m.name
                            ),
                        });
                    } else if m.is_stub && empty_capped < 150 {
                        empty_capped += 1;
                        issues.push(EmulatorCodeIssue {
                            kind: CodeIssueKind::StubOrTodo,
                            severity: Severity::Medium,
                            certainty: DiagnosticCertainty::Probable,
                            file: ast.relative_path.clone(),
                            line: m.start_line,
                            symbol: format!("{}.{}", ty.name, m.name),
                            message: format!("Método '{}' contém implementação provisória/stub", m.name),
                        });
                    }
                }
            }

            for todo in &ast.todos {
                if todo_capped < 120 {
                    todo_capped += 1;
                    issues.push(EmulatorCodeIssue {
                        kind: CodeIssueKind::StubOrTodo,
                        severity: Severity::Informational,
                        certainty: DiagnosticCertainty::UnknownInsufficientEvidence,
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
                    "{} classes, {} CM ativos ({}), {} SM ativos, {} achados",
                    metrics.total_classes,
                    metrics.registered_cm_opcodes,
                    active_client_dispatcher
                        .rsplit('/')
                        .next()
                        .unwrap_or("dispatcher"),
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
            active_client_dispatcher,
            opcode_collisions,
            cm_packets,
            sm_packets,
            cm_packet_io,
            sm_packet_io,
            packet_profiles,
            static_data,
            issues,
            all_type_fqns_count: all_fqns.len(),
            config_files,
        })
    }
}

fn is_descendant_of(name: &str, ancestor: &str, super_map: &HashMap<String, String>) -> bool {
    let mut cur = name;
    let mut visited = HashSet::new();
    while let Some(parent) = super_map.get(cur) {
        if parent == ancestor {
            return true;
        }
        if !visited.insert(parent.as_str()) {
            break;
        }
        cur = parent.as_str();
    }
    false
}

fn has_registered_ancestor(
    cls: &str,
    registered: &HashSet<&str>,
    super_map: &HashMap<String, String>,
) -> bool {
    let mut cur = cls;
    let mut visited = HashSet::new();
    while let Some(parent) = super_map.get(cur) {
        if registered.contains(parent.as_str()) {
            return true;
        }
        if !visited.insert(parent.as_str()) {
            break;
        }
        cur = parent.as_str();
    }
    false
}

fn resolve_internal_fqn(
    imp: &str,
    all_fqns: &HashSet<String>,
    all_static_fqns: &HashSet<String>,
    is_static: bool,
) -> bool {
    if all_fqns.contains(imp) || (is_static && all_static_fqns.contains(imp)) {
        return true;
    }
    // Walk ancestor prefixes to allow nested classes (Outer.Inner.Leaf) and static member imports
    let mut cur = imp;
    while let Some((prefix, _)) = cur.rsplit_once('.') {
        if all_fqns.contains(prefix) {
            return true;
        }
        cur = prefix;
    }
    false
}

fn is_documented_noop_packet(class_name: &str, doc: &str) -> bool {
    let up = class_name.to_ascii_uppercase();
    if up.contains("_ACK")
        || up.contains("PERF_METRICS")
        || up.contains("ENV_REPORT")
        || up.contains("PING_STATE")
        || up.contains("PING_SYNC")
        || up.contains("TELEMETRY")
        || up.contains("STAGE_CHANGE")
        || up.contains("MOTION_ACK")
        || up.contains("SCENE_ACK")
        || up.contains("EVENT_ACK")
        || up.contains("HEARTBEAT")
        || up.contains("_UNK")
        || up.ends_with("_BEGIN")
        || up == "CM_AUTH_SUCCESS"
        || up == "CM_BOARD_BUSINESS"
    {
        return true;
    }
    let dl = doc.to_ascii_lowercase();
    dl.contains("sem resposta") || dl.contains("no-op") || dl.contains("vazio") || dl.contains("ignorado")
}

fn compute_io_byte_bounds(calls: &[PacketIoCall], delegates_helper: bool) -> (usize, Option<usize>) {
    let mut min_total = 0usize;
    let mut max_total: Option<usize> = if delegates_helper { None } else { Some(0) };
    for c in calls {
        let (mn, mx) = c.byte_bounds();
        min_total = min_total.saturating_add(mn);
        max_total = match (max_total, mx) {
            (Some(acc), Some(v)) => Some(acc.saturating_add(v)),
            _ => None,
        };
    }
    (min_total, max_total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn analyzes_mini_java25_emulator_and_detects_real_issues_without_false_positives() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("src/com/aionemu/gameserver/network/aion/clientpackets")).unwrap();
        std::fs::create_dir_all(root.join("src/com/aionemu/gameserver/network/aion/serverpackets")).unwrap();
        std::fs::create_dir_all(root.join("src/com/aionemu/gameserver/network/factories")).unwrap();
        std::fs::create_dir_all(root.join("src/com/aionemu/gameserver/ai")).unwrap();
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
            root.join("src/com/aionemu/gameserver/ai/AIName.java"),
            r#"package com.aionemu.gameserver.ai; public @interface AIName { String value(); }"#,
        ).unwrap();
        std::fs::write(
            root.join("src/com/aionemu/gameserver/network/aion/AionConnection.java"),
            r#"package com.aionemu.gameserver.network.aion;
public class AionConnection {
    void init() { var x = com.aionemu.gameserver.network.factories.AionPacketHandlerFactory.getInstance(); }
}"#,
        ).unwrap();
        std::fs::write(
            root.join("src/com/aionemu/gameserver/network/factories/AionPacketHandlerFactory.java"),
            r#"package com.aionemu.gameserver.network.factories;
public class AionPacketHandlerFactory {
    public AionPacketHandlerFactory() {
        addPacket(CM_PING.class, 0xF2, State.IN_GAME); // [C_ALIVE]
        addPacket(CM_MISSING.class, 0xE0, State.IN_GAME);
    }
}"#,
        ).unwrap();
        std::fs::write(
            root.join("src/com/aionemu/gameserver/network/aion/ServerPacketsOpcodes.java"),
            r#"package com.aionemu.gameserver.network.aion;
public class ServerPacketsOpcodes {
    static { addPacketOpcode(270, S_SERVER_ENV.class); }
}"#,
        ).unwrap();
        std::fs::write(
            root.join("src/com/aionemu/gameserver/network/aion/clientpackets/CM_PING.java"),
            r#"package com.aionemu.gameserver.network.aion.clientpackets;
import com.aionemu.gameserver.ai.AIName;
public class CM_PING extends AionClientPacket {
    protected void readImpl() { readD(); }
    protected void runImpl() { }
}"#,
        ).unwrap();
        std::fs::write(
            root.join("src/com/aionemu/gameserver/network/aion/serverpackets/S_SERVER_ENV.java"),
            r#"package com.aionemu.gameserver.network.aion.serverpackets;
public class S_SERVER_ENV extends AionServerPacket {
    protected void writeImpl() { writeD(1); }
}"#,
        ).unwrap();
        std::fs::write(
            root.join("src/com/aionemu/gameserver/network/aion/clientpackets/CM_ORPHAN.java"),
            r#"package com.aionemu.gameserver.network.aion.clientpackets;
public class CM_ORPHAN extends AionClientPacket { }"#,
        ).unwrap();

        let analyzer = EmulatorAnalyzer::new(2);
        let report = analyzer.analyze(root, None, None).unwrap();
        assert_eq!(report.maven.java_release, "25");
        assert!(report.active_client_dispatcher.ends_with("AionPacketHandlerFactory.java"));
        assert_eq!(report.metrics.registered_cm_opcodes, 2);
        assert!(
            !report.issues.iter().any(|i| i.kind == CodeIssueKind::BrokenInternalImport),
            "@interface AIName import must resolve with zero false positives"
        );
        assert!(
            !report.issues.iter().any(|i| i.kind == CodeIssueKind::MissingPacketClass && i.symbol == "S_SERVER_ENV"),
            "S_SERVER_ENV must be recognized as valid server packet"
        );
        assert!(report.issues.iter().any(|i| i.kind == CodeIssueKind::MissingPacketClass && i.symbol == "CM_MISSING"));
        assert!(report.issues.iter().any(|i| i.kind == CodeIssueKind::UnregisteredPacket && i.symbol == "CM_ORPHAN"));
        assert!(report.issues.iter().any(|i| i.kind == CodeIssueKind::EmptyMethod && i.symbol == "CM_PING.runImpl"));
        assert!(report.issues.iter().any(|i| i.kind == CodeIssueKind::MissingStaticDataImport));
    }
}
