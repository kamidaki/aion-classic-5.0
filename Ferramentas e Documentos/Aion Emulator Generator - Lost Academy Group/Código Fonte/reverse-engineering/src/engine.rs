use crate::manager::{GhidraHealthStatus, GhidraManager};
use crate::pe_scanner::scan_pe_for_aion_protocol;
use chrono::{DateTime, Utc};
use eg_client_parser::PeInspection;
use eg_core::{
    AppLogger, AppPaths, EgError, EgResult, ReverseEngineeringSession, TaskCancellation,
    TaskHandle, hidden_command, kill_process_tree, sha256_file, validate_existing_file,
};
use eg_database::{BinaryCacheEntry, Database};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedFunction {
    pub name: String,
    pub address: String,
    pub size: u64,
    pub param_count: usize,
    pub calling_convention: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedSymbol {
    pub name: String,
    pub address: String,
    pub kind: String,
    pub external: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedString {
    pub address: String,
    pub value: String,
    pub protocol_relevant: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedXref {
    pub from_address: String,
    pub to_address: String,
    pub function: String,
    pub symbol_or_string: String,
    pub ref_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedStructField {
    pub name: String,
    pub offset: usize,
    pub data_type: String,
    pub length: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedStruct {
    pub name: String,
    pub size: usize,
    pub field_count: usize,
    #[serde(default)]
    pub fields: Vec<ExtractedStructField>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallGraphEdge {
    pub caller: String,
    pub caller_address: String,
    pub callee: String,
    pub callee_address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecompiledFunctionSnippet {
    pub name: String,
    pub address: String,
    #[serde(default)]
    pub signature: String,
    #[serde(default)]
    pub c_pseudocode: String,
    #[serde(default)]
    pub callers: Vec<String>,
    #[serde(default)]
    pub callees: Vec<String>,
    #[serde(default)]
    pub referenced_strings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativePacketFlow {
    pub packet_symbol: String,
    pub handler_function: String,
    pub handler_address: String,
    #[serde(default)]
    pub c_pseudocode: String,
    #[serde(default)]
    pub callers: Vec<String>,
    #[serde(default)]
    pub callees: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedOpcodeCandidate {
    pub name: String,
    pub direction: String,
    pub opcode: Option<u16>,
    pub source: String,
    pub evidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReverseEngineeringReport {
    pub session_id: String,
    pub binary_path: String,
    pub binary_name: String,
    pub binary_sha256: String,
    pub binary_size: u64,
    pub ghidra_version: String,
    pub cache_hit: bool,
    pub ghidra_executed: bool,
    pub pe: PeInspection,
    pub total_functions: usize,
    pub total_symbols: usize,
    pub total_strings: usize,
    pub functions: Vec<ExtractedFunction>,
    pub symbols: Vec<ExtractedSymbol>,
    pub strings: Vec<ExtractedString>,
    pub xrefs: Vec<ExtractedXref>,
    pub structs: Vec<ExtractedStruct>,
    #[serde(default)]
    pub call_edges: Vec<CallGraphEdge>,
    #[serde(default)]
    pub decompiled_functions: Vec<DecompiledFunctionSnippet>,
    #[serde(default)]
    pub packet_flows: Vec<NativePacketFlow>,
    #[serde(default)]
    pub packed_limitation: Option<String>,
    pub opcode_candidates: Vec<ExtractedOpcodeCandidate>,
    pub warnings: Vec<String>,
    pub report_markdown_path: Option<String>,
    pub analyzed_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct GhidraRunOptions {
    pub run_ghidra_headless: bool,
    pub force_reanalyze: bool,
    pub skip_headless_if_packed: bool,
    pub analysis_timeout_seconds: u64,
    pub max_java_memory_mb: u32,
}

impl Default for GhidraRunOptions {
    fn default() -> Self {
        Self {
            run_ghidra_headless: true,
            force_reanalyze: false,
            skip_headless_if_packed: true,
            analysis_timeout_seconds: 300,
            max_java_memory_mb: 4096,
        }
    }
}

#[derive(Debug, Deserialize)]
struct GhidraScriptExport {
    #[serde(default)]
    total_functions: usize,
    #[serde(default)]
    total_symbols: usize,
    #[serde(default)]
    total_strings: usize,
    #[serde(default)]
    functions: Vec<ExtractedFunction>,
    #[serde(default)]
    symbols: Vec<ExtractedSymbol>,
    #[serde(default)]
    strings: Vec<ExtractedString>,
    #[serde(default)]
    xrefs: Vec<ExtractedXref>,
    #[serde(default)]
    structs: Vec<ExtractedStruct>,
    #[serde(default)]
    call_edges: Vec<CallGraphEdge>,
    #[serde(default)]
    decompiled_functions: Vec<DecompiledFunctionSnippet>,
    #[serde(default)]
    packet_flows: Vec<NativePacketFlow>,
}

pub struct ReverseEngineeringEngine {
    manager: GhidraManager,
    db: Database,
    logger: AppLogger,
    output_dir: PathBuf,
}

impl ReverseEngineeringEngine {
    pub fn new(paths: &AppPaths, db: Database, logger: AppLogger) -> Self {
        Self {
            manager: GhidraManager::from_app_paths(paths),
            db,
            logger,
            output_dir: paths.analysis_output_dir.join("reverse_engineering"),
        }
    }

    pub fn health(&self) -> GhidraHealthStatus {
        self.manager.check_health()
    }

    /// Analyzes a target binary (`Game.dll`, `Aion.bin`, `CrySystem.dll`, or unpacked dump)
    /// using hash-keyed SQLite cache, native PE/packer pre-scan, and managed headless Ghidra.
    pub fn analyze_binary(
        &self,
        client_profile_id: &str,
        binary_path: &Path,
        options: &GhidraRunOptions,
        task: Option<&TaskHandle>,
        cancel: Option<&TaskCancellation>,
    ) -> EgResult<ReverseEngineeringReport> {
        let canon = validate_existing_file(binary_path)?;
        let binary_name = canon
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary")
            .to_string();
        let file_size = canon.metadata().map_err(|e| EgError::io(&canon, e))?.len();

        if let Some(t) = task {
            t.update(
                "Calculando SHA-256 do binário",
                1,
                5,
                0,
                0,
                format!("Validando integridade de {binary_name}..."),
            );
        }

        let sha256 = sha256_file(&canon)?;
        let health = self.manager.check_health();
        let tool_version = format!(
            "ghidra-{}-v2-headless={}",
            health.version, options.run_ghidra_headless
        );

        // 1. Check resumable SHA-256 cache
        if !options.force_reanalyze {
            if let Some(cached) = self.db.get_binary_cache(&sha256, &tool_version)? {
                if cached.status == "COMPLETED" {
                    if let Ok(mut report) =
                        serde_json::from_str::<ReverseEngineeringReport>(&cached.payload_json)
                    {
                        report.cache_hit = true;
                        self.logger.info(
                            "GHIDRA",
                            format!("Cache hit por SHA-256 para {binary_name} ({})", &sha256[..12]),
                        );
                        if let Some(t) = task {
                            t.update(
                                "Cache reutilizado",
                                5,
                                5,
                                0,
                                report.warnings.len(),
                                format!("Resultado anterior reutilizado para {binary_name}"),
                            );
                        }
                        return Ok(report);
                    }
                }
            }
        } else {
            let _ = self
                .db
                .invalidate_binary_cache_by_path(&canon.display().to_string());
        }

        if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
            return Err(EgError::Cancelled);
        }

        // 2. Native PE + Packer + C ABI Opcode Pre-Scan
        if let Some(t) = task {
            t.update(
                "Pré-análise PE e detecção de empacotamento",
                2,
                5,
                0,
                0,
                format!("Inspecionando cabeçalhos, entropia e símbolos de {binary_name}..."),
            );
        }
        let native_scan = scan_pe_for_aion_protocol(&canon)?;
        let mut warnings = Vec::new();
        if native_scan.pe.packed_or_protected {
            warnings.push(format!(
                "Binário '{}' apresenta indícios de proteção/empacotamento: {}",
                binary_name,
                native_scan.pe.protection_reasons.join("; ")
            ));
            warnings.push(
                "Para extração completa de funções e opcodes internos, recomenda-se fornecer também um dump desempacotado ou tabela de opcodes no perfil."
                    .to_string(),
            );
        }

        let session_id = format!("re-{}", Uuid::new_v4().simple());
        let mut opcode_candidates: Vec<ExtractedOpcodeCandidate> = native_scan
            .opcode_hits
            .iter()
            .map(|h| ExtractedOpcodeCandidate {
                name: h.name.clone(),
                direction: h.direction.clone(),
                opcode: h.opcode,
                source: "Native PE64 Scanner".to_string(),
                evidence: h.evidence.clone(),
            })
            .collect();

        // Mark in-progress in cache for interruption recovery
        let _ = self.db.put_binary_cache(&BinaryCacheEntry {
            sha256: sha256.clone(),
            binary_path: canon.display().to_string(),
            file_size,
            tool_version: tool_version.clone(),
            status: "IN_PROGRESS".to_string(),
            packed_detected: native_scan.pe.packed_or_protected,
            payload_json: "{}".to_string(),
            updated_at: Utc::now(),
        });

        let mut ghidra_executed = false;
        let mut total_functions = 0usize;
        let mut total_symbols = 0usize;
        let mut total_strings = native_scan.s_packet_strings + native_scan.c_packet_strings;
        let mut functions = Vec::new();
        let mut symbols = Vec::new();
        let mut strings = Vec::new();
        let mut xrefs = Vec::new();
        let mut structs = Vec::new();
        let mut call_edges = Vec::new();
        let mut decompiled_functions = Vec::new();
        let mut packet_flows = Vec::new();
        let packed_limitation = if native_scan.pe.packed_or_protected {
            Some(format!(
                "Binário '{}' está protegido/empacotado em disco ({}). Ghidra Headless foi pulado automaticamente para evitar resultados incompletos; forneça um dump desempacotado ou utilize correlação PCAP/CSV/Java AST.",
                binary_name,
                native_scan.pe.protection_reasons.join("; ")
            ))
        } else {
            None
        };

        // 3. Execute Ghidra Headless when requested, installed, and not fast-path skipped for packed PE
        if options.run_ghidra_headless && !(native_scan.pe.packed_or_protected && options.skip_headless_if_packed) {
            if let (Some(headless_exe), Some(jdk_home)) =
                (&health.headless_executable, &health.jdk_home)
            {
                if let Some(t) = task {
                    t.update(
                        "Executando Ghidra Headless v2 (Decompiler + Call Graph)",
                        3,
                        5,
                        0,
                        warnings.len(),
                        format!(
                            "Rodando analyzeHeadless + ExtractAionMetadata.java v2 em {binary_name}..."
                        ),
                    );
                }
                match self.run_headless_ghidra(
                    Path::new(headless_exe),
                    Path::new(jdk_home),
                    &canon,
                    &sha256,
                    options,
                    cancel,
                ) {
                    Ok(export) => {
                        ghidra_executed = true;
                        total_functions = export.total_functions;
                        total_symbols = export.total_symbols;
                        total_strings = export.total_strings;
                        functions = export.functions;
                        symbols = export.symbols;
                        for s in &export.strings {
                            if s.protocol_relevant && (s.value.starts_with("S_") || s.value.starts_with("C_")) {
                                let dir = if s.value.starts_with("C_") { "C->S" } else { "S->C" };
                                if !opcode_candidates.iter().any(|c| c.name == s.value) {
                                    opcode_candidates.push(ExtractedOpcodeCandidate {
                                        name: s.value.clone(),
                                        direction: dir.to_string(),
                                        opcode: None,
                                        source: "Ghidra Headless v2".to_string(),
                                        evidence: format!("String definida no Ghidra em {}", s.address),
                                    });
                                }
                            }
                        }
                        strings = export.strings;
                        xrefs = export.xrefs;
                        structs = export.structs;
                        call_edges = export.call_edges;
                        decompiled_functions = export.decompiled_functions;
                        packet_flows = export.packet_flows;
                    }
                    Err(EgError::Cancelled) => return Err(EgError::Cancelled),
                    Err(e) => {
                        let msg = format!("Ghidra Headless retornou erro (mantendo resultados nativos): {e}");
                        self.logger.warn("GHIDRA", &msg);
                        warnings.push(msg);
                    }
                }
            } else {
                warnings.push(
                    "Ghidra ou JDK compatível não localizado; executada apenas pré-análise PE nativa."
                        .to_string(),
                );
            }
        }

        // 4. Write Markdown & JSON reports into managed analysis output directory
        if let Some(t) = task {
            t.update(
                "Persistindo resultados e relatório de RE",
                4,
                5,
                0,
                warnings.len(),
                "Gravando cache SQLite e relatório técnico...",
            );
        }

        std::fs::create_dir_all(&self.output_dir)
            .map_err(|e| EgError::io(&self.output_dir, e))?;
        let md_path = self
            .output_dir
            .join(format!("re_{}_{}.md", sanitize_name(&binary_name), &sha256[..10]));

        let mut report = ReverseEngineeringReport {
            session_id: session_id.clone(),
            binary_path: canon.display().to_string(),
            binary_name: binary_name.clone(),
            binary_sha256: sha256.clone(),
            binary_size: file_size,
            ghidra_version: health.version.clone(),
            cache_hit: false,
            ghidra_executed,
            pe: native_scan.pe.clone(),
            total_functions,
            total_symbols,
            total_strings,
            functions,
            symbols,
            strings,
            xrefs,
            structs,
            call_edges,
            decompiled_functions,
            packet_flows,
            opcode_candidates,
            packed_limitation,
            warnings,
            report_markdown_path: Some(md_path.display().to_string()),
            analyzed_at: Utc::now(),
        };

        let md = render_re_markdown(&report);
        std::fs::write(&md_path, md).map_err(|e| EgError::io(&md_path, e))?;

        let payload_json = serde_json::to_string(&report)?;
        self.db.put_binary_cache(&BinaryCacheEntry {
            sha256: sha256.clone(),
            binary_path: canon.display().to_string(),
            file_size,
            tool_version,
            status: "COMPLETED".to_string(),
            packed_detected: report.pe.packed_or_protected,
            payload_json,
            updated_at: Utc::now(),
        })?;

        let re_session = ReverseEngineeringSession {
            id: session_id,
            client_profile_id: client_profile_id.to_string(),
            binary_path: canon.display().to_string(),
            binary_sha256: sha256,
            binary_size: file_size,
            architecture: report.pe.architecture.clone(),
            ghidra_version: health.version,
            packed_detected: report.pe.packed_or_protected,
            status: "COMPLETED".to_string(),
            functions_count: report.total_functions,
            symbols_count: report.total_symbols,
            strings_count: report.total_strings,
            opcodes_extracted: report.opcode_candidates.len(),
            cache_hit: false,
            report_path: report.report_markdown_path.clone(),
            started_at: report.analyzed_at,
            finished_at: Some(Utc::now()),
        };
        let _ = self.db.save_re_session(&re_session);
        let _ = self.db.record_operation(
            "GHIDRA",
            &format!("RE {binary_name}"),
            "OK",
            &format!(
                "funcs={}, syms={}, strings={}, opcodes={}, packed={}",
                report.total_functions,
                report.total_symbols,
                report.total_strings,
                report.opcode_candidates.len(),
                report.pe.packed_or_protected
            ),
        );

        report.cache_hit = false;
        if let Some(t) = task {
            t.update(
                "Engenharia reversa concluída",
                5,
                5,
                0,
                report.warnings.len(),
                format!("Relatório salvo em {}", md_path.display()),
            );
        }
        Ok(report)
    }

    fn run_headless_ghidra(
        &self,
        headless_bat: &Path,
        jdk_home: &Path,
        binary_path: &Path,
        sha256: &str,
        options: &GhidraRunOptions,
        cancel: Option<&TaskCancellation>,
    ) -> EgResult<GhidraScriptExport> {
        let _script_path = self.manager.ensure_scripts_deployed()?;
        let project_dir = self.manager.projects_dir.join(&sha256[..16]);
        std::fs::create_dir_all(&project_dir).map_err(|e| EgError::io(&project_dir, e))?;

        let project_name = format!("aion_{}", &sha256[..12]);
        let gpr_exists = project_dir.join(format!("{project_name}.gpr")).is_file();
        let export_json = project_dir.join("ghidra_export.json");
        let program_name = binary_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary");

        // Invoke analyzeHeadless.bat directly via Rust's hardened Windows .bat launcher
        // and strip Windows `\\?\` verbatim prefixes that Java's File.getCanonicalPath rejects!
        let clean_project_dir = strip_windows_verbatim(&project_dir);
        let clean_binary_path = strip_windows_verbatim(binary_path);
        let clean_scripts_dir = strip_windows_verbatim(&self.manager.scripts_dir);
        let clean_export_json = strip_windows_verbatim(&export_json);
        let clean_headless_bat = strip_windows_verbatim(headless_bat);
        let clean_jdk_home = strip_windows_verbatim(jdk_home);

        let mut cmd = hidden_command(&clean_headless_bat);
        if let Some(parent) = clean_headless_bat.parent() {
            cmd.current_dir(parent);
        }
        cmd.arg(&clean_project_dir).arg(&project_name);

        if gpr_exists && !options.force_reanalyze {
            // Resumable: process existing imported project without redundant re-import!
            cmd.arg("-process").arg(program_name).arg("-noanalysis");
        } else {
            cmd.arg("-import").arg(&clean_binary_path).arg("-overwrite");
        }

        cmd.arg("-analysisTimeoutPerFile")
            .arg(options.analysis_timeout_seconds.to_string())
            .arg("-scriptPath")
            .arg(&clean_scripts_dir)
            .arg("-postScript")
            .arg("ExtractAionMetadata.java")
            .arg(&clean_export_json)
            .env("JAVA_HOME", &clean_jdk_home)
            .env(
                "GHIDRA_HEADLESS_MAXMEM",
                format!("{}M", options.max_java_memory_mb.clamp(1024, 16384)),
            )
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|e| {
            EgError::ReverseEngineering(format!("Falha ao iniciar analyzeHeadless.bat: {e}"))
        })?;

        // Drain stdout/stderr on dedicated threads to prevent OS pipe buffer deadlocks
        let stdout_pipe = child.stdout.take();
        let stderr_pipe = child.stderr.take();
        let stdout_handle = std::thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut r) = stdout_pipe {
                let _ = r.read_to_end(&mut buf);
            }
            buf
        });
        let stderr_handle = std::thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut r) = stderr_pipe {
                let _ = r.read_to_end(&mut buf);
            }
            buf
        });

        let deadline = Instant::now() + Duration::from_secs(options.analysis_timeout_seconds + 90);
        let exit_status = loop {
            if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                kill_process_tree(child.id());
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_handle.join();
                let _ = stderr_handle.join();
                return Err(EgError::Cancelled);
            }
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => {
                    if Instant::now() > deadline {
                        kill_process_tree(child.id());
                        let _ = child.kill();
                        let _ = child.wait();
                        let _ = stdout_handle.join();
                        let _ = stderr_handle.join();
                        return Err(EgError::ReverseEngineering(
                            "Timeout excedido durante análise headless do Ghidra".into(),
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(150));
                }
                Err(e) => {
                    return Err(EgError::ReverseEngineering(format!(
                        "Erro monitorando processo Ghidra: {e}"
                    )));
                }
            }
        };

        let stdout_bytes = stdout_handle.join().unwrap_or_default();
        let stderr_bytes = stderr_handle.join().unwrap_or_default();
        if !export_json.is_file() {
            let stderr = String::from_utf8_lossy(&stderr_bytes);
            let stdout = String::from_utf8_lossy(&stdout_bytes);
            let detail = if !stderr.trim().is_empty() {
                stderr.chars().take(500).collect::<String>()
            } else {
                stdout.lines().rev().take(10).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" | ")
            };
            return Err(EgError::ReverseEngineering(format!(
                "Ghidra encerrou ({exit_status}) sem gerar ghidra_export.json. Detalhe: {detail}"
            )));
        }

        let raw = std::fs::read_to_string(&export_json).map_err(|e| EgError::io(&export_json, e))?;
        let parsed: GhidraScriptExport = serde_json::from_str(&raw)?;
        Ok(parsed)
    }
}

fn strip_windows_verbatim(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        PathBuf::from(stripped)
    } else {
        path.to_path_buf()
    }
}

fn sanitize_name(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

fn render_re_markdown(r: &ReverseEngineeringReport) -> String {
    let mut out = String::new();
    out.push_str(&format!("# Relatório de Engenharia Reversa — {}\n\n", r.binary_name));
    out.push_str(&format!("- **Sessão:** `{}`\n", r.session_id));
    out.push_str(&format!("- **Arquivo:** `{}`\n", r.binary_path));
    out.push_str(&format!("- **SHA-256:** `{}`\n", r.binary_sha256));
    out.push_str(&format!("- **Tamanho:** {} bytes\n", r.binary_size));
    out.push_str(&format!("- **Arquitetura:** `{}` (PE64={})\n", r.pe.architecture, r.pe.is_pe64));
    out.push_str(&format!("- **Entropia Global:** `{:.4}`\n", r.pe.file_entropy));
    out.push_str(&format!("- **Protegido/Empacotado:** `{}`\n", r.pe.packed_or_protected));
    out.push_str(&format!("- **Ghidra Executado:** `{}` (versão `{}`)\n", r.ghidra_executed, r.ghidra_version));
    out.push_str(&format!(
        "- **Totais Extraídos:** funções={}, símbolos={}, strings={}, xrefs={}, structs={}, call_edges={}, decompiled_fns={}, packet_flows={}, opcodes={}\n\n",
        r.total_functions,
        r.total_symbols,
        r.total_strings,
        r.xrefs.len(),
        r.structs.len(),
        r.call_edges.len(),
        r.decompiled_functions.len(),
        r.packet_flows.len(),
        r.opcode_candidates.len()
    ));

    if let Some(ref lim) = r.packed_limitation {
        out.push_str(&format!("> **Limitação de Empacotamento:** {lim}\n\n"));
    }

    if !r.warnings.is_empty() {
        out.push_str("## Avisos e Evidências de Proteção\n");
        for w in &r.warnings {
            out.push_str(&format!("- {w}\n"));
        }
        out.push('\n');
    }

    if !r.decompiled_functions.is_empty() {
        out.push_str("## Funções Descompiladas (Ghidra DecompInterface)\n");
        for df in r.decompiled_functions.iter().take(15) {
            out.push_str(&format!(
                "### `{}` (`{}`) — `{}`\n",
                df.name, df.address, df.signature
            ));
            out.push_str(&format!(
                "- Callers ({}): `{}` | Callees ({}): `{}`\n",
                df.callers.len(),
                df.callers.iter().take(5).cloned().collect::<Vec<_>>().join(", "),
                df.callees.len(),
                df.callees.iter().take(5).cloned().collect::<Vec<_>>().join(", ")
            ));
            if !df.c_pseudocode.is_empty() {
                out.push_str("```c\n");
                out.push_str(&df.c_pseudocode);
                out.push_str("\n```\n\n");
            }
        }
    }

    out.push_str("## Seções PE\n| Seção | VirtualAddr | RawSize | Entropia |\n|---|---|---:|---:|\n");
    for s in &r.pe.sections {
        out.push_str(&format!(
            "| `{}` | `0x{:X}` | {} | {:.4} |\n",
            s.name, s.virtual_address, s.raw_size, s.entropy
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deploys_extract_aion_metadata_java_script() {
        let dir = tempfile::tempdir().unwrap();
        let mgr = GhidraManager {
            ghidra_dist_dir: dir.path().join("ghidra"),
            scripts_dir: dir.path().join("ghidra/scripts"),
            projects_dir: dir.path().join("runtime/ghidra_projects"),
        };
        let p = mgr.ensure_scripts_deployed().unwrap();
        assert!(p.is_file());
        let txt = std::fs::read_to_string(&p).unwrap();
        assert!(txt.contains("class ExtractAionMetadata extends GhidraScript"));
    }
}
