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
    use std::path::Path;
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
}
