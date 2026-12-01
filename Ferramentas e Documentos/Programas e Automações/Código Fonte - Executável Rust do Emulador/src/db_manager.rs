use crate::config::{DatabaseSettings, RootConfig};
use mysql::prelude::*;
use mysql::{Conn, OptsBuilder, Pool, PoolConstraints, PoolOpts, Row};
use parking_lot::{Mutex, RwLock};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

const EMBEDDED_SQL_CS: &str =
    include_str!("../../../../Emulador - Produto Final/ChatServer/sql/aion_cs.sql");
const EMBEDDED_SQL_LS: &str =
    include_str!("../../../../Emulador - Produto Final/LoginServer/sql/aion_ls.sql");
const EMBEDDED_SQL_GS: &str =
    include_str!("../../../../Emulador - Produto Final/GameServer-GameForge/sql/aion_gs.sql");

const MYSQL_CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const MYSQL_IO_TIMEOUT: Duration = Duration::from_secs(5);
const RETRY_COOLDOWN: Duration = Duration::from_secs(10);
const SUMMARY_CACHE_TTL: Duration = Duration::from_secs(30);
const PLAYERS_CACHE_TTL: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbCheckResult {
    pub id: String,
    pub server_name: String,
    pub db_name: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub properties_file: String,
    #[serde(default)]
    pub active_source: String,
    pub connected: bool,
    pub db_exists: bool,
    pub tables_exist: bool,
    pub table_count: usize,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnInfo {
    pub cid: i64,
    pub name: String,
    pub type_name: String,
    pub notnull: bool,
    pub dflt_value: Option<String>,
    pub pk: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableSchema {
    pub db_id: String,
    pub name: String,
    pub row_count: i64,
    pub columns: Vec<ColumnInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseGroup {
    pub id: String,
    pub name: String,
    pub filename: String,
    pub size_bytes: u64,
    pub table_count: usize,
    pub total_rows: i64,
    pub tables: Vec<TableSchema>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableDataResult {
    pub db_id: String,
    pub table: String,
    pub columns: Vec<ColumnInfo>,
    pub pk_columns: Vec<String>,
    pub rows: Vec<HashMap<String, Value>>,
    pub total_rows: i64,
    pub page: usize,
    pub limit: usize,
    pub total_pages: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    pub is_select: bool,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    pub affected_rows: usize,
    pub execution_time_ms: f64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OnlinePlayerInfo {
    pub id: i64,
    pub name: String,
    pub account_name: String,
    pub class_name: String,
    pub race: String,
    pub exp: i64,
}

fn mysql_val_to_json(val: &mysql::Value) -> Value {
    match val {
        mysql::Value::NULL => Value::Null,
        mysql::Value::Bytes(b) => Value::String(String::from_utf8_lossy(b).to_string()),
        mysql::Value::Int(i) => serde_json::json!(i),
        mysql::Value::UInt(u) => serde_json::json!(u),
        mysql::Value::Float(f) => serde_json::json!(f),
        mysql::Value::Double(d) => serde_json::json!(d),
        mysql::Value::Date(y, m, d, h, min, s, _) => {
            Value::String(format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, m, d, h, min, s))
        }
        mysql::Value::Time(is_neg, d, h, min, s, _) => {
            let sign = if *is_neg { "-" } else { "" };
            Value::String(format!("{}{:02}:{:02}:{:02}", sign, d * 24 + (*h as u32), min, s))
        }
    }
}

fn row_get_str(r: &Row, idx: usize) -> Option<String> {
    match r.as_ref(idx) {
        Some(mysql::Value::NULL) | None => None,
        Some(mysql::Value::Bytes(b)) => Some(String::from_utf8_lossy(b).to_string()),
        Some(mysql::Value::Int(i)) => Some(i.to_string()),
        Some(mysql::Value::UInt(u)) => Some(u.to_string()),
        Some(mysql::Value::Float(f)) => Some(f.to_string()),
        Some(mysql::Value::Double(d)) => Some(d.to_string()),
        Some(mysql::Value::Date(y, m, d, h, min, s, _)) => {
            Some(format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, m, d, h, min, s))
        }
        Some(mysql::Value::Time(is_neg, d, h, min, s, _)) => {
            let sign = if *is_neg { "-" } else { "" };
            Some(format!("{}{:02}:{:02}:{:02}", sign, d * 24 + (*h as u32), min, s))
        }
    }
}

fn row_get_str_or_default(r: &Row, idx: usize) -> String {
    row_get_str(r, idx).unwrap_or_default()
}

fn row_get_i64(r: &Row, idx: usize) -> i64 {
    match r.as_ref(idx) {
        Some(mysql::Value::Int(i)) => *i,
        Some(mysql::Value::UInt(u)) => *u as i64,
        Some(mysql::Value::Bytes(b)) => {
            String::from_utf8_lossy(b).trim().parse::<i64>().unwrap_or(0)
        }
        _ => 0,
    }
}

fn compact_pool_opts() -> PoolOpts {
    // 0 idle connections when unused, max 4 connections per DB (avoids 50-60 idle MySQL sessions).
    let constraints = PoolConstraints::new(0, 4).expect("valid pool constraints");
    PoolOpts::default().with_constraints(constraints)
}

fn build_mysql_opts(
    host: &str,
    port: u16,
    user: &str,
    pass: &str,
    db_name: Option<&str>,
) -> OptsBuilder {
    let mut opts = OptsBuilder::new()
        .ip_or_hostname(Some(host))
        .tcp_port(port)
        .user(Some(user))
        .pass(Some(pass))
        .prefer_socket(false)
        .tcp_connect_timeout(Some(MYSQL_CONNECT_TIMEOUT))
        .read_timeout(Some(MYSQL_IO_TIMEOUT))
        .write_timeout(Some(MYSQL_IO_TIMEOUT))
        .pool_opts(compact_pool_opts());
    if let Some(db) = db_name {
        opts = opts.db_name(Some(db));
    }
    opts
}

fn escape_sql_literal(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "''")
}

#[derive(Clone)]
struct DbConnState {
    db_key: String,
    pool: Option<Arc<Pool>>,
    sqlite_fallback_active: bool,
    db_name: String,
    host: String,
    port: u16,
    user: String,
    pass: String,
    properties_file: String,
    active_source: String,
    last_diagnostic: Option<String>,
    last_attempt: Option<Instant>,
}

#[derive(Clone)]
pub struct DbManager {
    state: Arc<RwLock<DbConnState>>,
    fallback_cfg: DatabaseSettings,
    config_json_available: bool,
}

impl DbManager {
    fn infer_db_key(cfg_db: &DatabaseSettings) -> String {
        let lower_db = cfg_db.database.to_ascii_lowercase();
        let lower_prop = cfg_db.properties_file.to_ascii_lowercase();
        if lower_db.contains("_ls") || lower_prop.contains("loginserver") {
            "ls".to_string()
        } else if lower_db.contains("_cs") || lower_prop.contains("chatserver") {
            "cs".to_string()
        } else if lower_db.contains("_gs3") || lower_prop.contains("battleroyale") {
            "battleroyale".to_string()
        } else if lower_db.contains("_gs2") || lower_prop.contains("remake") {
            "remake".to_string()
        } else {
            "gameforge".to_string()
        }
    }

    pub fn is_sqlite_fallback(&self) -> bool {
        self.state.read().sqlite_fallback_active
    }

    pub fn engine_name(&self) -> String {
        if self.state.read().sqlite_fallback_active {
            "SQLite (Fallback HA)".to_string()
        } else {
            "MySQL".to_string()
        }
    }

    pub fn mark_sqlite_fallback(&self, reason: Option<String>) {
        let db_key = self.state.read().db_key.clone();
        if crate::sqlite_fallback::ensure_initialized(&db_key).is_ok() {
            let mut st = self.state.write();
            st.pool = None;
            st.sqlite_fallback_active = true;
            st.active_source = format!(
                "SQLite HA ({})",
                crate::sqlite_fallback::sqlite_filename_for_key(&db_key)
            );
            if let Some(r) = reason {
                st.last_diagnostic = Some(r);
            }
            st.last_attempt = Some(Instant::now());
        }
    }

    pub fn sanitize_error(msg: &str, secret_password: &str) -> String {
        if secret_password.is_empty() {
            return msg.to_string();
        }
        msg.replace(secret_password, "***")
    }

    pub fn db_name(&self) -> String {
        self.state.read().db_name.clone()
    }

    #[allow(dead_code)]
    pub fn active_source(&self) -> String {
        self.state.read().active_source.clone()
    }

    #[allow(dead_code)]
    pub fn last_diagnostic(&self) -> Option<String> {
        self.state.read().last_diagnostic.clone()
    }

    /// Strict parser for `database.properties`.
    /// Never mixes values with `config.json`: requires `database.url` (valid `jdbc:mysql://...`),
    /// non-empty `database.user`, and presence of `database.password`.
    pub fn parse_db_properties_strict(
        content: &str,
    ) -> Result<(String, u16, String, String, String), String> {
        if content.trim().is_empty() {
            return Err("arquivo database.properties está vazio".to_string());
        }

        let mut url: Option<String> = None;
        let mut user: Option<String> = None;
        let mut pass: Option<String> = None;

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('!') {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                let key = k.trim();
                let val = v.trim();
                match key {
                    "database.url" => url = Some(val.to_string()),
                    "database.user" => user = Some(val.to_string()),
                    "database.password" => pass = Some(val.to_string()),
                    _ => {}
                }
            }
        }

        let mut missing = Vec::new();
        if url.as_deref().map(|s| s.is_empty()).unwrap_or(true) {
            missing.push("database.url");
        }
        if user.as_deref().map(|s| s.is_empty()).unwrap_or(true) {
            missing.push("database.user");
        }
        if pass.is_none() {
            missing.push("database.password");
        }
        if !missing.is_empty() {
            return Err(format!(
                "propriedades obrigatórias ausentes ou vazias em database.properties: {}",
                missing.join(", ")
            ));
        }

        let raw_url = url.unwrap();
        let (host, port, db) = DatabaseSettings::parse_jdbc_url(&raw_url).ok_or_else(|| {
            "database.url inválida em database.properties (esperado formato jdbc:mysql://host:porta/banco)"
                .to_string()
        })?;

        Ok((host, port, user.unwrap(), pass.unwrap(), db))
    }

    fn find_properties_path(properties_hint: &str) -> Option<PathBuf> {
        if properties_hint.trim().is_empty() {
            return None;
        }
        let mut candidates = Vec::new();
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                candidates.push(exe_dir.join(properties_hint));
            }
        }
        candidates.push(PathBuf::from(properties_hint));

        for p in candidates {
            if p.is_file() {
                return Some(p);
            }
        }
        None
    }

    fn read_primary_from_properties(
        properties_hint: &str,
    ) -> Result<(String, u16, String, String, String, String), String> {
        let path = Self::find_properties_path(properties_hint).ok_or_else(|| {
            if properties_hint.trim().is_empty() {
                "caminho de database.properties não definido".to_string()
            } else {
                format!("arquivo '{}' não encontrado", properties_hint)
            }
        })?;

        let content = fs::read_to_string(&path)
            .map_err(|e| format!("falha ao ler '{}': {}", path.display(), e))?;
        let (host, port, user, pass, db) = Self::parse_db_properties_strict(&content)?;
        Ok((host, port, user, pass, db, path.to_string_lossy().to_string()))
    }

    fn read_fallback_from_config(
        cfg_db: &DatabaseSettings,
        root_fallback_db: Option<&DatabaseSettings>,
        config_json_available: bool,
    ) -> Result<(String, u16, String, String, String), String> {
        if !config_json_available {
            return Err(
                "arquivo Config/config.json não encontrado. Renomeie Config/config-example.json para Config/config.json e configure suas credenciais MySQL."
                    .to_string(),
            );
        }

        if let Some(params) = cfg_db.resolved_params() {
            return Ok(params);
        }
        if let Some(root_db) = root_fallback_db {
            if let Some(params) = root_db.resolved_params() {
                return Ok(params);
            }
        }
        Err("credenciais incompletas em Config/config.json (url ou host/database/user obrigatórios)".to_string())
    }

    fn normalize_fallback_cfg(
        cfg_db: &DatabaseSettings,
        root_fallback_db: Option<&DatabaseSettings>,
    ) -> DatabaseSettings {
        let mut fallback_effective = cfg_db.clone();
        fallback_effective.sync_from_url();
        if fallback_effective.resolved_params().is_none() {
            if let Some(root_db) = root_fallback_db {
                let mut r = root_db.clone();
                r.sync_from_url();
                if r.resolved_params().is_some() {
                    r.properties_file = cfg_db.properties_file.clone();
                    r.label = cfg_db.label.clone();
                    r.color = cfg_db.color.clone();
                    fallback_effective = r;
                }
            }
        }
        fallback_effective
    }

    /// Zero-I/O lazy constructor: instant (<0.1ms) on startup; actual MySQL fallback connection
    /// happens asynchronously during background warmup or on-demand when queried.
    pub fn new_lazy(
        cfg_db: &DatabaseSettings,
        root_fallback_db: Option<&DatabaseSettings>,
        config_json_available: bool,
    ) -> Self {
        let fallback_effective = Self::normalize_fallback_cfg(cfg_db, root_fallback_db);
        let (fb_host, fb_port, fb_user, fb_pass, fb_db) = fallback_effective
            .resolved_params()
            .unwrap_or_else(|| {
                (
                    fallback_effective.host.clone(),
                    fallback_effective.port,
                    fallback_effective.user.clone(),
                    fallback_effective.password.clone(),
                    fallback_effective.database.clone(),
                )
            });

        let db_key = Self::infer_db_key(&fallback_effective);

        Self {
            state: Arc::new(RwLock::new(DbConnState {
                db_key,
                pool: None,
                sqlite_fallback_active: false,
                db_name: fb_db,
                host: fb_host,
                port: fb_port,
                user: fb_user,
                pass: fb_pass,
                properties_file: cfg_db.properties_file.clone(),
                active_source: "lazy".to_string(),
                last_diagnostic: None,
                last_attempt: None,
            })),
            fallback_cfg: fallback_effective,
            config_json_available,
        }
    }

    pub fn new_lazy_with_key(
        db_key: &str,
        cfg_db: &DatabaseSettings,
        root_fallback_db: Option<&DatabaseSettings>,
        config_json_available: bool,
    ) -> Self {
        let mgr = Self::new_lazy(cfg_db, root_fallback_db, config_json_available);
        mgr.state.write().db_key = db_key.to_string();
        mgr
    }

    /// Eager constructor respecting the exact same priority order as the Java servers:
    /// Attempt 1: `database.properties` -> Attempt 2 (fallback): `Config/config.json` -> Attempt 3: SQLite HA.
    pub fn connect_with_fallback(
        cfg_db: &DatabaseSettings,
        root_fallback_db: Option<&DatabaseSettings>,
        config_json_available: bool,
    ) -> Self {
        let mgr = Self::new_lazy(cfg_db, root_fallback_db, config_json_available);
        let _ = mgr.ensure_connected_internal(true);
        mgr
    }

    pub fn connect_with_fallback_key(
        db_key: &str,
        cfg_db: &DatabaseSettings,
        root_fallback_db: Option<&DatabaseSettings>,
        config_json_available: bool,
    ) -> Self {
        let mgr = Self::new_lazy_with_key(db_key, cfg_db, root_fallback_db, config_json_available);
        let _ = mgr.ensure_connected_internal(true);
        mgr
    }

    pub fn get_pool(&self) -> Option<Arc<Pool>> {
        self.state.read().pool.clone()
    }

    /// Ensures the pool is connected using the strict fallback priority
    /// (`database.properties` -> `Config/config.json` -> local SQLite HA), respecting retry cooldown.
    pub fn ensure_connected(&self) -> Option<Arc<Pool>> {
        self.ensure_connected_internal(false)
    }

    pub fn ensure_connected_force(&self) -> Option<Arc<Pool>> {
        self.ensure_connected_internal(true)
    }

    fn ensure_connected_internal(&self, force: bool) -> Option<Arc<Pool>> {
        let (prop_hint, db_key) = {
            let st = self.state.read();
            if let Some(ref p) = st.pool {
                return Some(p.clone());
            }
            if !force {
                if let Some(last) = st.last_attempt {
                    if last.elapsed() < RETRY_COOLDOWN {
                        return None;
                    }
                }
            }
            (st.properties_file.clone(), st.db_key.clone())
        };

        // Attempt 1: database.properties (executed completely outside any lock)
        let attempt1_err = match Self::read_primary_from_properties(&prop_hint) {
            Ok((host, port, user, pass, db_name, resolved_prop)) => {
                match Self::try_create_pool_result(&host, port, &user, &pass, &db_name) {
                    Ok(pool) => {
                        let was_fallback = self.state.read().sqlite_fallback_active;
                        if was_fallback {
                            eprintln!(
                                "[DbManager] MySQL restabelecido! Retornando automaticamente de SQLite HA para fonte primária (database.properties): {}:{}/{}",
                                host, port, db_name
                            );
                        } else {
                            eprintln!(
                                "[DbManager] Conectado via fonte primária (database.properties): {}:{}/{} (usuário={})",
                                host, port, db_name, user
                            );
                        }
                        let mut st = self.state.write();
                        st.pool = Some(pool.clone());
                        st.sqlite_fallback_active = false;
                        st.db_name = db_name;
                        st.host = host;
                        st.port = port;
                        st.user = user;
                        st.pass = pass;
                        st.properties_file = resolved_prop;
                        st.active_source = "database.properties".to_string();
                        st.last_diagnostic = None;
                        st.last_attempt = Some(Instant::now());
                        return Some(pool);
                    }
                    Err(err) => {
                        let safe_err = Self::sanitize_error(&err, &pass);
                        eprintln!(
                            "[DbManager] Falha na Tentativa 1 (database.properties {}:{}/{}, usuário={}): {}. Acionando fallback para Config/config.json...",
                            host, port, db_name, user, safe_err
                        );
                        safe_err
                    }
                }
            }
            Err(err) => err,
        };

        // Attempt 2: Config/config.json (strictly atomic — never mixes credentials with Attempt 1)
        let attempt2_err = match Self::read_fallback_from_config(
            &self.fallback_cfg,
            None,
            self.config_json_available,
        ) {
            Ok((host, port, user, pass, db_name)) => {
                match Self::try_create_pool_result(&host, port, &user, &pass, &db_name) {
                    Ok(pool) => {
                        let was_fallback = self.state.read().sqlite_fallback_active;
                        if was_fallback {
                            eprintln!(
                                "[DbManager] MySQL restabelecido! Retornando automaticamente de SQLite HA para fallback MySQL (Config/config.json): {}:{}/{}",
                                host, port, db_name
                            );
                        } else {
                            eprintln!(
                                "[DbManager] Conectado via fallback (Config/config.json): {}:{}/{} (usuário={})",
                                host, port, db_name, user
                            );
                        }
                        let mut st = self.state.write();
                        st.pool = Some(pool.clone());
                        st.sqlite_fallback_active = false;
                        st.db_name = db_name;
                        st.host = host;
                        st.port = port;
                        st.user = user;
                        st.pass = pass;
                        st.active_source = "Config/config.json".to_string();
                        st.last_diagnostic = None;
                        st.last_attempt = Some(Instant::now());
                        return Some(pool);
                    }
                    Err(err) => {
                        let safe_err = Self::sanitize_error(&err, &pass);
                        eprintln!(
                            "[DbManager] Falha na Tentativa 2 (Config/config.json {}:{}/{}, usuário={}): {}",
                            host, port, db_name, user, safe_err
                        );
                        safe_err
                    }
                }
            }
            Err(err) => err,
        };

        let full_diag = format!(
            "Falha ao conectar no MySQL em ambas as fontes. Tentativa 1 (database.properties): {} | Tentativa 2 (Config/config.json): {}",
            attempt1_err, attempt2_err
        );

        // Attempt 3: Automatic SQLite HA Local Fallback (keeps probing MySQL every RETRY_COOLDOWN for automatic recovery)
        let sqlite_ok = crate::sqlite_fallback::ensure_initialized(&db_key).is_ok();
        let mut st = self.state.write();
        st.pool = None;
        if sqlite_ok {
            st.sqlite_fallback_active = true;
            st.active_source = format!(
                "SQLite HA ({})",
                crate::sqlite_fallback::sqlite_filename_for_key(&db_key)
            );
        } else {
            st.sqlite_fallback_active = false;
            st.active_source = "none".to_string();
        }
        st.last_diagnostic = Some(full_diag);
        st.last_attempt = Some(Instant::now());
        None
    }

    /// Create a compact MySQL pool (0 idle, max 4) and verify connectivity with fast timeouts.
    fn try_create_pool_result(
        host: &str,
        port: u16,
        user: &str,
        pass: &str,
        db_name: &str,
    ) -> Result<Arc<Pool>, String> {
        if host.trim().is_empty() || user.trim().is_empty() {
            return Err("host ou usuário não informados".to_string());
        }
        let opts = build_mysql_opts(host, port, user, pass, Some(db_name));
        let pool = Pool::new(opts).map_err(|e| Self::sanitize_error(&e.to_string(), pass))?;
        let _conn = pool
            .get_conn()
            .map_err(|e| Self::sanitize_error(&e.to_string(), pass))?;
        Ok(Arc::new(pool))
    }

    /// Connects to MySQL server without selecting a schema using a single lightweight `Conn`
    /// (zero temporary pool allocation/leaks), respecting the exact fallback order:
    /// `database.properties` -> `Config/config.json`.
    fn connect_base_server_with_fallback(
        &self,
    ) -> Result<(Conn, String, u16, String, String, String, String), String> {
        let prop_file = self.state.read().properties_file.clone();

        // Attempt 1: database.properties
        let attempt1_err = match Self::read_primary_from_properties(&prop_file) {
            Ok((host, port, user, pass, db_name, _)) => {
                let opts = build_mysql_opts(&host, port, &user, &pass, None);
                match Conn::new(opts) {
                    Ok(conn) => {
                        return Ok((
                            conn,
                            host,
                            port,
                            user,
                            pass,
                            db_name,
                            "database.properties".to_string(),
                        ));
                    }
                    Err(e) => Self::sanitize_error(&e.to_string(), &pass),
                }
            }
            Err(e) => e,
        };

        // Attempt 2: Config/config.json
        let attempt2_err = match Self::read_fallback_from_config(
            &self.fallback_cfg,
            None,
            self.config_json_available,
        ) {
            Ok((host, port, user, pass, db_name)) => {
                let opts = build_mysql_opts(&host, port, &user, &pass, None);
                match Conn::new(opts) {
                    Ok(conn) => {
                        return Ok((
                            conn,
                            host,
                            port,
                            user,
                            pass,
                            db_name,
                            "Config/config.json".to_string(),
                        ));
                    }
                    Err(e) => Self::sanitize_error(&e.to_string(), &pass),
                }
            }
            Err(e) => e,
        };

        Err(format!(
            "Tentativa 1 (database.properties): {} | Tentativa 2 (Config/config.json): {}",
            attempt1_err, attempt2_err
        ))
    }

    /// Check if connection to MySQL works, if database exists, and count of tables.
    pub fn check_status(&self, id: &str, server_name: &str) -> DbCheckResult {
        let snap = self.state.read().clone();
        let mut res = DbCheckResult {
            id: id.to_string(),
            server_name: server_name.to_string(),
            db_name: snap.db_name,
            host: snap.host,
            port: snap.port,
            user: snap.user,
            password: String::new(),
            properties_file: snap.properties_file,
            active_source: snap.active_source,
            connected: false,
            db_exists: false,
            tables_exist: false,
            table_count: 0,
            error: None,
        };

        let (mut conn, host, port, user, _pass, db_name, active_src) =
            match self.connect_base_server_with_fallback() {
                Ok(v) => v,
                Err(e) => {
                    // Automatic SQLite HA fallback status when MySQL is unreachable
                    let db_key = snap.db_key.clone();
                    let (sq_ok, sq_tables, _sq_rows) = crate::sqlite_fallback::get_summary(&db_key);
                    if sq_ok {
                        self.mark_sqlite_fallback(Some(e.clone()));
                        res.active_source = format!(
                            "SQLite HA ({})",
                            crate::sqlite_fallback::sqlite_filename_for_key(&db_key)
                        );
                        res.connected = true;
                        res.db_exists = true;
                        res.tables_exist = sq_tables > 0;
                        res.table_count = sq_tables;
                        res.error = Some(format!(
                            "MySQL offline — operando em fallback automático SQLite HA (reconexão automática ativa). Detalhe: {}",
                            e
                        ));
                    } else {
                        res.active_source = "none".to_string();
                        res.error = Some(e);
                    }
                    return res;
                }
            };

        res.host = host;
        res.port = port;
        res.user = user;
        res.db_name = db_name.clone();
        res.active_source = active_src;
        res.connected = true;

        let safe_db = escape_sql_literal(&db_name);
        let check_db_sql = format!(
            "SELECT SCHEMA_NAME FROM INFORMATION_SCHEMA.SCHEMATA WHERE SCHEMA_NAME = '{}'",
            safe_db
        );
        match conn.query_first::<String, _>(&check_db_sql) {
            Ok(Some(_)) => {
                res.db_exists = true;
            }
            Ok(None) => {
                res.db_exists = false;
                return res;
            }
            Err(e) => {
                res.error = Some(format!("Erro ao checar database: {}", e));
                return res;
            }
        }

        let count_tables_sql = format!(
            "SELECT COUNT(*) FROM INFORMATION_SCHEMA.TABLES WHERE TABLE_SCHEMA = '{}'",
            safe_db
        );
        match conn.query_first::<i64, _>(&count_tables_sql) {
            Ok(Some(count)) => {
                let cnt = count.max(0) as usize;
                res.table_count = cnt;
                res.tables_exist = cnt > 0;
            }
            Ok(None) => {
                res.table_count = 0;
                res.tables_exist = false;
            }
            Err(e) => {
                res.error = Some(format!("Erro ao contar tabelas: {}", e));
            }
        }

        res
    }

    /// Automatically create database and tables from SQL template
    pub fn create_database_and_tables(&self, id: &str) -> Result<usize, String> {
        let (mut conn, host, port, user, pass, db_name, active_src) =
            self.connect_base_server_with_fallback()?;

        let create_db_sql = format!(
            "CREATE DATABASE IF NOT EXISTS `{}` DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;",
            db_name
        );
        conn.query_drop(&create_db_sql)
            .map_err(|e| format!("Erro ao criar database '{}': {}", db_name, e))?;

        let db_pool = Self::try_create_pool_result(&host, port, &user, &pass, &db_name)
            .map_err(|e| {
                format!(
                    "Erro ao conectar ao novo banco '{}' ({}): {}",
                    db_name, active_src, e
                )
            })?;
        let mut db_conn = db_pool.get_conn().map_err(|e| {
            format!(
                "Erro de sessão no novo banco '{}': {}",
                db_name,
                Self::sanitize_error(&e.to_string(), &pass)
            )
        })?;

        let sql_content = Self::load_sql_content(id)?;
        let statements = Self::split_sql_statements(&sql_content);
        let mut created_count = 0;

        for stmt in statements {
            let s = stmt.trim();
            if s.is_empty() {
                continue;
            }
            if let Err(e) = db_conn.query_drop(s) {
                eprintln!(
                    "[DbManager] Aviso ao executar SQL na criação ({}): {}",
                    db_name, e
                );
            } else if s.len() >= 12 && s[..12].eq_ignore_ascii_case("CREATE TABLE") {
                created_count += 1;
            }
        }

        {
            let mut st = self.state.write();
            st.pool = Some(db_pool);
            st.host = host;
            st.port = port;
            st.user = user;
            st.pass = pass;
            st.db_name = db_name.clone();
            st.active_source = active_src.clone();
            st.last_diagnostic = None;
            st.last_attempt = Some(Instant::now());
        }

        eprintln!(
            "[DbManager] Banco '{}' criado com sucesso via {}! Tabelas criadas: {}",
            db_name, active_src, created_count
        );

        Ok(created_count)
    }

    fn load_sql_content(id: &str) -> Result<String, String> {
        let (file_name, srv_folder, embedded) = match id {
            "cs" | "chat" => ("aion_cs.sql", "ChatServer", EMBEDDED_SQL_CS),
            "ls" | "login" => ("aion_ls.sql", "LoginServer", EMBEDDED_SQL_LS),
            _ => ("aion_gs.sql", "GameServer-GameForge", EMBEDDED_SQL_GS),
        };

        let mut candidates = Vec::new();
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                candidates.push(exe_dir.join(srv_folder).join("sql").join(file_name));
                candidates.push(exe_dir.join("sql").join(file_name));
            }
        }
        candidates.push(PathBuf::from(srv_folder).join("sql").join(file_name));
        candidates.push(PathBuf::from("sql").join(file_name));

        for p in &candidates {
            if let Ok(content) = fs::read_to_string(p) {
                if !content.trim().is_empty() {
                    return Ok(content);
                }
            }
        }

        Ok(embedded.to_string())
    }

    fn split_sql_statements(sql: &str) -> Vec<String> {
        let mut stmts = Vec::new();
        let mut cur = String::new();
        let mut in_single_quote = false;
        let mut in_double_quote = false;
        let mut in_backtick = false;
        let mut in_line_comment = false;
        let mut in_block_comment = false;
        let chars: Vec<char> = sql.chars().collect();
        let len = chars.len();
        let mut i = 0;

        while i < len {
            let c = chars[i];
            let next_c = if i + 1 < len { Some(chars[i + 1]) } else { None };

            if in_line_comment {
                if c == '\n' {
                    in_line_comment = false;
                }
                i += 1;
                continue;
            }

            if in_block_comment {
                if c == '*' && next_c == Some('/') {
                    in_block_comment = false;
                    i += 2;
                    continue;
                }
                i += 1;
                continue;
            }

            if in_single_quote {
                cur.push(c);
                if c == '\\' && i + 1 < len {
                    i += 1;
                    cur.push(chars[i]);
                } else if c == '\'' {
                    in_single_quote = false;
                }
                i += 1;
                continue;
            }

            if in_double_quote {
                cur.push(c);
                if c == '\\' && i + 1 < len {
                    i += 1;
                    cur.push(chars[i]);
                } else if c == '"' {
                    in_double_quote = false;
                }
                i += 1;
                continue;
            }

            if in_backtick {
                cur.push(c);
                if c == '`' {
                    in_backtick = false;
                }
                i += 1;
                continue;
            }

            if c == '-' && next_c == Some('-') {
                in_line_comment = true;
                i += 2;
                continue;
            }
            if c == '/' && next_c == Some('*') {
                in_block_comment = true;
                i += 2;
                continue;
            }
            if c == '#' {
                in_line_comment = true;
                i += 1;
                continue;
            }

            if c == '\'' {
                in_single_quote = true;
                cur.push(c);
                i += 1;
                continue;
            }
            if c == '"' {
                in_double_quote = true;
                cur.push(c);
                i += 1;
                continue;
            }
            if c == '`' {
                in_backtick = true;
                cur.push(c);
                i += 1;
                continue;
            }

            if c == ';' {
                let trimmed = cur.trim();
                if !trimmed.is_empty() {
                    stmts.push(trimmed.to_string());
                }
                cur.clear();
                i += 1;
                continue;
            }

            cur.push(c);
            i += 1;
        }

        let trimmed = cur.trim();
        if !trimmed.is_empty() {
            stmts.push(trimmed.to_string());
        }

        stmts
    }

    /// Ultra-fast summary via `information_schema.TABLES` (~1ms, zero InnoDB full table scans).
    /// Automatically probes MySQL recovery and serves local SQLite HA when MySQL is unavailable.
    pub fn get_summary(&self) -> (bool, usize, i64) {
        let pool_opt = self.ensure_connected();
        let (db_name, db_key, is_sqlite) = {
            let st = self.state.read();
            (st.db_name.clone(), st.db_key.clone(), st.sqlite_fallback_active)
        };

        if let Some(pool) = pool_opt {
            if let Ok(mut conn) = pool.get_conn() {
                let safe_db = escape_sql_literal(&db_name);
                let query = format!(
                    "SELECT COUNT(*), COALESCE(SUM(COALESCE(TABLE_ROWS, 0)), 0) \
                     FROM information_schema.TABLES WHERE TABLE_SCHEMA = '{}'",
                    safe_db
                );
                match conn.query_first::<Row, _>(&query) {
                    Ok(Some(row)) => {
                        let tables = row_get_i64(&row, 0).max(0) as usize;
                        let rows = row_get_i64(&row, 1).max(0);
                        return (true, tables, rows);
                    }
                    Ok(None) => return (true, 0, 0),
                    Err(e) => {
                        self.mark_sqlite_fallback(Some(format!("MySQL desconectado: {}", e)));
                    }
                }
            } else {
                self.mark_sqlite_fallback(Some("Conexão MySQL perdida em execução".to_string()));
            }
        }

        if is_sqlite || self.is_sqlite_fallback() {
            return crate::sqlite_fallback::get_summary(&db_key);
        }
        (false, 0, 0)
    }

    /// Fast metadata-driven schema inspection (connects lazily on-demand when Database Studio opens,
    /// falling back seamlessly to SQLite HA when MySQL is unavailable).
    pub fn get_all_databases_schema(&self) -> Result<Vec<DatabaseGroup>, String> {
        let pool = match self.ensure_connected() {
            Some(p) => p,
            None => {
                let (db_key, is_sq) = {
                    let st = self.state.read();
                    (st.db_key.clone(), st.sqlite_fallback_active)
                };
                if is_sq {
                    return crate::sqlite_fallback::get_database_schema(&db_key);
                }
                let st = self.state.read();
                return Err(format!(
                    "Conexão MySQL ({}:{}) não configurada ou inativa.",
                    st.host, st.port
                ));
            }
        };

        let (db_name, host, port, user) = {
            let st = self.state.read();
            (st.db_name.clone(), st.host.clone(), st.port, st.user.clone())
        };

        let mut conn = pool
            .get_conn()
            .map_err(|e| format!("Erro MySQL ao conectar: {}", e))?;

        let safe_db = escape_sql_literal(&db_name);

        // 1. Single fast metadata query for all tables & row counts (eliminates 80+ table full scans)
        let tbl_query = format!(
            "SELECT TABLE_NAME, COALESCE(TABLE_ROWS, 0) \
             FROM information_schema.TABLES \
             WHERE TABLE_SCHEMA = '{}' \
             ORDER BY TABLE_NAME",
            safe_db
        );
        let tbl_rows: Vec<Row> = conn.query(&tbl_query).unwrap_or_default();

        // 2. Single fast metadata query for all columns
        let cols_query = format!(
            "SELECT TABLE_NAME, COLUMN_NAME, DATA_TYPE, IS_NULLABLE, COLUMN_KEY, COLUMN_DEFAULT \
             FROM information_schema.COLUMNS \
             WHERE TABLE_SCHEMA = '{}' \
             ORDER BY TABLE_NAME, ORDINAL_POSITION",
            safe_db
        );
        let col_rows: Vec<Row> = conn.query(&cols_query).unwrap_or_default();

        let mut cols_by_table: HashMap<String, Vec<ColumnInfo>> = HashMap::new();
        for r in col_rows {
            let tbl_name = row_get_str_or_default(&r, 0);
            let col_name = row_get_str_or_default(&r, 1);
            let type_name = row_get_str_or_default(&r, 2);
            let null_str = row_get_str_or_default(&r, 3);
            let key_str = row_get_str_or_default(&r, 4);
            let dflt_val = row_get_str(&r, 5);

            let list = cols_by_table.entry(tbl_name).or_default();
            let cid = list.len() as i64;
            list.push(ColumnInfo {
                cid,
                name: col_name,
                type_name,
                notnull: null_str.eq_ignore_ascii_case("NO"),
                dflt_value: dflt_val,
                pk: key_str.to_uppercase().contains("PRI"),
            });
        }

        let mut table_schemas = Vec::with_capacity(tbl_rows.len());
        let mut total_rows = 0i64;

        for r in tbl_rows {
            let tbl_name = row_get_str_or_default(&r, 0);
            let row_count = row_get_i64(&r, 1).max(0);
            total_rows += row_count;
            let columns = cols_by_table.remove(&tbl_name).unwrap_or_default();

            table_schemas.push(TableSchema {
                db_id: db_name.clone(),
                name: tbl_name,
                row_count,
                columns,
            });
        }

        Ok(vec![DatabaseGroup {
            id: db_name.clone(),
            name: format!("MySQL: {}@{}:{}", user, host, port),
            filename: db_name,
            size_bytes: 0,
            table_count: table_schemas.len(),
            total_rows,
            tables: table_schemas,
        }])
    }

    pub fn get_table_data(
        &self,
        _db_id: Option<&str>,
        table: &str,
        page: usize,
        limit: usize,
        _search: Option<&str>,
        _sort_col: Option<&str>,
        _sort_order: Option<&str>,
    ) -> Result<TableDataResult, String> {
        let pool = match self.ensure_connected() {
            Some(p) => p,
            None => {
                let (db_key, is_sq) = {
                    let st = self.state.read();
                    (st.db_key.clone(), st.sqlite_fallback_active)
                };
                if is_sq {
                    return crate::sqlite_fallback::get_table_data(&db_key, table, page, limit);
                }
                return Err("Conexão MySQL inativa".to_string());
            }
        };

        let mut conn = pool
            .get_conn()
            .map_err(|e| format!("Erro de conexão: {}", e))?;

        let cols_query = format!("SHOW COLUMNS FROM `{}`", table);
        let cols_rows: Vec<Row> = conn.query(&cols_query).map_err(|e| e.to_string())?;

        let mut columns = Vec::new();
        let mut pk_columns = Vec::new();

        for (idx, r) in cols_rows.iter().enumerate() {
            let col_name = row_get_str_or_default(r, 0);
            let type_name = row_get_str_or_default(r, 1);
            let null_str = row_get_str_or_default(r, 2);
            let key_str = row_get_str_or_default(r, 3);
            let dflt_val = row_get_str(r, 4);
            let is_pk = key_str.to_uppercase().contains("PRI");

            if is_pk {
                pk_columns.push(col_name.clone());
            }

            columns.push(ColumnInfo {
                cid: idx as i64,
                name: col_name,
                type_name,
                notnull: null_str.eq_ignore_ascii_case("NO"),
                dflt_value: dflt_val,
                pk: is_pk,
            });
        }

        let count_query = format!("SELECT COUNT(*) FROM `{}`", table);
        let count_row: Option<Row> = conn.query_first(&count_query).unwrap_or(None);
        let total_rows = count_row.map(|r| row_get_i64(&r, 0)).unwrap_or(0);

        let safe_limit = limit.max(1);
        let offset = page.saturating_sub(1) * safe_limit;
        let data_query = format!("SELECT * FROM `{}` LIMIT {}, {}", table, offset, safe_limit);
        let rows_data: Vec<Row> = conn.query(&data_query).map_err(|e| e.to_string())?;

        let mut rows = Vec::with_capacity(rows_data.len());
        for r in rows_data {
            let mut row_map = HashMap::new();
            for (idx, col) in columns.iter().enumerate() {
                let json_val = if let Some(val) = r.as_ref(idx) {
                    mysql_val_to_json(val)
                } else {
                    Value::Null
                };
                row_map.insert(col.name.clone(), json_val);
            }
            rows.push(row_map);
        }

        let total_pages = if total_rows == 0 {
            1
        } else {
            ((total_rows as usize) + safe_limit - 1) / safe_limit
        };

        Ok(TableDataResult {
            db_id: self.db_name(),
            table: table.to_string(),
            columns,
            pk_columns,
            rows,
            total_rows,
            page,
            limit: safe_limit,
            total_pages,
        })
    }

    pub fn insert_row(
        &self,
        _db_id: Option<&str>,
        table: &str,
        data: &HashMap<String, Value>,
    ) -> Result<u64, String> {
        let pool = self
            .ensure_connected()
            .ok_or_else(|| "MySQL inativo (modo SQLite HA em somente leitura no Studio até reconciliação)".to_string())?;

        let mut conn = pool.get_conn().map_err(|e| e.to_string())?;

        let keys: Vec<&String> = data.keys().collect();
        let cols = keys
            .iter()
            .map(|k| format!("`{}`", k))
            .collect::<Vec<_>>()
            .join(", ");
        let vals = keys
            .iter()
            .map(|k| match data.get(*k) {
                Some(Value::String(s)) => format!("'{}'", s.replace('\'', "''")),
                Some(Value::Number(n)) => n.to_string(),
                Some(Value::Bool(b)) => {
                    if *b {
                        "1".to_string()
                    } else {
                        "0".to_string()
                    }
                }
                _ => "NULL".to_string(),
            })
            .collect::<Vec<_>>()
            .join(", ");

        let sql = format!("INSERT INTO `{}` ({}) VALUES ({})", table, cols, vals);
        conn.query_drop(&sql).map_err(|e| e.to_string())?;
        Ok(conn.last_insert_id())
    }

    pub fn update_row(
        &self,
        _db_id: Option<&str>,
        table: &str,
        pk: &HashMap<String, Value>,
        updates: &HashMap<String, Value>,
    ) -> Result<usize, String> {
        let pool = self
            .ensure_connected()
            .ok_or_else(|| "MySQL inativo (modo SQLite HA em somente leitura no Studio até reconciliação)".to_string())?;

        let mut conn = pool.get_conn().map_err(|e| e.to_string())?;

        let sets = updates
            .iter()
            .map(|(k, v)| {
                let val = match v {
                    Value::String(s) => format!("'{}'", s.replace('\'', "''")),
                    Value::Number(n) => n.to_string(),
                    Value::Bool(b) => {
                        if *b {
                            "1".to_string()
                        } else {
                            "0".to_string()
                        }
                    }
                    _ => "NULL".to_string(),
                };
                format!("`{}` = {}", k, val)
            })
            .collect::<Vec<_>>()
            .join(", ");

        let wheres = pk
            .iter()
            .map(|(k, v)| {
                let val = match v {
                    Value::String(s) => format!("'{}'", s.replace('\'', "''")),
                    Value::Number(n) => n.to_string(),
                    _ => "NULL".to_string(),
                };
                format!("`{}` = {}", k, val)
            })
            .collect::<Vec<_>>()
            .join(" AND ");

        let sql = format!("UPDATE `{}` SET {} WHERE {}", table, sets, wheres);
        conn.query_drop(&sql).map_err(|e| e.to_string())?;
        Ok(conn.affected_rows() as usize)
    }

    pub fn delete_row(
        &self,
        _db_id: Option<&str>,
        table: &str,
        pk: &HashMap<String, Value>,
    ) -> Result<usize, String> {
        let pool = self
            .ensure_connected()
            .ok_or_else(|| "MySQL inativo (modo SQLite HA em somente leitura no Studio até reconciliação)".to_string())?;

        let mut conn = pool.get_conn().map_err(|e| e.to_string())?;

        let wheres = pk
            .iter()
            .map(|(k, v)| {
                let val = match v {
                    Value::String(s) => format!("'{}'", s.replace('\'', "''")),
                    Value::Number(n) => n.to_string(),
                    _ => "NULL".to_string(),
                };
                format!("`{}` = {}", k, val)
            })
            .collect::<Vec<_>>()
            .join(" AND ");

        let sql = format!("DELETE FROM `{}` WHERE {}", table, wheres);
        conn.query_drop(&sql).map_err(|e| e.to_string())?;
        Ok(conn.affected_rows() as usize)
    }

    pub fn truncate_table(&self, _db_id: Option<&str>, table: &str) -> Result<(), String> {
        let pool = self
            .ensure_connected()
            .ok_or_else(|| "MySQL inativo (modo SQLite HA em somente leitura no Studio até reconciliação)".to_string())?;

        let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
        let _ = conn.query_drop("SET FOREIGN_KEY_CHECKS = 0");
        if conn.query_drop(format!("DELETE FROM `{}`", table)).is_err() {
            let _ = conn.query_drop(format!("TRUNCATE TABLE `{}`", table));
        }
        let _ = conn.query_drop("SET FOREIGN_KEY_CHECKS = 1");
        Ok(())
    }

    pub fn clean_all_tables(&self) -> Result<Vec<String>, String> {
        let pool = self
            .ensure_connected()
            .ok_or_else(|| "MySQL inativo (modo SQLite HA em somente leitura no Studio até reconciliação)".to_string())?;

        let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
        let tables: Vec<String> = conn.query("SHOW TABLES").map_err(|e| e.to_string())?;
        if tables.is_empty() {
            return Ok(Vec::new());
        }

        let _ = conn.query_drop("SET FOREIGN_KEY_CHECKS = 0");
        for t in &tables {
            if conn.query_drop(format!("DELETE FROM `{}`", t)).is_err() {
                let _ = conn.query_drop(format!("TRUNCATE TABLE `{}`", t));
            }
        }
        let _ = conn.query_drop("SET FOREIGN_KEY_CHECKS = 1");

        Ok(tables)
    }

    pub fn execute_query(&self, _db_id: Option<&str>, sql: &str) -> Result<QueryResult, String> {
        let pool = match self.ensure_connected() {
            Some(p) => p,
            None => {
                let (db_key, is_sq) = {
                    let st = self.state.read();
                    (st.db_key.clone(), st.sqlite_fallback_active)
                };
                if is_sq {
                    return crate::sqlite_fallback::execute_query(&db_key, sql);
                }
                return Err("Conexão MySQL inativa".to_string());
            }
        };

        let mut conn = pool
            .get_conn()
            .map_err(|e| format!("Erro de conexão: {}", e))?;
        let start = Instant::now();
        let trimmed = sql.trim();
        let upper_prefix = trimmed.chars().take(10).collect::<String>().to_uppercase();
        let is_select = upper_prefix.starts_with("SELECT")
            || upper_prefix.starts_with("SHOW")
            || upper_prefix.starts_with("DESCRIBE");

        if is_select {
            let rows: Vec<Row> = conn.query(trimmed).map_err(|e| e.to_string())?;
            let duration = start.elapsed().as_secs_f64() * 1000.0;

            let mut columns = Vec::new();
            let mut result_rows = Vec::with_capacity(rows.len());

            if let Some(first) = rows.first() {
                for col in first.columns_ref() {
                    columns.push(col.name_str().to_string());
                }
            }

            for r in rows {
                let mut row_vals = Vec::with_capacity(columns.len());
                for idx in 0..columns.len() {
                    let json_val = if let Some(val) = r.as_ref(idx) {
                        mysql_val_to_json(val)
                    } else {
                        Value::Null
                    };
                    row_vals.push(json_val);
                }
                result_rows.push(row_vals);
            }

            Ok(QueryResult {
                is_select: true,
                columns,
                rows: result_rows,
                affected_rows: 0,
                execution_time_ms: duration,
                error: None,
            })
        } else {
            conn.query_drop(trimmed).map_err(|e| e.to_string())?;
            let duration = start.elapsed().as_secs_f64() * 1000.0;
            let affected = conn.affected_rows() as usize;

            Ok(QueryResult {
                is_select: false,
                columns: Vec::new(),
                rows: Vec::new(),
                affected_rows: affected,
                execution_time_ms: duration,
                error: None,
            })
        }
    }

    pub fn get_online_players(&self) -> Vec<OnlinePlayerInfo> {
        let pool = match self.get_pool() {
            Some(p) => p,
            None => {
                let (db_key, is_sq) = {
                    let st = self.state.read();
                    (st.db_key.clone(), st.sqlite_fallback_active)
                };
                if is_sq {
                    return crate::sqlite_fallback::get_online_players(&db_key);
                }
                return Vec::new();
            }
        };

        let mut conn = match pool.get_conn() {
            Ok(c) => c,
            Err(_) => {
                let db_key = self.state.read().db_key.clone();
                return crate::sqlite_fallback::get_online_players(&db_key);
            }
        };

        let query = "SELECT id, name, account_name, player_class, race, exp \
                     FROM players WHERE online = 1 ORDER BY last_online DESC LIMIT 100";
        let rows: Vec<Row> = conn.query(query).unwrap_or_default();

        let mut list = Vec::with_capacity(rows.len());
        for r in rows {
            list.push(OnlinePlayerInfo {
                id: row_get_i64(&r, 0),
                name: row_get_str_or_default(&r, 1),
                account_name: row_get_str_or_default(&r, 2),
                class_name: row_get_str_or_default(&r, 3),
                race: row_get_str_or_default(&r, 4),
                exp: row_get_i64(&r, 5),
            });
        }
        list
    }
}

// ---------------------------------------------------------------------------
// DbManagerMulti — High-Performance Lazy Multi-DB Manager
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseSummary {
    pub id: String,
    pub label: String,
    pub color: String,
    pub is_connected: bool,
    pub engine: String,
    pub host: String,
    pub port: u16,
    pub db_name: String,
    pub user: String,
    #[serde(default)]
    pub active_source: String,
    pub total_tables: usize,
    pub total_rows: i64,
}

#[derive(Clone)]
pub struct DbManagerMulti {
    managers: Arc<RwLock<HashMap<String, DbManager>>>,
    fallback_default: Arc<RwLock<DbManager>>,
    summary_cache: Arc<Mutex<Option<(Instant, Vec<DatabaseSummary>)>>>,
    players_cache: Arc<Mutex<(Option<Instant>, Vec<OnlinePlayerInfo>)>>,
}

impl DbManagerMulti {
    fn build_managers_map(
        databases: &HashMap<String, DatabaseSettings>,
        root_fallback_db: Option<&DatabaseSettings>,
        config_json_available: bool,
        eager: bool,
    ) -> (HashMap<String, DbManager>, DbManager) {
        let default_db = DatabaseSettings::default();
        let make = |key: &str, cfg: &DatabaseSettings| {
            if eager {
                DbManager::connect_with_fallback_key(key, cfg, root_fallback_db, config_json_available)
            } else {
                DbManager::new_lazy_with_key(key, cfg, root_fallback_db, config_json_available)
            }
        };

        let mut managers = HashMap::new();
        for (k, v) in databases {
            managers.insert(k.clone(), make(k, v));
        }

        let gs = managers
            .get("gameforge")
            .or_else(|| managers.get("gs"))
            .cloned()
            .unwrap_or_else(|| make("gameforge", databases.get("gs").unwrap_or(&default_db)));

        let ls = managers
            .get("ls")
            .cloned()
            .unwrap_or_else(|| make("ls", databases.get("ls").unwrap_or(&default_db)));

        let cs = managers
            .get("cs")
            .cloned()
            .unwrap_or_else(|| make("cs", databases.get("cs").unwrap_or(&default_db)));

        managers.entry("gs".to_string()).or_insert_with(|| gs.clone());
        managers.entry("ls".to_string()).or_insert_with(|| ls.clone());
        managers.entry("cs".to_string()).or_insert_with(|| cs.clone());

        (managers, gs)
    }

    /// Zero-blocking lazy constructor for fast launcher boot (<1ms).
    pub fn new_lazy(
        databases: &HashMap<String, DatabaseSettings>,
        root_fallback_db: Option<&DatabaseSettings>,
        config_json_available: bool,
    ) -> Self {
        let (managers, default_gs) =
            Self::build_managers_map(databases, root_fallback_db, config_json_available, false);
        Self {
            managers: Arc::new(RwLock::new(managers)),
            fallback_default: Arc::new(RwLock::new(default_gs)),
            summary_cache: Arc::new(Mutex::new(None)),
            players_cache: Arc::new(Mutex::new((None, Vec::new()))),
        }
    }

    #[allow(dead_code)]
    pub fn new(
        databases: &HashMap<String, DatabaseSettings>,
        root_fallback_db: Option<&DatabaseSettings>,
        config_json_available: bool,
    ) -> Self {
        let (managers, default_gs) =
            Self::build_managers_map(databases, root_fallback_db, config_json_available, true);
        Self {
            managers: Arc::new(RwLock::new(managers)),
            fallback_default: Arc::new(RwLock::new(default_gs)),
            summary_cache: Arc::new(Mutex::new(None)),
            players_cache: Arc::new(Mutex::new((None, Vec::new()))),
        }
    }

    /// Hot-reloads database definitions when `Config/config.json` changes at runtime.
    pub fn reload_from_config(
        &self,
        databases: &HashMap<String, DatabaseSettings>,
        root_fallback_db: Option<&DatabaseSettings>,
        config_json_available: bool,
    ) {
        let (new_map, new_default) =
            Self::build_managers_map(databases, root_fallback_db, config_json_available, false);
        *self.managers.write() = new_map;
        *self.fallback_default.write() = new_default;
        self.invalidate_summary_cache();
        *self.players_cache.lock() = (None, Vec::new());
    }

    /// Connects ONLY databases belonging to enabled servers in parallel so startup stays instant
    /// and disabled GameServers consume zero MySQL connections.
    pub fn warm_enabled_databases(&self, config: &RootConfig) {
        let mut target_keys = HashSet::new();
        for srv_key in config.ordered_server_keys(true) {
            target_keys.insert(config.resolve_server_db_key(&srv_key));
        }

        let to_warm: Vec<DbManager> = {
            let map = self.managers.read();
            target_keys
                .into_iter()
                .filter_map(|k| map.get(&k).cloned())
                .collect()
        };

        let handles: Vec<_> = to_warm
            .into_iter()
            .map(|mgr| {
                std::thread::spawn(move || {
                    let _ = mgr.ensure_connected();
                })
            })
            .collect();

        for h in handles {
            let _ = h.join();
        }

        self.invalidate_summary_cache();
    }

    pub fn invalidate_summary_cache(&self) {
        *self.summary_cache.lock() = None;
    }

    /// Non-blocking snapshot of cached DB summaries (never runs network I/O on `/api/metrics`).
    pub fn get_cached_summaries(&self) -> Vec<DatabaseSummary> {
        if let Some((_, ref summaries)) = *self.summary_cache.lock() {
            return summaries.clone();
        }
        self.build_passive_summaries()
    }

    fn build_passive_summaries(&self) -> Vec<DatabaseSummary> {
        let map = self.managers.read();
        let mut keys: Vec<String> = map.keys().cloned().collect();
        keys.sort();
        let mut list = Vec::new();
        for k in keys {
            if k == "gs" && map.contains_key("gameforge") {
                continue;
            }
            if let Some(mgr) = map.get(&k) {
                let st = mgr.state.read();
                let (label, color) = Self::db_display_meta(&k, &st.db_name);
                let engine = if st.sqlite_fallback_active {
                    "SQLite (Fallback HA)".to_string()
                } else {
                    "MySQL".to_string()
                };
                list.push(DatabaseSummary {
                    id: k,
                    label,
                    color,
                    is_connected: st.pool.is_some() || st.sqlite_fallback_active,
                    engine,
                    host: st.host.clone(),
                    port: st.port,
                    db_name: st.db_name.clone(),
                    user: st.user.clone(),
                    active_source: st.active_source.clone(),
                    total_tables: 0,
                    total_rows: 0,
                });
            }
        }
        list
    }

    fn db_display_meta(id: &str, db_name: &str) -> (String, String) {
        let label = match id {
            "cs" => "Chat Server (CS)".to_string(),
            "ls" => "Login Server (LS)".to_string(),
            "gameforge" => "GameForge (GSID 1)".to_string(),
            "remake" => "Remake (GSID 2)".to_string(),
            "battleroyale" => "BattleRoyale (GSID 3)".to_string(),
            _ => db_name.to_string(),
        };
        let color = match id {
            "cs" => "#00CED1",
            "ls" => "#FFD700",
            "gameforge" | "gs" => "#38bdf8",
            "remake" => "#10b981",
            "battleroyale" => "#f97316",
            _ => "#3b82f6",
        };
        (label, color.to_string())
    }

    /// Refreshes summaries for all configured databases (cached for 30s).
    pub fn get_all_summaries(&self) -> Vec<DatabaseSummary> {
        {
            let cache = self.summary_cache.lock();
            if let Some((instant, ref summaries)) = *cache {
                if instant.elapsed() < SUMMARY_CACHE_TTL {
                    return summaries.clone();
                }
            }
        }

        let entries: Vec<(String, DbManager)> = {
            let map = self.managers.read();
            let has_gf = map.contains_key("gameforge");
            let mut keys: Vec<String> = map.keys().cloned().collect();
            keys.sort();
            keys.into_iter()
                .filter(|k| !(k == "gs" && has_gf))
                .filter_map(|k| map.get(&k).cloned().map(|m| (k, m)))
                .collect()
        };

        let mut list = Vec::with_capacity(entries.len());
        for (k, mgr) in entries {
            let (connected, tables, rows) = mgr.get_summary();
            let engine = mgr.engine_name();
            let st = mgr.state.read();
            let (label, color) = Self::db_display_meta(&k, &st.db_name);
            list.push(DatabaseSummary {
                id: k,
                label,
                color,
                is_connected: connected,
                engine,
                host: st.host.clone(),
                port: st.port,
                db_name: st.db_name.clone(),
                user: st.user.clone(),
                active_source: st.active_source.clone(),
                total_tables: tables,
                total_rows: rows,
            });
        }

        *self.summary_cache.lock() = Some((Instant::now(), list.clone()));
        list
    }

    /// Resolves which DbManager instance to target based on `db_id`.
    pub fn resolve_mgr(&self, db_id: Option<&str>) -> DbManager {
        let map = self.managers.read();
        if let Some(id) = db_id {
            if let Some(m) = map.get(id) {
                return m.clone();
            }
            if id == "ls" || id == "login" || id.contains("ls") || id.contains("login") {
                if let Some(m) = map.get("ls") {
                    return m.clone();
                }
            }
            if id == "cs" || id == "chat" || id.contains("cs") || id.contains("chat") {
                if let Some(m) = map.get("cs") {
                    return m.clone();
                }
            }
            if id == "gameforge" || id == "gf" || id == "gs1" {
                if let Some(m) = map.get("gameforge") {
                    return m.clone();
                }
            }
            if id == "remake" || id == "rm" || id == "gs2" {
                if let Some(m) = map.get("remake") {
                    return m.clone();
                }
            }
            if id == "battleroyale" || id == "br" || id == "gs3" {
                if let Some(m) = map.get("battleroyale") {
                    return m.clone();
                }
            }
        }
        map.get("gs")
            .cloned()
            .unwrap_or_else(|| self.fallback_default.read().clone())
    }

    /// Returns combined schema for all databases (connects lazily on demand in Database Studio).
    pub fn get_all_databases_schema(&self) -> Result<Vec<DatabaseGroup>, String> {
        let entries: Vec<(String, DbManager)> = {
            let map = self.managers.read();
            let has_gf = map.contains_key("gameforge");
            let mut keys: Vec<String> = map.keys().cloned().collect();
            keys.sort();
            keys.into_iter()
                .filter(|k| !(k == "gs" && has_gf))
                .filter_map(|k| map.get(&k).cloned().map(|m| (k, m)))
                .collect()
        };

        let mut all = Vec::new();
        for (k, mgr) in entries {
            if let Ok(mut dbs) = mgr.get_all_databases_schema() {
                let db_name = mgr.db_name();
                for d in &mut dbs {
                    d.id = k.clone();
                    d.name = format!("{} ({})", k.to_uppercase(), db_name);
                    d.filename = db_name.clone();
                    for t in &mut d.tables {
                        t.db_id = k.clone();
                    }
                }
                all.append(&mut dbs);
            }
        }
        Ok(all)
    }

    pub fn get_table_data(
        &self,
        db_id: Option<&str>,
        table: &str,
        page: usize,
        limit: usize,
        search: Option<&str>,
        sort_col: Option<&str>,
        sort_order: Option<&str>,
    ) -> Result<TableDataResult, String> {
        self.resolve_mgr(db_id)
            .get_table_data(db_id, table, page, limit, search, sort_col, sort_order)
    }

    pub fn insert_row(
        &self,
        db_id: Option<&str>,
        table: &str,
        data: &HashMap<String, Value>,
    ) -> Result<u64, String> {
        self.resolve_mgr(db_id).insert_row(db_id, table, data)
    }

    pub fn update_row(
        &self,
        db_id: Option<&str>,
        table: &str,
        pk: &HashMap<String, Value>,
        updates: &HashMap<String, Value>,
    ) -> Result<usize, String> {
        self.resolve_mgr(db_id).update_row(db_id, table, pk, updates)
    }

    pub fn delete_row(
        &self,
        db_id: Option<&str>,
        table: &str,
        pk: &HashMap<String, Value>,
    ) -> Result<usize, String> {
        self.resolve_mgr(db_id).delete_row(db_id, table, pk)
    }

    pub fn truncate_table(&self, db_id: Option<&str>, table: &str) -> Result<(), String> {
        self.invalidate_summary_cache();
        self.resolve_mgr(db_id).truncate_table(db_id, table)
    }

    pub fn execute_query(&self, db_id: Option<&str>, sql: &str) -> Result<QueryResult, String> {
        self.resolve_mgr(db_id).execute_query(db_id, sql)
    }

    pub fn clean_all_tables(&self, db_id: Option<&str>) -> Result<Vec<String>, String> {
        self.invalidate_summary_cache();
        self.resolve_mgr(db_id).clean_all_tables()
    }

    /// Cached non-blocking reader for online players (never queries MySQL directly).
    pub fn get_cached_online_players(&self) -> Vec<OnlinePlayerInfo> {
        self.players_cache.lock().1.clone()
    }

    /// Refreshes online players across ALL currently online GameServers (5s TTL).
    /// When no GameServer is Online, skips MySQL entirely (0 queries/s!).
    pub fn refresh_online_players_for_servers(&self, active_gs_db_keys: &[String]) -> Vec<OnlinePlayerInfo> {
        if active_gs_db_keys.is_empty() {
            let mut cache = self.players_cache.lock();
            cache.0 = Some(Instant::now());
            cache.1.clear();
            return Vec::new();
        }

        {
            let cache = self.players_cache.lock();
            if let Some(last) = cache.0 {
                if last.elapsed() < PLAYERS_CACHE_TTL {
                    return cache.1.clone();
                }
            }
        }

        let mut seen_dbs = HashSet::new();
        let mut merged = Vec::new();

        for db_key in active_gs_db_keys {
            let mgr = self.resolve_mgr(Some(db_key));
            let schema = mgr.db_name();
            if !seen_dbs.insert(schema) {
                continue;
            }
            if mgr.ensure_connected().is_some() || mgr.is_sqlite_fallback() {
                merged.extend(mgr.get_online_players());
            }
        }

        let mut cache = self.players_cache.lock();
        cache.0 = Some(Instant::now());
        cache.1 = merged.clone();
        merged
    }

    pub fn check_database(&self, db_id: &str) -> DbCheckResult {
        let label = match db_id {
            "cs" => "Chat Server",
            "ls" => "Login Server",
            "gameforge" => "GameForge (GSID 1)",
            "remake" => "Remake (GSID 2)",
            "battleroyale" => "BattleRoyale (GSID 3)",
            _ => db_id,
        };
        self.resolve_mgr(Some(db_id)).check_status(db_id, label)
    }

    pub fn check_all_databases(&self) -> Vec<DbCheckResult> {
        let entries: Vec<(String, DbManager)> = {
            let map = self.managers.read();
            let has_gf = map.contains_key("gameforge");
            let mut keys: Vec<String> = map.keys().cloned().collect();
            keys.sort();
            keys.into_iter()
                .filter(|k| !(k == "gs" && has_gf))
                .filter_map(|k| map.get(&k).cloned().map(|m| (k, m)))
                .collect()
        };

        entries
            .into_iter()
            .map(|(k, mgr)| {
                let label = match k.as_str() {
                    "cs" => "Chat Server",
                    "ls" => "Login Server",
                    "gameforge" => "GameForge (GSID 1)",
                    "remake" => "Remake (GSID 2)",
                    "battleroyale" => "BattleRoyale (GSID 3)",
                    _ => &k,
                };
                mgr.check_status(&k, label)
            })
            .collect()
    }

    pub fn create_database(&self, db_id: &str) -> Result<usize, String> {
        self.invalidate_summary_cache();
        self.resolve_mgr(Some(db_id)).create_database_and_tables(db_id)
    }

    fn read_gameserver_login_password(working_dir: &str) -> String {
        let default_pw = "LostAcademyGroup".to_string();
        if working_dir.trim().is_empty() {
            return default_pw;
        }
        let mut candidates = Vec::new();
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                candidates.push(exe_dir.join(working_dir).join("config").join("network").join("network.properties"));
            }
        }
        candidates.push(PathBuf::from(working_dir).join("config").join("network").join("network.properties"));

        for path in candidates {
            if let Ok(content) = fs::read_to_string(&path) {
                for line in content.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() || trimmed.starts_with('#') {
                        continue;
                    }
                    if let Some((k, v)) = trimmed.split_once('=') {
                        if k.trim() == "gameserver.network.login.password" && !v.trim().is_empty() {
                            return v.trim().to_string();
                        }
                    }
                }
            }
        }
        default_pw
    }

    /// Selects a healthy base manager regardless of whether `gameforge` is enabled or disabled.
    fn pick_base_manager(&self, config: &RootConfig) -> DbManager {
        for srv_key in config.ordered_server_keys(true) {
            let db_key = config.resolve_server_db_key(&srv_key);
            if let Some(mgr) = self.managers.read().get(&db_key).cloned() {
                return mgr;
            }
        }
        self.resolve_mgr(Some("ls"))
    }

    /// Prepares local SQLite HA databases (`Config/sqlite_ha/*.db`) and registers all enabled
    /// GameServer GSIDs into `auth_security.db` so servers boot seamlessly when MySQL is offline.
    fn prepare_sqlite_fallback_orchestration(
        &self,
        config: &RootConfig,
        reason: &str,
        log_center: &crate::logs::LogCenter,
    ) -> Result<(), String> {
        let log_info = |msg: &str| {
            println!("{}", msg);
            log_center.push("launcher", msg);
        };
        log_info(&format!(
            "[DATABASE] MySQL remoto/LAN indisponível ({}). Ativando failover automático para SQLite HA local (Config/sqlite_ha/)...",
            reason
        ));

        let mut gsid_entries: Vec<(u32, String)> = Vec::new();
        for srv_key in config.enabled_gameserver_keys() {
            if let Some(srv_cfg) = config.servers.get(&srv_key) {
                if let Some(gsid) = srv_cfg.gsid {
                    let pw = Self::read_gameserver_login_password(&srv_cfg.working_dir);
                    gsid_entries.push((gsid, pw));
                }
            }
        }

        if config.servers.get("chat").map(|s| s.enabled).unwrap_or(true) {
            crate::sqlite_fallback::ensure_initialized("cs")?;
            self.resolve_mgr(Some("cs")).mark_sqlite_fallback(Some(reason.to_string()));
        }
        if config.servers.get("login").map(|s| s.enabled).unwrap_or(true) {
            crate::sqlite_fallback::ensure_initialized("ls")?;
            crate::sqlite_fallback::ensure_loginserver_gameservers(&gsid_entries)?;
            self.resolve_mgr(Some("ls")).mark_sqlite_fallback(Some(reason.to_string()));
        }
        for srv_key in config.enabled_gameserver_keys() {
            let db_key = config.resolve_server_db_key(&srv_key);
            crate::sqlite_fallback::ensure_initialized(&db_key)?;
            self.resolve_mgr(Some(&db_key)).mark_sqlite_fallback(Some(reason.to_string()));
        }

        self.invalidate_summary_cache();
        log_info("[DATABASE] Modo SQLite HA (Fallback) pronto! Todos os servidores podem iniciar normalmente e retornarão ao MySQL automaticamente quando reconectado.");
        log_info("<STATUS> DATABASE INITIALIZATION COMPLETED");
        Ok(())
    }

    /// Automated and intelligent multi-GameServer database orchestration system.
    /// Dynamically reads ALL enabled servers from `Config/config.json` (1, 2, 3, or N GameServers),
    /// creates missing schemas/tables, applies migrations, and registers every enabled GSID in LoginServer.
    /// Automatically falls back to local SQLite HA (`Config/sqlite_ha/`) whenever MySQL is unreachable.
    pub fn prepare_databases_orchestration(
        &self,
        config: &RootConfig,
        log_center: &crate::logs::LogCenter,
    ) -> Result<(), String> {
        let log_info = |msg: &str| {
            println!("{}", msg);
            log_center.push("launcher", msg);
        };

        log_info("[DATABASE] Verificando conexão (prioridade: database.properties -> Config/config.json -> SQLite HA)...");

        let primary_mgr = self.pick_base_manager(config);
        let (mut base_conn, active_host, active_port, active_user, _active_pass, _active_db, active_source) =
            match primary_mgr.connect_base_server_with_fallback() {
                Ok(v) => v,
                Err(e) => {
                    return self.prepare_sqlite_fallback_orchestration(config, &e, log_center);
                }
            };

        log_info(&format!(
            "[DATABASE] Conexão estabelecida via {} ({}:{}, usuário={}).",
            active_source, active_host, active_port, active_user
        ));

        // 1. Prepare ChatServer database if chat server is enabled (or present)
        if config.servers.get("chat").map(|s| s.enabled).unwrap_or(true) {
            let cs_mgr = self.resolve_mgr(Some("cs"));
            self.prepare_single_db(&mut base_conn, &cs_mgr, "ChatServer", "cs", log_center)?;
        }

        // 2. Prepare LoginServer database and register ALL enabled GameServers dynamically
        if config.servers.get("login").map(|s| s.enabled).unwrap_or(true) {
            let ls_mgr = self.resolve_mgr(Some("ls"));
            self.prepare_single_db(&mut base_conn, &ls_mgr, "LoginServer", "ls", log_center)?;
            self.ensure_loginserver_gameserver_registrations(&ls_mgr, config, log_center)?;
        }

        // 3. Dynamically prepare ALL enabled GameServers from config.json (sorted by GSID)
        let enabled_gs_keys = config.enabled_gameserver_keys();
        for srv_key in enabled_gs_keys {
            let srv_cfg = match config.servers.get(&srv_key) {
                Some(sc) => sc,
                None => continue,
            };
            let db_key = config.resolve_server_db_key(&srv_key);
            let mgr = self.resolve_mgr(Some(&db_key));
            let db_name = config.resolve_server_db_name(&srv_key);

            self.prepare_gameserver_db(
                &mut base_conn,
                &mgr,
                &srv_key,
                &srv_cfg.label,
                &srv_cfg.working_dir,
                &db_name,
                log_center,
            )?;
        }

        self.invalidate_summary_cache();
        log_info("[DATABASE] Todos os bancos necessários estão prontos.");
        log_info("<STATUS> DATABASE INITIALIZATION COMPLETED");
        Ok(())
    }

    /// Ensures a single server's database (and LoginServer GSID registration for GameServers)
    /// is ready before manual start from the UI. Automatically falls back to local SQLite HA
    /// if MySQL is unreachable so servers never fail to boot offline.
    pub fn ensure_server_db_ready(
        &self,
        srv_key: &str,
        config: &RootConfig,
        log_center: &crate::logs::LogCenter,
    ) -> Result<(), String> {
        let db_key = config.resolve_server_db_key(srv_key);
        let mgr = self.resolve_mgr(Some(&db_key));
        let (mut base_conn, _, _, _, _, _, _) = match mgr.connect_base_server_with_fallback() {
            Ok(v) => v,
            Err(e) => {
                crate::sqlite_fallback::ensure_initialized(&db_key)?;
                mgr.mark_sqlite_fallback(Some(e.clone()));
                if srv_key == "login" || config.servers.get(srv_key).map(|s| s.is_gameserver(srv_key)).unwrap_or(false) {
                    let mut gsid_entries = Vec::new();
                    for gk in config.enabled_gameserver_keys() {
                        if let Some(sc) = config.servers.get(&gk) {
                            if let Some(gsid) = sc.gsid {
                                gsid_entries.push((gsid, Self::read_gameserver_login_password(&sc.working_dir)));
                            }
                        }
                    }
                    let _ = crate::sqlite_fallback::ensure_loginserver_gameservers(&gsid_entries);
                }
                log_center.push(
                    srv_key,
                    &format!(
                        "[DATABASE] MySQL indisponível ({}) — iniciando {} em modo SQLite HA local com reconexão automática.",
                        e, srv_key
                    ),
                );
                self.invalidate_summary_cache();
                return Ok(());
            }
        };

        if srv_key == "chat" {
            self.prepare_single_db(&mut base_conn, &mgr, "ChatServer", "cs", log_center)?;
        } else if srv_key == "login" {
            self.prepare_single_db(&mut base_conn, &mgr, "LoginServer", "ls", log_center)?;
            self.ensure_loginserver_gameserver_registrations(&mgr, config, log_center)?;
        } else if let Some(srv_cfg) = config.servers.get(srv_key) {
            let db_name = config.resolve_server_db_name(srv_key);
            self.prepare_gameserver_db(
                &mut base_conn,
                &mgr,
                srv_key,
                &srv_cfg.label,
                &srv_cfg.working_dir,
                &db_name,
                log_center,
            )?;
            let ls_mgr = self.resolve_mgr(Some("ls"));
            let _ = self.ensure_loginserver_gameserver_registrations(&ls_mgr, config, log_center);
        }

        self.invalidate_summary_cache();
        Ok(())
    }

    fn prepare_gameserver_db(
        &self,
        base_conn: &mut Conn,
        mgr: &DbManager,
        srv_key: &str,
        label: &str,
        working_dir: &str,
        db_name: &str,
        log_center: &crate::logs::LogCenter,
    ) -> Result<(), String> {
        let log_info = |msg: &str| {
            println!("{}", msg);
            log_center.push("launcher", msg);
        };

        log_info(&format!("[DATABASE] Verificando {}...", db_name));
        let safe_db = escape_sql_literal(db_name);
        let check_db_sql = format!(
            "SELECT SCHEMA_NAME FROM INFORMATION_SCHEMA.SCHEMATA WHERE SCHEMA_NAME = '{}'",
            safe_db
        );
        let exists: bool = base_conn
            .query_first::<String, _>(&check_db_sql)
            .map_err(|e| format!("Erro ao checar database '{}': {}", db_name, e))?
            .is_some();

        if !exists {
            log_info(&format!(
                "[DATABASE] Banco {} não encontrado. Criando banco {}...",
                label, db_name
            ));
            let create_db_sql = format!(
                "CREATE DATABASE IF NOT EXISTS `{}` DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;",
                db_name
            );
            base_conn
                .query_drop(&create_db_sql)
                .map_err(|e| format!("Erro ao criar '{}': {}", db_name, e))?;
            log_info("[DATABASE] Executando migrations...");
            self.initialize_and_migrate_gs_db(mgr, srv_key, working_dir, db_name, log_center)?;
            log_info(&format!(
                "[DATABASE] Banco {} criado e estrutura validada.",
                label
            ));
        } else {
            log_info(&format!("[DATABASE] Banco {} validado.", label));
            self.initialize_and_migrate_gs_db(mgr, srv_key, working_dir, db_name, log_center)?;
        }
        Ok(())
    }

    fn prepare_single_db(
        &self,
        base_conn: &mut Conn,
        mgr: &DbManager,
        label: &str,
        srv_id: &str,
        log_center: &crate::logs::LogCenter,
    ) -> Result<(), String> {
        let db_name = mgr.db_name();
        let log_info = |msg: &str| {
            println!("{}", msg);
            log_center.push("launcher", msg);
        };

        log_info(&format!("[DATABASE] Verificando {}...", db_name));
        let safe_db = escape_sql_literal(&db_name);
        let check_db_sql = format!(
            "SELECT SCHEMA_NAME FROM INFORMATION_SCHEMA.SCHEMATA WHERE SCHEMA_NAME = '{}'",
            safe_db
        );
        let exists: bool = base_conn
            .query_first::<String, _>(&check_db_sql)
            .map_err(|e| format!("Erro ao checar database '{}': {}", db_name, e))?
            .is_some();

        if !exists {
            log_info(&format!(
                "[DATABASE] Banco {} não encontrado. Criando banco...",
                label
            ));
            let create_db_sql = format!(
                "CREATE DATABASE IF NOT EXISTS `{}` DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;",
                db_name
            );
            base_conn
                .query_drop(&create_db_sql)
                .map_err(|e| format!("Erro ao criar '{}': {}", db_name, e))?;
            mgr.create_database_and_tables(srv_id)?;
            log_info(&format!("[DATABASE] Banco {} criado e validado.", label));
        } else {
            let count_sql = format!(
                "SELECT COUNT(*) FROM INFORMATION_SCHEMA.TABLES WHERE TABLE_SCHEMA = '{}'",
                safe_db
            );
            let table_count: i64 = base_conn
                .query_first::<i64, _>(&count_sql)
                .map_err(|e| format!("Erro ao contar tabelas em '{}': {}", db_name, e))?
                .unwrap_or(0);

            if table_count == 0 {
                log_info(&format!(
                    "[DATABASE] Banco {} está vazio. Inicializando tabelas base...",
                    label
                ));
                mgr.create_database_and_tables(srv_id)?;
            }
            let _ = mgr.ensure_connected();
            log_info(&format!("[DATABASE] Banco {} validado.", label));
        }
        Ok(())
    }

    fn ensure_loginserver_gameserver_registrations(
        &self,
        ls_mgr: &DbManager,
        config: &RootConfig,
        log_center: &crate::logs::LogCenter,
    ) -> Result<(), String> {
        let pool = ls_mgr
            .ensure_connected_force()
            .ok_or_else(|| "Falha ao conectar no LoginServer DB".to_string())?;
        let ls_db = ls_mgr.db_name();
        let mut conn = pool
            .get_conn()
            .map_err(|e| format!("Erro ao obter conexão em {}: {}", ls_db, e))?;

        let create_table_sql = "CREATE TABLE IF NOT EXISTS `gameservers` (
            `id` int NOT NULL AUTO_INCREMENT,
            `mask` varchar(45) NOT NULL,
            `password` varchar(65) NOT NULL,
            PRIMARY KEY (`id`)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";
        conn.query_drop(create_table_sql)
            .map_err(|e| format!("Erro ao criar tabela gameservers: {}", e))?;

        for srv_key in config.enabled_gameserver_keys() {
            if let Some(srv_cfg) = config.servers.get(&srv_key) {
                if let Some(gsid) = srv_cfg.gsid {
                    let gs_password = Self::read_gameserver_login_password(&srv_cfg.working_dir);
                    let safe_pw = escape_sql_literal(&gs_password);
                    let upsert_sql = format!(
                        "INSERT INTO `gameservers` (`id`, `mask`, `password`) VALUES ({}, '*', '{}') \
                         ON DUPLICATE KEY UPDATE `password` = VALUES(`password`);",
                        gsid, safe_pw
                    );
                    conn.query_drop(&upsert_sql).map_err(|e| {
                        format!("Erro ao registrar GSID {} no LS: {}", gsid, e)
                    })?;
                    log_center.push(
                        "launcher",
                        &format!(
                            "[DATABASE] GSID {} ({}) registrado automaticamente no LoginServer.",
                            gsid, srv_key
                        ),
                    );
                }
            }
        }
        Ok(())
    }

    fn initialize_and_migrate_gs_db(
        &self,
        mgr: &DbManager,
        srv_key: &str,
        working_dir: &str,
        db_name: &str,
        log_center: &crate::logs::LogCenter,
    ) -> Result<(), String> {
        let pool = mgr
            .ensure_connected_force()
            .ok_or_else(|| format!("Falha ao conectar no pool {}", db_name))?;

        let mut conn = pool
            .get_conn()
            .map_err(|e| format!("Erro ao obter conexão em {}: {}", db_name, e))?;

        let hist_table_sql = "CREATE TABLE IF NOT EXISTS `__migration_history` (
            `id` INT AUTO_INCREMENT PRIMARY KEY,
            `filename` VARCHAR(255) NOT NULL UNIQUE,
            `applied_at` TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";
        conn.query_drop(hist_table_sql)
            .map_err(|e| format!("Erro ao criar __migration_history: {}", e))?;

        let safe_db = escape_sql_literal(db_name);
        let count_sql = format!(
            "SELECT COUNT(*) FROM INFORMATION_SCHEMA.TABLES \
             WHERE TABLE_SCHEMA = '{}' AND TABLE_NAME != '__migration_history'",
            safe_db
        );
        let table_count: i64 = conn
            .query_first::<i64, _>(&count_sql)
            .map_err(|e| format!("Erro ao contar tabelas em '{}': {}", db_name, e))?
            .unwrap_or(0);

        if table_count == 0 {
            let base_sql = DbManager::load_sql_content("gs")?;
            let stmts = DbManager::split_sql_statements(&base_sql);
            for stmt in stmts {
                let s = stmt.trim();
                if !s.is_empty() {
                    let _ = conn.query_drop(s);
                }
            }
            let _ = conn.query_drop(
                "INSERT IGNORE INTO `__migration_history` (`filename`) VALUES ('aion_gs.sql');",
            );
            log_center.push(
                "launcher",
                &format!("[DATABASE] Base schema aion_gs.sql aplicado em {}.", db_name),
            );
        }

        let srv_folder = if !working_dir.trim().is_empty() {
            working_dir.to_string()
        } else {
            match srv_key {
                "gameforge" => "GameServer-GameForge".to_string(),
                "remake" => "GameServer-Remake".to_string(),
                "battleroyale" => "GameServer-BattleRoyale".to_string(),
                _ => "GameServer-GameForge".to_string(),
            }
        };

        let mut candidates = Vec::new();
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                candidates.push(exe_dir.join(&srv_folder).join("sql"));
                candidates.push(exe_dir.join("GameServer-GameForge").join("sql"));
                candidates.push(exe_dir.join("sql"));
            }
        }
        candidates.push(PathBuf::from(&srv_folder).join("sql"));
        candidates.push(PathBuf::from("GameServer-GameForge/sql"));
        candidates.push(PathBuf::from("sql"));

        for dir in candidates {
            if let Ok(entries) = fs::read_dir(dir) {
                let mut sql_files = Vec::new();
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_file() {
                        let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                        if name.starts_with("update_") && name.ends_with(".sql") {
                            sql_files.push((name, p));
                        }
                    }
                }
                sql_files.sort_by(|a, b| a.0.cmp(&b.0));

                for (name, path) in sql_files {
                    let safe_name = escape_sql_literal(&name);
                    let check_sql = format!(
                        "SELECT 1 FROM `__migration_history` WHERE `filename` = '{}'",
                        safe_name
                    );
                    let already_applied: bool = conn
                        .query_first::<i32, _>(&check_sql)
                        .ok()
                        .flatten()
                        .is_some();

                    if !already_applied {
                        if let Ok(content) = fs::read_to_string(&path) {
                            let stmts = DbManager::split_sql_statements(&content);
                            for stmt in stmts {
                                let s = stmt.trim();
                                if !s.is_empty() {
                                    let _ = conn.query_drop(s);
                                }
                            }
                            let ins_sql = format!(
                                "INSERT IGNORE INTO `__migration_history` (`filename`) VALUES ('{}');",
                                safe_name
                            );
                            let _ = conn.query_drop(&ins_sql);
                            log_center.push(
                                "launcher",
                                &format!(
                                    "[DATABASE] Migration '{}' aplicada em {}.",
                                    name, db_name
                                ),
                            );
                        }
                    }
                }
                break;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_properties_parser_accepts_complete_file() {
        let content = "\
# Database Config
database.url = jdbc:mysql://127.0.0.1:3306/aionclassic_cs?serverTimezone=&characterEncoding=UTF-8
database.user = LostAcademyGroup
database.password = LostAcademyGroup
";
        let (host, port, user, pass, db) = DbManager::parse_db_properties_strict(content).unwrap();
        assert_eq!(host, "127.0.0.1");
        assert_eq!(port, 3306);
        assert_eq!(user, "LostAcademyGroup");
        assert_eq!(pass, "LostAcademyGroup");
        assert_eq!(db, "aionclassic_cs");
    }

    #[test]
    fn strict_properties_parser_rejects_empty_and_incomplete_files() {
        assert!(DbManager::parse_db_properties_strict("   \n  ").is_err());
        let missing_pass =
            "database.url = jdbc:mysql://127.0.0.1:3306/aionclassic_cs\ndatabase.user = root\n";
        let err = DbManager::parse_db_properties_strict(missing_pass).unwrap_err();
        assert!(err.contains("database.password"));
    }

    #[test]
    fn sanitize_error_masks_secret_password() {
        let masked = DbManager::sanitize_error(
            "Access denied with secret_pw_999 for host",
            "secret_pw_999",
        );
        assert!(!masked.contains("secret_pw_999"));
        assert!(masked.contains("***"));
    }

    #[test]
    fn connect_with_fallback_reports_both_attempts_and_activates_sqlite_ha_when_mysql_unavailable() {
        let mut cfg = DatabaseSettings::default();
        cfg.properties_file = "nonexistent_dir/database.properties".to_string();
        let mgr = DbManager::connect_with_fallback(&cfg, None, false);
        assert!(mgr.is_sqlite_fallback());
        assert!(mgr.active_source().starts_with("SQLite HA"));
        assert_eq!(mgr.engine_name(), "SQLite (Fallback HA)");
        let diag = mgr.last_diagnostic().unwrap_or_default();
        assert!(diag.contains("Tentativa 1"));
        assert!(diag.contains("Tentativa 2"));
        assert!(diag.contains("config-example.json"));
    }

    #[test]
    fn lazy_db_manager_initializes_instantly_without_blocking() {
        let start = Instant::now();
        let cfg = RootConfig::default();
        let multi = DbManagerMulti::new_lazy(&cfg.databases, Some(&cfg.database), false);
        let elapsed = start.elapsed();
        assert!(
            elapsed < Duration::from_millis(50),
            "Lazy DbManagerMulti must not block startup (took {:?})",
            elapsed
        );
        assert!(multi.get_cached_online_players().is_empty());
        assert!(!multi.get_cached_summaries().is_empty());
    }
}
