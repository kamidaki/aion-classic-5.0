//! Integration, Security, Concurrency, and Java 25 Build Verification Suite
//! for Aion Emulator Generator — Lost Academy Group.

#[cfg(test)]
mod integration_tests {
    use eg_client_parser::{PakArchive, decode_bxml_to_xml_string, inspect_pe_bytes, is_bxml};
    use eg_core::{
        AppLogger, EgError, GameVersionProfile, TaskCancellation, ensure_within_root,
        redact_secrets, sha256_file,
    };
    use eg_correction_engine::CorrectionEngine;
    use eg_database::Database;
    use eg_emulator_generator::{EmulatorGenerator, GeneratorRequest};
    use eg_integrations::run_maven_goal;
    use eg_reverse_engineering::scan_pe_for_aion_protocol;
    use std::path::{Path, PathBuf};
    use tempfile::tempdir;

    #[test]
    fn e2e_generated_java25_emulator_compiles_with_maven_and_runs_selftest() {
        let dir = tempdir().unwrap();
        let mut req = GeneratorRequest::default_java25(dir.path().to_path_buf());
        req.project_name = "lost-academy-e2e-java25".into();

        let report = EmulatorGenerator::generate(&req, None, None, None).unwrap();
        assert!(report.total_files_created >= 20);
        let proj_root = Path::new(&report.project_root);
        assert!(proj_root.join("EVIDENCE_MANIFEST.json").is_file());

        // REAL Maven Java 25 compilation of the generated multi-module emulator!
        let build = run_maven_goal(proj_root, &["compile", "test-compile"]).unwrap();
        assert!(
            build.success,
            "Generated Java 25 project failed mvn compile!\nSTDOUT:\n{}\nSTDERR:\n{}",
            build.stdout, build.stderr
        );

        // Execute the generated ProtocolSelfTest with JDK 25!
        let jdk25 = eg_integrations::find_jdk25_home().expect("JDK 25 installed");
        let java_exe = jdk25.join("bin").join("java.exe");
        let cp = format!(
            "{};{};{}",
            proj_root.join("commons/target/classes").display(),
            proj_root.join("game-server/target/classes").display(),
            proj_root.join("game-server/target/test-classes").display()
        );
        let run = eg_core::hidden_command(&java_exe)
            .args(["-cp", &cp, "com.aionemu.gameserver.ProtocolSelfTest"])
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&run.stdout);
        assert!(
            run.status.success() && stdout.contains("ProtocolSelfTest OK"),
            "ProtocolSelfTest failed: stdout={stdout} stderr={}",
            String::from_utf8_lossy(&run.stderr)
        );
    }

    #[test]
    fn e2e_real_client_pak_bxml_and_gamedll_rea_parity() {
        let client_root = Path::new(r"D:\GameForge\aionclassic");
        if !client_root.is_dir() {
            return;
        }
        // 1. Verify real obfuscated Aion PAK + CRC32 + BXML decoding on data\npcs\npcs.pak
        let npcs_pak = client_root.join(r"data\npcs\npcs.pak");
        let pak = PakArchive::open(&npcs_pak).unwrap();
        assert!(!pak.entries.is_empty());
        let first_xml = pak
            .entries
            .iter()
            .find(|e| e.name.to_ascii_lowercase().ends_with(".xml"))
            .expect("XML entry inside npcs.pak");
        let raw = pak.read_entry(&npcs_pak, first_xml).unwrap();
        if is_bxml(&raw) {
            let xml = decode_bxml_to_xml_string(&raw).unwrap();
            assert!(xml.starts_with("<?xml"));
            assert!(xml.len() > 50);
        }

        // 2. Verify bin64\Game.dll matches REA Phase 0 observed SHA-256 and packer detection
        let game_dll = client_root.join(r"bin64\Game.dll");
        let digest = sha256_file(&game_dll).unwrap();
        assert_eq!(
            digest,
            "26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2"
        );
        let scan = scan_pe_for_aion_protocol(&game_dll).unwrap();
        assert!(scan.pe.is_pe64);
        assert_eq!(scan.pe.architecture, "x86_64");
        assert!(scan.pe.packed_or_protected);
        let raw_bytes = std::fs::read(&game_dll).unwrap();
        let pe = inspect_pe_bytes(&raw_bytes).unwrap();
        assert!(pe.sections.iter().any(|s| s.name == "vdzakmlo"));
    }

    #[test]
    fn e2e_security_path_traversal_and_secret_masking() {
        let dir = tempdir().unwrap();
        let emu = dir.path().join("emu");
        std::fs::create_dir_all(&emu).unwrap();
        let db = Database::open(&dir.path().join("sec.sqlite")).unwrap();
        let ce = CorrectionEngine::new(dir.path().join("bak"), db, AppLogger::new(None, 20));

        // Path traversal attempt MUST be blocked before reading or writing!
        let err = ce.build_proposal(
            &emu,
            r"..\..\Windows\win.ini",
            "Traversal attack",
            "pwned".into(),
            vec![],
            vec![],
            "blocked",
        );
        assert!(matches!(err, Err(EgError::SecurityViolation(_))));
        assert!(ensure_within_root(&emu, Path::new("../outside.txt")).is_err());

        // Secret redaction
        let leaked = "Authorization: Bearer super_secret_token_999999 GEMINI_API_KEY=AIzaSyTestKey12345678901234567890";
        let clean = redact_secrets(leaked);
        assert!(!clean.contains("AIzaSyTestKey"));
        assert!(!clean.contains("super_secret_token"));
    }

    #[test]
    fn e2e_cooperative_cancellation_is_thread_safe() {
        let cancel = TaskCancellation::new();
        let c2 = cancel.clone();
        let h = std::thread::spawn(move || {
            let mut iters = 0usize;
            while !c2.is_cancelled() && iters < 10_000_000 {
                iters += 1;
                std::hint::spin_loop();
            }
            c2.is_cancelled()
        });
        cancel.cancel();
        assert!(h.join().unwrap());
    }

    #[test]
    fn e2e_classic_50_base_template_reuses_real_modules_and_compiles_with_maven_jdk25() {
        let classic_base = Path::new(r"D:\AION CLASSIC 5.0 - EMULADOR\Código Fonte - Emulador");
        if !classic_base.join("commons").join("pom.xml").is_file() {
            return;
        }
        let dir = tempdir().unwrap();
        let mut req = GeneratorRequest::default_java25(dir.path().to_path_buf());
        req.project_name = "lost-academy-classic50-e2e".into();
        req.classic_50_base_root = Some(classic_base.to_path_buf());

        let report = EmulatorGenerator::generate(&req, None, None, None).unwrap();
        assert!(report.used_classic_50_base_template);
        assert!(report.reused_modules.contains(&"commons".to_string()));
        assert!(report.reused_modules.contains(&"login-server".to_string()));
        assert!(report.reused_modules.contains(&"chat-server".to_string()));

        let proj_root = Path::new(&report.project_root);
        let build = run_maven_goal(proj_root, &["compile", "-Dmaven.test.skip=true"]).unwrap();
        assert!(
            build.success,
            "Classic 5.0 Base Template failed mvn compile!\nSTDOUT:\n{}\nSTDERR:\n{}",
            build.stdout, build.stderr
        );

        // Verify non-zero compiled .class artifacts in game-server/target/classes AND commons!
        let gs_classes = proj_root
            .join("game-server")
            .join("target")
            .join("classes")
            .join("com")
            .join("aionemu")
            .join("gameserver")
            .join("GameServer.class");
        assert!(gs_classes.is_file(), "Expected compiled GameServer.class at {}", gs_classes.display());
        let commons_base_pkt = proj_root
            .join("commons")
            .join("target")
            .join("classes")
            .join("com")
            .join("aionemu")
            .join("commons")
            .join("network")
            .join("packet")
            .join("BaseServerPacket.class");
        assert!(commons_base_pkt.is_file(), "Expected compiled BaseServerPacket.class");
    }

    #[test]
    fn e2e_game_version_profile_crypt_parity() {
        let vp = GameVersionProfile::aion_classic_50_eu();
        for op in [0u16, 1, 14, 18, 24, 33, 48, 71, 247, 806] {
            assert_eq!(vp.decode_client_opcode(vp.encode_client_opcode(op)), op);
            assert_eq!(vp.decode_server_opcode(vp.encode_server_opcode(op)), op);
        }
    }

    // =========================================================================
    // SECTION 15 MANDATORY QUALITY & REGRESSION TEST SUITE (ALL 19 SCENARIOS)
    // =========================================================================

    #[test]
    fn sec15_01_and_02_valid_and_invalid_xml_validation() {
        let valid = r#"<?xml version="1.0" encoding="UTF-8"?><items><item_template id="100000001" level="50" quality="MYTHIC"/></items>"#;
        assert!(eg_client_parser::validate_xml_well_formed(valid).is_ok());

        let invalid_unclosed = r#"<?xml version="1.0" encoding="UTF-8"?><items><item_template id="100000001"><unclosed></items>"#;
        assert!(eg_client_parser::validate_xml_well_formed(invalid_unclosed).is_err());

        let invalid_garbage = r#"<items attr="broken"#;
        assert!(eg_client_parser::validate_xml_well_formed(invalid_garbage).is_err());
    }

    #[test]
    fn sec15_03_04_05_06_18_missing_surplus_single_multi_attr_diffs_and_idempotency() {
        use eg_client_parser::ClientXmlRecord;
        use eg_static_data_engine::{
            generate_item_template_xml_xsd, insert_missing_xml_records_idempotent,
            patch_xml_attributes_idempotent, remove_xml_records_by_ids_idempotent,
        };
        use std::collections::{BTreeMap, BTreeSet, HashMap};

        let dir = tempdir().unwrap();
        let gen_root = dir.path().join("generated");
        std::fs::create_dir_all(&gen_root).unwrap();
        let xml_path = gen_root.join("item_templates.xml");
        std::fs::write(
            &xml_path,
            r#"<?xml version="1.0" encoding="UTF-8"?>
<item_templates>
    <item_template id="100" level="10" max_stack_count="1" quality="COMMON" custom_server_tag="KEEP_ME" />
    <item_template id="999" level="1" max_stack_count="1" quality="COMMON" />
</item_templates>
"#,
        )
        .unwrap();

        // 3. Semantic insertion of missing item (with DIVINITY quality + weapon_stats!)
        let mut fields = HashMap::new();
        fields.insert("id".into(), "200".into());
        fields.insert("name".into(), "divinity_sword_test".into());
        fields.insert("level".into(), "65".into());
        fields.insert("quality".into(), "divinity".into());
        fields.insert("weapon_type".into(), "1h_sword".into());
        fields.insert("min_damage".into(), "120".into());
        fields.insert("max_damage".into(), "150".into());
        fields.insert("attack_delay".into(), "1400".into());
        fields.insert("attack_range".into(), "1.5".into());
        let rec = ClientXmlRecord {
            tag: "client_item".into(),
            id: Some(200),
            name: Some("divinity_sword_test".into()),
            desc: Some("STR_DIVINITY_SWORD".into()),
            fields,
        };
        let snippet = generate_item_template_xml_xsd(&rec, Some("Divinity Sword"), None);
        assert!(snippet.contains(r#"quality="DIVINITY""#));
        assert!(!snippet.contains("item_quality="));
        assert!(snippet.contains("<weapon_stats"));

        let ins1 = insert_missing_xml_records_idempotent(
            &gen_root,
            &xml_path,
            "item_templates",
            "item_template",
            "id",
            &[("200".into(), snippet.clone())],
        )
        .unwrap();
        assert_eq!(ins1.records_added, 1);

        // 18a. Idempotency of insertion: second run MUST insert 0!
        let ins2 = insert_missing_xml_records_idempotent(
            &gen_root,
            &xml_path,
            "item_templates",
            "item_template",
            "id",
            &[("200".into(), snippet)],
        )
        .unwrap();
        assert_eq!(ins2.records_added, 0);

        // 5 & 6. Single & Multi-attribute divergence patch while preserving protected server-only field
        let mut patches: HashMap<String, BTreeMap<String, String>> = HashMap::new();
        let mut attrs = BTreeMap::new();
        attrs.insert("level".into(), "55".into());
        attrs.insert("max_stack_count".into(), "100".into());
        attrs.insert("quality".into(), "EPIC".into());
        attrs.insert("custom_server_tag".into(), "SHOULD_BE_BLOCKED".into());
        patches.insert("100".into(), attrs);

        let pat1 = patch_xml_attributes_idempotent(
            &gen_root,
            &xml_path,
            "item_template",
            "id",
            &patches,
            &["custom_server_tag".into()],
        )
        .unwrap();
        assert_eq!(pat1.records_updated, 1);
        let body_after_patch = std::fs::read_to_string(&xml_path).unwrap();
        assert!(body_after_patch.contains(r#"level="55""#));
        assert!(body_after_patch.contains(r#"max_stack_count="100""#));
        assert!(body_after_patch.contains(r#"quality="EPIC""#));
        assert!(body_after_patch.contains(r#"custom_server_tag="KEEP_ME""#));

        // 18b. Idempotency of patching: second run MUST update 0!
        let pat2 = patch_xml_attributes_idempotent(
            &gen_root,
            &xml_path,
            "item_template",
            "id",
            &patches,
            &["custom_server_tag".into()],
        )
        .unwrap();
        assert_eq!(pat2.records_updated, 0);

        // 4. Controlled surplus record removal
        let mut rm_ids = BTreeSet::new();
        rm_ids.insert("999".into());
        let rm1 = remove_xml_records_by_ids_idempotent(
            &gen_root,
            &xml_path,
            "item_template",
            "id",
            &rm_ids,
        )
        .unwrap();
        assert_eq!(rm1.records_removed, 1);
        assert!(!std::fs::read_to_string(&xml_path).unwrap().contains(r#"id="999""#));

        // 18c. Idempotency of removal: second run MUST remove 0!
        let rm2 = remove_xml_records_by_ids_idempotent(
            &gen_root,
            &xml_path,
            "item_template",
            "id",
            &rm_ids,
        )
        .unwrap();
        assert_eq!(rm2.records_removed, 0);
    }

    #[test]
    fn sec15_07_and_08_broken_references_and_duplicate_ids_dependency_graph() {
        use eg_static_data_engine::{
            DependencyEdgeKind, DependencyGraph, EntityNodeKind, NodeKey,
        };

        let mut g = DependencyGraph::new();
        g.register_node(NodeKey::numeric(EntityNodeKind::Npc, 203001), "Start NPC", "npc_templates.xml");
        // 8. Duplicate ID registration
        g.register_node(NodeKey::numeric(EntityNodeKind::Npc, 203001), "Duplicate NPC", "npc_templates.xml");
        g.register_node(NodeKey::numeric(EntityNodeKind::Quest, 1001), "Main Quest", "quest_data.xml");
        // Valid edge
        g.add_edge(
            NodeKey::numeric(EntityNodeKind::Quest, 1001),
            NodeKey::numeric(EntityNodeKind::Npc, 203001),
            DependencyEdgeKind::StartsAtNpc,
            "quest_data.xml",
        );
        // 7. Broken cross-domain reference (missing Item 182200999)
        g.add_edge(
            NodeKey::numeric(EntityNodeKind::Quest, 1001),
            NodeKey::numeric(EntityNodeKind::Item, 182200999),
            DependencyEdgeKind::RewardsItem,
            "quest_data.xml",
        );

        let report = g.build_report();
        assert_eq!(report.duplicate_ids.len(), 1);
        assert_eq!(report.duplicate_ids[0].entity_id, "203001");
        assert_eq!(report.broken_references.len(), 1);
        assert_eq!(report.broken_references[0].missing_target.id, "182200999");

        // Impact analysis when deleting NPC 203001 must include Quest 1001!
        let impact = g.analyze_impact(&[NodeKey::numeric(EntityNodeKind::Npc, 203001)], 4);
        assert!(impact.direct_dependents.iter().any(|n| n.id == "1001"));
    }

    #[test]
    fn sec15_09_10_11_16_quest_missing_stub_broken_deps_and_duplicate_handler() {
        use eg_static_data_engine::{QuestHandlerKind, audit_all_quests};
        use std::collections::HashSet;

        let dir = tempdir().unwrap();
        let client_dir = dir.path().join("client");
        let emu_dir = dir.path().join("emu");
        std::fs::create_dir_all(&client_dir).unwrap();
        std::fs::create_dir_all(emu_dir.join("data/static_data/quest_data")).unwrap();
        std::fs::create_dir_all(emu_dir.join("data/static_data/quest_script_data")).unwrap();
        std::fs::create_dir_all(emu_dir.join("data/handlers/quest/test_zone")).unwrap();

        // 3 quests in server:
        // 10001 -> NO handler + missing NPC/Item dependency
        // 10002 -> STUB/incomplete Java handler (empty register + TODO)
        // 10003 -> DUPLICATE handler (BOTH Java AND XML script!)
        std::fs::write(
            emu_dir.join("data/static_data/quest_data/quest_data.xml"),
            r#"<?xml version="1.0" encoding="UTF-8"?>
<quests>
    <quest id="10001" name="NoHandlerQuest" minlevel_permitted="1">
        <rewards exp="500"><reward_item item_id="999999" count="1"/></rewards>
    </quest>
    <quest id="10002" name="StubQuest" minlevel_permitted="1" />
    <quest id="10003" name="DuplicateQuest" minlevel_permitted="1" />
</quests>"#,
        )
        .unwrap();

        std::fs::write(
            emu_dir.join("data/static_data/quest_script_data/test_zone.xml"),
            r#"<?xml version="1.0" encoding="UTF-8"?>
<quest_scripts>
    <report_to id="10003" start_npc_ids="203001" end_npc_ids="203002"/>
</quest_scripts>"#,
        )
        .unwrap();

        // Incomplete stub Java handler for 10002
        std::fs::write(
            emu_dir.join("data/handlers/quest/test_zone/_10002StubQuest.java"),
            r#"package quest.test_zone;
public class _10002StubQuest extends AbstractQuestHandler {
    public _10002StubQuest() { super(10002); }
    @Override public void register() { // TODO implement }
}"#,
        )
        .unwrap();

        // Duplicate Java handler for 10003 (also registered in XML above!)
        std::fs::write(
            emu_dir.join("data/handlers/quest/test_zone/_10003DuplicateQuest.java"),
            r#"package quest.test_zone;
public class _10003DuplicateQuest extends AbstractQuestHandler {
    public _10003DuplicateQuest() { super(10003); }
    @Override public void register() { qe.registerQuestNpc(203001).addOnQuestStart(10003); }
    @Override public boolean onDialogEvent(QuestEnv env) { return sendQuestDialog(env, 1011); }
}"#,
        )
        .unwrap();

        let known_npcs: HashSet<u32> = [203001, 203002].into_iter().collect();
        let known_items: HashSet<u32> = [182200001].into_iter().collect();

        let report = audit_all_quests(&client_dir, &emu_dir, None, &known_items, &known_npcs).unwrap();

        let q1 = report.records.iter().find(|r| r.quest_id == 10001).unwrap();
        assert_eq!(q1.handler_kind, QuestHandlerKind::None);
        assert!(!q1.missing_dependencies.is_empty(), "Expected missing item 999999 dependency");

        let q2 = report.records.iter().find(|r| r.quest_id == 10002).unwrap();
        assert!(!q2.handler_is_complete, "Expected stub handler to be flagged incomplete");

        let q3 = report.records.iter().find(|r| r.quest_id == 10003).unwrap();
        assert!(
            matches!(q3.handler_kind, QuestHandlerKind::BothDuplicate(_)),
            "Expected duplicate Java+XML handler detection, got {:?}",
            q3.handler_kind
        );
        assert_eq!(report.quests_duplicate_handler, 1);
    }

    #[test]
    fn sec15_12_and_13_instance_missing_handler_and_invalid_constructor() {
        use eg_static_data_engine::audit_all_instances;

        let dir = tempdir().unwrap();
        let client_dir = dir.path().join("client");
        let emu_dir = dir.path().join("emu");
        std::fs::create_dir_all(&client_dir).unwrap();
        std::fs::create_dir_all(emu_dir.join("data/static_data")).unwrap();
        std::fs::create_dir_all(emu_dir.join("data/handlers/instance")).unwrap();

        std::fs::write(
            emu_dir.join("data/static_data/world_maps.xml"),
            r#"<?xml version="1.0" encoding="UTF-8"?>
<world_maps>
    <map id="300900000" name="NoHandlerInst" world_size="1024" instance="true"/>
    <map id="300901000" name="BadCtorInst" world_size="1024" instance="true"/>
</world_maps>"#,
        )
        .unwrap();

        // Incomplete handler missing required (WorldMapInstance) constructor!
        std::fs::write(
            emu_dir.join("data/handlers/instance/BadCtorInstance.java"),
            r#"package instance;
@InstanceID(300901000)
public class BadCtorInstance extends GeneralInstanceHandler {
    public BadCtorInstance() {} // MISSING WorldMapInstance param!
}"#,
        )
        .unwrap();

        let rep = audit_all_instances(&client_dir, &emu_dir, None).unwrap();
        let i1 = rep.records.iter().find(|i| i.map_id == 300900000).unwrap();
        assert!(!i1.handler_exists);

        let i2 = rep.records.iter().find(|i| i.map_id == 300901000).unwrap();
        assert!(i2.handler_exists);
        assert!(!i2.handler_has_valid_ctor, "Expected missing WorldMapInstance ctor detection");
        assert!(!i2.handler_is_complete);
    }

    #[test]
    fn sec15_14_and_15_java25_compile_failure_and_xsd_validation_failure() {
        use eg_static_data_engine::{validate_xml_against_xsd_jdk25, verify_java_file_compiles_jdk25};

        let dir = tempdir().unwrap();
        let bad_java = dir.path().join("BrokenHandler.java");
        std::fs::write(&bad_java, "public class BrokenHandler { this is invalid java ??? }").unwrap();

        let (ok, msg) = verify_java_file_compiles_jdk25(&bad_java, dir.path()).unwrap();
        assert!(!ok, "Invalid Java MUST fail JDK 25 javac validation! msg={msg}");

        // Real XSD validation failure detection via JDK 25 SchemaFactory!
        let ref_xsd = Path::new(
            r"D:\AION CLASSIC 5.0 - EMULADOR\Emulador - Produto Final\GameServer-GameForge\data\static_data\items\item_templates.xsd",
        );
        if ref_xsd.is_file() {
            let bad_item_xml = dir.path().join("bad_items.xml");
            // Invalid attribute `item_quality` (legacy Python bug!) MUST fail XSD validation!
            std::fs::write(
                &bad_item_xml,
                r#"<?xml version="1.0" encoding="UTF-8"?>
<item_templates>
    <item_template id="100000001" level="1" item_quality="EPIC" max_stack_count="1"/>
</item_templates>"#,
            )
            .unwrap();
            let (xsd_ok, xsd_msg) =
                validate_xml_against_xsd_jdk25(&bad_item_xml, ref_xsd, &dir.path().join("xsd_scratch"))
                    .unwrap();
            assert!(!xsd_ok, "XSD MUST reject invalid attribute item_quality! msg={xsd_msg}");
        }
    }

    #[test]
    fn sec15_17_boot_failure_detection_honest_error_and_warn_counting() {
        use eg_emulator_generator::classify_boot_log_lines;

        let failing_log = "\
2026-12-01T10:00:01,000-03:00 INFO  [main] com.aionemu.gameserver.GameServer - Booting...
2026-12-01T10:00:02,000-03:00 WARN  [main] com.aionemu.gameserver.questEngine.QuestEngine - Duplicate handler for quest: 1001
2026-12-01T10:00:03,000-03:00 ERROR [main] com.aionemu.gameserver.dataholders.loadingutils.XmlDataLoader - org.xml.sax.SAXParseException: cvc-complex-type.3.2.2
";
        let (errs, warns, _post) = classify_boot_log_lines(
            failing_log,
            "Exception in thread \"main\" java.lang.NullPointerException",
        );
        assert_eq!(errs.len(), 2, "Must count both log ERROR and stderr Exception");
        assert_eq!(warns.len(), 1, "Must count log WARN without suppressing");
    }

    #[test]
    fn sec15_19_protected_reference_folders_write_blocking() {
        use eg_core::{
            assert_not_protected_reference_path, ensure_writable_generated_path, safe_write_string,
        };
        use eg_emulator_generator::{IndependentRuntimeRequest, build_independent_runtime};

        let protected_cases = [
            r"D:\AION CLASSIC 5.0 - EMULADOR\Emulador - Produto Final",
            r"D:\AION CLASSIC 5.0 - EMULADOR\Emulador - Produto Final\GameServer-GameForge\data\static_data\items\item_templates.xml",
            r"d:\aion classic 5.0 - emulador\emulador - produto final\Config\config.json",
            r"D:\AION CLASSIC 5.0 - EMULADOR\Código Fonte - Emulador",
            r"D:\AION CLASSIC 5.0 - EMULADOR\código fonte - emulador\game-server-gameforge\pom.xml",
            r"D:\AION CLASSIC 5.0 - EMULADOR\Ferramentas e Documentos\..\Emulador - Produto Final\test.txt",
            r"D:\AION CLASSIC 5.0 - EMULADOR\Ferramentas e Documentos\Aion Emulator Generator - Lost Academy Group\..\..\Código Fonte - Emulador\test.java",
        ];

        for p in protected_cases {
            let res = assert_not_protected_reference_path(Path::new(p));
            assert!(
                matches!(res, Err(EgError::SecurityViolation(_))),
                "Protected reference path MUST be blocked: {p}"
            );
        }

        // safe_write_string & ensure_writable_generated_path MUST reject protected folders
        let dir = tempdir().unwrap();
        assert!(ensure_writable_generated_path(
            Path::new(r"D:\AION CLASSIC 5.0 - EMULADOR\Emulador - Produto Final"),
            Path::new(r"D:\AION CLASSIC 5.0 - EMULADOR\Emulador - Produto Final\test.xml")
        )
        .is_err());
        assert!(safe_write_string(
            dir.path(),
            Path::new(r"D:\AION CLASSIC 5.0 - EMULADOR\Código Fonte - Emulador\hack.txt"),
            "blocked"
        )
        .is_err());

        // EmulatorGenerator MUST reject protected output_dir
        let gen_req = GeneratorRequest::default_java25(PathBuf::from(
            r"D:\AION CLASSIC 5.0 - EMULADOR\Emulador - Produto Final",
        ));
        assert!(matches!(
            EmulatorGenerator::generate(&gen_req, None, None, None),
            Err(EgError::SecurityViolation(_))
        ));

        // IndependentRuntimeBuilder MUST reject protected generated_root
        let rt_req = IndependentRuntimeRequest {
            client_root: dir.path().to_path_buf(),
            reference_source_root: dir.path().to_path_buf(),
            reference_product_root: dir.path().to_path_buf(),
            generated_root: PathBuf::from(r"D:\AION CLASSIC 5.0 - EMULADOR\Código Fonte - Emulador"),
            run_maven_build: false,
            reconstruct_quest_ids: vec![],
            reconstruct_instance_ids: vec![],
        };
        assert!(matches!(
            build_independent_runtime(&rt_req, None, None, None, None),
            Err(EgError::SecurityViolation(_))
        ));
    }
}
