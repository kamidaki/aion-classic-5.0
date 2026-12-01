use chrono::Utc;
use eg_ai_engine::{AiHealthStatus, AiRequest, AiResponse, GeminiClient};
use eg_client_parser::{ClientAnalysisReport, ClientAnalyzer};
use eg_core::{
    AnalysisSession, AppConfig, AppLogger, AppPaths, ClientProfile, DiffDecision, EgError,
    EgResult, GameVersionProfile, TaskHandle, TaskManager, TaskStatus,
};
use eg_correction_engine::{CorrectionEngine, CorrectionExecutionResult, CorrectionProposal};
use eg_database::{CorrectionHistoryRecord, Database, OperationHistoryEntry};
use eg_diff_engine::{DiffEngine, DiffItem, DiffReport};
use eg_emulator_analyzer::{EmulatorAnalysisReport, EmulatorAnalyzer};
use eg_emulator_generator::{EmulatorGenerator, GenerationReport, GeneratorRequest};
use eg_integrations::{BuildResult, JavaToolchainStatus, detect_toolchain, run_maven_goal};
use eg_protocol_engine::{
    PacketGenerationOutcome, PacketSpecInput, ProtocolAuditReport, ProtocolEngine,
    generate_cm_packet, generate_sm_packet,
};
use eg_reverse_engineering::{
    GhidraHealthStatus, GhidraRunOptions, ReverseEngineeringEngine, ReverseEngineeringReport,
};
use eg_static_data_engine::{StaticDataAuditReport, StaticDataEngine};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct EngineSnapshot {
    pub client_report: Option<ClientAnalysisReport>,
    pub emulator_report: Option<EmulatorAnalysisReport>,
    pub re_reports: Vec<ReverseEngineeringReport>,
    pub protocol_report: Option<ProtocolAuditReport>,
    pub static_data_report: Option<StaticDataAuditReport>,
    pub diff_report: Option<DiffReport>,
    pub active_proposal: Option<CorrectionProposal>,
    pub last_correction: Option<CorrectionExecutionResult>,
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
    pub config: Arc<Mutex<AppConfig>>,
    pub state: Arc<Mutex<EngineSnapshot>>,
    runtime: Arc<tokio::runtime::Runtime>,
}

impl PlatformEngine {
    pub fn bootstrap() -> EgResult<Self> {
        let paths = AppPaths::discover()?;
        let logger = AppLogger::new(Some(paths.logs_dir.join("aion_emulator_generator.jsonl")), 2500);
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

        logger.info(
            "ENGINE",
            format!(
                "PlatformEngine inicializada em {} (standalone={}, workers={})",
                paths.app_base_dir.display(),
                paths.standalone_mode,
                config.max_worker_threads
            ),
        );

        Ok(Self {
            paths,
            db,
            logger,
            tasks: TaskManager::new(),
            config: Arc::new(Mutex::new(config)),
            state: Arc::new(Mutex::new(EngineSnapshot::default())),
            runtime: Arc::new(runtime),
        })
    }

    pub fn current_config(&self) -> AppConfig {
        self.config
            .lock()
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
        if let Ok(mut g) = self.config.lock() {
            *g = cfg;
        }
        let _ = self.db.record_operation(
            "CONFIG",
            "Salvar Configuração",
            "OK",
            "Configuração atualizada e persistida no SQLite",
        );
        self.logger.info("CONFIG", "Configuração salva no SQLite.");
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
                    if let Ok(mut st) = eng.state.lock() {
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
                    if let Ok(mut st) = eng.state.lock() {
                        st.last_error = Some(msg.clone());
                    }
                    handle.finish(TaskStatus::Failed, msg);
                }
            }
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

        let out_file = self.paths.analysis_output_dir.join("latest_client_analysis.json");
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

        if let Ok(mut st) = self.state.lock() {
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

        let out_file = self.paths.analysis_output_dir.join("latest_emulator_analysis.json");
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
        sess.files_analyzed =
            report.metrics.core_java_files + report.metrics.handler_java_files + report.static_data.total_xml_files;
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

        if let Ok(mut st) = self.state.lock() {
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
        if let Ok(mut st) = self.state.lock() {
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
        if let Ok(mut st) = self.state.lock() {
            st.static_data_report = Some(report.clone());
        }
        Ok(report)
    }

    pub fn run_protocol_audit(&self, task: Option<&TaskHandle>) -> EgResult<ProtocolAuditReport> {
        let emu = {
            let existing = self.state.lock().ok().and_then(|s| s.emulator_report.clone());
            match existing {
                Some(r) => r,
                None => self.run_emulator_analysis(task)?,
            }
        };
        let re_reports = self
            .state
            .lock()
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
        if let Ok(mut st) = self.state.lock() {
            st.protocol_report = Some(report.clone());
        }
        Ok(report)
    }

    pub fn run_diff_comparison(&self, task: Option<&TaskHandle>) -> EgResult<DiffReport> {
        let (client_opt, emu_opt, proto_opt, sd_opt) = {
            let st = self.state.lock().map_err(|e| EgError::Config(e.to_string()))?;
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
        let report = DiffEngine::compare(
            client_opt.as_ref(),
            Some(&emu),
            Some(&proto),
            sd_opt.as_ref(),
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

        if let Ok(mut st) = self.state.lock() {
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
        self.db.set_diff_decision(diff_id, decision.clone(), note)?;
        if let Ok(mut st) = self.state.lock() {
            if let Some(ref mut rep) = st.diff_report {
                if let Some(it) = rep.items.iter_mut().find(|i| i.id == diff_id) {
                    it.decision = decision;
                    it.operator_note = note.to_string();
                }
            }
        }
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
            // Replace the matching full statement line containing `anchor`
            let mut replaced = false;
            let lines: Vec<String> = original
                .lines()
                .map(|ln| {
                    if !replaced && ln.contains(anchor.as_str()) {
                        replaced = true;
                        let indent: String =
                            ln.chars().take_while(|c| c.is_whitespace()).collect();
                        let comment = ln.find("//").map(|i| &ln[i..]).unwrap_or("");
                        if comment.is_empty() {
                            format!("{indent}{repl}")
                        } else {
                            format!("{indent}{repl} {comment}")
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
            let mut out = lines.join("\n");
            if original.ends_with('\n') {
                out.push('\n');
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
            format!("Correção: {} ({})", item.incompatibility_type, item.exact_location),
            proposed,
            vec![],
            vec![
                format!("Altera '{}'", hint.target_relative_path),
                "Exige validação de compilação Java 25 e teste de login/protocolo".into(),
            ],
            item.recommended_fix.clone(),
        )?;

        if let Ok(mut st) = self.state.lock() {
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
                format!("Nova classe funcional {} pronta para compilação Java 25", bundle.class_name),
            ) {
                if let Ok(mut st) = self.state.lock() {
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
        if let Ok(mut st) = self.state.lock() {
            st.last_correction = Some(res.clone());
        }
        Ok(res)
    }

    pub fn rollback_correction(&self, tx_id: &str) -> EgResult<String> {
        let ce = CorrectionEngine::new(
            self.paths.backups_dir.clone(),
            self.db.clone(),
            self.logger.clone(),
        );
        ce.rollback(tx_id)
    }

    pub fn generate_emulator(
        &self,
        req: &GeneratorRequest,
        task: Option<&TaskHandle>,
    ) -> EgResult<GenerationReport> {
        let (client_opt, proto_opt) = {
            let st = self.state.lock().map_err(|e| EgError::Config(e.to_string()))?;
            (st.client_report.clone(), st.protocol_report.clone())
        };
        let report =
            EmulatorGenerator::generate(req, client_opt.as_ref(), proto_opt.as_ref(), task)?;
        let cfg = self.current_config();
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
        if let Ok(mut st) = self.state.lock() {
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
        if let Ok(mut st) = self.state.lock() {
            st.last_ai_response = Some(resp.clone());
        }
        Ok(resp)
    }

    pub fn run_maven_build(&self, project_dir: &Path, goals: &[&str]) -> EgResult<BuildResult> {
        let res = run_maven_goal(project_dir, goals)?;
        let _ = self.db.record_operation(
            "BUILD",
            &format!("mvn {}", goals.join(" ")),
            if res.success { "OK" } else { "ERROR" },
            &format!("exit={}, {}ms, jdk={}", res.exit_code, res.duration_ms, res.jdk_used),
        );
        if let Ok(mut st) = self.state.lock() {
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
