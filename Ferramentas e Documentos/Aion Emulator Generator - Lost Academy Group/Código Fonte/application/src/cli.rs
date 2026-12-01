use clap::Subcommand;
use eg_core::{ClientProfile, CompatibilityProfile, EmulatorProfile, GameVersionProfile};
use eg_emulator_generator::GeneratorRequest;
use eg_engine::PlatformEngine;
use eg_reverse_engineering::GhidraRunOptions;
use std::path::{Path, PathBuf};

#[derive(Subcommand, Debug)]
pub enum CliCommand {
    /// Verifica saúde da instalação, C ABI, SQLite, Ghidra, JDK 25, Maven e Gemini AI
    Doctor,
    /// Exibe perfis e sessões persistidas
    Status,
    /// Executa análise recursiva do cliente configurado
    AnalyzeClient {
        #[arg(long)]
        extract_entities: bool,
    },
    /// Executa auditoria AST Java 25 do emulador configurado
    AnalyzeEmulator,
    /// Executa engenharia reversa (PE + opcional Ghidra Headless) sobre um binário
    ReBinary {
        #[arg(long)]
        binary: PathBuf,
        #[arg(long)]
        headless: bool,
        #[arg(long)]
        force: bool,
    },
    /// Executa auditoria de protocolo CM/SM + Crypt.java
    AuditProtocol,
    /// Executa mapeamento semântico DATA/ <-> static_data/
    AuditStaticData,
    /// Executa pipeline progressivo completo (8 etapas com cache SHA-256 + Agente Gemini)
    Pipeline {
        #[arg(long)]
        force: bool,
    },
    /// Executa comparação completa em 10 níveis (Cliente vs Emulador)
    Diff,
    /// Executa o Agente Autônomo Gemini sobre os gatilhos reais identificados
    AiAutonomous {
        #[arg(long, default_value_t = 2)]
        max_calls: usize,
    },
    /// Gera novo projeto de emulador Java 25 compilável (Template Oficial Classic 5.0)
    GenerateEmulator {
        #[arg(long, default_value = "aion-emulator-generated")]
        name: String,
        #[arg(long)]
        output_dir: PathBuf,
        #[arg(long)]
        compile: bool,
        #[arg(long)]
        standalone_only: bool,
    },
}

pub fn run_cli(cmd: CliCommand) -> anyhow::Result<()> {
    let engine = PlatformEngine::bootstrap()?;
    let cfg = engine.current_config();

    match cmd {
        CliCommand::Doctor => {
            let crc_ok = eg_native::crc32_ieee(b"123456789") == 0xCBF43926;
            let ghidra = engine.ghidra_health();
            let ai = engine.ai_health();
            let tc = engine.toolchain_status();
            println!("=== Aion Emulator Generator - Lost Academy Group (Doctor) ===");
            println!("Base Dir        : {}", engine.paths.app_base_dir.display());
            println!("Standalone Mode : {}", engine.paths.standalone_mode);
            println!("Database SQLite : {}", engine.paths.database_path.display());
            println!("C ABI Native    : {}", if crc_ok { "OK" } else { "FAIL" });
            println!(
                "Client Path     : {} [{}]",
                cfg.paths.client_path,
                if Path::new(&cfg.paths.client_path).is_dir() { "OK" } else { "MISSING" }
            );
            println!(
                "Emulator Path   : {} [{}]",
                cfg.paths.emulator_path,
                if Path::new(&cfg.paths.emulator_path).is_dir() { "OK" } else { "MISSING" }
            );
            println!(
                "Ghidra          : installed={} standalone={} version={}",
                ghidra.installed, ghidra.managed_standalone, ghidra.version
            );
            println!(
                "Java 25 + Maven : ready={} jdk={:?} mvn={:?}",
                tc.ready_for_java25_maven, tc.jdk25_home, tc.maven_path
            );
            println!(
                "Env File        : {} ({} vars)",
                engine
                    .paths
                    .env_file_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "(nenhum .env encontrado)".into()),
                engine.paths.env_vars_loaded
            );
            println!(
                "Gemini AI       : configured={} model={} key={}",
                ai.configured, ai.model, ai.masked_key
            );
        }
        CliCommand::Status => {
            let c: Vec<ClientProfile> = engine.db.list_profiles("client")?;
            let e: Vec<EmulatorProfile> = engine.db.list_profiles("emulator")?;
            let v: Vec<GameVersionProfile> = engine.db.list_profiles("version")?;
            let cp: Vec<CompatibilityProfile> = engine.db.list_profiles("compatibility")?;
            let sess = engine.db.list_analysis_sessions(10)?;
            println!(
                "Profiles: client={} emulator={} version={} compat={} | Sessions={}",
                c.len(),
                e.len(),
                v.len(),
                cp.len(),
                sess.len()
            );
        }
        CliCommand::AnalyzeClient { extract_entities } => {
            let rep = engine.run_client_analysis(extract_entities, None)?;
            println!(
                "Client Analysis OK | version='{}' | files={} | paks={} (internal={}) | binaries={} | items={} npcs={} skills={} quests={} strings={}",
                rep.detected_version,
                rep.total_files_scanned,
                rep.domain_counts.pak_archives,
                rep.domain_counts.pak_internal_files,
                rep.binaries.len(),
                rep.domain_counts.items,
                rep.domain_counts.npcs,
                rep.domain_counts.skills,
                rep.domain_counts.quests,
                rep.domain_counts.strings
            );
        }
        CliCommand::AnalyzeEmulator => {
            let rep = engine.run_emulator_analysis(None)?;
            println!(
                "Emulator Analysis OK | Java {} ({}) | core={} handlers={} classes={} methods={} | CM={} SM={} | static_xml={} | issues={}",
                rep.maven.java_release,
                rep.maven.version,
                rep.metrics.core_java_files,
                rep.metrics.handler_java_files,
                rep.metrics.total_classes,
                rep.metrics.total_methods,
                rep.metrics.registered_cm_opcodes,
                rep.metrics.registered_sm_opcodes,
                rep.static_data.total_xml_files,
                rep.issues.len()
            );
        }
        CliCommand::ReBinary {
            binary,
            headless,
            force,
        } => {
            let opts = GhidraRunOptions {
                run_ghidra_headless: headless,
                force_reanalyze: force,
                analysis_timeout_seconds: 300,
                max_java_memory_mb: 4096,
                skip_headless_if_packed: true,
            };
            let rep = engine.run_reverse_engineering(&binary, &opts, None)?;
            println!(
                "RE OK | {} | arch={} | sha256={} | cache_hit={} | ghidra_exec={} | packed={} | funcs={} syms={} strings={} call_edges={} decompiled={} flows={} opcodes={}",
                rep.binary_name,
                rep.pe.architecture,
                &rep.binary_sha256[..16],
                rep.cache_hit,
                rep.ghidra_executed,
                rep.pe.packed_or_protected,
                rep.total_functions,
                rep.total_symbols,
                rep.total_strings,
                rep.call_edges.len(),
                rep.decompiled_functions.len(),
                rep.packet_flows.len(),
                rep.opcode_candidates.len()
            );
        }
        CliCommand::AuditProtocol => {
            let rep = engine.run_protocol_audit(None)?;
            println!(
                "Protocol Audit OK | crypt_ok={} | compared={} matched={} mismatch={} missing={} commented={}",
                rep.crypt_matches_profile,
                rep.total_compared,
                rep.matched_count,
                rep.mismatch_count,
                rep.missing_in_emulator_count,
                rep.unimplemented_commented_count
            );
        }
        CliCommand::AuditStaticData => {
            let rep = engine.run_static_data_audit(None)?;
            println!(
                "Static Data Audit OK | mapped={}/{} | missing_in_server={} | server_only_custom={}",
                rep.domains_mapped,
                rep.total_domains,
                rep.total_missing_in_server,
                rep.total_server_only_custom
            );
            for d in &rep.domains {
                println!(
                    "  - {:12} | client={:6} | server={:6} | match={:6} | cov={:5.1}% | missing={}",
                    d.domain,
                    d.client_record_count,
                    d.server_record_count,
                    d.matched_ids,
                    d.coverage_percent,
                    d.missing_in_server_count
                );
            }
        }
        CliCommand::Pipeline { force } => {
            let snap = engine.run_progressive_pipeline_sync(force);
            println!("=== Progressive Pipeline v2 ===\n{}", snap.overall_summary);
            for st in &snap.stages {
                println!(
                    "  [{:10}] {:42} | {}/{} | {}ms | {}",
                    st.status.as_str(),
                    st.stage.label_pt(),
                    st.processed,
                    st.total,
                    st.duration_ms,
                    st.summary
                );
                if let Some(ref deg) = st.degradation_reason {
                    println!("      -> Degraded: {deg}");
                }
            }
        }
        CliCommand::AiAutonomous { max_calls } => {
            let _ = engine.run_progressive_pipeline_sync(false);
            let rep = engine.run_autonomous_ai_now(max_calls, None)?;
            println!(
                "Autonomous Gemini OK | triggers={} live={} cache={} failed={} skipped={} cost=${:.5}",
                rep.triggers_evaluated,
                rep.proposals_generated_live,
                rep.proposals_reused_from_cache,
                rep.proposals_failed_validation,
                rep.skipped_due_to_budget_or_offline,
                rep.total_cost_usd
            );
            for p in &rep.proposals {
                println!(
                    "  - [{}] {} -> {} (staged: {})",
                    p.status.as_str(),
                    p.title,
                    p.target_relative_path,
                    p.staging_file_path
                );
            }
        }
        CliCommand::Diff => {
            let rep = engine.run_diff_comparison(None)?;
            println!(
                "Diff OK | total={} | CONFIRMED={} PROBABLE={} INCONCLUSIVE={} NOT_FOUND={} | CRIT={} HIGH={} MED={} LOW={} INFO={} | custom={} fixable={}",
                rep.total_items,
                rep.confirmed_count,
                rep.probable_count,
                rep.inconclusive_count,
                rep.not_found_count,
                rep.critical_count,
                rep.high_count,
                rep.medium_count,
                rep.low_count,
                rep.informational_count,
                rep.intentional_custom_candidates,
                rep.fixable_count
            );
        }
        CliCommand::GenerateEmulator {
            name,
            output_dir,
            compile,
            standalone_only,
        } => {
            let mut req = GeneratorRequest::default_java25(output_dir);
            req.project_name = name;
            req.version_profile = engine.active_version_profile();
            if standalone_only {
                req.classic_50_base_root = Some(PathBuf::from("__force_standalone__"));
            }
            let rep = engine.generate_emulator(&req, None)?;
            println!(
                "Generator OK | classic50_base={} | reused={:?} | files={} | modules={:?} | root={}",
                rep.used_classic_50_base_template,
                rep.reused_modules,
                rep.total_files_created,
                rep.modules_created,
                rep.project_root
            );
            if compile {
                let b = engine.run_maven_build(Path::new(&rep.project_root), &["compile", "test-compile"], None)?;
                println!(
                    "Maven Java 25 Build | success={} | exit={} | {} ms | jdk={}",
                    b.success, b.exit_code, b.duration_ms, b.jdk_used
                );
                if !b.success {
                    for e in &b.compiler_errors {
                        eprintln!("  ERR: {e}");
                    }
                    anyhow::bail!("Falha na compilação Maven do projeto gerado");
                }
            }
        }
    }
    Ok(())
}
