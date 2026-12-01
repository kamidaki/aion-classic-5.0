pub mod pipeline;

use chrono::{DateTime, Utc};
use eg_ai_engine::{
    AiHealthStatus, AiRequest, AiResponse, AutonomousAgentRunReport, AutonomousAiAgent,
    GeminiClient,
};
use eg_client_parser::{ClientAnalysisReport, ClientAnalyzer};
use eg_core::{
    AnalysisSession, AppConfig, AppLogger, AppPaths, ClientProfile, DiffDecision, EgError,
    EgResult, GameVersionProfile, PipelineStageId, ReverseEngineeringSession, StagedAiProposal,
    StagedProposalStatus, TaskCancellation, TaskHandle, TaskManager, TaskStatus,
};
use eg_correction_engine::{CorrectionEngine, CorrectionExecutionResult, CorrectionProposal};
use eg_database::{CorrectionHistoryRecord, Database, OperationHistoryEntry};
use eg_diff_engine::{DiffEngine, DiffItem, DiffReport};
use eg_emulator_analyzer::{EmulatorAnalysisReport, EmulatorAnalyzer};
use eg_emulator_generator::{EmulatorGenerator, GenerationReport, GeneratorRequest};
use eg_integrations::{
    BuildResult, JavaToolchainStatus, detect_toolchain, run_maven_goal_cancellable,
};
use eg_protocol_engine::{
    PacketGenerationOutcome, PacketSpecInput, ProtocolAuditReport, ProtocolEngine,
    generate_cm_packet, generate_sm_packet,
};
use eg_reverse_engineering::{
    GhidraHealthStatus, GhidraRunOptions, ReverseEngineeringEngine, ReverseEngineeringReport,
};
use eg_static_data_engine::{StaticDataAuditReport, StaticDataEngine};
pub use pipeline::{PipelineSnapshot, collect_autonomous_triggers};
use pipeline::{PipelineControl, execute_progressive_pipeline};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

/// In-memory read-optimized snapshot used by the GUI render loop.
/// Eliminates ALL per-frame filesystem checks, SQLite queries, and process spawns
/// so the UI stays 100% responsive and 0% CPU when idle.
#[derive(Debug, Clone)]
pub struct UiReadCache {
    pub client_path_exists: bool,
    pub emulator_path_exists: bool,
    pub ghidra_health: GhidraHealthStatus,
    pub ai_health: AiHealthStatus,
    pub toolchain: JavaToolchainStatus,
    pub env_file_loaded: Option<String>,
    pub env_vars_loaded: usize,
    pub analysis_sessions: Vec<AnalysisSession>,
    pub re_sessions: Vec<ReverseEngineeringSession>,
    pub recent_operations: Vec<OperationHistoryEntry>,
    pub recent_corrections: Vec<CorrectionHistoryRecord>,
    pub last_refreshed_at: Option<DateTime<Utc>>,
    pub refreshing: bool,
}

#[derive(Default)]
pub struct EngineSnapshot {
    pub client_report: Option<ClientAnalysisReport>,
    pub emulator_report: Option<EmulatorAnalysisReport>,
    pub re_reports: Vec<ReverseEngineeringReport>,
    pub protocol_report: Option<ProtocolAuditReport>,
    pub static_data_report: Option<StaticDataAuditReport>,
    pub diff_report: Option<DiffReport>,
    pub active_proposal: Option<CorrectionProposal>,
    pub batch_proposals: Vec<CorrectionProposal>,
    pub staged_ai_proposals: Vec<StagedAiProposal>,
    pub last_autonomous_ai_report: Option<AutonomousAgentRunReport>,
    pub last_correction: Option<CorrectionExecutionResult>,
    pub last_correction_feedback: Option<(bool, String)>,
    pub last_protocol_feedback: Option<String>,
    pub last_ai_test_status: Option<(bool, String)>,
    pub last_settings_banner: Option<(bool, String)>,
    pub open_correction_center_requested: bool,
    pub last_generation: Option<GenerationReport>,
    pub last_ai_response: Option<AiResponse>,
    pub last_build_result: Option<BuildResult>,
    pub last_error: Option<String>,
}

#[derive(Clone)]
pub struct PlatformEngine {
    pub paths: AppPaths,
    pub db: Database,
    pub logger: AppLogger,
    pub tasks: TaskManager,
    pub config: Arc<RwLock<AppConfig>>,
    pub state: Arc<RwLock<EngineSnapshot>>,
    ui_cache: Arc<RwLock<UiReadCache>>,
    pipeline_ctrl: Arc<PipelineControl>,
    refresh_in_flight: Arc<AtomicBool>,
    runtime: Arc<tokio::runtime::Runtime>,
}

impl PlatformEngine {
    pub fn bootstrap() -> EgResult<Self> {
        let paths = AppPaths::discover()?;
        let logger = AppLogger::new(
            Some(paths.logs_dir.join("aion_emulator_generator.jsonl")),
            2500,
        );
        let db = Database::open(&paths.database_path)?;

        let config = match db.load_config()? {
            Some(c) => c,
            None => {
                let c = AppConfig::default_with_dirs(
                    paths.analysis_output_dir.display().to_string(),
                    paths.generator_output_dir.display().to_string(),
                    paths.ghidra_dist_dir.display().to_string(),
                );
                db.save_config(&c)?;
                c
            }
        };
        db.seed_default_profiles(&config.paths.client_path, &config.paths.emulator_path)?;

        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(config.max_worker_threads.clamp(2, 8))
            .enable_all()
            .build()
            .map_err(|e| EgError::Config(format!("Falha ao inicializar runtime Tokio: {e}")))?;

        let env_desc = paths
            .env_file_path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "(nenhum .env encontrado)".to_string());
        logger.info(
            "ENGINE",
            format!(
                "PlatformEngine inicializada em {} (standalone={}, workers={}, env={}, env_vars={}, gemini_key={})",
                paths.app_base_dir.display(),
                paths.standalone_mode,
                config.max_worker_threads,
                env_desc,
                paths.env_vars_loaded,
                GeminiClient::api_key_from_env().is_some()
            ),
        );

        let initial_cache = Self::build_ui_cache(&paths, &db, &logger, &config, paths.env_file_path.clone(), paths.env_vars_loaded);
        let initial_staged = db.list_staged_ai_proposals(40).unwrap_or_default();
        let initial_state = EngineSnapshot {
            staged_ai_proposals: initial_staged,
            ..Default::default()
        };

        Ok(Self {
            paths,
            db,
            logger,
            tasks: TaskManager::new(),
            config: Arc::new(RwLock::new(config)),
            state: Arc::new(RwLock::new(initial_state)),
            ui_cache: Arc::new(RwLock::new(initial_cache)),
            pipeline_ctrl: Arc::new(PipelineControl::default()),
            refresh_in_flight: Arc::new(AtomicBool::new(false)),
            runtime: Arc::new(runtime),
        })
    }

    /// Instant non-blocking snapshot of the 8-stage automatic progressive startup pipeline.
    pub fn pipeline_snapshot(&self) -> PipelineSnapshot {
        self.pipeline_ctrl.snapshot()
    }

    /// Starts (or restarts) the automatic progressive 8-stage startup pipeline in the background.
    pub fn start_progressive_pipeline(&self, force_rerun: bool) {
        self.start_progressive_pipeline_from(force_rerun, None);
    }

    /// Re-runs the progressive pipeline forcing recomputation from a specific stage onwards.
    pub fn start_progressive_pipeline_from(
        &self,
        force_rerun: bool,
        force_from: Option<PipelineStageId>,
    ) {
        // Cancel any previous run cleanly and bump monotonic run_id
        if let Ok(mut c) = self.pipeline_ctrl.cancel.write() {
            c.cancel();
            *c = TaskCancellation::new();
        }
        self.pipeline_ctrl.paused.store(false, Ordering::SeqCst);
        let run_id = self.pipeline_ctrl.run_id.fetch_add(1, Ordering::SeqCst) + 1;
        let cancel = self
            .pipeline_ctrl
            .cancel
            .read()
            .map(|c| c.clone())
            .unwrap_or_else(|_| TaskCancellation::new());

        let eng = self.clone();
        let ctrl = self.pipeline_ctrl.clone();
        self.runtime.spawn_blocking(move || {
            execute_progressive_pipeline(eng, ctrl, run_id, force_rerun, force_from, cancel);
        });
    }

    /// Runs the progressive pipeline synchronously on the current thread (useful for CLI & E2E verification).
    pub fn run_progressive_pipeline_sync(&self, force_rerun: bool) -> PipelineSnapshot {
        if let Ok(mut c) = self.pipeline_ctrl.cancel.write() {
            c.cancel();
            *c = TaskCancellation::new();
        }
        self.pipeline_ctrl.paused.store(false, Ordering::SeqCst);
        let run_id = self.pipeline_ctrl.run_id.fetch_add(1, Ordering::SeqCst) + 1;
        let cancel = self
            .pipeline_ctrl
            .cancel
            .read()
            .map(|c| c.clone())
            .unwrap_or_else(|_| TaskCancellation::new());
        execute_progressive_pipeline(
            self.clone(),
            self.pipeline_ctrl.clone(),
            run_id,
            force_rerun,
            None,
            cancel,
        );
        self.pipeline_snapshot()
    }

    pub fn pause_pipeline(&self) {
        self.pipeline_ctrl.paused.store(true, Ordering::SeqCst);
        if let Ok(mut s) = self.pipeline_ctrl.snapshot.write() {
            s.paused = true;
        }
        self.tasks.notify_ui();
    }

    pub fn resume_pipeline(&self) {
        self.pipeline_ctrl.paused.store(false, Ordering::SeqCst);
        if let Ok(mut s) = self.pipeline_ctrl.snapshot.write() {
            s.paused = false;
        }
        self.tasks.notify_ui();
    }

    pub fn cancel_pipeline(&self) {
        self.pipeline_ctrl.paused.store(false, Ordering::SeqCst);
        if let Ok(c) = self.pipeline_ctrl.cancel.read() {
            c.cancel();
        }
        self.tasks.notify_ui();
    }

    /// Triggers the Autonomous Background Gemini Agent on current findings immediately.
    pub fn run_autonomous_ai_now(
        &self,
        max_calls: usize,
        task: Option<&TaskHandle>,
    ) -> EgResult<AutonomousAgentRunReport> {
        let cfg = self.current_config();
        let emu_path = PathBuf::from(&cfg.paths.emulator_path);
        let (emu, proto, re_reports) = {
            let st = self.state.read().map_err(|e| EgError::Config(e.to_string()))?;
            (
                st.emulator_report.clone(),
                st.protocol_report.clone(),
                st.re_reports.clone(),
            )
        };
        let triggers = collect_autonomous_triggers(
            &emu_path,
            emu.as_ref(),
            proto.as_ref(),
            &re_reports,
        );
        let agent = AutonomousAiAgent::new(cfg.gemini, self.db.clone(), self.logger.clone());
        let cancel = task.map(|t| &t.cancellation);
        let rep = self.runtime.block_on(agent.run_autonomous_batch(
            &self.paths.ai_staging_dir,
            &triggers,
            max_calls,
            task,
            cancel,
        ))?;
        let all_staged = self.db.list_staged_ai_proposals(40).unwrap_or_default();
        if let Ok(mut st) = self.state.write() {
            st.staged_ai_proposals = all_staged;
            st.last_autonomous_ai_report = Some(rep.clone());
        }
        // Re-consolidate DIFF so newly validated AI proposals appear immediately
        let _ = self.run_diff_comparison(None);
        self.refresh_cache_async();
        Ok(rep)
    }

    pub fn update_staged_ai_status(
        &self,
        proposal_id: &str,
        status: StagedProposalStatus,
    ) -> EgResult<()> {
        self.db.update_staged_ai_proposal_status(proposal_id, status)?;
        let all_staged = self.db.list_staged_ai_proposals(40).unwrap_or_default();
        if let Ok(mut st) = self.state.write() {
            st.staged_ai_proposals = all_staged;
        }
        let _ = self.run_diff_comparison(None);
        self.tasks.notify_ui();
        Ok(())
    }

    fn build_ui_cache(
        paths: &AppPaths,
        db: &Database,
        logger: &AppLogger,
        cfg: &AppConfig,
        env_file: Option<PathBuf>,
        env_vars_loaded: usize,
    ) -> UiReadCache {
        let client_path_exists = Path::new(&cfg.paths.client_path).is_dir();
        let emulator_path_exists = Path::new(&cfg.paths.emulator_path).is_dir();
        let ghidra_health =
            ReverseEngineeringEngine::new(paths, db.clone(), logger.clone()).health();
        let ai_health =
            GeminiClient::new(cfg.gemini.clone(), db.clone(), logger.clone()).health();
        let toolchain = detect_toolchain();
        let analysis_sessions = db.list_analysis_sessions(40).unwrap_or_default();
        let re_sessions = db.list_re_sessions(30).unwrap_or_default();
        let recent_operations = db.list_operations(25).unwrap_or_default();
        let recent_corrections = db.list_corrections(30).unwrap_or_default();

        UiReadCache {
            client_path_exists,
            emulator_path_exists,
            ghidra_health,
            ai_health,
            toolchain,
            env_file_loaded: env_file.map(|p| p.display().to_string()),
            env_vars_loaded,
            analysis_sessions,
            re_sessions,
            recent_operations,
            recent_corrections,
            last_refreshed_at: Some(Utc::now()),
            refreshing: false,
        }
    }

    /// Instant, non-blocking read snapshot for the GUI thread (ZERO I/O, ZERO SQLite, ZERO processes).
    pub fn ui_cache_snapshot(&self) -> UiReadCache {
        self.ui_cache
            .read()
            .map(|g| g.clone())
            .unwrap_or_else(|e| e.into_inner().clone())
    }

    /// Synchronously refreshes the cached environment and SQLite summaries (used by background workers and CLI).
    pub fn refresh_cache_sync(&self) {
        let cfg = self.current_config();
        let (env_file, env_vars) = self
            .ui_cache
            .read()
            .map(|c| (c.env_file_loaded.as_ref().map(PathBuf::from), c.env_vars_loaded))
            .unwrap_or((self.paths.env_file_path.clone(), self.paths.env_vars_loaded));
        let fresh = Self::build_ui_cache(&self.paths, &self.db, &self.logger, &cfg, env_file, env_vars);
        if let Ok(mut g) = self.ui_cache.write() {
            *g = fresh;
        }
        self.tasks.notify_ui();
    }

    /// Schedules a coalesced asynchronous cache refresh on the background Tokio worker pool.
    /// Never blocks the GUI thread; wakes the UI automatically once updated.
    pub fn refresh_cache_async(&self) {
        if self
            .refresh_in_flight
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return;
        }
        if let Ok(mut g) = self.ui_cache.write() {
            g.refreshing = true;
        }
        let eng = self.clone();
        self.runtime.spawn_blocking(move || {
            eng.refresh_cache_sync();
            eng.refresh_in_flight.store(false, Ordering::SeqCst);
            eng.tasks.notify_ui();
        });
    }

    /// Reloads `.env` files cleanly from disk on a background thread and updates the UI cache.
    pub fn reload_env_and_refresh_async(&self) {
        let eng = self.clone();
        self.runtime.spawn_blocking(move || {
            let summary = eng.paths.reload_env();
            let cfg = eng.current_config();
            let loaded_file = summary.loaded_files.first().cloned();
            let fresh = Self::build_ui_cache(
                &eng.paths,
                &eng.db,
                &eng.logger,
                &cfg,
                loaded_file.clone(),
                summary.loaded_keys,
            );
            let gemini_ok = fresh.ai_health.configured;
            if let Ok(mut g) = eng.ui_cache.write() {
                *g = fresh;
            }
            eng.logger.info(
                "ENV",
                format!(
                    ".env recarregado ({} variáveis ativas, arquivo={}, Gemini={})",
                    summary.loaded_keys,
                    loaded_file
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "nenhum".into()),
                    if gemini_ok { "ONLINE" } else { "OFFLINE" }
                ),
            );
            eng.tasks.notify_ui();
        });
    }

    /// Executes an arbitrary lightweight closure on the Tokio blocking thread pool without
    /// spawning a foreground task progress bar, then wakes the UI automatically.
    pub fn spawn_silent<F>(&self, f: F)
    where
        F: FnOnce(PlatformEngine) + Send + 'static,
    {
        let eng = self.clone();
        self.runtime.spawn_blocking(move || {
            f(eng.clone());
            eng.tasks.notify_ui();
        });
    }

    pub fn current_config(&self) -> AppConfig {
        self.config
            .read()
            .map(|c| c.clone())
            .unwrap_or_else(|_| {
                AppConfig::default_with_dirs(
                    self.paths.analysis_output_dir.display().to_string(),
                    self.paths.generator_output_dir.display().to_string(),
                    self.paths.ghidra_dist_dir.display().to_string(),
                )
            })
    }

    pub fn save_config(&self, cfg: AppConfig) -> EgResult<()> {
        self.db.save_config(&cfg)?;
        if let Ok(mut g) = self.config.write() {
            *g = cfg;
        }
        let _ = self.db.record_operation(
            "CONFIG",
            "Salvar Configuração",
            "OK",
            "Configuração atualizada e persistida no SQLite",
        );
        self.logger.info("CONFIG", "Configuração salva no SQLite.");
        self.refresh_cache_async();
        Ok(())
    }

    pub fn active_version_profile(&self) -> GameVersionProfile {
        let cfg = self.current_config();
        self.db
            .list_profiles::<GameVersionProfile>("version")
            .ok()
            .and_then(|v| {
                v.into_iter()
                    .find(|p| p.id == cfg.active_version_profile_id)
            })
            .unwrap_or_else(GameVersionProfile::aion_classic_50_eu)
    }

    pub fn active_client_profile(&self) -> ClientProfile {
        let cfg = self.current_config();
        self.db
            .list_profiles::<ClientProfile>("client")
            .ok()
            .and_then(|v| {
                v.into_iter()
                    .find(|p| p.id == cfg.active_client_profile_id)
            })
            .unwrap_or_else(|| ClientProfile::default_gameforge_50(&cfg.paths.client_path))
    }

    pub fn ghidra_health(&self) -> GhidraHealthStatus {
        ReverseEngineeringEngine::new(&self.paths, self.db.clone(), self.logger.clone()).health()
    }

    pub fn ai_health(&self) -> AiHealthStatus {
        let cfg = self.current_config();
        GeminiClient::new(cfg.gemini, self.db.clone(), self.logger.clone()).health()
    }

    pub fn toolchain_status(&self) -> JavaToolchainStatus {
        detect_toolchain()
    }

    pub fn spawn_background<F>(&self, category: &'static str, title: String, f: F)
    where
        F: FnOnce(PlatformEngine, TaskHandle) -> EgResult<String> + Send + 'static,
    {
        let eng = self.clone();
        let handle = self.tasks.start_task(category, title);
        let worker_handle = handle.clone();
        self.runtime.spawn_blocking(move || {
            let res = f(eng.clone(), worker_handle);
            match res {
                Ok(msg) => {
                    if let Ok(mut st) = eng.state.write() {
                        st.last_error = None;
                    }
                    handle.finish(TaskStatus::Completed, msg);
                }
                Err(EgError::Cancelled) => {
                    handle.finish(TaskStatus::Cancelled, "Cancelado pelo usuário");
                }
                Err(e) => {
                    let msg = format!("{e}");
                    eng.logger.error(category, &msg);
                    if let Ok(mut st) = eng.state.write() {
                        st.last_error = Some(msg.clone());
                    }
                    handle.finish(TaskStatus::Failed, msg);
                }
            }
            eng.refresh_cache_async();
        });
    }

    pub fn run_client_analysis(
        &self,
        extract_entities: bool,
        task: Option<&TaskHandle>,
    ) -> EgResult<ClientAnalysisReport> {
        let cfg = self.current_config();
        let analyzer = ClientAnalyzer::new(cfg.max_worker_threads);
        let cancel = task.map(|t| &t.cancellation);
        let report = analyzer.analyze(
            Path::new(&cfg.paths.client_path),
            extract_entities,
            task,
            cancel,
        )?;

        let out_file = self
            .paths
            .analysis_output_dir
            .join("latest_client_analysis.json");
        let _ = std::fs::write(&out_file, serde_json::to_string_pretty(&report)?);

        let mut sess = AnalysisSession::new(
            "CLIENT_ANALYSIS",
            &cfg.active_client_profile_id,
            &cfg.active_emulator_profile_id,
            &report.detected_version,
            "N/A",
            vec!["eg-client-parser".into(), "eg-native".into()],
        );
        sess.status = "COMPLETED".into();
        sess.files_analyzed = report.total_files_scanned;
        sess.finished_at = Some(Utc::now());
        let _ = self.db.save_analysis_session(&sess);
        let _ = self.db.record_operation(
            "CLIENT",
            "Client Analysis",
            "OK",
            &format!(
                "{} arquivos, {} PAKs ({} internos), items={}, npcs={}, skills={}, quests={}",
                report.total_files_scanned,
                report.domain_counts.pak_archives,
                report.domain_counts.pak_internal_files,
                report.domain_counts.items,
                report.domain_counts.npcs,
                report.domain_counts.skills,
                report.domain_counts.quests
            ),
        );

        if let Ok(mut st) = self.state.write() {
            st.client_report = Some(report.clone());
        }
        Ok(report)
    }

    pub fn run_emulator_analysis(
        &self,
        task: Option<&TaskHandle>,
    ) -> EgResult<EmulatorAnalysisReport> {
        let cfg = self.current_config();
        let analyzer = EmulatorAnalyzer::new(cfg.max_worker_threads);
        let cancel = task.map(|t| &t.cancellation);
        let report = analyzer.analyze(Path::new(&cfg.paths.emulator_path), task, cancel)?;

        let out_file = self
            .paths
            .analysis_output_dir
            .join("latest_emulator_analysis.json");
        let _ = std::fs::write(&out_file, serde_json::to_string_pretty(&report)?);

        let mut sess = AnalysisSession::new(
            "EMULATOR_ANALYSIS",
            &cfg.active_client_profile_id,
            &cfg.active_emulator_profile_id,
            "N/A",
            format!("Java {} ({})", report.maven.java_release, report.maven.version),
            vec!["eg-emulator-analyzer".into(), "tree-sitter-java".into()],
        );
        sess.status = "COMPLETED".into();
        sess.files_analyzed = report.metrics.core_java_files
            + report.metrics.handler_java_files
            + report.static_data.total_xml_files;
        sess.divergences_found = report.issues.len();
        sess.missing_files = report.static_data.missing_imports.len();
        sess.finished_at = Some(Utc::now());
        let _ = self.db.save_analysis_session(&sess);
        let _ = self.db.record_operation(
            "EMULATOR",
            "Emulator Audit",
            "OK",
            &format!(
                "Java {}, {} classes, {} CM, {} SM, {} issues",
                report.maven.java_release,
                report.metrics.total_classes,
                report.metrics.registered_cm_opcodes,
                report.metrics.registered_sm_opcodes,
                report.issues.len()
            ),
        );

        if let Ok(mut st) = self.state.write() {
            st.emulator_report = Some(report.clone());
        }
        Ok(report)
    }

    pub fn run_reverse_engineering(
        &self,
        binary_path: &Path,
        options: &GhidraRunOptions,
        task: Option<&TaskHandle>,
    ) -> EgResult<ReverseEngineeringReport> {
        let cfg = self.current_config();
        let re_eng =
            ReverseEngineeringEngine::new(&self.paths, self.db.clone(), self.logger.clone());
        let cancel = task.map(|t| &t.cancellation);
        let report = re_eng.analyze_binary(
            &cfg.active_client_profile_id,
            binary_path,
            options,
            task,
            cancel,
        )?;
        if let Ok(mut st) = self.state.write() {
            st.re_reports.retain(|r| r.binary_path != report.binary_path);
            st.re_reports.push(report.clone());
        }
        Ok(report)
    }

    pub fn run_static_data_audit(
        &self,
        task: Option<&TaskHandle>,
    ) -> EgResult<StaticDataAuditReport> {
        let cfg = self.current_config();
        let vp = self.active_version_profile();
        let engine = StaticDataEngine::classic_50_eu();
        let cancel = task.map(|t| &t.cancellation);
        let report = engine.audit(
            Path::new(&cfg.paths.client_path),
            Path::new(&cfg.paths.emulator_path),
            &vp.regional_override_folder,
            task,
            cancel,
        )?;
        let _ = self.db.record_operation(
            "STATIC_DATA",
            "Static Data Audit",
            "OK",
            &format!(
                "{}/{} domínios mapeados, {} IDs ausentes no servidor, {} exclusivos",
                report.domains_mapped,
                report.total_domains,
                report.total_missing_in_server,
                report.total_server_only_custom
            ),
        );
        if let Ok(mut st) = self.state.write() {
            st.static_data_report = Some(report.clone());
        }
        Ok(report)
    }

    pub fn run_protocol_audit(&self, task: Option<&TaskHandle>) -> EgResult<ProtocolAuditReport> {
        let emu = {
            let existing = self.state.read().ok().and_then(|s| s.emulator_report.clone());
            match existing {
                Some(r) => r,
                None => self.run_emulator_analysis(task)?,
            }
        };
        let re_reports = self
            .state
            .read()
            .ok()
            .map(|s| s.re_reports.clone())
            .unwrap_or_default();
        let vp = self.active_version_profile();
        let cp = self.active_client_profile();
        let opcodes_dir = cp
            .official_opcodes_dir
            .as_deref()
            .map(PathBuf::from)
            .filter(|p| p.is_dir());

        let report = ProtocolEngine::audit(&vp, &emu, opcodes_dir.as_deref(), &re_reports);
        let _ = self.db.record_operation(
            "PROTOCOL",
            "Protocol Audit",
            "OK",
            &format!(
                "total={}, matched={}, mismatch={}, missing={}",
                report.total_compared,
                report.matched_count,
                report.mismatch_count,
                report.missing_in_emulator_count
            ),
        );
        if let Ok(mut st) = self.state.write() {
            st.protocol_report = Some(report.clone());
        }
        Ok(report)
    }

    pub fn run_diff_comparison(&self, task: Option<&TaskHandle>) -> EgResult<DiffReport> {
        let (client_opt, emu_opt, proto_opt, sd_opt) = {
            let st = self.state.read().map_err(|e| EgError::Config(e.to_string()))?;
            (
                st.client_report.clone(),
                st.emulator_report.clone(),
                st.protocol_report.clone(),
                st.static_data_report.clone(),
            )
        };

        let emu = match emu_opt {
            Some(e) => e,
            None => self.run_emulator_analysis(task)?,
        };
        let proto = match proto_opt {
            Some(p) => p,
            None => self.run_protocol_audit(task)?,
        };
        let decisions = self.db.load_all_diff_decisions().unwrap_or_default();
        let staged_ai = self
            .state
            .read()
            .ok()
            .map(|s| s.staged_ai_proposals.clone())
            .unwrap_or_else(|| self.db.list_staged_ai_proposals(40).unwrap_or_default());
        let report = DiffEngine::compare_v2(
            client_opt.as_ref(),
            Some(&emu),
            Some(&proto),
            sd_opt.as_ref(),
            &staged_ai,
            &decisions,
        );

        let cfg = self.current_config();
        let mut sess = AnalysisSession::new(
            "COMPATIBILITY_DIFF",
            &cfg.active_client_profile_id,
            &cfg.active_emulator_profile_id,
            client_opt
                .as_ref()
                .map(|c| c.detected_version.as_str())
                .unwrap_or("Aion Classic 5.0"),
            format!("Java {}", emu.maven.java_release),
            vec!["eg-diff-engine".into(), "eg-protocol-engine".into()],
        );
        sess.status = "COMPLETED".into();
        sess.files_analyzed = emu.metrics.core_java_files + emu.metrics.handler_java_files;
        sess.divergences_found = report.total_items;
        sess.missing_files = emu.static_data.missing_imports.len();
        sess.corrections_available = report.fixable_count;
        sess.finished_at = Some(Utc::now());
        let _ = self.db.save_analysis_session(&sess);
        let _ = self.db.record_operation(
            "DIFF",
            "Compatibility Diff",
            "OK",
            &format!(
                "{} divergências (CRIT={}, HIGH={}, MED={}, FIXABLE={})",
                report.total_items,
                report.critical_count,
                report.high_count,
                report.medium_count,
                report.fixable_count
            ),
        );

        if let Ok(mut st) = self.state.write() {
            st.diff_report = Some(report.clone());
        }
        Ok(report)
    }

    pub fn set_diff_decision(
        &self,
        diff_id: &str,
        decision: DiffDecision,
        note: &str,
    ) -> EgResult<()> {
        if let Ok(mut st) = self.state.write() {
            if let Some(ref mut rep) = st.diff_report {
                if let Some(it) = rep.items.iter_mut().find(|i| i.id == diff_id) {
                    it.decision = decision.clone();
                    it.operator_note = note.to_string();
                }
            }
        }
        self.db.set_diff_decision(diff_id, decision, note)?;
        Ok(())
    }

    pub fn build_correction_for_diff(&self, item: &DiffItem) -> EgResult<CorrectionProposal> {
        let cfg = self.current_config();
        let emu_root = PathBuf::from(&cfg.paths.emulator_path);
        let ce = CorrectionEngine::new(
            self.paths.backups_dir.clone(),
            self.db.clone(),
            self.logger.clone(),
        );

        let hint = item.fix_hint.as_ref().ok_or_else(|| {
            EgError::Correction(
                "Esta divergência requer revisão manual ou especificação adicional antes de gerar patch automático."
                    .into(),
            )
        })?;

        let target_abs = emu_root.join(hint.target_relative_path.replace('/', "\\"));
        let proposed = if let (Some(anchor), Some(repl)) =
            (&hint.search_anchor, &hint.replacement_snippet)
        {
            let original =
                std::fs::read_to_string(&target_abs).map_err(|e| EgError::io(&target_abs, e))?;
            let has_bom = original.starts_with('\u{FEFF}');
            let body = original.strip_prefix('\u{FEFF}').unwrap_or(&original);
            let eol = if body.contains("\r\n") { "\r\n" } else { "\n" };
            let mut replaced = false;
            let lines: Vec<String> = body
                .lines()
                .map(|ln| {
                    if !replaced && ln.contains(anchor.as_str()) {
                        replaced = true;
                        if hint.fix_kind == "SPAWN_Z_FIX" {
                            repl.clone()
                        } else {
                            let indent: String =
                                ln.chars().take_while(|c| c.is_whitespace()).collect();
                            let comment = ln.find("//").map(|i| &ln[i..]).unwrap_or("");
                            if comment.is_empty() {
                                format!("{indent}{repl}")
                            } else {
                                format!("{indent}{repl} {comment}")
                            }
                        }
                    } else {
                        ln.to_string()
                    }
                })
                .collect();
            if !replaced {
                return Err(EgError::Correction(format!(
                    "Âncora '{anchor}' não localizada em '{}'",
                    hint.target_relative_path
                )));
            }
            let mut out = String::new();
            if has_bom {
                out.push('\u{FEFF}');
            }
            out.push_str(&lines.join(eol));
            if body.ends_with('\n') {
                out.push_str(eol);
            }
            out
        } else if let Some(ref snippet) = hint.replacement_snippet {
            snippet.clone()
        } else {
            return Err(EgError::Correction(
                "Use o Protocol Engine para informar os campos comprovados antes de gerar este pacote."
                    .into(),
            ));
        };

        let proposal = ce.build_proposal(
            &emu_root,
            &hint.target_relative_path,
            format!(
                "Correção: {} ({})",
                item.incompatibility_type, item.exact_location
            ),
            proposed,
            vec![],
            vec![
                format!("Altera '{}'", hint.target_relative_path),
                "Exige validação de compilação Java 25 e teste de login/protocolo".into(),
            ],
            item.recommended_fix.clone(),
        )?;

        if let Ok(mut st) = self.state.write() {
            st.active_proposal = Some(proposal.clone());
        }
        Ok(proposal)
    }

    pub fn build_packet_proposal(
        &self,
        spec: &PacketSpecInput,
        is_cm: bool,
    ) -> EgResult<PacketGenerationOutcome> {
        let outcome = if is_cm {
            generate_cm_packet(spec)
        } else {
            generate_sm_packet(spec)
        };
        if let PacketGenerationOutcome::Generated(ref bundle) = outcome {
            let cfg = self.current_config();
            let ce = CorrectionEngine::new(
                self.paths.backups_dir.clone(),
                self.db.clone(),
                self.logger.clone(),
            );
            if let Ok(prop) = ce.build_proposal(
                Path::new(&cfg.paths.emulator_path),
                &bundle.relative_java_path,
                format!("Gerar pacote {} (0x{:04X})", bundle.class_name, spec.opcode),
                bundle.java_source.clone(),
                vec!["AionClientPacket / AionServerPacket".into()],
                vec![format!(
                    "Registrar também em {}: {}",
                    bundle.registration_target_file,
                    bundle.registration_line.trim()
                )],
                format!(
                    "Nova classe funcional {} pronta para compilação Java 25",
                    bundle.class_name
                ),
            ) {
                if let Ok(mut st) = self.state.write() {
                    st.active_proposal = Some(prop);
                }
            }
        }
        Ok(outcome)
    }

    pub fn apply_correction(
        &self,
        proposal: &CorrectionProposal,
        simulation_mode: bool,
        run_compile_check: bool,
    ) -> EgResult<CorrectionExecutionResult> {
        let cfg = self.current_config();
        if cfg.read_only_mode && !simulation_mode {
            return Err(EgError::Correction(
                "Modo Somente Leitura está ativo nas Configurações. Desative-o ou execute em Modo Simulação (Dry-Run)."
                    .into(),
            ));
        }
        let ce = CorrectionEngine::new(
            self.paths.backups_dir.clone(),
            self.db.clone(),
            self.logger.clone(),
        );
        let res = ce.execute_correction(
            Path::new(&cfg.paths.emulator_path),
            proposal,
            simulation_mode,
            run_compile_check,
        )?;
        if res.applied {
            let _ = self.db.invalidate_pipeline_checkpoints(&[
                "emulator_ast_v2",
                "protocol_flow_v2",
                "static_data_spawn_v2",
            ]);
        }
        if let Ok(mut st) = self.state.write() {
            st.last_correction = Some(res.clone());
        }
        self.refresh_cache_async();
        Ok(res)
    }

    pub fn apply_batch_correction(
        &self,
        batch_title: &str,
        proposals: &[CorrectionProposal],
        simulation_mode: bool,
        run_compile_check: bool,
    ) -> EgResult<CorrectionExecutionResult> {
        let cfg = self.current_config();
        if cfg.read_only_mode && !simulation_mode {
            return Err(EgError::Correction(
                "Modo Somente Leitura está ativo nas Configurações. Desative-o ou execute em Modo Simulação (Dry-Run)."
                    .into(),
            ));
        }
        let ce = CorrectionEngine::new(
            self.paths.backups_dir.clone(),
            self.db.clone(),
            self.logger.clone(),
        );
        let res = ce.execute_batch_correction(
            Path::new(&cfg.paths.emulator_path),
            batch_title,
            proposals,
            simulation_mode,
            run_compile_check,
        )?;
        if res.applied {
            let _ = self.db.invalidate_pipeline_checkpoints(&[
                "emulator_ast_v2",
                "protocol_flow_v2",
                "static_data_spawn_v2",
            ]);
        }
        if let Ok(mut st) = self.state.write() {
            st.last_correction = Some(res.clone());
        }
        self.refresh_cache_async();
        Ok(res)
    }

    pub fn rollback_correction(&self, tx_id: &str) -> EgResult<String> {
        self.rollback_correction_with_options(tx_id, false)
    }

    pub fn rollback_correction_with_options(
        &self,
        tx_id: &str,
        force_overwrite: bool,
    ) -> EgResult<String> {
        let ce = CorrectionEngine::new(
            self.paths.backups_dir.clone(),
            self.db.clone(),
            self.logger.clone(),
        );
        let msg = ce.rollback_with_options(tx_id, force_overwrite)?;
        let _ = self.db.invalidate_pipeline_checkpoints(&[
            "emulator_ast_v2",
            "protocol_flow_v2",
            "static_data_spawn_v2",
        ]);
        self.refresh_cache_async();
        Ok(msg)
    }

    pub fn generate_emulator(
        &self,
        req: &GeneratorRequest,
        task: Option<&TaskHandle>,
    ) -> EgResult<GenerationReport> {
        let cfg = self.current_config();
        let (client_opt, proto_opt, staged_ai) = {
            let st = self.state.read().map_err(|e| EgError::Config(e.to_string()))?;
            (
                st.client_report.clone(),
                st.protocol_report.clone(),
                st.staged_ai_proposals.clone(),
            )
        };
        let mut effective_req = req.clone();
        if effective_req.classic_50_base_root.is_none() {
            effective_req.classic_50_base_root =
                GeneratorRequest::discover_classic_50_base_root(Path::new(&cfg.paths.emulator_path));
        }
        let report = EmulatorGenerator::generate_with_ai(
            &effective_req,
            client_opt.as_ref(),
            proto_opt.as_ref(),
            &staged_ai,
            task,
        )?;
        let mut sess = AnalysisSession::new(
            "EMULATOR_GENERATION",
            &cfg.active_client_profile_id,
            &cfg.active_emulator_profile_id,
            &req.version_profile.display_name,
            &req.language,
            vec!["eg-emulator-generator".into()],
        );
        sess.status = "COMPLETED".into();
        sess.components_generated = report.total_files_created;
        sess.finished_at = Some(Utc::now());
        let _ = self.db.save_analysis_session(&sess);
        let _ = self.db.record_operation(
            "GENERATOR",
            &format!("Gerar {}", req.project_name),
            "OK",
            &format!(
                "{} arquivos em {} (módulos: {})",
                report.total_files_created,
                report.project_root,
                report.modules_created.join(", ")
            ),
        );
        if let Ok(mut st) = self.state.write() {
            st.last_generation = Some(report.clone());
        }
        Ok(report)
    }

    pub fn run_ai_request(
        &self,
        req: &AiRequest,
        task: Option<&TaskHandle>,
    ) -> EgResult<AiResponse> {
        let cfg = self.current_config();
        let client = GeminiClient::new(cfg.gemini, self.db.clone(), self.logger.clone());
        let cancel = task.map(|t| &t.cancellation);
        let resp = self.runtime.block_on(client.execute(req, cancel))?;
        if let Ok(mut st) = self.state.write() {
            st.last_ai_response = Some(resp.clone());
        }
        Ok(resp)
    }

    pub fn test_gemini_connection(&self, task: Option<&TaskHandle>) -> EgResult<String> {
        let cfg = self.current_config();
        let client = GeminiClient::new(cfg.gemini, self.db.clone(), self.logger.clone());
        let cancel = task.map(|t| &t.cancellation);
        let res = self.runtime.block_on(client.test_connection(cancel));
        match &res {
            Ok(msg) => {
                if let Ok(mut st) = self.state.write() {
                    st.last_ai_test_status = Some((true, msg.clone()));
                }
            }
            Err(e) => {
                if let Ok(mut st) = self.state.write() {
                    st.last_ai_test_status = Some((false, format!("{e}")));
                }
            }
        }
        res
    }

    pub fn run_maven_build(
        &self,
        project_dir: &Path,
        goals: &[&str],
        task: Option<&TaskHandle>,
    ) -> EgResult<BuildResult> {
        let cancel = task.map(|t| &t.cancellation);
        let res = run_maven_goal_cancellable(project_dir, goals, cancel)?;
        let _ = self.db.record_operation(
            "BUILD",
            &format!("mvn {}", goals.join(" ")),
            if res.success { "OK" } else { "ERROR" },
            &format!(
                "exit={}, {}ms, jdk={}",
                res.exit_code, res.duration_ms, res.jdk_used
            ),
        );
        if let Ok(mut st) = self.state.write() {
            st.last_build_result = Some(res.clone());
        }
        Ok(res)
    }

    pub fn recent_corrections(&self, limit: usize) -> Vec<CorrectionHistoryRecord> {
        self.db.list_corrections(limit).unwrap_or_default()
    }

    pub fn recent_operations(&self, limit: usize) -> Vec<OperationHistoryEntry> {
        self.db.list_operations(limit).unwrap_or_default()
    }
}
