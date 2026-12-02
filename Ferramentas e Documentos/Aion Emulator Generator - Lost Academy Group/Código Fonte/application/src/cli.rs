use clap::Subcommand;
use eg_core::{ClientProfile, CompatibilityProfile, EmulatorProfile, GameVersionProfile};
use eg_emulator_generator::{GeneratorRequest, IndependentRuntimeRequest};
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
    /// Indexa evidências RE das DLLs do cliente (ScriptDLL64.dll RTTI + Ghidra Headless) no SQLite
    IndexRe {
        #[arg(long)]
        ghidra: bool,
    },
    /// Executa auditoria granular v3 de todos os 30 domínios + Quests + Instances + Grafo de Dependências
    AuditDomains {
        #[arg(long)]
        client_path: Option<PathBuf>,
        #[arg(long)]
        emulator_path: Option<PathBuf>,
        #[arg(long)]
        output_json: Option<PathBuf>,
    },
    /// Compara dados estáticos PAK/BXML entre o cliente oficial e o cliente modificado
    CompareClients {
        #[arg(long)]
        official: PathBuf,
        #[arg(long)]
        modified: PathBuf,
        #[arg(long)]
        output_json: Option<PathBuf>,
    },
    /// Executa auditoria profunda completa (NPCs, IA, Spawns/Duplicados/Z, Walkers, Lojas, Diálogos, Quests, Instâncias)
    AuditDeep {
        #[arg(long)]
        client_path: Option<PathBuf>,
        #[arg(long)]
        emulator_path: Option<PathBuf>,
        #[arg(long)]
        output_json: Option<PathBuf>,
    },
    /// Constrói runtime independente completo em Produto Compilado/runtime/generated + INICIAR EMULADOR.bat
    BuildRuntime {
        #[arg(long)]
        skip_maven: bool,
        #[arg(long, value_delimiter = ',')]
        reconstruct_quests: Vec<u32>,
        #[arg(long, value_delimiter = ',')]
        reconstruct_instances: Vec<u32>,
    },
    /// Executa boot real do emulador gerado em runtime/generated e valida 0 ERROR / 0 WARN
    ValidateBoot {
        #[arg(long, default_value_t = 180)]
        timeout: u64,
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
        CliCommand::IndexRe { ghidra } => {
            let rep = engine.run_re_evidence_indexing(ghidra, None)?;
            println!(
                "RE Evidence Index OK | bin_dir={} | dlls={} (unpacked={}, packed={}) | rtti_classes={} | quest_ids={} | instance_prefixes={} | rows_persisted={} | ghidra_ingested={}",
                rep.client_bin_dir,
                rep.dlls_inspected,
                rep.unpacked_dlls,
                rep.packed_dlls,
                rep.total_rtti_classes,
                rep.distinct_quest_ids_indexed,
                rep.distinct_instance_prefixes_indexed,
                rep.total_evidence_rows_persisted,
                rep.ghidra_reports_ingested
            );
            for d in &rep.dll_inventory {
                println!(
                    "  - {:20} | size={:10} | entropy={:.2} | packed={:<5} | rtti={:6} | quests={:5} | inst={:4} | {}",
                    d.dll_name,
                    d.file_size,
                    d.entropy,
                    d.packed,
                    d.rtti_class_count,
                    d.quest_class_count,
                    d.instance_class_count,
                    d.ghidra_status
                );
            }
            for lim in &rep.limitations {
                println!("  [LIMITAÇÃO HONESTA] {lim}");
            }
        }
        CliCommand::AuditDomains {
            client_path,
            emulator_path,
            output_json,
        } => {
            let rep = if client_path.is_some() || emulator_path.is_some() {
                let c_dir = client_path.unwrap_or_else(|| PathBuf::from(&cfg.paths.client_path));
                let e_dir = emulator_path.unwrap_or_else(|| PathBuf::from(&cfg.paths.emulator_path));
                eg_static_data_engine::StaticDataEngine::classic_50_eu().audit_with_db(
                    &c_dir,
                    &e_dir,
                    "europe",
                    Some(&engine.db),
                    None,
                    None,
                )?
            } else {
                engine.run_static_data_audit(None)?
            };
            if let Some(ref out_p) = output_json {
                if let Some(parent) = out_p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(out_p, serde_json::to_string_pretty(&rep)?)?;
            }
            println!(
                "=== Auditoria Granular v3 ({}/{} domínios mapeados) ===",
                rep.domains_mapped, rep.total_domains
            );
            println!(
                "Totais: ausentes={} | divergentes={} ({} diffs) | excedentes_servidor={}",
                rep.total_missing_in_server,
                rep.total_divergent_records,
                rep.total_property_diffs,
                rep.total_server_only_custom
            );
            for d in &rep.domains {
                println!(
                    "  - {:22} | client={:6} | server={:6} | match={:6} | cov={:5.1}% | miss={:5} | div={:5} ({:5} diffs) | dup={:3} | extra={:5}",
                    d.domain,
                    d.client_record_count,
                    d.server_record_count,
                    d.matched_ids,
                    d.coverage_percent,
                    d.missing_in_server_count,
                    d.divergent_records_count,
                    d.total_property_diffs,
                    d.duplicate_ids.len(),
                    d.server_only_custom_count
                );
            }
            if let Some(ref qa) = rep.quest_audit {
                println!(
                    "Quests: client={} server={} match={} missing={} surplus={} divergent={} | java={} xml={} no_handler={} incomplete={} dup_handler={} dll_evidence={}",
                    qa.total_client_quests,
                    qa.total_server_quests,
                    qa.matched_quests,
                    qa.missing_in_server_count,
                    qa.surplus_in_server_count,
                    qa.divergent_quests_count,
                    qa.quests_with_java_handler,
                    qa.quests_with_xml_handler,
                    qa.quests_missing_handler,
                    qa.quests_incomplete_handler,
                    qa.quests_duplicate_handler,
                    qa.quests_with_dll_evidence
                );
            }
            if let Some(ref ia) = rep.instance_audit {
                println!(
                    "Instances: total={} with_handler={} missing_handler={} incomplete={} dll_evidence={} divergent_cooltime={}",
                    ia.total_instances_found,
                    ia.instances_with_handler,
                    ia.instances_missing_handler,
                    ia.instances_incomplete_handler,
                    ia.instances_with_dll_evidence,
                    ia.instances_with_divergent_cooltime
                );
            }
            if let Some(ref dg) = rep.dependency_graph {
                println!(
                    "DependencyGraph: nodes={} edges={} broken_refs={} duplicate_ids={}",
                    dg.total_nodes,
                    dg.total_edges,
                    dg.broken_references.len(),
                    dg.duplicate_ids.len()
                );
            }
            if let Some(ref st) = rep.spawn_terrain {
                println!(
                    "Spawn Z-Height: maps={} spots_checked={} anomalies={}",
                    st.maps_loaded,
                    st.spots_checked,
                    st.anomalies.len()
                );
            }
        }
        CliCommand::CompareClients {
            official,
            modified,
            output_json,
        } => {
            let rep = eg_static_data_engine::compare_clients(&official, &modified)?;
            println!("=== Comparação de Clientes: Oficial vs Modificado ===");
            for d in &rep.datasets {
                println!(
                    "  - {:24} | off={:6} | mod={:6} | +add={:5} | -rem={:5} | ~chg={:5}",
                    d.dataset,
                    d.official_count,
                    d.modified_count,
                    d.added_in_modified_count,
                    d.removed_in_modified_count,
                    d.changed_records_count
                );
            }
            if let Some(ref out_p) = output_json {
                if let Some(parent) = out_p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(out_p, serde_json::to_string_pretty(&rep)?)?;
                println!("Relatório salvo em: {}", out_p.display());
            }
        }
        CliCommand::AuditDeep {
            client_path,
            emulator_path,
            output_json,
        } => {
            let c_dir = client_path.unwrap_or_else(|| PathBuf::from(&cfg.paths.client_path));
            let e_dir = emulator_path.unwrap_or_else(|| PathBuf::from(&cfg.paths.emulator_path));
            let rep = eg_static_data_engine::run_deep_audit(&c_dir, &e_dir, Some(&engine.db))?;
            println!("=== Auditoria Profunda Classic 5.0 ===");
            println!("Client  : {}", rep.client_root);
            println!("Emulator: {}", rep.emulator_root);
            println!(
                "NPCs/AI : cli={} srv={} miss={} extra={} | AIs={} (aggro={}) invalid_ai={} | missing_spawned_tpl={} missing_handler_tpl={} | reassigned={} (spawned={}) | title_diff={} speed_diff={} range_diff={} tribe_diff={} ai_diff={} zero_hp_lvl={}",
                rep.npcs.total_client_npcs,
                rep.npcs.total_server_npcs,
                rep.npcs.missing_in_server_count,
                rep.npcs.surplus_in_server_count,
                rep.npcs.registered_ai_names_count,
                rep.npcs.aggro_ai_names_count,
                rep.npcs.invalid_ai_count,
                rep.npcs.missing_template_for_spawned_count,
                rep.npcs.missing_template_for_handler_spawned.len(),
                rep.npcs.reassigned_name_id_count,
                rep.npcs.reassigned_name_id_spawned_count,
                rep.npcs.title_id_mismatch_count,
                rep.npcs.speed_mismatch_count,
                rep.npcs.range_or_hpgauge_mismatch_count,
                rep.npcs.tribe_mismatch_count,
                rep.npcs.ai_mismatch_vs_client_count,
                rep.npcs.suspicious_zero_hp_or_lvl_count
            );
            println!(
                "Spawns  : files={} spots={} walker_spots={} | dup_pairs(<2m)={} | invalid_npc={} | terrain_maps={} buried_z={} | cli_world_maps={} cli_spots={} cli_miss={} cli_mispos={}",
                rep.spawns.total_spawn_files,
                rep.spawns.total_spots,
                rep.spawns.total_walker_spots,
                rep.spawns.duplicate_pairs_count,
                rep.spawns.invalid_npc_id_spawns_count,
                rep.spawns.terrain_maps_loaded,
                rep.spawns.buried_spots_count,
                rep.spawns.client_world_maps_parsed,
                rep.spawns.client_world_spots_total,
                rep.spawns.client_spots_missing_in_server_count,
                rep.spawns.client_spots_mispositioned_count
            );
            println!(
                "Walkers : cli_routes={} srv_routes={} miss_routes={} | broken_spawn_wid={} broken_handler_wid={} | both_wid_and_rw={} | div_steps={} step_z_buried={} | stationary_near_start={}",
                rep.walkers.client_waypoint_routes_count,
                rep.walkers.server_walker_routes_count,
                rep.walkers.missing_client_routes_in_server,
                rep.walkers.broken_walker_ids_in_spawns_count,
                rep.walkers.broken_walker_ids_in_handlers_count,
                rep.walkers.spawns_with_walker_and_random_walk_count,
                rep.walkers.divergent_route_steps_count,
                rep.walkers.route_step_z_buried_count,
                rep.walkers.stationary_spawns_matching_route_start_count
            );
            println!(
                "Shops   : cli_gl_eu={} srv_gl_eu={} miss={} extra={} div={} | ti={}/{} pu={}/{} | trade_npcs cli={} srv={} miss={} extra={} div={} | bad_items={} bad_npcs={}",
                rep.shops.client_goodslists_europe,
                rep.shops.server_goodslists_europe,
                rep.shops.missing_goodslists_europe.len(),
                rep.shops.surplus_goodslists_europe.len(),
                rep.shops.divergent_goodslists_europe_count,
                rep.shops.client_trade_in_lists_europe,
                rep.shops.server_trade_in_lists_europe,
                rep.shops.client_purchase_lists,
                rep.shops.server_purchase_lists,
                rep.shops.client_trade_npcs_count,
                rep.shops.server_tradelist_templates_count,
                rep.shops.missing_npc_tradelists_count,
                rep.shops.surplus_npc_tradelists_count,
                rep.shops.divergent_npc_tradelists_count,
                rep.shops.invalid_shop_item_ids_count,
                rep.shops.invalid_shop_npc_ids_count
            );
            println!(
                "Dialogs : cli_talk_cursor={} cli_gov_funcs={} | func_mismatch={} obsolete_103={} missing_is_dialog={} dist_diff={} | broken_tele_npc={} broken_tele_loc={} broken_portal_npc={} broken_portal_loc={} | client_htmls={}",
                rep.dialogs.client_npcs_with_talk_or_trade_cursor,
                rep.dialogs.client_npcs_with_governed_funcs,
                rep.dialogs.server_npcs_with_func_dialog_mismatch,
                rep.dialogs.server_npcs_with_obsolete_code_103,
                rep.dialogs.server_npcs_missing_is_dialog,
                rep.dialogs.server_npcs_talk_distance_mismatch,
                rep.dialogs.broken_teleporter_npcs_count,
                rep.dialogs.broken_teleporter_locs_count,
                rep.dialogs.broken_portal_npcs_count,
                rep.dialogs.broken_portal_locs_count,
                rep.dialogs.client_dialog_html_entries_count
            );
            println!(
                "Quests  : cli={} srv={} match={} miss={} extra={} | cli_no_handler={} cli_incomplete={} cli_dup={} | prop_diffs={} miss_deps={} broken_prereq={} unspawned_start={}",
                rep.quests.total_client_quests,
                rep.quests.total_server_quests,
                rep.quests.matched_quests,
                rep.quests.missing_in_server_count,
                rep.quests.surplus_in_server_count,
                rep.quests.client_missing_handler_total,
                rep.quests.client_incomplete_handler_count,
                rep.quests.client_duplicate_handler_count,
                rep.quests.client_property_diffs_count,
                rep.quests.client_missing_deps_count,
                rep.quests.client_prereq_broken_count,
                rep.quests.client_unspawned_start_npc_quests_count
            );
            println!(
                "Insts   : cli_worlds={} cli_cooltimes={} cli_inits={} | srv_total={} complete_h={} incomplete_h={} cli_missing_h={} | miss_maps={} cooltime_div={} legacy_surplus={} no_spawns={} no_portals={}",
                rep.instances.client_world_instances_count,
                rep.instances.client_cooltimes_count,
                rep.instances.client_inits_count,
                rep.instances.server_instances_total,
                rep.instances.server_with_complete_handler,
                rep.instances.server_with_incomplete_handler,
                rep.instances.server_missing_handler,
                rep.instances.client_instances_missing_in_server_maps.len(),
                rep.instances.cooltime_divergences.len(),
                rep.instances.surplus_legacy_cooltime_ids.len(),
                rep.instances.instances_without_spawns.len(),
                rep.instances.instances_without_portals.len()
            );
            if let Some(ref out_p) = output_json {
                if let Some(parent) = out_p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(out_p, serde_json::to_string_pretty(&rep)?)?;
                println!("Relatório salvo em: {}", out_p.display());
            }
        }
        CliCommand::BuildRuntime {
            skip_maven,
            reconstruct_quests,
            reconstruct_instances,
        } => {
            if !reconstruct_quests.is_empty() || !reconstruct_instances.is_empty() {
                if engine.state.read().ok().and_then(|s| s.static_data_report.as_ref().and_then(|sd| sd.quest_audit.as_ref().map(|_| ()))).is_none() {
                    println!("Executando auditoria v3 prévia para reconstrução de quests/instances...");
                    let _ = engine.run_static_data_audit(None)?;
                }
            }
            let req = IndependentRuntimeRequest {
                client_root: PathBuf::from(&cfg.paths.client_path),
                reference_source_root: engine.reference_source_root(),
                reference_product_root: engine.reference_product_root(),
                generated_root: engine.generated_runtime_root(),
                run_maven_build: !skip_maven,
                reconstruct_quest_ids: reconstruct_quests,
                reconstruct_instance_ids: reconstruct_instances,
            };
            let manifest = engine.build_independent_emulator_runtime(req, None)?;
            println!(
                "=== Runtime Independente Gerado com Sucesso ==="
            );
            println!("Manifest ID : {}", manifest.manifest_id);
            println!("Destino     : {}", manifest.generated_root);
            println!("GameServer  : {}", manifest.gameserver_dir);
            println!("Launcher BAT: {}", manifest.bat_launcher_path);
            println!("Maven OK    : {} ({} ms) - {}", manifest.maven_build_ok, manifest.maven_duration_ms, manifest.maven_summary);
            println!("Quests Rec. : {:?}", manifest.quests_reconstructed);
            println!("Inst. Rec.  : {:?}", manifest.instances_reconstructed);
            for (jar, sha) in &manifest.jar_hashes {
                println!("  JAR {:36} SHA256={}", jar, sha);
            }
            for c in &manifest.components {
                println!("  [{}] {:32} ({} arquivos) - {}", c.status, c.component, c.file_count, c.detail);
            }
        }
        CliCommand::ValidateBoot { timeout } => {
            let rep = engine.validate_generated_runtime_boot(timeout, None)?;
            println!("=== Validação Real de Boot do Emulador Gerado ===");
            println!("GameServer Dir : {}", rep.generated_gameserver_dir);
            println!("Iniciou OK     : {} ({} ms)", rep.started_successfully, rep.duration_ms);
            println!("Startup ERRORs : {}", rep.startup_error_count);
            println!("Startup WARNs  : {}", rep.startup_warn_count);
            println!("Passou 0E / 0W : {}", rep.passed_zero_error_zero_warn);
            println!(
                "Métricas       : JVM='{}' | DB={} | XSD={} | Maps={} | Items={} | NPCs={} | Skills={} | Quests={} (handlers={}) | Instances={} | Spawns={} | Port7777={}",
                rep.generated_metrics.jvm_version,
                rep.generated_metrics.db_connected,
                rep.generated_metrics.xsd_validated,
                rep.generated_metrics.maps_loaded,
                rep.generated_metrics.items_loaded,
                rep.generated_metrics.npcs_loaded,
                rep.generated_metrics.skills_loaded,
                rep.generated_metrics.quests_data_loaded,
                rep.generated_metrics.quest_handlers_loaded,
                rep.generated_metrics.instance_handlers_loaded,
                rep.generated_metrics.npc_spawns_loaded,
                rep.generated_metrics.listening_port_7777
            );
            if !rep.comparison.is_empty() {
                println!("Comparação vs Referência Original:");
                for row in &rep.comparison {
                    println!(
                        "  - {:36} | Ref={:<12} | Gerado={:<12} | {}",
                        row.metric, row.reference_original, row.generated_emulator, row.status
                    );
                }
            }
            for e in &rep.startup_errors {
                eprintln!("  [STARTUP ERROR] {e}");
            }
            for w in &rep.startup_warns {
                eprintln!("  [STARTUP WARN]  {w}");
            }
            for ev in &rep.post_startup_external_events {
                println!("  [PÓS-BOOT EXTERNO] {ev}");
            }
            if !rep.passed_zero_error_zero_warn {
                anyhow::bail!(
                    "Validação de boot falhou: started={}, startup_errors={}, startup_warns={}",
                    rep.started_successfully,
                    rep.startup_error_count,
                    rep.startup_warn_count
                );
            }
        }
    }
    Ok(())
}
