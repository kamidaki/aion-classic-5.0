use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LauncherSettings {
    #[serde(default = "default_false")]
    pub start_with_windows: bool,
    #[serde(default = "default_true")]
    pub auto_start_servers_on_launch: bool,
    #[serde(default = "default_seq_delay")]
    pub start_sequence_delay_seconds: u64,
    #[serde(default = "default_clean_days")]
    pub clean_archived_logs_days: u32,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PathsSettings {
    #[serde(default = "default_base_dir")]
    pub base_dir: String,
    #[serde(default = "default_java_dir")]
    pub java_dir: String,
    #[serde(default = "default_chat_dir")]
    pub chat_server_dir: String,
    #[serde(default = "default_login_dir")]
    pub login_server_dir: String,
    #[serde(default = "default_game_dir")]
    pub game_server_dir: String,
    #[serde(default = "default_chat_log")]
    pub chat_server_log_dir: String,
    #[serde(default = "default_login_log")]
    pub login_server_log_dir: String,
    #[serde(default = "default_game_log")]
    pub game_server_log_dir: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GuiSettings {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_width")]
    pub window_width: u32,
    #[serde(default = "default_height")]
    pub window_height: u32,
    #[serde(default = "default_http_port")]
    pub http_port: u16,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct DatabaseSettings {
    #[serde(default = "default_true")]
    pub auto_read_properties: bool,
    /// Optional full JDBC URL (e.g. "jdbc:mysql://127.0.0.1:3306/aionclassic_cs?serverTimezone=&characterEncoding=UTF-8")
    #[serde(default)]
    pub url: String,
    #[serde(default = "default_db_host")]
    pub host: String,
    #[serde(default = "default_db_port")]
    pub port: u16,
    #[serde(default = "default_db_user")]
    pub user: String,
    #[serde(default = "default_db_pass")]
    pub password: String,
    #[serde(default = "default_db_name")]
    pub database: String,
    /// Optional: explicit path to the database.properties file for this DB
    #[serde(default)]
    pub properties_file: String,
    /// Display label for the UI (e.g. "Game Server")
    #[serde(default)]
    pub label: String,
    /// Color tag for the UI card
    #[serde(default)]
    pub color: String,
}

impl DatabaseSettings {
    /// Extracts (host, port, db_name) from a JDBC MySQL URL.
    pub fn parse_jdbc_url(url: &str) -> Option<(String, u16, String)> {
        let trimmed = url.trim();
        let after_scheme = trimmed.strip_prefix("jdbc:mysql://")?;
        let host_and_db = after_scheme.split('?').next().unwrap_or(after_scheme);
        let (hp, db_part) = host_and_db.split_once('/')?;
        let db = db_part.trim();
        if hp.trim().is_empty() || db.is_empty() {
            return None;
        }
        let (host, port) = if let Some((h, p)) = hp.split_once(':') {
            let parsed_port = p.trim().parse::<u16>().ok()?;
            (h.trim().to_string(), parsed_port)
        } else {
            (hp.trim().to_string(), 3306u16)
        };
        if host.is_empty() {
            return None;
        }
        Some((host, port, db.to_string()))
    }

    pub fn build_jdbc_url(host: &str, port: u16, database: &str) -> String {
        format!(
            "jdbc:mysql://{}:{}/{}?serverTimezone=&characterEncoding=UTF-8",
            host.trim(),
            port,
            database.trim()
        )
    }

    /// Synchronizes host/port/database fields from `url` when `url` is explicitly configured.
    pub fn sync_from_url(&mut self) {
        if !self.url.trim().is_empty() {
            if let Some((host, port, db)) = Self::parse_jdbc_url(&self.url) {
                self.host = host;
                self.port = port;
                self.database = db;
            }
        } else if !self.host.trim().is_empty() && !self.database.trim().is_empty() {
            self.url = Self::build_jdbc_url(&self.host, self.port, &self.database);
        }
    }

    /// Rebuilds `url` from `host`/`port`/`database` when saved from the visual UI editor.
    pub fn sync_url_from_fields(&mut self) {
        if !self.host.trim().is_empty() && !self.database.trim().is_empty() {
            let query = self
                .url
                .split_once('?')
                .map(|(_, q)| q)
                .filter(|q| !q.trim().is_empty())
                .unwrap_or("serverTimezone=&characterEncoding=UTF-8");
            self.url = format!(
                "jdbc:mysql://{}:{}/{}?{}",
                self.host.trim(),
                self.port,
                self.database.trim(),
                query
            );
        }
    }

    /// Returns atomic (host, port, user, password, database) tuple from this single config block.
    pub fn resolved_params(&self) -> Option<(String, u16, String, String, String)> {
        let (host, port, database) = if !self.url.trim().is_empty() {
            Self::parse_jdbc_url(&self.url)?
        } else {
            if self.host.trim().is_empty() || self.database.trim().is_empty() {
                return None;
            }
            (self.host.trim().to_string(), self.port, self.database.trim().to_string())
        };
        if self.user.trim().is_empty() {
            return None;
        }
        Some((host, port, self.user.trim().to_string(), self.password.clone(), database))
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ServerConfig {
    #[serde(default = "default_java")]
    pub java_exe: String,
    #[serde(default)]
    pub jvm_args: Vec<String>,
    pub main_class: String,
    pub classpath: String,
    #[serde(default = "default_empty")]
    pub working_dir: String,
    pub label: String,
    pub tag: String,
    #[serde(default)]
    pub gsid: Option<u32>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub color: String,
    #[serde(default)]
    pub management_port: Option<u16>,
    #[serde(default = "default_shutdown_delay")]
    pub shutdown_delay_seconds: u64,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct RootConfig {
    #[serde(default)]
    pub launcher: LauncherSettings,
    #[serde(default)]
    pub paths: PathsSettings,
    #[serde(default)]
    pub gui: GuiSettings,
    /// Legacy single-database config (kept for backward compat, prefer `databases`)
    #[serde(default)]
    pub database: DatabaseSettings,
    /// Multi-database map: keys are "gs", "ls", "cs"
    #[serde(default)]
    pub databases: HashMap<String, DatabaseSettings>,
    #[serde(default)]
    pub servers: HashMap<String, ServerConfig>,
}

fn default_true() -> bool { true }
fn default_false() -> bool { false }
fn default_seq_delay() -> u64 { 5 }
fn default_clean_days() -> u32 { 7 }
fn default_base_dir() -> String { ".".to_string() }
fn default_java_dir() -> String { "Config/java-deployment".to_string() }
fn default_chat_dir() -> String { "ChatServer".to_string() }
fn default_login_dir() -> String { "LoginServer".to_string() }
fn default_game_dir() -> String { "GameServer-GameForge".to_string() }
fn default_chat_log() -> String { "ChatServer/log".to_string() }
fn default_login_log() -> String { "LoginServer/log".to_string() }
fn default_game_log() -> String { "GameServer-GameForge/log".to_string() }
fn default_theme() -> String { "dark".to_string() }
fn default_width() -> u32 { 1440 }
fn default_height() -> u32 { 900 }
fn default_http_port() -> u16 { 18080 }
fn default_empty() -> String { "".to_string() }
fn default_db_host() -> String { "127.0.0.1".to_string() }
fn default_db_name() -> String { "aionclassic_gs".to_string() }
fn default_db_port() -> u16 { 3306 }
fn default_db_user() -> String { "LostAcademyGroup".to_string() }
fn default_db_pass() -> String { "LostAcademyGroup".to_string() }
fn default_java() -> String { "Config/java-deployment/bin/java.exe".to_string() }
fn default_shutdown_delay() -> u64 { 5 }

impl Default for LauncherSettings {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            auto_start_servers_on_launch: true,
            start_sequence_delay_seconds: default_seq_delay(),
            clean_archived_logs_days: default_clean_days(),
        }
    }
}

impl Default for PathsSettings {
    fn default() -> Self {
        Self {
            base_dir: default_base_dir(),
            java_dir: default_java_dir(),
            chat_server_dir: default_chat_dir(),
            login_server_dir: default_login_dir(),
            game_server_dir: default_game_dir(),
            chat_server_log_dir: default_chat_log(),
            login_server_log_dir: default_login_log(),
            game_server_log_dir: default_game_log(),
        }
    }
}

impl Default for GuiSettings {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            window_width: default_width(),
            window_height: default_height(),
            http_port: default_http_port(),
        }
    }
}

impl Default for DatabaseSettings {
    fn default() -> Self {
        Self {
            auto_read_properties: true,
            url: "jdbc:mysql://127.0.0.1:3306/aionclassic_cs?serverTimezone=&characterEncoding=UTF-8".to_string(),
            host: "127.0.0.1".to_string(),
            port: 3306,
            user: "LostAcademyGroup".to_string(),
            password: "LostAcademyGroup".to_string(),
            database: "aionclassic_cs".to_string(),
            properties_file: "".to_string(),
            label: "".to_string(),
            color: "".to_string(),
        }
    }
}

fn default_databases() -> HashMap<String, DatabaseSettings> {
    let mut m = HashMap::new();
    m.insert("cs".to_string(), DatabaseSettings {
        auto_read_properties: true,
        url: "jdbc:mysql://127.0.0.1:3306/aionclassic_cs?serverTimezone=&characterEncoding=UTF-8".to_string(),
        host: "127.0.0.1".to_string(),
        port: 3306,
        user: "LostAcademyGroup".to_string(),
        password: "LostAcademyGroup".to_string(),
        database: "aionclassic_cs".to_string(),
        properties_file: "ChatServer/config/network/database.properties".to_string(),
        label: "Chat Server".to_string(),
        color: "#00CED1".to_string(),
    });
    m.insert("ls".to_string(), DatabaseSettings {
        auto_read_properties: true,
        url: "jdbc:mysql://127.0.0.1:3306/aionclassic_ls?serverTimezone=&characterEncoding=UTF-8".to_string(),
        host: "127.0.0.1".to_string(),
        port: 3306,
        user: "LostAcademyGroup".to_string(),
        password: "LostAcademyGroup".to_string(),
        database: "aionclassic_ls".to_string(),
        properties_file: "LoginServer/config/network/database.properties".to_string(),
        label: "Login Server".to_string(),
        color: "#FFD700".to_string(),
    });
    m.insert("gameforge".to_string(), DatabaseSettings {
        auto_read_properties: true,
        url: "jdbc:mysql://127.0.0.1:3306/aionclassic_gs?serverTimezone=&characterEncoding=UTF-8".to_string(),
        host: "127.0.0.1".to_string(),
        port: 3306,
        user: "LostAcademyGroup".to_string(),
        password: "LostAcademyGroup".to_string(),
        database: "aionclassic_gs".to_string(),
        properties_file: "GameServer-GameForge/config/network/database.properties".to_string(),
        label: "GameForge DB (GSID 1)".to_string(),
        color: "#38bdf8".to_string(),
    });
    m.insert("remake".to_string(), DatabaseSettings {
        auto_read_properties: true,
        url: "jdbc:mysql://127.0.0.1:3306/aionclassic_gs2?serverTimezone=&characterEncoding=UTF-8".to_string(),
        host: "127.0.0.1".to_string(),
        port: 3306,
        user: "LostAcademyGroup".to_string(),
        password: "LostAcademyGroup".to_string(),
        database: "aionclassic_gs2".to_string(),
        properties_file: "GameServer-Remake/config/network/database.properties".to_string(),
        label: "Remake DB (GSID 2)".to_string(),
        color: "#10b981".to_string(),
    });
    m.insert("battleroyale".to_string(), DatabaseSettings {
        auto_read_properties: true,
        url: "jdbc:mysql://127.0.0.1:3306/aionclassic_gs3?serverTimezone=&characterEncoding=UTF-8".to_string(),
        host: "127.0.0.1".to_string(),
        port: 3306,
        user: "LostAcademyGroup".to_string(),
        password: "LostAcademyGroup".to_string(),
        database: "aionclassic_gs3".to_string(),
        properties_file: "GameServer-BattleRoyale/config/network/database.properties".to_string(),
        label: "BattleRoyale DB (GSID 3)".to_string(),
        color: "#f97316".to_string(),
    });
    // Backward compatibility aliases
    m.insert("gs".to_string(), DatabaseSettings {
        auto_read_properties: true,
        url: "jdbc:mysql://127.0.0.1:3306/aionclassic_gs?serverTimezone=&characterEncoding=UTF-8".to_string(),
        host: "127.0.0.1".to_string(),
        port: 3306,
        user: "LostAcademyGroup".to_string(),
        password: "LostAcademyGroup".to_string(),
        database: "aionclassic_gs".to_string(),
        properties_file: "GameServer-GameForge/config/network/database.properties".to_string(),
        label: "GameForge DB".to_string(),
        color: "#38bdf8".to_string(),
    });
    m
}

impl Default for RootConfig {
    fn default() -> Self {
        let mut servers = HashMap::new();

        servers.insert(
            "chat".to_string(),
            ServerConfig {
                java_exe: "Config/java-deployment/bin/java.exe".to_string(),
                jvm_args: vec![
                    "-Xms128m".to_string(),
                    "-Xmx256m".to_string(),
                    "-Dfile.encoding=UTF-8".to_string(),
                    "-DconsoleEncoding=UTF-8".to_string(),
                ],
                main_class: "com.aionemu.chatserver.ChatServer".to_string(),
                classpath: "./libs/*".to_string(),
                working_dir: "ChatServer".to_string(),
                label: "Chat Server".to_string(),
                tag: "CS".to_string(),
                gsid: None,
                enabled: true,
                color: "#00CED1".to_string(),
                management_port: None,
                shutdown_delay_seconds: 5,
            },
        );

        servers.insert(
            "login".to_string(),
            ServerConfig {
                java_exe: "Config/java-deployment/bin/java.exe".to_string(),
                jvm_args: vec![
                    "-Xms64m".to_string(),
                    "-Xmx128m".to_string(),
                    "-server".to_string(),
                    "-Dfile.encoding=UTF-8".to_string(),
                    "-DconsoleEncoding=UTF-8".to_string(),
                ],
                main_class: "com.aionemu.loginserver.LoginServer".to_string(),
                classpath: "./libs/*".to_string(),
                working_dir: "LoginServer".to_string(),
                label: "Login Server".to_string(),
                tag: "LS".to_string(),
                gsid: None,
                enabled: true,
                color: "#FFD700".to_string(),
                management_port: None,
                shutdown_delay_seconds: 5,
            },
        );

        servers.insert(
            "gameforge".to_string(),
            ServerConfig {
                java_exe: "Config/java-deployment/bin/java.exe".to_string(),
                jvm_args: vec![
                    "-Xms1G".to_string(),
                    "-Xmx4G".to_string(),
                    "-XX:+UseNUMA".to_string(),
                    "-XX:+UseCompactObjectHeaders".to_string(),
                    "-Dfile.encoding=UTF-8".to_string(),
                    "-DconsoleEncoding=UTF-8".to_string(),
                ],
                main_class: "com.aionemu.gameserver.GameServer".to_string(),
                classpath: "./libs/*".to_string(),
                working_dir: "GameServer-GameForge".to_string(),
                label: "GameForge".to_string(),
                tag: "GF".to_string(),
                gsid: Some(1),
                enabled: true,
                color: "#38bdf8".to_string(),
                management_port: Some(7777),
                shutdown_delay_seconds: 5,
            },
        );
        servers.insert(
            "remake".to_string(),
            ServerConfig {
                java_exe: "Config/java-deployment/bin/java.exe".to_string(),
                jvm_args: vec![
                    "-Xms1G".to_string(),
                    "-Xmx4G".to_string(),
                    "-XX:+UseNUMA".to_string(),
                    "-XX:+UseCompactObjectHeaders".to_string(),
                    "-Dfile.encoding=UTF-8".to_string(),
                    "-DconsoleEncoding=UTF-8".to_string(),
                ],
                main_class: "com.aionemu.gameserver.GameServer".to_string(),
                classpath: "./libs/*".to_string(),
                working_dir: "GameServer-Remake".to_string(),
                label: "Remake".to_string(),
                tag: "RM".to_string(),
                gsid: Some(2),
                enabled: false,
                color: "#10b981".to_string(),
                management_port: Some(7778),
                shutdown_delay_seconds: 5,
            },
        );
        servers.insert(
            "battleroyale".to_string(),
            ServerConfig {
                java_exe: "Config/java-deployment/bin/java.exe".to_string(),
                jvm_args: vec![
                    "-Xms1G".to_string(),
                    "-Xmx4G".to_string(),
                    "-XX:+UseNUMA".to_string(),
                    "-XX:+UseCompactObjectHeaders".to_string(),
                    "-Dfile.encoding=UTF-8".to_string(),
                    "-DconsoleEncoding=UTF-8".to_string(),
                ],
                main_class: "com.aionemu.gameserver.GameServer".to_string(),
                classpath: "./libs/*".to_string(),
                working_dir: "GameServer-BattleRoyale".to_string(),
                label: "BattleRoyale".to_string(),
                tag: "BR".to_string(),
                gsid: Some(3),
                enabled: false,
                color: "#f97316".to_string(),
                management_port: Some(7779),
                shutdown_delay_seconds: 5,
            },
        );

        Self {
            launcher: LauncherSettings::default(),
            paths: PathsSettings::default(),
            gui: GuiSettings::default(),
            database: DatabaseSettings::default(),
            databases: default_databases(),
            servers,
        }
    }
}

impl ServerConfig {
    /// Returns true when this entry represents a GameServer instance (as opposed to core `chat`/`login`).
    pub fn is_gameserver(&self, key: &str) -> bool {
        self.gsid.is_some() || (key != "chat" && key != "login")
    }

    /// Formats the JVM Xms/Xmx heap bounds configured in `jvm_args` for display.
    pub fn jvm_heap_summary(&self) -> String {
        let mut xms = None;
        let mut xmx = None;
        for arg in &self.jvm_args {
            if let Some(v) = arg.strip_prefix("-Xms") {
                xms = Some(v.to_string());
            } else if let Some(v) = arg.strip_prefix("-Xmx") {
                xmx = Some(v.to_string());
            }
        }
        match (xms, xmx) {
            (Some(a), Some(b)) => format!("Xms {} / Xmx {}", a, b),
            (None, Some(b)) => format!("Xmx {}", b),
            (Some(a), None) => format!("Xms {}", a),
            (None, None) => "Padrão JVM".to_string(),
        }
    }
}

impl RootConfig {
    /// Synchronizes all `DatabaseSettings` fields from their `url` property (when `url` is present).
    pub fn sync_databases_from_urls(&mut self) {
        self.database.sync_from_url();
        for db in self.databases.values_mut() {
            db.sync_from_url();
        }
    }

    /// Synchronizes all `DatabaseSettings` `url` strings from `host`/`port`/`database` before persisting.
    pub fn sync_databases_urls_from_fields(&mut self) {
        self.database.sync_url_from_fields();
        for db in self.databases.values_mut() {
            db.sync_url_from_fields();
        }
    }

    /// Returns server keys in canonical boot/display order:
    /// `chat` -> `login` -> all GameServers sorted by `(gsid, key)`.
    /// When `only_enabled` is true, strictly filters by `enabled == true` from `Config/config.json`.
    pub fn ordered_server_keys(&self, only_enabled: bool) -> Vec<String> {
        let mut result = Vec::with_capacity(self.servers.len());

        for core_key in ["chat", "login"] {
            if let Some(sc) = self.servers.get(core_key) {
                if !only_enabled || sc.enabled {
                    result.push(core_key.to_string());
                }
            }
        }

        let mut gs_entries: Vec<(u32, String)> = self
            .servers
            .iter()
            .filter(|(k, sc)| {
                k.as_str() != "chat"
                    && k.as_str() != "login"
                    && (!only_enabled || sc.enabled)
            })
            .map(|(k, sc)| (sc.gsid.unwrap_or(u32::MAX), k.clone()))
            .collect();

        gs_entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        for (_, k) in gs_entries {
            result.push(k);
        }

        result
    }

    /// Returns all GameServer keys where `enabled == true`, sorted by `(gsid, key)`.
    pub fn enabled_gameserver_keys(&self) -> Vec<String> {
        self.ordered_server_keys(true)
            .into_iter()
            .filter(|k| {
                self.servers
                    .get(k)
                    .map(|sc| sc.is_gameserver(k))
                    .unwrap_or(false)
            })
            .collect()
    }

    /// Resolves the database key in `config.databases` associated with a server key.
    pub fn resolve_server_db_key(&self, srv_key: &str) -> String {
        match srv_key {
            "chat" => "cs".to_string(),
            "login" => "ls".to_string(),
            other => {
                if self.databases.contains_key(other) {
                    other.to_string()
                } else {
                    "gs".to_string()
                }
            }
        }
    }

    /// Resolves the MySQL schema name for a given server key directly from `config.databases`.
    pub fn resolve_server_db_name(&self, srv_key: &str) -> String {
        let db_key = self.resolve_server_db_key(srv_key);
        if let Some(db_cfg) = self.databases.get(&db_key) {
            if let Some((_, _, _, _, db)) = db_cfg.resolved_params() {
                return db;
            }
            if !db_cfg.database.trim().is_empty() {
                return db_cfg.database.clone();
            }
        }
        match srv_key {
            "chat" => "aionclassic_cs".to_string(),
            "login" => "aionclassic_ls".to_string(),
            "remake" => "aionclassic_gs2".to_string(),
            "battleroyale" => "aionclassic_gs3".to_string(),
            _ => "aionclassic_gs".to_string(),
        }
    }

    /// Resolves the default TCP port for a given server key.
    pub fn resolve_server_port(&self, srv_key: &str) -> Option<u16> {
        if let Some(sc) = self.servers.get(srv_key) {
            if sc.management_port.is_some() {
                return sc.management_port;
            }
        }
        match srv_key {
            "chat" => Some(10241),
            "login" => Some(2106),
            "gameforge" | "game" => Some(7777),
            "remake" => Some(7778),
            "battleroyale" => Some(7779),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct LoadedConfig {
    pub config: RootConfig,
    pub active_path: std::path::PathBuf,
    pub config_json_exists: bool,
    pub loaded_from_example: bool,
}

/// Resolves the canonical save path for `config.json` (preferring `Config/config.json`).
pub fn resolve_config_save_path() -> std::path::PathBuf {
    let config_dir = Path::new("Config");
    if config_dir.is_dir() || Path::new("Config/config.json").exists() || Path::new("Config/config-example.json").exists() {
        return std::path::PathBuf::from("Config/config.json");
    }
    if Path::new("config.json").exists() {
        return std::path::PathBuf::from("config.json");
    }
    std::path::PathBuf::from("Config/config.json")
}

/// Loads `Config/config.json` (or legacy `config.json`). If absent, reads `Config/config-example.json`
/// in read-only mode (without creating or overwriting any files on disk) so the launcher starts cleanly
/// while reporting clearly that `Config/config.json` has not been configured yet.
pub fn resolve_and_load_config_in_dir(base_dir: &Path) -> LoadedConfig {
    let primary_candidates = [
        base_dir.join("Config").join("config.json"),
        base_dir.join("config.json"),
    ];

    for p in &primary_candidates {
        if p.is_file() {
            if let Ok(content) = fs::read_to_string(p) {
                if let Ok(mut cfg) = serde_json::from_str::<RootConfig>(&content) {
                    cfg.sync_databases_from_urls();
                    return LoadedConfig {
                        config: cfg,
                        active_path: p.clone(),
                        config_json_exists: true,
                        loaded_from_example: false,
                    };
                }
            }
        }
    }

    let example_path = base_dir.join("Config").join("config-example.json");
    if example_path.is_file() {
        if let Ok(content) = fs::read_to_string(&example_path) {
            if let Ok(mut cfg) = serde_json::from_str::<RootConfig>(&content) {
                cfg.sync_databases_from_urls();
                return LoadedConfig {
                    config: cfg,
                    active_path: base_dir.join("Config").join("config.json"),
                    config_json_exists: false,
                    loaded_from_example: true,
                };
            }
        }
    }

    let mut default_cfg = RootConfig::default();
    default_cfg.sync_databases_from_urls();
    LoadedConfig {
        config: default_cfg,
        active_path: base_dir.join("Config").join("config.json"),
        config_json_exists: false,
        loaded_from_example: false,
    }
}

pub fn resolve_and_load_config() -> LoadedConfig {
    resolve_and_load_config_in_dir(Path::new("."))
}

pub fn load_config(path_str: &str) -> RootConfig {
    let p = Path::new(path_str);
    if p.is_file() {
        if let Ok(content) = fs::read_to_string(p) {
            if let Ok(mut cfg) = serde_json::from_str::<RootConfig>(&content) {
                cfg.sync_databases_from_urls();
                return cfg;
            }
        }
    }

    let loaded = resolve_and_load_config();
    loaded.config
}

pub fn save_config(path_str: &str, config: &RootConfig) -> io::Result<()> {
    let p = Path::new(path_str);
    if let Some(parent) = p.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let mut normalized = config.clone();
    normalized.sync_databases_urls_from_fields();
    let json = serde_json::to_string_pretty(&normalized)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    fs::write(p, json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_directory(name: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("aion-launcher-{}-{}-{}", name, std::process::id(), unique))
    }

    #[test]
    fn parses_minimal_config_json_with_url_only() {
        let dir = test_directory("minimal-json");
        let cfg_dir = dir.join("Config");
        fs::create_dir_all(&cfg_dir).unwrap();
        let cfg_file = cfg_dir.join("config.json");
        fs::write(
            &cfg_file,
            r#"{
                "database": {
                    "url": "jdbc:mysql://127.0.0.1:3399/aionclassic_cs?serverTimezone=&characterEncoding=UTF-8",
                    "user": "test_user",
                    "password": "test_password"
                }
            }"#,
        )
        .unwrap();

        let loaded = resolve_and_load_config_in_dir(&dir);
        assert!(loaded.config_json_exists);
        assert!(!loaded.loaded_from_example);
        assert_eq!(loaded.config.database.host, "127.0.0.1");
        assert_eq!(loaded.config.database.port, 3399);
        assert_eq!(loaded.config.database.database, "aionclassic_cs");
        assert_eq!(loaded.config.database.user, "test_user");

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn reads_config_example_when_config_json_is_absent_without_creating_config_json() {
        let dir = test_directory("example-only");
        let cfg_dir = dir.join("Config");
        fs::create_dir_all(&cfg_dir).unwrap();
        let example = cfg_dir.join("config-example.json");
        fs::write(
            &example,
            r#"{
                "database": {
                    "url": "jdbc:mysql://127.0.0.1:3306/aionclassic_cs?serverTimezone=&characterEncoding=UTF-8",
                    "user": "LostAcademyGroup",
                    "password": "LostAcademyGroup"
                }
            }"#,
        )
        .unwrap();

        let loaded = resolve_and_load_config_in_dir(&dir);
        assert!(!loaded.config_json_exists);
        assert!(loaded.loaded_from_example);
        assert!(!cfg_dir.join("config.json").exists(), "Não deve criar config.json automaticamente");
        assert_eq!(loaded.config.database.user, "LostAcademyGroup");

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn save_config_synchronizes_jdbc_url_from_fields() {
        let dir = test_directory("save-sync");
        let cfg_file = dir.join("Config").join("config.json");
        let mut cfg = RootConfig::default();
        cfg.database.host = "127.0.0.1".to_string();
        cfg.database.port = 3308;
        cfg.database.database = "aionclassic_cs".to_string();
        save_config(&cfg_file.to_string_lossy(), &cfg).unwrap();

        let reloaded = fs::read_to_string(&cfg_file).unwrap();
        assert!(reloaded.contains("jdbc:mysql://127.0.0.1:3308/aionclassic_cs?"));
        fs::remove_dir_all(dir).unwrap();
    }
}
