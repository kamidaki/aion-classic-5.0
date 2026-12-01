use crate::PlatformEngine;
use chrono::{DateTime, Utc};
use eg_ai_engine::{AutonomousAiAgent, GeminiClient};
use eg_client_parser::{ClientAnalysisReport, ClientAnalyzer};
use eg_core::{
    AiTriggerCandidate, AiTriggerKind, AnalysisSession, DiagnosticCertainty, EgError, EgResult,
    PipelineCheckpoint, PipelineStageId, PipelineStageState, StageStatus, TaskCancellation,
    compute_tree_fingerprint, sha256_bytes,
};
use eg_diff_engine::DiffEngine;
use eg_emulator_analyzer::{CodeIssueKind, EmulatorAnalysisReport, EmulatorAnalyzer};
use eg_protocol_engine::{PacketComparisonStatus, ProtocolAuditReport, ProtocolEngine};
use eg_reverse_engineering::{GhidraRunOptions, ReverseEngineeringEngine, ReverseEngineeringReport};
use eg_static_data_engine::{StaticDataAuditReport, StaticDataEngine};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineSnapshot {
    pub run_id: u64,
    pub running: bool,
    pub paused: bool,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub stages: Vec<PipelineStageState>,
    pub active_stage: Option<PipelineStageId>,
    pub overall_summary: String,
    pub staged_proposals_count: usize,
}

impl Default for PipelineSnapshot {
    fn default() -> Self {
        Self {
            run_id: 0,
            running: false,
            paused: false,
            started_at: None,
            finished_at: None,
            stages: PipelineStageId::ALL
                .iter()
                .map(|s| PipelineStageState::pending(*s))
                .collect(),
            active_stage: None,
            overall_summary: "Pronto para iniciar análise progressiva automática.".to_string(),
            staged_proposals_count: 0,
        }
    }
}

pub struct PipelineControl {
    pub run_id: AtomicU64,
    pub paused: AtomicBool,
    pub cancel: RwLock<TaskCancellation>,
    pub snapshot: RwLock<PipelineSnapshot>,
}

impl Default for PipelineControl {
    fn default() -> Self {
        Self {
            run_id: AtomicU64::new(0),
            paused: AtomicBool::new(false),
            cancel: RwLock::new(TaskCancellation::new()),
            snapshot: RwLock::new(PipelineSnapshot::default()),
        }
    }
}

impl PipelineControl {
    pub fn snapshot(&self) -> PipelineSnapshot {
        self.snapshot
            .read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    fn is_current_run(&self, run_id: u64) -> bool {
        self.run_id.load(Ordering::SeqCst) == run_id
    }

    fn update_stage<F>(&self, run_id: u64, stage: PipelineStageId, f: F)
    where
        F: FnOnce(&mut PipelineStageState),
    {
        if !self.is_current_run(run_id) {
            return;
        }
        if let Ok(mut snap) = self.snapshot.write() {
            if let Some(st) = snap.stages.iter_mut().find(|s| s.stage == stage) {
                f(st);
                st.updated_at = Utc::now();
            }
        }
    }

    fn set_active_stage(&self, run_id: u64, stage: Option<PipelineStageId>, summary: impl Into<String>) {
        if !self.is_current_run(run_id) {
            return;
        }
        if let Ok(mut snap) = self.snapshot.write() {
            snap.active_stage = stage;
            snap.overall_summary = summary.into();
        }
    }

    fn wait_if_paused(&self, run_id: u64, stage: PipelineStageId, cancel: &TaskCancellation) -> EgResult<()> {
        if cancel.is_cancelled() || !self.is_current_run(run_id) {
            return Err(EgError::Cancelled);
        }
        if self.paused.load(Ordering::SeqCst) {
            self.update_stage(run_id, stage, |s| {
                s.status = StageStatus::Paused;
            });
            while self.paused.load(Ordering::SeqCst) {
                if cancel.is_cancelled() || !self.is_current_run(run_id) {
                    return Err(EgError::Cancelled);
                }
                std::thread::sleep(Duration::from_millis(120));
            }
            self.update_stage(run_id, stage, |s| {
                s.status = StageStatus::Running;
            });
        }
        Ok(())
    }
}

/// Runs the full 8-stage automatic progressive startup pipeline sequentially on a background thread.
/// Uses composite DAG fingerprints + SQLite checkpoints to skip unchanged stages safely,
/// never fabricates fake percentages, gracefully degrades when optional tools/keys are unavailable,
/// and supports pause/resume/cancel/partial re-run.
pub fn execute_progressive_pipeline(
    eng: PlatformEngine,
    control: Arc<PipelineControl>,
    run_id: u64,
    force_rerun: bool,
    force_from_stage: Option<PipelineStageId>,
    cancel: TaskCancellation,
) {
    let should_force = |stage: PipelineStageId| -> bool {
        if force_rerun {
            return true;
        }
        if let Some(from) = force_from_stage {
            let from_idx = PipelineStageId::ALL
                .iter()
                .position(|s| *s == from)
                .unwrap_or(0);
            let cur_idx = PipelineStageId::ALL
                .iter()
                .position(|s| *s == stage)
                .unwrap_or(0);
            return cur_idx >= from_idx;
        }
        false
    };

    if let Ok(mut snap) = control.snapshot.write() {
        snap.run_id = run_id;
        snap.running = true;
        snap.paused = false;
        snap.started_at = Some(Utc::now());
        snap.finished_at = None;
        snap.active_stage = Some(PipelineStageId::ClientDiscovery);
        snap.overall_summary = "Iniciando pipeline progressivo automático...".to_string();
        snap.stages = PipelineStageId::ALL
            .iter()
            .map(|s| PipelineStageState::pending(*s))
            .collect();
    }
    eng.tasks.notify_ui();

    let cfg = eng.current_config();
    let client_path = PathBuf::from(&cfg.paths.client_path);
    let emu_path = PathBuf::from(&cfg.paths.emulator_path);
    let vp = eng.active_version_profile();
    let cp = eng.active_client_profile();

    let mut client_fp = String::from("no-client");
    let mut emu_fp = String::from("no-emu");
    let mut re_fp = String::from("no-re");

    let mut client_report: Option<ClientAnalysisReport> = None;
    let mut emu_report: Option<EmulatorAnalysisReport> = None;
    let mut re_reports: Vec<ReverseEngineeringReport> = Vec::new();
    let mut proto_report: Option<ProtocolAuditReport> = None;
    let mut sd_report: Option<StaticDataAuditReport> = None;

    // -------------------------------------------------------------------------
    // Stage 1: Client Discovery (fast existence, cc.ini, version & fingerprint)
    // -------------------------------------------------------------------------
    let st1_start = Instant::now();
    if control.wait_if_paused(run_id, PipelineStageId::ClientDiscovery, &cancel).is_err() {
        finish_cancelled(&eng, &control, run_id);
        return;
    }
    control.set_active_stage(run_id, Some(PipelineStageId::ClientDiscovery), "Verificando diretório e versão do Cliente...");
    control.update_stage(run_id, PipelineStageId::ClientDiscovery, |s| {
        s.status = StageStatus::Running;
        s.current_item = cfg.paths.client_path.clone();
        s.summary = "Calculando fingerprint SHA-256 do Cliente...".into();
    });
    eng.tasks.notify_ui();

    if client_path.is_dir() {
        client_fp = compute_client_fingerprint(&client_path);
        control.update_stage(run_id, PipelineStageId::ClientDiscovery, |s| {
            s.status = StageStatus::Completed;
            s.processed = 1;
            s.total = 1;
            s.fingerprint = client_fp.clone();
            s.duration_ms = st1_start.elapsed().as_millis() as u64;
            s.summary = format!("Cliente localizado ({})", &client_fp[..10.min(client_fp.len())]);
        });
    } else {
        control.update_stage(run_id, PipelineStageId::ClientDiscovery, |s| {
            s.status = StageStatus::Degraded;
            s.degradation_reason = Some(format!("Diretório do cliente não encontrado: {}", cfg.paths.client_path));
            s.summary = "Cliente ausente — análise seguirá apenas com o emulador.".into();
            s.duration_ms = st1_start.elapsed().as_millis() as u64;
        });
    }
    eng.tasks.notify_ui();

    // -------------------------------------------------------------------------
    // Stage 2: Client Structure & Data (PAKs, BXML, Catalogs)
    // -------------------------------------------------------------------------
    let st2_start = Instant::now();
    if control.wait_if_paused(run_id, PipelineStageId::ClientStructureAndData, &cancel).is_err() {
        finish_cancelled(&eng, &control, run_id);
        return;
    }
    if client_path.is_dir() {
        control.set_active_stage(run_id, Some(PipelineStageId::ClientStructureAndData), "Analisando arquivos PAK/BXML do Cliente...");
        control.update_stage(run_id, PipelineStageId::ClientStructureAndData, |s| {
            s.status = StageStatus::Running;
            s.summary = "Verificando cache SHA-256...".into();
        });
        eng.tasks.notify_ui();

        let cached_ok = if !should_force(PipelineStageId::ClientStructureAndData) {
            eng.db
                .get_pipeline_checkpoint("client_structure_v2")
                .ok()
                .flatten()
                .and_then(|ck| {
                    if ck.fingerprint == client_fp {
                        serde_json::from_str::<ClientAnalysisReport>(&ck.payload_json).ok()
                    } else {
                        None
                    }
                })
        } else {
            None
        };

        if let Some(rep) = cached_ok {
            let summary = format!(
                "{} arquivos, {} PAKs (cache reutilizado)",
                rep.total_files_scanned, rep.domain_counts.pak_archives
            );
            client_report = Some(rep.clone());
            if let Ok(mut st) = eng.state.write() {
                st.client_report = Some(rep);
            }
            control.update_stage(run_id, PipelineStageId::ClientStructureAndData, |s| {
                s.status = StageStatus::CachedReused;
                s.processed = 1;
                s.total = 1;
                s.fingerprint = client_fp.clone();
                s.duration_ms = st2_start.elapsed().as_millis() as u64;
                s.summary = summary;
            });
        } else {
            let task_handle = eng
                .tasks
                .start_task("PIPELINE", "Etapa 2: Estruturas & PAKs do Cliente");
            let bridge_stop = Arc::new(AtomicBool::new(false));
            let bridge = spawn_progress_bridge(
                eng.clone(),
                control.clone(),
                run_id,
                PipelineStageId::ClientStructureAndData,
                task_handle.id.clone(),
                bridge_stop.clone(),
            );
            let analyzer = ClientAnalyzer::new(cfg.max_worker_threads);
            let res = analyzer.analyze(&client_path, true, Some(&task_handle), Some(&cancel));
            bridge_stop.store(true, Ordering::SeqCst);
            let _ = bridge.join();

            match res {
                Ok(rep) => {
                    let summary = format!(
                        "{} arquivos, {} PAKs ({} itens, {} NPCs)",
                        rep.total_files_scanned,
                        rep.domain_counts.pak_archives,
                        rep.domain_counts.items,
                        rep.domain_counts.npcs
                    );
                    if let Ok(json) = serde_json::to_string(&rep) {
                        let _ = eng.db.put_pipeline_checkpoint(&PipelineCheckpoint {
                            stage_key: "client_structure_v2".into(),
                            status: StageStatus::Completed,
                            fingerprint: client_fp.clone(),
                            summary: summary.clone(),
                            payload_json: json,
                            duration_ms: st2_start.elapsed().as_millis() as u64,
                            updated_at: Utc::now(),
                        });
                    }
                    let out_file = eng.paths.analysis_output_dir.join("latest_client_analysis.json");
                    if let Ok(pretty) = serde_json::to_string_pretty(&rep) {
                        let _ = std::fs::write(&out_file, pretty);
                    }
                    client_report = Some(rep.clone());
                    if let Ok(mut st) = eng.state.write() {
                        st.client_report = Some(rep);
                    }
                    task_handle.finish(eg_core::TaskStatus::Completed, summary.clone());
                    control.update_stage(run_id, PipelineStageId::ClientStructureAndData, |s| {
                        s.status = StageStatus::Completed;
                        s.fingerprint = client_fp.clone();
                        s.duration_ms = st2_start.elapsed().as_millis() as u64;
                        s.summary = summary;
                    });
                }
                Err(EgError::Cancelled) => {
                    task_handle.finish(eg_core::TaskStatus::Cancelled, "Cancelado");
                    finish_cancelled(&eng, &control, run_id);
                    return;
                }
                Err(e) => {
                    let msg = format!("{e}");
                    task_handle.finish(eg_core::TaskStatus::Failed, msg.clone());
                    control.update_stage(run_id, PipelineStageId::ClientStructureAndData, |s| {
                        s.status = StageStatus::Failed;
                        s.degradation_reason = Some(msg.clone());
                        s.summary = format!("Falha ao analisar cliente: {msg}");
                        s.duration_ms = st2_start.elapsed().as_millis() as u64;
                    });
                }
            }
        }
    } else {
        control.update_stage(run_id, PipelineStageId::ClientStructureAndData, |s| {
            s.status = StageStatus::Skipped;
            s.summary = "Pulado (diretório do cliente indisponível)".into();
        });
    }
    eng.tasks.notify_ui();

    // -------------------------------------------------------------------------
    // Stage 3: Emulator Discovery & Java 25 AST
    // -------------------------------------------------------------------------
    let st3_start = Instant::now();
    if control.wait_if_paused(run_id, PipelineStageId::EmulatorDiscoveryAndAst, &cancel).is_err() {
        finish_cancelled(&eng, &control, run_id);
        return;
    }
    if emu_path.is_dir() {
        control.set_active_stage(run_id, Some(PipelineStageId::EmulatorDiscoveryAndAst), "Auditando classes Java 25 e handlers do Emulador...");
        control.update_stage(run_id, PipelineStageId::EmulatorDiscoveryAndAst, |s| {
            s.status = StageStatus::Running;
            s.current_item = cfg.paths.emulator_path.clone();
            s.summary = "Calculando fingerprint do código Java...".into();
        });
        eng.tasks.notify_ui();

        emu_fp = compute_emulator_fingerprint(&emu_path);
        let cached_ok = if !should_force(PipelineStageId::EmulatorDiscoveryAndAst) {
            eng.db
                .get_pipeline_checkpoint("emulator_ast_v2")
                .ok()
                .flatten()
                .and_then(|ck| {
                    if ck.fingerprint == emu_fp {
                        serde_json::from_str::<EmulatorAnalysisReport>(&ck.payload_json).ok()
                    } else {
                        None
                    }
                })
        } else {
            None
        };

        if let Some(rep) = cached_ok {
            let summary = format!(
                "{} classes Java, {} CM / {} SM, {} alertas (cache)",
                rep.metrics.total_classes,
                rep.metrics.registered_cm_opcodes,
                rep.metrics.registered_sm_opcodes,
                rep.issues.len()
            );
            emu_report = Some(rep.clone());
            if let Ok(mut st) = eng.state.write() {
                st.emulator_report = Some(rep);
            }
            control.update_stage(run_id, PipelineStageId::EmulatorDiscoveryAndAst, |s| {
                s.status = StageStatus::CachedReused;
                s.processed = 1;
                s.total = 1;
                s.fingerprint = emu_fp.clone();
                s.duration_ms = st3_start.elapsed().as_millis() as u64;
                s.summary = summary;
            });
        } else {
            let task_handle = eng
                .tasks
                .start_task("PIPELINE", "Etapa 3: Emulador & AST Java 25");
            let bridge_stop = Arc::new(AtomicBool::new(false));
            let bridge = spawn_progress_bridge(
                eng.clone(),
                control.clone(),
                run_id,
                PipelineStageId::EmulatorDiscoveryAndAst,
                task_handle.id.clone(),
                bridge_stop.clone(),
            );
            let analyzer = EmulatorAnalyzer::new(cfg.max_worker_threads);
            let res = analyzer.analyze(&emu_path, Some(&task_handle), Some(&cancel));
            bridge_stop.store(true, Ordering::SeqCst);
            let _ = bridge.join();

            match res {
                Ok(rep) => {
                    let summary = format!(
                        "{} classes Java, {} CM / {} SM, {} alertas AST",
                        rep.metrics.total_classes,
                        rep.metrics.registered_cm_opcodes,
                        rep.metrics.registered_sm_opcodes,
                        rep.issues.len()
                    );
                    if let Ok(json) = serde_json::to_string(&rep) {
                        let _ = eng.db.put_pipeline_checkpoint(&PipelineCheckpoint {
                            stage_key: "emulator_ast_v2".into(),
                            status: StageStatus::Completed,
                            fingerprint: emu_fp.clone(),
                            summary: summary.clone(),
                            payload_json: json,
                            duration_ms: st3_start.elapsed().as_millis() as u64,
                            updated_at: Utc::now(),
                        });
                    }
                    let out_file = eng.paths.analysis_output_dir.join("latest_emulator_analysis.json");
                    if let Ok(pretty) = serde_json::to_string_pretty(&rep) {
                        let _ = std::fs::write(&out_file, pretty);
                    }
                    emu_report = Some(rep.clone());
                    if let Ok(mut st) = eng.state.write() {
                        st.emulator_report = Some(rep);
                    }
                    task_handle.finish(eg_core::TaskStatus::Completed, summary.clone());
                    control.update_stage(run_id, PipelineStageId::EmulatorDiscoveryAndAst, |s| {
                        s.status = StageStatus::Completed;
                        s.fingerprint = emu_fp.clone();
                        s.duration_ms = st3_start.elapsed().as_millis() as u64;
                        s.summary = summary;
                    });
                }
                Err(EgError::Cancelled) => {
                    task_handle.finish(eg_core::TaskStatus::Cancelled, "Cancelado");
                    finish_cancelled(&eng, &control, run_id);
                    return;
                }
                Err(e) => {
                    let msg = format!("{e}");
                    task_handle.finish(eg_core::TaskStatus::Failed, msg.clone());
                    control.update_stage(run_id, PipelineStageId::EmulatorDiscoveryAndAst, |s| {
                        s.status = StageStatus::Failed;
                        s.degradation_reason = Some(msg.clone());
                        s.summary = format!("Falha ao analisar emulador: {msg}");
                        s.duration_ms = st3_start.elapsed().as_millis() as u64;
                    });
                }
            }
        }
    } else {
        control.update_stage(run_id, PipelineStageId::EmulatorDiscoveryAndAst, |s| {
            s.status = StageStatus::Failed;
            s.degradation_reason = Some(format!("Diretório do emulador não encontrado: {}", cfg.paths.emulator_path));
            s.summary = "Emulador indisponível.".into();
        });
    }
    eng.tasks.notify_ui();

    // -------------------------------------------------------------------------
    // Stage 4: Binary Verification & Ghidra Reverse Engineering (packed-aware!)
    // -------------------------------------------------------------------------
    let st4_start = Instant::now();
    if control.wait_if_paused(run_id, PipelineStageId::BinaryVerificationAndGhidra, &cancel).is_err() {
        finish_cancelled(&eng, &control, run_id);
        return;
    }
    control.set_active_stage(run_id, Some(PipelineStageId::BinaryVerificationAndGhidra), "Verificando binários PE e cache Ghidra...");
    control.update_stage(run_id, PipelineStageId::BinaryVerificationAndGhidra, |s| {
        s.status = StageStatus::Running;
        s.summary = "Inspecionando bin64/ (Game.dll, CrySystem.dll, TextEngine.dll)...".into();
    });
    eng.tasks.notify_ui();

    if client_path.is_dir() {
        let re_engine = ReverseEngineeringEngine::new(&eng.paths, eng.db.clone(), eng.logger.clone());
        let candidates = [
            client_path.join("bin64").join("Game.dll"),
            client_path.join("bin64").join("CrySystem.dll"),
            client_path.join("bin64").join("TextEngine.dll"),
        ];
        let existing_bins: Vec<PathBuf> = candidates.into_iter().filter(|p| p.is_file()).collect();
        let total_bins = existing_bins.len();
        let mut packed_names = Vec::new();
        let mut ghidra_decompiled_total = 0usize;
        let mut fp_acc = String::new();

        for (i, bin) in existing_bins.iter().enumerate() {
            if cancel.is_cancelled() || !control.is_current_run(run_id) {
                finish_cancelled(&eng, &control, run_id);
                return;
            }
            let bname = bin
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            control.update_stage(run_id, PipelineStageId::BinaryVerificationAndGhidra, |s| {
                s.processed = i + 1;
                s.total = total_bins.max(1);
                s.current_item = bname.clone();
            });
            eng.tasks.notify_ui();

            // Run fast native PE + cached Ghidra check; for small unpacked TextEngine.dll (< 512KB),
            // allow Ghidra Headless automatically if not cached! For packed Game.dll/CrySystem.dll,
            // fast-path skips headless cleanly so startup stays super fast and honest!
            let fsize = std::fs::metadata(bin).map(|m| m.len()).unwrap_or(0);
            let run_headless_auto = bname.eq_ignore_ascii_case("TextEngine.dll") && fsize < 512 * 1024;
            let opts = GhidraRunOptions {
                run_ghidra_headless: run_headless_auto,
                force_reanalyze: should_force(PipelineStageId::BinaryVerificationAndGhidra),
                analysis_timeout_seconds: 120,
                max_java_memory_mb: 4096,
                skip_headless_if_packed: true,
            };

            if let Ok(rep) = re_engine.analyze_binary(
                &cfg.active_client_profile_id,
                bin,
                &opts,
                None,
                Some(&cancel),
            ) {
                fp_acc.push_str(&rep.binary_sha256);
                if rep.pe.packed_or_protected {
                    packed_names.push(rep.binary_name.clone());
                }
                ghidra_decompiled_total += rep.decompiled_functions.len();
                re_reports.push(rep);
            }
        }
        re_fp = sha256_bytes(fp_acc.as_bytes());
        if let Ok(mut st) = eng.state.write() {
            st.re_reports = re_reports.clone();
        }
        let degraded = !packed_names.is_empty();
        control.update_stage(run_id, PipelineStageId::BinaryVerificationAndGhidra, |s| {
            s.status = if degraded { StageStatus::Degraded } else { StageStatus::Completed };
            s.processed = total_bins;
            s.total = total_bins;
            s.fingerprint = re_fp.clone();
            s.duration_ms = st4_start.elapsed().as_millis() as u64;
            if degraded {
                s.degradation_reason = Some(format!(
                    "Binários empacotados/protegidos: {} (correlação PCAP/CSV/AST ativa).",
                    packed_names.join(", ")
                ));
            }
            s.summary = format!(
                "{} binários verificados ({} protegidos, {} funções Ghidra descompiladas)",
                re_reports.len(),
                packed_names.len(),
                ghidra_decompiled_total
            );
        });
    } else {
        control.update_stage(run_id, PipelineStageId::BinaryVerificationAndGhidra, |s| {
            s.status = StageStatus::Skipped;
            s.summary = "Pulado (cliente indisponível)".into();
        });
    }
    eng.tasks.notify_ui();

    // -------------------------------------------------------------------------
    // Stage 5: Protocol Audit & Bidirectional Packet Flow Reconstruction
    // -------------------------------------------------------------------------
    let st5_start = Instant::now();
    if control.wait_if_paused(run_id, PipelineStageId::ProtocolAndFlowReconstruction, &cancel).is_err() {
        finish_cancelled(&eng, &control, run_id);
        return;
    }
    if let Some(ref emu) = emu_report {
        control.set_active_stage(run_id, Some(PipelineStageId::ProtocolAndFlowReconstruction), "Reconstruindo fluxos C→CM→Service→SM→S...");
        control.update_stage(run_id, PipelineStageId::ProtocolAndFlowReconstruction, |s| {
            s.status = StageStatus::Running;
            s.current_item = emu.active_client_dispatcher.clone();
            s.summary = "Correlacionando opcodes wire, payloads PCAP e AST Java...".into();
        });
        eng.tasks.notify_ui();

        let opcodes_dir = cp
            .official_opcodes_dir
            .as_deref()
            .map(PathBuf::from)
            .filter(|p| p.is_dir());
        let opcodes_fp = opcodes_dir
            .as_deref()
            .map(|d| compute_tree_fingerprint(d, &[""], &["csv", "txt"], "opcodes-v2"))
            .unwrap_or_else(|| "no-csv".into());
        let proto_fp = sha256_bytes(format!("proto-v2|{emu_fp}|{re_fp}|{opcodes_fp}|{}", vp.id).as_bytes());

        let rep = ProtocolEngine::audit(&vp, emu, opcodes_dir.as_deref(), &re_reports);
        let summary = format!(
            "{} sincronizados, {} divergências, {} fluxos reconstruídos",
            rep.matched_count,
            rep.mismatch_count,
            rep.reconstructed_flows.len()
        );
        if let Ok(json) = serde_json::to_string(&rep) {
            let _ = eng.db.put_pipeline_checkpoint(&PipelineCheckpoint {
                stage_key: "protocol_flow_v2".into(),
                status: StageStatus::Completed,
                fingerprint: proto_fp.clone(),
                summary: summary.clone(),
                payload_json: json,
                duration_ms: st5_start.elapsed().as_millis() as u64,
                updated_at: Utc::now(),
            });
        }
        proto_report = Some(rep.clone());
        if let Ok(mut st) = eng.state.write() {
            st.protocol_report = Some(rep);
        }
        control.update_stage(run_id, PipelineStageId::ProtocolAndFlowReconstruction, |s| {
            s.status = StageStatus::Completed;
            s.processed = proto_report.as_ref().map(|p| p.total_compared).unwrap_or(0);
            s.total = s.processed;
            s.fingerprint = proto_fp;
            s.duration_ms = st5_start.elapsed().as_millis() as u64;
            s.summary = summary;
        });
    } else {
        control.update_stage(run_id, PipelineStageId::ProtocolAndFlowReconstruction, |s| {
            s.status = StageStatus::Skipped;
            s.summary = "Pulado (análise do emulador indisponível)".into();
        });
    }
    eng.tasks.notify_ui();

    // -------------------------------------------------------------------------
    // Stage 6: Static Data & Client Terrain Z-Height vs NPC Spawn Comparison
    // -------------------------------------------------------------------------
    let st6_start = Instant::now();
    if control.wait_if_paused(run_id, PipelineStageId::StaticDataAndSpawnComparison, &cancel).is_err() {
        finish_cancelled(&eng, &control, run_id);
        return;
    }
    if client_path.is_dir() && emu_path.is_dir() {
        control.set_active_stage(run_id, Some(PipelineStageId::StaticDataAndSpawnComparison), "Comparando Static Data e terreno Z-height dos NPCs...");
        control.update_stage(run_id, PipelineStageId::StaticDataAndSpawnComparison, |s| {
            s.status = StageStatus::Running;
            s.summary = "Verificando cache SHA-256 de Static Data & Spawns...".into();
        });
        eng.tasks.notify_ui();

        let sd_fp = sha256_bytes(format!("sd-v2|{client_fp}|{emu_fp}|{}", vp.regional_override_folder).as_bytes());
        let cached_ok = if !should_force(PipelineStageId::StaticDataAndSpawnComparison) {
            eng.db
                .get_pipeline_checkpoint("static_data_spawn_v3")
                .ok()
                .flatten()
                .and_then(|ck| {
                    if ck.fingerprint == sd_fp {
                        serde_json::from_str::<StaticDataAuditReport>(&ck.payload_json).ok()
                    } else {
                        None
                    }
                })
        } else {
            None
        };

        if let Some(rep) = cached_ok {
            let z_cnt = rep.spawn_terrain.as_ref().map(|t| t.anomalies.len()).unwrap_or(0);
            let summary = format!(
                "{}/{} domínios, {} anomalias Z prováveis (cache)",
                rep.domains_mapped, rep.total_domains, z_cnt
            );
            sd_report = Some(rep.clone());
            if let Ok(mut st) = eng.state.write() {
                st.static_data_report = Some(rep);
            }
            control.update_stage(run_id, PipelineStageId::StaticDataAndSpawnComparison, |s| {
                s.status = StageStatus::CachedReused;
                s.processed = 1;
                s.total = 1;
                s.fingerprint = sd_fp;
                s.duration_ms = st6_start.elapsed().as_millis() as u64;
                s.summary = summary;
            });
        } else {
            let task_handle = eng
                .tasks
                .start_task("PIPELINE", "Etapa 6: Static Data & Terreno Z-height");
            let bridge_stop = Arc::new(AtomicBool::new(false));
            let bridge = spawn_progress_bridge(
                eng.clone(),
                control.clone(),
                run_id,
                PipelineStageId::StaticDataAndSpawnComparison,
                task_handle.id.clone(),
                bridge_stop.clone(),
            );
            let engine_sd = StaticDataEngine::classic_50_eu();
            let res = engine_sd.audit_with_db(
                &client_path,
                &emu_path,
                &vp.regional_override_folder,
                Some(&eng.db),
                Some(&task_handle),
                Some(&cancel),
            );
            bridge_stop.store(true, Ordering::SeqCst);
            let _ = bridge.join();

            match res {
                Ok(rep) => {
                    let z_cnt = rep.spawn_terrain.as_ref().map(|t| t.anomalies.len()).unwrap_or(0);
                    let summary = format!(
                        "{}/{} domínios, {} divergentes, {} anomalias Z",
                        rep.domains_mapped, rep.total_domains, rep.total_divergent_records, z_cnt
                    );
                    if let Ok(json) = serde_json::to_string(&rep) {
                        let _ = eng.db.put_pipeline_checkpoint(&PipelineCheckpoint {
                            stage_key: "static_data_spawn_v3".into(),
                            status: StageStatus::Completed,
                            fingerprint: sd_fp.clone(),
                            summary: summary.clone(),
                            payload_json: json,
                            duration_ms: st6_start.elapsed().as_millis() as u64,
                            updated_at: Utc::now(),
                        });
                    }
                    sd_report = Some(rep.clone());
                    if let Ok(mut st) = eng.state.write() {
                        st.static_data_report = Some(rep);
                    }
                    task_handle.finish(eg_core::TaskStatus::Completed, summary.clone());
                    control.update_stage(run_id, PipelineStageId::StaticDataAndSpawnComparison, |s| {
                        s.status = StageStatus::Completed;
                        s.fingerprint = sd_fp;
                        s.duration_ms = st6_start.elapsed().as_millis() as u64;
                        s.summary = summary;
                    });
                }
                Err(EgError::Cancelled) => {
                    task_handle.finish(eg_core::TaskStatus::Cancelled, "Cancelado");
                    finish_cancelled(&eng, &control, run_id);
                    return;
                }
                Err(e) => {
                    let msg = format!("{e}");
                    task_handle.finish(eg_core::TaskStatus::Failed, msg.clone());
                    control.update_stage(run_id, PipelineStageId::StaticDataAndSpawnComparison, |s| {
                        s.status = StageStatus::Degraded;
                        s.degradation_reason = Some(msg.clone());
                        s.summary = format!("Static data parcial: {msg}");
                        s.duration_ms = st6_start.elapsed().as_millis() as u64;
                    });
                }
            }
        }
    } else {
        control.update_stage(run_id, PipelineStageId::StaticDataAndSpawnComparison, |s| {
            s.status = StageStatus::Skipped;
            s.summary = "Pulado (requer cliente e emulador)".into();
        });
    }
    eng.tasks.notify_ui();

    // -------------------------------------------------------------------------
    // Stage 7: Autonomous Background Gemini Engineering Agent
    // -------------------------------------------------------------------------
    let st7_start = Instant::now();
    if control.wait_if_paused(run_id, PipelineStageId::AutonomousGeminiReview, &cancel).is_err() {
        finish_cancelled(&eng, &control, run_id);
        return;
    }
    control.set_active_stage(run_id, Some(PipelineStageId::AutonomousGeminiReview), "Agente Autônomo Gemini avaliando gatilhos prioritários...");
    control.update_stage(run_id, PipelineStageId::AutonomousGeminiReview, |s| {
        s.status = StageStatus::Running;
        s.summary = "Selecionando gatilhos confirmados para revisão autônoma...".into();
    });
    eng.tasks.notify_ui();

    let triggers = collect_autonomous_triggers(
        &emu_path,
        emu_report.as_ref(),
        proto_report.as_ref(),
        &re_reports,
    );
    let agent = AutonomousAiAgent::new(cfg.gemini.clone(), eng.db.clone(), eng.logger.clone());
    let max_startup_calls = 2usize.min(cfg.gemini.autonomous_max_daily_calls as usize);
    let ai_online = GeminiClient::api_key_from_env().is_some();

    let ai_res = eng.runtime.block_on(agent.run_autonomous_batch(
        &eng.paths.ai_staging_dir,
        &triggers,
        max_startup_calls,
        None,
        Some(&cancel),
    ));

    let all_staged = eng.db.list_staged_ai_proposals(40).unwrap_or_default();
    if let Ok(mut st) = eng.state.write() {
        st.staged_ai_proposals = all_staged.clone();
    }

    match ai_res {
        Ok(rep) => {
            if let Ok(mut st) = eng.state.write() {
                st.last_autonomous_ai_report = Some(rep.clone());
            }
            let degraded = !ai_online || !cfg.gemini.autonomous_agent_enabled || rep.skipped_due_to_budget_or_offline > 0;
            let summary = format!(
                "{} gatilhos • {} novas propostas • {} cache • {} em staging",
                rep.triggers_evaluated,
                rep.proposals_generated_live,
                rep.proposals_reused_from_cache,
                all_staged.len()
            );
            control.update_stage(run_id, PipelineStageId::AutonomousGeminiReview, |s| {
                s.status = if degraded && rep.proposals_generated_live == 0 && rep.proposals_reused_from_cache == 0 {
                    StageStatus::Degraded
                } else {
                    StageStatus::Completed
                };
                s.processed = rep.triggers_evaluated;
                s.total = triggers.len().max(rep.triggers_evaluated);
                s.duration_ms = st7_start.elapsed().as_millis() as u64;
                if degraded && !rep.notes.is_empty() {
                    s.degradation_reason = Some(rep.notes.join(" | "));
                }
                s.summary = summary;
            });
        }
        Err(EgError::Cancelled) => {
            finish_cancelled(&eng, &control, run_id);
            return;
        }
        Err(e) => {
            let msg = format!("{e}");
            control.update_stage(run_id, PipelineStageId::AutonomousGeminiReview, |s| {
                s.status = StageStatus::Degraded;
                s.degradation_reason = Some(msg.clone());
                s.summary = format!("Gemini degradado (pipeline prossegue): {msg}");
                s.duration_ms = st7_start.elapsed().as_millis() as u64;
            });
        }
    }
    eng.tasks.notify_ui();

    // -------------------------------------------------------------------------
    // Stage 8: Diff Consolidation & Final Summary
    // -------------------------------------------------------------------------
    let st8_start = Instant::now();
    if control.wait_if_paused(run_id, PipelineStageId::DiffConsolidation, &cancel).is_err() {
        finish_cancelled(&eng, &control, run_id);
        return;
    }
    control.set_active_stage(run_id, Some(PipelineStageId::DiffConsolidation), "Consolidando DIFFs multi-nível e recomendações...");
    control.update_stage(run_id, PipelineStageId::DiffConsolidation, |s| {
        s.status = StageStatus::Running;
        s.summary = "Aplicando classificação de certeza e decisões salvas...".into();
    });
    eng.tasks.notify_ui();

    let decisions = eng.db.load_all_diff_decisions().unwrap_or_default();
    let diff = DiffEngine::compare_v2(
        client_report.as_ref(),
        emu_report.as_ref(),
        proto_report.as_ref(),
        sd_report.as_ref(),
        &all_staged,
        &decisions,
    );

    let diff_summary = format!(
        "{} itens ({} confirmados, {} prováveis, {} inconclusivos, {} aplicáveis)",
        diff.total_items,
        diff.confirmed_count,
        diff.probable_count,
        diff.inconclusive_count,
        diff.fixable_count
    );

    let mut sess = AnalysisSession::new(
        "PROGRESSIVE_PIPELINE_V2",
        &cfg.active_client_profile_id,
        &cfg.active_emulator_profile_id,
        client_report
            .as_ref()
            .map(|c| c.detected_version.as_str())
            .unwrap_or("Aion Classic 5.0"),
        emu_report
            .as_ref()
            .map(|e| format!("Java {}", e.maven.java_release))
            .unwrap_or_else(|| "N/A".into()),
        vec![
            "eg-client-parser".into(),
            "eg-emulator-analyzer".into(),
            "eg-reverse-engineering".into(),
            "eg-protocol-engine".into(),
            "eg-static-data-engine".into(),
            "eg-ai-engine".into(),
            "eg-diff-engine".into(),
        ],
    );
    sess.status = "COMPLETED".into();
    sess.files_analyzed = client_report
        .as_ref()
        .map(|c| c.total_files_scanned)
        .unwrap_or(0)
        + emu_report
            .as_ref()
            .map(|e| e.metrics.core_java_files + e.metrics.handler_java_files)
            .unwrap_or(0);
    sess.divergences_found = diff.confirmed_count + diff.probable_count;
    sess.corrections_available = diff.fixable_count;
    sess.finished_at = Some(Utc::now());
    let _ = eng.db.save_analysis_session(&sess);
    let _ = eng
        .db
        .record_operation("PIPELINE", "Análise Progressiva Automática", "OK", &diff_summary);

    if let Ok(mut st) = eng.state.write() {
        st.diff_report = Some(diff);
    }

    control.update_stage(run_id, PipelineStageId::DiffConsolidation, |s| {
        s.status = StageStatus::Completed;
        s.processed = 1;
        s.total = 1;
        s.duration_ms = st8_start.elapsed().as_millis() as u64;
        s.summary = diff_summary.clone();
    });

    if control.is_current_run(run_id) {
        if let Ok(mut snap) = control.snapshot.write() {
            snap.running = false;
            snap.paused = false;
            snap.active_stage = None;
            snap.finished_at = Some(Utc::now());
            snap.staged_proposals_count = all_staged.len();
            snap.overall_summary = format!("Pipeline concluído — {diff_summary}");
        }
    }
    eng.refresh_cache_sync();
    eng.tasks.notify_ui();
}

fn finish_cancelled(eng: &PlatformEngine, control: &Arc<PipelineControl>, run_id: u64) {
    if control.is_current_run(run_id) {
        if let Ok(mut snap) = control.snapshot.write() {
            snap.running = false;
            snap.paused = false;
            snap.active_stage = None;
            snap.finished_at = Some(Utc::now());
            snap.overall_summary = "Análise progressiva cancelada pelo usuário.".to_string();
        }
    }
    eng.tasks.notify_ui();
}

fn spawn_progress_bridge(
    eng: PlatformEngine,
    control: Arc<PipelineControl>,
    run_id: u64,
    stage: PipelineStageId,
    task_id: String,
    stop: Arc<AtomicBool>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        while !stop.load(Ordering::SeqCst) {
            if let Some(t) = eng.tasks.snapshot().into_iter().find(|t| t.id == task_id) {
                control.update_stage(run_id, stage, |s| {
                    s.processed = t.progress.processed;
                    s.total = t.progress.total;
                    s.current_item = t.progress.message.clone();
                    s.summary = t.progress.stage.clone();
                });
                eng.tasks.notify_ui();
            }
            std::thread::sleep(Duration::from_millis(160));
        }
    })
}

fn compute_client_fingerprint(client_root: &Path) -> String {
    let mut acc = String::from("client-v2|");
    for rel in ["cc.ini", "version.ini", "bin64\\Game.dll", "bin64\\CrySystem.dll", "bin64\\TextEngine.dll"] {
        let p = client_root.join(rel);
        if let Ok(meta) = std::fs::metadata(&p) {
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            acc.push_str(&format!("{rel}:{}@{mtime};", meta.len()));
        }
    }
    acc.push_str(&compute_tree_fingerprint(
        client_root,
        &["data"],
        &["pak"],
        "client-paks-v2",
    ));
    sha256_bytes(acc.as_bytes())
}

fn compute_emulator_fingerprint(emu_root: &Path) -> String {
    let mut acc = String::from("emu-v2|");
    if let Ok(meta) = std::fs::metadata(emu_root.join("pom.xml")) {
        acc.push_str(&format!("pom:{};", meta.len()));
    }
    acc.push_str(&compute_tree_fingerprint(
        emu_root,
        &["src", "data\\handlers"],
        &["java"],
        "emu-java-v2",
    ));
    if let Ok(sd_meta) = std::fs::metadata(emu_root.join("data").join("static_data").join("static_data.xml")) {
        acc.push_str(&format!("sdxml:{};", sd_meta.len()));
    }
    sha256_bytes(acc.as_bytes())
}

/// Collects real, evidence-backed triggers for the Autonomous Background Gemini Agent (Section 6).
pub fn collect_autonomous_triggers(
    emu_root: &Path,
    emu: Option<&EmulatorAnalysisReport>,
    proto: Option<&ProtocolAuditReport>,
    re_reports: &[ReverseEngineeringReport],
) -> Vec<AiTriggerCandidate> {
    let mut out = Vec::new();
    let active_disp = emu
        .map(|e| e.active_client_dispatcher.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("src/com/aionemu/gameserver/network/factories/AionPacketHandlerFactory.java");

    // 1. Confirmed protocol opcode mismatches or missing packets observed in PCAP
    if let Some(p) = proto {
        for entry in &p.entries {
            if entry.certainty != DiagnosticCertainty::ConfirmedIncompatible {
                continue;
            }
            if matches!(
                entry.status,
                PacketComparisonStatus::OpcodeMismatch | PacketComparisonStatus::MissingInEmulator
            ) {
                let target_rel = if entry.status == PacketComparisonStatus::OpcodeMismatch {
                    if entry.direction == "C->S" {
                        active_disp.to_string()
                    } else {
                        "src/com/aionemu/gameserver/network/aion/ServerPacketsOpcodes.java".to_string()
                    }
                } else if entry.direction == "C->S" {
                    format!(
                        "src/com/aionemu/gameserver/network/aion/clientpackets/{}.java",
                        entry.class_name
                    )
                } else {
                    format!(
                        "src/com/aionemu/gameserver/network/aion/serverpackets/{}.java",
                        entry.class_name
                    )
                };
                let ev_str = entry
                    .evidences
                    .iter()
                    .map(|e| format!("[{}] {}: {} ({})", e.confidence.as_str(), e.source, e.summary, e.location))
                    .collect::<Vec<_>>()
                    .join("\n");
                let existing = read_snippet_bounded(&emu_root.join(target_rel.replace('/', "\\")), 2500);
                out.push(AiTriggerCandidate {
                    trigger_id: format!("trig-proto-{}", entry.class_name),
                    kind: if entry.status == PacketComparisonStatus::MissingInEmulator {
                        AiTriggerKind::MissingJavaImplementation
                    } else {
                        AiTriggerKind::ConfirmedClientEmulatorDivergence
                    },
                    priority: 1,
                    title: format!(
                        "{}: {} ({:?} vs {:?})",
                        if entry.status == PacketComparisonStatus::MissingInEmulator {
                            "Implementar pacote ausente"
                        } else {
                            "Corrigir divergência de opcode"
                        },
                        entry.class_name,
                        entry.client_opcode,
                        entry.emulator_opcode
                    ),
                    target_relative_path: target_rel,
                    symbol: entry.class_name.clone(),
                    evidence_bundle: format!(
                        "Direção: {}\nNative: {:?}\nExplicação: {}\nEvidências:\n{}",
                        entry.direction, entry.native_name, entry.explanation, ev_str
                    ),
                    existing_code_snippet: existing,
                });
            }
        }

        // 2. Confirmed packet payload size mismatches from ReconstructedPacketFlow
        for flow in &p.reconstructed_flows {
            if flow.payload_compatible == Some(false) {
                let target_rel = flow
                    .server_path
                    .clone()
                    .unwrap_or_else(|| format!("src/com/aionemu/gameserver/network/aion/{}.java", flow.server_class));
                let existing = read_snippet_bounded(&emu_root.join(target_rel.replace('/', "\\")), 3500);
                out.push(AiTriggerCandidate {
                    trigger_id: format!("trig-payload-{}", flow.server_class),
                    kind: AiTriggerKind::PacketStructureReconstructed,
                    priority: 2,
                    title: format!("Corrigir payload incompatível em {}", flow.server_class),
                    target_relative_path: target_rel,
                    symbol: flow.server_class.clone(),
                    evidence_bundle: format!(
                        "Fluxo: {}\nPCAP range: {:?} ({} ocorrências)\nEmulador min_fixed={}B max_fixed={:?}B\nNota: {}\nCampos AST: {:?}",
                        flow.layman_summary,
                        flow.pcap_payload_range,
                        flow.pcap_occurrences,
                        flow.min_fixed_bytes,
                        flow.max_fixed_bytes,
                        flow.payload_note,
                        flow.fields
                            .iter()
                            .take(20)
                            .map(|f| format!("{}({})@L{}", f.method, f.field_hint, f.line))
                            .collect::<Vec<_>>()
                    ),
                    existing_code_snippet: existing,
                });
            }
        }
    }

    // 3. New Ghidra native packet flows discovered in unpacked client binaries
    for rep in re_reports {
        for pf in rep.packet_flows.iter().take(4) {
            out.push(AiTriggerCandidate {
                trigger_id: format!("trig-ghidra-{}", pf.packet_symbol),
                kind: AiTriggerKind::NewGhidraPacketDiscovered,
                priority: 3,
                title: format!("Analisar fluxo nativo Ghidra '{}'", pf.packet_symbol),
                target_relative_path: format!(
                    "src/com/aionemu/gameserver/network/aion/{}.java",
                    pf.packet_symbol
                ),
                symbol: pf.packet_symbol.clone(),
                evidence_bundle: format!(
                    "Binário: {}\nHandler: {} @ {}\nCallers: {:?}\nCallees: {:?}\nPseudocódigo C:\n{}",
                    rep.binary_name,
                    pf.handler_function,
                    pf.handler_address,
                    pf.callers,
                    pf.callees,
                    pf.c_pseudocode
                ),
                existing_code_snippet: None,
            });
        }
    }

    // 4. High-priority confirmed AST issues (OpcodeStateCollision or EmptyMethod in CM/SM packets)
    if let Some(e) = emu {
        for iss in e.issues.iter().filter(|i| {
            matches!(
                i.kind,
                CodeIssueKind::OpcodeStateCollision | CodeIssueKind::EmptyMethod
            )
        }).take(4) {
            let existing = read_snippet_bounded(&emu_root.join(iss.file.replace('/', "\\")), 3000);
            out.push(AiTriggerCandidate {
                trigger_id: format!("trig-ast-{}-{}", iss.symbol, iss.line),
                kind: if iss.kind == CodeIssueKind::OpcodeStateCollision {
                    AiTriggerKind::ConfirmedClientEmulatorDivergence
                } else {
                    AiTriggerKind::IncompleteClassOrStub
                },
                priority: if iss.kind == CodeIssueKind::OpcodeStateCollision { 2 } else { 4 },
                title: format!("Revisar {} em {}", iss.symbol, iss.file),
                target_relative_path: iss.file.clone(),
                symbol: iss.symbol.clone(),
                evidence_bundle: format!(
                    "Arquivo: {}:{}\nSímbolo: {}\nDiagnóstico AST: {}",
                    iss.file, iss.line, iss.symbol, iss.message
                ),
                existing_code_snippet: existing,
            });
        }
    }

    out.truncate(12);
    out
}

fn read_snippet_bounded(path: &Path, max_chars: usize) -> Option<String> {
    let raw = std::fs::read_to_string(path).ok()?;
    Some(raw.chars().take(max_chars).collect())
}
