use chrono::{DateTime, Utc};
use eg_core::{
    EgError, EgResult, TaskHandle, assert_not_protected_reference_path, hidden_command,
    kill_process_tree, safe_remove_dir_all,
};
use eg_integrations::detect_toolchain;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BootMetricsSnapshot {
    pub jvm_version: String,
    pub db_connected: bool,
    pub db_source: String,
    pub xsd_validated: bool,
    pub maps_loaded: usize,
    pub items_loaded: usize,
    pub npcs_loaded: usize,
    pub skills_loaded: usize,
    pub quests_data_loaded: usize,
    pub quest_handlers_loaded: usize,
    pub instance_handlers_loaded: usize,
    pub ai_handlers_loaded: usize,
    pub npc_spawns_loaded: usize,
    pub gather_spawns_loaded: usize,
    pub listening_port_7777: bool,
    pub started_seconds: Option<u64>,
    pub services_detected: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootLogComparisonRow {
    pub metric: String,
    pub reference_original: String,
    pub generated_emulator: String,
    pub status: String, // "MATCH" | "IMPROVED" | "DIFF"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootValidationReport {
    pub validated_at: DateTime<Utc>,
    pub generated_gameserver_dir: String,
    pub started_successfully: bool,
    pub duration_ms: u64,
    pub startup_error_count: usize,
    pub startup_warn_count: usize,
    pub post_startup_external_events: Vec<String>,
    pub startup_errors: Vec<String>,
    pub startup_warns: Vec<String>,
    pub server_errors_log_lines: Vec<String>,
    pub server_warnings_log_lines: Vec<String>,
    pub generated_metrics: BootMetricsSnapshot,
    pub reference_metrics: Option<BootMetricsSnapshot>,
    pub comparison: Vec<BootLogComparisonRow>,
    pub passed_zero_error_zero_warn: bool,
    pub console_tail: Vec<String>,
}

/// Boots ONLY the generated emulator inside `generated_root/GameServer` (NEVER the original!),
/// cleans `cache/` and `log/` first so XSD validation & ScriptManager run fresh, waits until
/// `"Game server started in"` + settle window (8s), inspects EVERY log line without filtering or
/// suppressing errors/warnings, terminates the JVM cleanly, and compares against the reference log!
pub fn validate_generated_emulator_boot(
    generated_root: &Path,
    reference_console_log: Option<&Path>,
    timeout_seconds: u64,
    task: Option<&TaskHandle>,
) -> EgResult<BootValidationReport> {
    assert_not_protected_reference_path(generated_root)?;
    let gs_dir = generated_root.join("GameServer");
    assert_not_protected_reference_path(&gs_dir)?;

    if !gs_dir.join("libs").join("game-server-LostAcademyGroup.jar").is_file() {
        return Err(EgError::PathInvalid(format!(
            "Runtime gerado ausente em '{}' (game-server-LostAcademyGroup.jar não encontrado).",
            gs_dir.display()
        )));
    }

    // 1. Pre-flight port check (prevent BindException / LocalWebServer WARN on occupied ports)
    for port in [7777u16, 17777u16] {
        if TcpStream::connect_timeout(
            &format!("127.0.0.1:{port}").parse().unwrap(),
            Duration::from_millis(250),
        )
        .is_ok()
        {
            return Err(EgError::Integration {
                tool: "BootValidator".into(),
                message: format!(
                    "Porta TCP {port} já está ocupada em 127.0.0.1! Encerre o processo na porta {port} antes de validar o emulador gerado."
                ),
            });
        }
    }

    // 2. Clean cache/ and log/ strictly inside generated_root/GameServer so XSD & ScriptCompilerCache run fresh!
    let cache_dir = gs_dir.join("cache");
    if cache_dir.exists() {
        safe_remove_dir_all(generated_root, &cache_dir)?;
    }
    let log_dir = gs_dir.join("log");
    if log_dir.exists() {
        safe_remove_dir_all(generated_root, &log_dir)?;
    }
    std::fs::create_dir_all(&cache_dir).map_err(|e| EgError::io(&cache_dir, e))?;
    std::fs::create_dir_all(&log_dir).map_err(|e| EgError::io(&log_dir, e))?;

    // 3. Locate JDK 25 java.exe (must have javac.exe sibling for ToolProvider!)
    let tc = detect_toolchain();
    let jdk_home = tc.jdk25_home.ok_or_else(|| EgError::Integration {
        tool: "JDK 25".into(),
        message: "JDK 25 não localizado para inicialização do emulador gerado.".into(),
    })?;
    let java_exe = PathBuf::from(&jdk_home).join("bin").join("java.exe");
    let javac_exe = PathBuf::from(&jdk_home).join("bin").join("javac.exe");
    if !java_exe.is_file() || !javac_exe.is_file() {
        return Err(EgError::Integration {
            tool: "JDK 25".into(),
            message: format!("JDK 25 incompleto em '{jdk_home}' (java.exe e javac.exe exigidos)."),
        });
    }

    if let Some(t) = task {
        t.update(
            "Inicializando GameServer gerado (validação 0 ERROR / 0 WARN)",
            1,
            3,
            0,
            0,
            format!("JVM: {}", java_exe.display()),
        );
    }

    let started_at = Instant::now();
    let mut child = hidden_command(&java_exe)
        .current_dir(&gs_dir)
        .args([
            "-Xms1024m",
            "-Xmx4096m",
            "-Dfile.encoding=UTF-8",
            "-cp",
            "./libs/*",
            "com.aionemu.gameserver.GameServer",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| EgError::io(&java_exe, e))?;

    let console_log_path = log_dir.join("server_console.log");
    let errors_log_path = log_dir.join("server_errors.log");
    let warnings_log_path = log_dir.join("server_warnings.log");

    let deadline = Duration::from_secs(timeout_seconds.max(60));
    let mut started_marker_seen_at: Option<Instant> = None;
    let mut exited_early = false;

    loop {
        if let Ok(Some(_status)) = child.try_wait() {
            exited_early = true;
            break;
        }
        if console_log_path.is_file() {
            if let Ok(text) = std::fs::read_to_string(&console_log_path) {
                if started_marker_seen_at.is_none() && text.contains("Game server started in ") {
                    started_marker_seen_at = Some(Instant::now());
                    if let Some(t) = task {
                        t.update(
                            "GameServer iniciado — aguardando estabilização pós-boot (8s)",
                            2,
                            3,
                            0,
                            0,
                            "Monitorando server_console.log, server_errors.log e server_warnings.log...",
                        );
                    }
                }
            }
        }
        if let Some(seen) = started_marker_seen_at {
            // Wait 8 seconds after "Game server started in" so LS/CS connect & async threads settle
            if seen.elapsed() >= Duration::from_secs(8) {
                break;
            }
        }
        if started_at.elapsed() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }

    // Terminate JVM process tree cleanly so ports 7777 / 17777 are immediately released
    let pid = child.id();
    kill_process_tree(pid);
    let output = child.wait_with_output().ok();
    let duration_ms = started_at.elapsed().as_millis() as u64;

    let console_text = std::fs::read_to_string(&console_log_path).unwrap_or_default();
    let errors_file_text = std::fs::read_to_string(&errors_log_path).unwrap_or_default();
    let warnings_file_text = std::fs::read_to_string(&warnings_log_path).unwrap_or_default();
    let stderr_text = output
        .as_ref()
        .map(|o| String::from_utf8_lossy(&o.stderr).to_string())
        .unwrap_or_default();

    let (startup_errors, startup_warns, post_startup_events) =
        classify_boot_log_lines(&console_text, &stderr_text);

    let server_errors_log_lines: Vec<String> = errors_file_text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    let server_warnings_log_lines: Vec<String> = warnings_file_text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();

    let startup_error_count = startup_errors.len().max(server_errors_log_lines.len());
    let startup_warn_count = startup_warns.len().max(server_warnings_log_lines.len());

    let generated_metrics = parse_boot_metrics(&console_text);
    let reference_metrics = reference_console_log
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| parse_boot_metrics(&t));

    let comparison = match &reference_metrics {
        Some(ref_m) => build_comparison_table(ref_m, &generated_metrics),
        None => Vec::new(),
    };

    let started_successfully = !exited_early
        && started_marker_seen_at.is_some()
        && generated_metrics.listening_port_7777;
    let passed_zero_error_zero_warn =
        started_successfully && startup_error_count == 0 && startup_warn_count == 0;

    let console_tail: Vec<String> = console_text
        .lines()
        .rev()
        .take(35)
        .map(str::to_string)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    if let Some(t) = task {
        t.update(
            "Validação de inicialização concluída",
            3,
            3,
            0,
            0,
            format!(
                "started={} | ERROR={} | WARN={} | {} ms",
                started_successfully, startup_error_count, startup_warn_count, duration_ms
            ),
        );
    }

    Ok(BootValidationReport {
        validated_at: Utc::now(),
        generated_gameserver_dir: gs_dir.display().to_string(),
        started_successfully,
        duration_ms,
        startup_error_count,
        startup_warn_count,
        post_startup_external_events: post_startup_events,
        startup_errors,
        startup_warns,
        server_errors_log_lines,
        server_warnings_log_lines,
        generated_metrics,
        reference_metrics,
        comparison,
        passed_zero_error_zero_warn,
        console_tail,
    })
}

/// Honest separation of startup log lines vs post-startup external events (Section 11.1).
/// Never hides or downgrades any ERROR or WARN from the startup period!
pub fn classify_boot_log_lines(
    console_text: &str,
    stderr_text: &str,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let err_re = Regex::new(r"^\d{4}-\d{2}-\d{2}[T ]\S+\s+ERROR\b").unwrap();
    let warn_re = Regex::new(r"^\d{4}-\d{2}-\d{2}[T ]\S+\s+WARN\b").unwrap();

    let mut errors = Vec::new();
    let mut warns = Vec::new();
    let mut post_events = Vec::new();
    let mut past_started_marker = false;

    for raw_line in console_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if err_re.is_match(line) {
            errors.push(line.to_string());
        } else if warn_re.is_match(line) {
            warns.push(line.to_string());
        } else if past_started_marker
            && (line.contains("Could not connect to login server")
                || line.contains("Could not connect to chat server")
                || line.contains("Connected to login server")
                || line.contains("Connected to chat server"))
        {
            post_events.push(line.to_string());
        }

        if line.contains("Game server started in ") {
            past_started_marker = true;
        }
    }

    for raw_line in stderr_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        // Ignore harmless JVM standard info lines if any, flag exceptions/errors strictly
        if line.contains("Exception") || line.contains("Error") || line.contains("ERROR") {
            errors.push(format!("[stderr] {line}"));
        } else if line.contains("WARNING:") {
            warns.push(format!("[stderr] {line}"));
        }
    }

    (errors, warns, post_events)
}

pub fn parse_boot_metrics(console_text: &str) -> BootMetricsSnapshot {
    let mut m = BootMetricsSnapshot::default();
    let num_before = |line: &str, suffix: &str| -> Option<usize> {
        let idx = line.find(suffix)?;
        let prefix = line[..idx].trim();
        prefix.split_whitespace().last()?.parse::<usize>().ok()
    };

    let mut services = BTreeMap::new();
    for line in console_text.lines() {
        if let Some(pos) = line.find("JVM: ") {
            m.jvm_version = line[pos + 5..].trim().to_string();
        }
        if line.contains("Conexão estabelecida com sucesso") || line.contains("HikariPool-1 - Start completed") {
            m.db_connected = true;
        }
        if line.contains("usando a fonte de fallback:") || line.contains("usando a fonte primária:") {
            if let Some(pos) = line.find("usando a fonte") {
                m.db_source = line[pos..].trim().to_string();
            }
        }
        if line.contains("Validated ") && line.contains("static_data.xml") {
            m.xsd_validated = true;
        }
        if line.contains("StaticData - Loaded ") {
            if let Some(n) = num_before(line, " maps") { m.maps_loaded = n; }
            if let Some(n) = num_before(line, " item templates") { m.items_loaded = n; }
            if let Some(n) = num_before(line, " npc templates") { m.npcs_loaded = n; }
            if let Some(n) = num_before(line, " skill templates") { m.skills_loaded = n; }
            if let Some(n) = num_before(line, " quest data entries") { m.quests_data_loaded = n; }
        }
        if line.contains("QuestEngine - Loaded ") {
            if let Some(n) = num_before(line, " quest handlers") { m.quest_handlers_loaded = n; }
        }
        if line.contains("InstanceEngine - Loaded ") {
            if let Some(n) = num_before(line, " instance handlers") { m.instance_handlers_loaded = n; }
        }
        if line.contains("AIEngine - Loaded ") {
            if let Some(n) = num_before(line, " AI handlers") { m.ai_handlers_loaded = n; }
        }
        if line.contains("SpawnEngine - Loaded ") {
            if let Some(n) = num_before(line, " npc spawns") { m.npc_spawns_loaded = n; }
            if let Some(n) = num_before(line, " gatherable spawns") { m.gather_spawns_loaded = n; }
        }
        if line.contains("Listening on all addresses on port 7777") {
            m.listening_port_7777 = true;
        }
        if let Some(pos) = line.find("Game server started in ") {
            let tail = &line[pos + 23..];
            if let Some(secs) = tail.split_whitespace().next().and_then(|s| s.parse::<u64>().ok()) {
                m.started_seconds = Some(secs);
            }
        }
        for svc in [
            "GeoIPFilterService",
            "DatabaseSchemaService",
            "GeoWorldLoader",
            "NavService",
            "PathDatService",
            "GlobalTradeService",
            "BattlePassService",
            "HTMLCache",
            "PeriodicInstanceManager",
            "LocalWebServer",
            "AionLookShopService",
            "NioServer",
        ] {
            if line.contains(svc) {
                services.insert(svc.to_string(), ());
            }
        }
    }
    m.services_detected = services.into_keys().collect();
    m
}

fn build_comparison_table(
    ref_m: &BootMetricsSnapshot,
    gen_m: &BootMetricsSnapshot,
) -> Vec<BootLogComparisonRow> {
    let cmp_usize = |name: &str, r: usize, g: usize| BootLogComparisonRow {
        metric: name.into(),
        reference_original: r.to_string(),
        generated_emulator: g.to_string(),
        status: if r == g {
            "MATCH".into()
        } else if g > r {
            "IMPROVED".into()
        } else {
            "DIFF".into()
        },
    };
    let cmp_bool = |name: &str, r: bool, g: bool| BootLogComparisonRow {
        metric: name.into(),
        reference_original: if r { "OK" } else { "NO" }.into(),
        generated_emulator: if g { "OK" } else { "NO" }.into(),
        status: if r == g { "MATCH".into() } else { "DIFF".into() },
    };

    vec![
        cmp_bool("Conexão MySQL (DatabaseFactory)", ref_m.db_connected, gen_m.db_connected),
        cmp_bool("Validação XSD (static_data.xml)", ref_m.xsd_validated, gen_m.xsd_validated),
        cmp_usize("Mapas (world_maps)", ref_m.maps_loaded, gen_m.maps_loaded),
        cmp_usize("Itens (item_templates)", ref_m.items_loaded, gen_m.items_loaded),
        cmp_usize("NPCs (npc_templates)", ref_m.npcs_loaded, gen_m.npcs_loaded),
        cmp_usize("Skills (skill_templates)", ref_m.skills_loaded, gen_m.skills_loaded),
        cmp_usize("Quest Data (quest_data.xml)", ref_m.quests_data_loaded, gen_m.quests_data_loaded),
        cmp_usize("Quest Handlers (Java + XML)", ref_m.quest_handlers_loaded, gen_m.quest_handlers_loaded),
        cmp_usize("Instance Handlers (@InstanceID)", ref_m.instance_handlers_loaded, gen_m.instance_handlers_loaded),
        cmp_usize("AI Handlers", ref_m.ai_handlers_loaded, gen_m.ai_handlers_loaded),
        cmp_usize("NPC Spawns", ref_m.npc_spawns_loaded, gen_m.npc_spawns_loaded),
        cmp_usize("Gatherable Spawns", ref_m.gather_spawns_loaded, gen_m.gather_spawns_loaded),
        cmp_bool("GameServer Escutando Porta 7777", ref_m.listening_port_7777, gen_m.listening_port_7777),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_startup_errors_warns_and_post_startup_events_honestly() {
        let log = "\
2026-12-01T10:00:01,000-03:00 INFO  [main] com.aionemu.gameserver.dataholders.StaticData - Loaded 79671 item templates
2026-12-01T10:00:02,000-03:00 WARN  [main] com.aionemu.gameserver.questEngine.QuestEngine - Duplicate handler for quest: 1001
2026-12-01T10:00:03,000-03:00 ERROR [main] com.aionemu.gameserver.dataholders.DataManager - Static data validation failed
2026-12-01T10:00:04,000-03:00 INFO  [main] com.aionemu.gameserver.GameServer - Game server started in 12 seconds.
2026-12-01T10:00:05,000-03:00 INFO  [main] com.aionemu.gameserver.network.loginserver.LoginServer - Could not connect to login server at 127.0.0.1:9014, trying again in 10s
";
        let (errs, warns, post) = classify_boot_log_lines(log, "");
        assert_eq!(errs.len(), 1);
        assert_eq!(warns.len(), 1);
        assert_eq!(post.len(), 1);
        let metrics = parse_boot_metrics(log);
        assert_eq!(metrics.items_loaded, 79671);
        assert_eq!(metrics.started_seconds, Some(12));
    }
}
