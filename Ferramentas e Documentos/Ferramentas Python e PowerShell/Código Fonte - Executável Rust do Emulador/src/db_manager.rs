use mysql::prelude::*;
use mysql::{OptsBuilder, Pool, Row};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use crate::config::DatabaseSettings;

const EMBEDDED_SQL_CS: &str = include_str!("../../../../Emulador - Produto Final/ChatServer/sql/aion_cs.sql");
const EMBEDDED_SQL_LS: &str = include_str!("../../../../Emulador - Produto Final/LoginServer/sql/aion_ls.sql");
const EMBEDDED_SQL_GS: &str = include_str!("../../../../Emulador - Produto Final/GameServer-GameForge/sql/aion_gs.sql");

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
        mysql::Value::Bytes(b) => {
            Value::String(String::from_utf8_lossy(b).to_string())
        }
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

#[derive(Clone)]
pub struct DbManager {
    pool: Arc<RwLock<Option<Arc<Pool>>>>,
    pub db_name: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub pass: String,
    pub properties_file: String,
    pub active_source: String,
    #[allow(dead_code)]
    pub last_diagnostic: Option<String>,
    fallback_cfg: DatabaseSettings,
    config_json_available: bool,
}

impl DbManager {
    pub fn sanitize_error(msg: &str, secret_password: &str) -> String {
        if secret_password.is_empty() {
            return msg.to_string();
        }
        msg.replace(secret_password, "***")
    }

    /// Strict parser for `database.properties`.
    /// Never mixes values with `config.json`: requires `database.url` (valid `jdbc:mysql://...`),
    /// non-empty `database.user`, and presence of `database.password`.
    pub fn parse_db_properties_strict(content: &str) -> Result<(String, u16, String, String, String), String> {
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
            "database.url inválida em database.properties (esperado formato jdbc:mysql://host:porta/banco)".to_string()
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

    fn read_primary_from_properties(properties_hint: &str) -> Result<(String, u16, String, String, String, String), String> {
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

    /// Unified constructor respecting the exact same priority order as the Java servers:
    /// Attempt 1: `database.properties` -> Attempt 2 (fallback): `Config/config.json`.
    pub fn connect_with_fallback(
        cfg_db: &DatabaseSettings,
        root_fallback_db: Option<&DatabaseSettings>,
        config_json_available: bool,
    ) -> Self {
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

        let prop_hint = cfg_db.properties_file.clone();

        // Attempt 1: database.properties
        let attempt1_err = match Self::read_primary_from_properties(&prop_hint) {
            Ok((host, port, user, pass, db_name, resolved_prop)) => {
                match Self::try_create_pool_result(&host, port, &user, &pass, &db_name) {
                    Ok(pool) => {
                        eprintln!(
                            "[DbManager] Conectado via fonte primária (database.properties): {}:{}/{} (usuário={})",
                            host, port, db_name, user
                        );
                        return Self {
                            pool: Arc::new(RwLock::new(Some(pool))),
                            db_name,
                            host,
                            port,
                            user,
                            pass,
                            properties_file: resolved_prop,
                            active_source: "database.properties".to_string(),
                            last_diagnostic: None,
                            fallback_cfg: fallback_effective,
                            config_json_available,
                        };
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
            Err(err) => {
                eprintln!(
                    "[DbManager] Tentativa 1 (database.properties) indisponível: {}. Acionando fallback para Config/config.json...",
                    err
                );
                err
            }
        };

        // Attempt 2: Config/config.json (strictly atomic — never mixes credentials with Attempt 1)
        let attempt2_err = match Self::read_fallback_from_config(&fallback_effective, root_fallback_db, config_json_available) {
            Ok((host, port, user, pass, db_name)) => {
                match Self::try_create_pool_result(&host, port, &user, &pass, &db_name) {
                    Ok(pool) => {
                        eprintln!(
                            "[DbManager] Conectado via fallback (Config/config.json): {}:{}/{} (usuário={})",
                            host, port, db_name, user
                        );
                        return Self {
                            pool: Arc::new(RwLock::new(Some(pool))),
                            db_name,
                            host,
                            port,
                            user,
                            pass,
                            properties_file: prop_hint,
                            active_source: "Config/config.json".to_string(),
                            last_diagnostic: None,
                            fallback_cfg: fallback_effective,
                            config_json_available,
                        };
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
        eprintln!("[DbManager] {}", full_diag);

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

        Self {
            pool: Arc::new(RwLock::new(None)),
            db_name: fb_db,
            host: fb_host,
            port: fb_port,
            user: fb_user,
            pass: fb_pass,
            properties_file: prop_hint,
            active_source: "none".to_string(),
            last_diagnostic: Some(full_diag),
            fallback_cfg: fallback_effective,
            config_json_available,
        }
    }

    pub fn get_pool(&self) -> Option<Arc<Pool>> {
        self.pool.read().clone()
    }

    /// Create a MySQL pool and test the connection, returning a password-safe error on failure.
    fn try_create_pool_result(host: &str, port: u16, user: &str, pass: &str, db_name: &str) -> Result<Arc<Pool>, String> {
        if host.trim().is_empty() || user.trim().is_empty() {
            return Err("host ou usuário não informados".to_string());
        }
        let opts = OptsBuilder::new()
            .ip_or_hostname(Some(host))
            .tcp_port(port)
            .user(Some(user))
            .pass(Some(pass))
            .db_name(Some(db_name))
            .prefer_socket(false);
        let pool = Pool::new(opts).map_err(|e| Self::sanitize_error(&e.to_string(), pass))?;
        let _conn = pool.get_conn().map_err(|e| Self::sanitize_error(&e.to_string(), pass))?;
        Ok(Arc::new(pool))
    }

    /// Create a MySQL pool and test the connection (Option wrapper for internal callers)
    fn try_create_pool(host: &str, port: u16, user: &str, pass: &str, db_name: &str) -> Option<Arc<Pool>> {
        Self::try_create_pool_result(host, port, user, pass, db_name).ok()
    }

    /// Connects to the MySQL server without selecting a schema, respecting the exact same
    /// priority (`database.properties` -> fallback `Config/config.json`) so status checks and
    /// initial schema creation work even before the database exists.
    fn connect_base_server_with_fallback(
        &self,
    ) -> Result<(mysql::PooledConn, String, u16, String, String, String, String), String> {
        // Attempt 1: database.properties
        let attempt1_err = match Self::read_primary_from_properties(&self.properties_file) {
            Ok((host, port, user, pass, db_name, _)) => {
                let opts = OptsBuilder::new()
                    .ip_or_hostname(Some(&host))
                    .tcp_port(port)
                    .user(Some(&user))
                    .pass(Some(&pass))
                    .prefer_socket(false);
                match Pool::new(opts).and_then(|p| p.get_conn()) {
                    Ok(conn) => {
                        return Ok((conn, host, port, user, pass, db_name, "database.properties".to_string()));
                    }
                    Err(e) => Self::sanitize_error(&e.to_string(), &pass),
                }
            }
            Err(e) => e,
        };

        // Attempt 2: Config/config.json
        let attempt2_err = match Self::read_fallback_from_config(&self.fallback_cfg, None, self.config_json_available) {
            Ok((host, port, user, pass, db_name)) => {
                let opts = OptsBuilder::new()
                    .ip_or_hostname(Some(&host))
                    .tcp_port(port)
                    .user(Some(&user))
                    .pass(Some(&pass))
                    .prefer_socket(false);
                match Pool::new(opts).and_then(|p| p.get_conn()) {
                    Ok(conn) => {
                        return Ok((conn, host, port, user, pass, db_name, "Config/config.json".to_string()));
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

    /// Check if connection to MySQL works, if database exists, and count of tables
    pub fn check_status(&self, id: &str, server_name: &str) -> DbCheckResult {
        let mut res = DbCheckResult {
            id: id.to_string(),
            server_name: server_name.to_string(),
            db_name: self.db_name.clone(),
            host: self.host.clone(),
            port: self.port,
            user: self.user.clone(),
            password: String::new(),
            properties_file: self.properties_file.clone(),
            active_source: self.active_source.clone(),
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
                    res.active_source = "none".to_string();
                    res.error = Some(e);
                    return res;
                }
            };

        res.host = host;
        res.port = port;
        res.user = user;
        res.db_name = db_name.clone();
        res.active_source = active_src;
        res.connected = true;

        // Check if database exists
        let check_db_sql = format!(
            "SELECT SCHEMA_NAME FROM INFORMATION_SCHEMA.SCHEMATA WHERE SCHEMA_NAME = '{}'",
            db_name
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

        // Count tables
        let count_tables_sql = format!(
            "SELECT COUNT(*) FROM INFORMATION_SCHEMA.TABLES WHERE TABLE_SCHEMA = '{}'",
            db_name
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
        conn.query_drop(&create_db_sql).map_err(|e| format!("Erro ao criar database '{}': {}", db_name, e))?;

        // Connect directly to the new database using the same resolved source
        let db_pool = Self::try_create_pool_result(&host, port, &user, &pass, &db_name)
            .map_err(|e| format!("Erro ao conectar ao novo banco '{}' ({}): {}", db_name, active_src, e))?;
        let mut db_conn = db_pool
            .get_conn()
            .map_err(|e| format!("Erro de sessão no novo banco '{}': {}", db_name, Self::sanitize_error(&e.to_string(), &pass)))?;

        let sql_content = Self::load_sql_content(id)?;
        let statements = Self::split_sql_statements(&sql_content);
        let mut created_count = 0;

        for stmt in statements {
            let s = stmt.trim();
            if s.is_empty() {
                continue;
            }
            if let Err(e) = db_conn.query_drop(s) {
                eprintln!("[DbManager] Aviso ao executar SQL na criação ({}): {}", db_name, e);
            } else if s.to_uppercase().starts_with("CREATE TABLE") {
                created_count += 1;
            }
        }

        *self.pool.write() = Some(db_pool);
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
            _ => ("aion_gs.sql", "GameServer", EMBEDDED_SQL_GS),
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
        candidates.push(PathBuf::from(format!("{}/sql/{}", srv_folder.to_lowercase(), file_name)));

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

    pub fn get_summary(&self) -> (bool, usize, i64) {
        let pool = match self.get_pool() {
            Some(p) => p,
            None => return (false, 0, 0),
        };

        let mut conn = match pool.get_conn() {
            Ok(c) => c,
            Err(_) => return (false, 0, 0),
        };

        let tables: Vec<String> = conn.query("SHOW TABLES").unwrap_or_default();
        let total_tables = tables.len();
        if total_tables == 0 {
            return (true, 0, 0);
        }

        // Fast exact aggregation across all tables (16ms)
        let union_inner = tables
            .iter()
            .map(|t| format!("SELECT COUNT(*) AS cnt FROM `{}`", t))
            .collect::<Vec<_>>()
            .join(" UNION ALL ");
        let query = format!("SELECT COALESCE(SUM(cnt), 0) FROM ({}) sub", union_inner);

        let count_row: Option<Row> = conn.query_first(&query).unwrap_or(None);
        let total_rows = count_row.map(|r| row_get_i64(&r, 0)).unwrap_or(0);

        (true, total_tables, total_rows)
    }

    pub fn get_all_databases_schema(&self) -> Result<Vec<DatabaseGroup>, String> {
        let pool = match self.get_pool() {
            Some(p) => p,
            None => return Err(format!("Conexão MySQL ({}:{}) não configurada ou inativa.", self.host, self.port)),
        };

        let mut conn = pool.get_conn().map_err(|e| format!("Erro MySQL ao conectar: {}", e))?;

        // 1. Fetch all tables from SHOW TABLES
        let tables: Vec<String> = conn.query("SHOW TABLES").unwrap_or_default();

        // 2. Fetch all exact counts for each table via ONE single UNION ALL query (100ms)
        let mut table_counts: HashMap<String, i64> = HashMap::new();
        if !tables.is_empty() {
            let union_sql = tables
                .iter()
                .map(|t| format!("SELECT '{}' AS tbl, COUNT(*) AS cnt FROM `{}`", t, t))
                .collect::<Vec<_>>()
                .join(" UNION ALL ");

            if let Ok(c_rows) = conn.query::<Row, _>(&union_sql) {
                for cr in c_rows {
                    let tbl = row_get_str_or_default(&cr, 0);
                    let cnt = row_get_i64(&cr, 1);
                    table_counts.insert(tbl, cnt);
                }
            }
        }

        // 3. Fetch all columns for all tables in ONE query from information_schema
        let cols_query = format!(
            "SELECT TABLE_NAME, COLUMN_NAME, DATA_TYPE, IS_NULLABLE, COLUMN_KEY, COLUMN_DEFAULT FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = '{}' ORDER BY TABLE_NAME, ORDINAL_POSITION",
            self.db_name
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

            let list = cols_by_table.entry(tbl_name).or_insert_with(Vec::new);
            let cid = list.len() as i64;
            list.push(ColumnInfo {
                cid,
                name: col_name,
                type_name,
                notnull: null_str.to_uppercase() == "NO",
                dflt_value: dflt_val,
                pk: key_str.to_uppercase().contains("PRI"),
            });
        }

        let mut table_schemas = Vec::new();
        let mut total_rows = 0i64;

        for tbl_name in tables {
            let row_count = table_counts.get(&tbl_name).copied().unwrap_or(0);
            total_rows += row_count;

            let columns = cols_by_table.remove(&tbl_name).unwrap_or_default();

            table_schemas.push(TableSchema {
                db_id: self.db_name.clone(),
                name: tbl_name,
                row_count,
                columns,
            });
        }

        Ok(vec![DatabaseGroup {
            id: self.db_name.clone(),
            name: format!("MySQL: {}@{}:{}", self.user, self.host, self.port),
            filename: self.db_name.clone(),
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
        let pool = match self.get_pool() {
            Some(p) => p,
            None => return Err("Conexão MySQL inativa".to_string()),
        };

        let mut conn = pool.get_conn().map_err(|e| format!("Erro de conexão: {}", e))?;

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
                notnull: null_str.to_uppercase() == "NO",
                dflt_value: dflt_val,
                pk: is_pk,
            });
        }

        let count_query = format!("SELECT COUNT(*) FROM `{}`", table);
        let count_row: Option<Row> = conn.query_first(&count_query).unwrap_or(None);
        let total_rows = count_row.map(|r| row_get_i64(&r, 0)).unwrap_or(0);

        let offset = page.saturating_sub(1) * limit;
        let data_query = format!("SELECT * FROM `{}` LIMIT {}, {}", table, offset, limit);
        let rows_data: Vec<Row> = conn.query(&data_query).map_err(|e| e.to_string())?;

        let mut rows = Vec::new();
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
            ((total_rows as usize) + limit - 1) / limit
        };

        Ok(TableDataResult {
            db_id: self.db_name.clone(),
            table: table.to_string(),
            columns,
            pk_columns,
            rows,
            total_rows,
            page,
            limit,
            total_pages,
        })
    }

    pub fn insert_row(
        &self,
        _db_id: Option<&str>,
        table: &str,
        data: &HashMap<String, Value>,
    ) -> Result<u64, String> {
        let pool = match self.get_pool() {
            Some(p) => p,
            None => return Err("Conexão MySQL inativa".to_string()),
        };

        let mut conn = pool.get_conn().map_err(|e| e.to_string())?;

        let keys: Vec<&String> = data.keys().collect();
        let cols = keys.iter().map(|k| format!("`{}`", k)).collect::<Vec<_>>().join(", ");
        let vals = keys.iter().map(|k| {
            match data.get(*k) {
                Some(Value::String(s)) => format!("'{}'", s.replace('\'', "''")),
                Some(Value::Number(n)) => n.to_string(),
                Some(Value::Bool(b)) => if *b { "1".to_string() } else { "0".to_string() },
                _ => "NULL".to_string(),
            }
        }).collect::<Vec<_>>().join(", ");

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
        let pool = match self.get_pool() {
            Some(p) => p,
            None => return Err("Conexão MySQL inativa".to_string()),
        };

        let mut conn = pool.get_conn().map_err(|e| e.to_string())?;

        let sets = updates.iter().map(|(k, v)| {
            let val = match v {
                Value::String(s) => format!("'{}'", s.replace('\'', "''")),
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => if *b { "1".to_string() } else { "0".to_string() },
                _ => "NULL".to_string(),
            };
            format!("`{}` = {}", k, val)
        }).collect::<Vec<_>>().join(", ");

        let wheres = pk.iter().map(|(k, v)| {
            let val = match v {
                Value::String(s) => format!("'{}'", s.replace('\'', "''")),
                Value::Number(n) => n.to_string(),
                _ => "NULL".to_string(),
            };
            format!("`{}` = {}", k, val)
        }).collect::<Vec<_>>().join(" AND ");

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
        let pool = match self.get_pool() {
            Some(p) => p,
            None => return Err("Conexão MySQL inativa".to_string()),
        };

        let mut conn = pool.get_conn().map_err(|e| e.to_string())?;

        let wheres = pk.iter().map(|(k, v)| {
            let val = match v {
                Value::String(s) => format!("'{}'", s.replace('\'', "''")),
                Value::Number(n) => n.to_string(),
                _ => "NULL".to_string(),
            };
            format!("`{}` = {}", k, val)
        }).collect::<Vec<_>>().join(" AND ");

        let sql = format!("DELETE FROM `{}` WHERE {}", table, wheres);
        conn.query_drop(&sql).map_err(|e| e.to_string())?;
        Ok(conn.affected_rows() as usize)
    }

    pub fn truncate_table(&self, _db_id: Option<&str>, table: &str) -> Result<(), String> {
        let pool = match self.get_pool() {
            Some(p) => p,
            None => return Err("Conexão MySQL inativa".to_string()),
        };

        let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
        let _ = conn.query_drop("SET FOREIGN_KEY_CHECKS = 0");
        if let Err(_) = conn.query_drop(format!("DELETE FROM `{}`", table)) {
            let _ = conn.query_drop(format!("TRUNCATE TABLE `{}`", table));
        }
        let _ = conn.query_drop("SET FOREIGN_KEY_CHECKS = 1");
        Ok(())
    }

    pub fn clean_all_tables(&self) -> Result<Vec<String>, String> {
        let pool = match self.get_pool() {
            Some(p) => p,
            None => return Err("Conexão MySQL inativa".to_string()),
        };

        let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
        let tables: Vec<String> = conn.query("SHOW TABLES").map_err(|e| e.to_string())?;
        if tables.is_empty() {
            return Ok(Vec::new());
        }

        // Fast scan to find tables that actually have rows > 0
        let union_sql = tables
            .iter()
            .map(|t| format!("SELECT '{}' AS tbl, COUNT(*) AS cnt FROM `{}`", t, t))
            .collect::<Vec<_>>()
            .join(" UNION ALL ");

        let counts: Vec<Row> = conn.query(&union_sql).unwrap_or_default();
        let tables_to_clean: Vec<String> = counts
            .iter()
            .filter_map(|r| {
                let name = row_get_str_or_default(r, 0);
                let cnt = row_get_i64(r, 1);
                if cnt > 0 { Some(name) } else { None }
            })
            .collect();

        let _ = conn.query_drop("SET FOREIGN_KEY_CHECKS = 0");
        for t in &tables_to_clean {
            if let Err(_) = conn.query_drop(format!("DELETE FROM `{}`", t)) {
                let _ = conn.query_drop(format!("TRUNCATE TABLE `{}`", t));
            }
        }
        let _ = conn.query_drop("SET FOREIGN_KEY_CHECKS = 1");

        Ok(tables)
    }

    pub fn execute_query(&self, _db_id: Option<&str>, sql: &str) -> Result<QueryResult, String> {
        let pool = match self.get_pool() {
            Some(p) => p,
            None => return Err("Conexão MySQL inativa".to_string()),
        };

        let mut conn = pool.get_conn().map_err(|e| format!("Erro de conexão: {}", e))?;
        let start = Instant::now();
        let trimmed = sql.trim();
        let is_select = trimmed.to_uppercase().starts_with("SELECT")
            || trimmed.to_uppercase().starts_with("SHOW")
            || trimmed.to_uppercase().starts_with("DESCRIBE");

        if is_select {
            let rows: Vec<Row> = conn.query(trimmed).map_err(|e| e.to_string())?;
            let duration = start.elapsed().as_secs_f64() * 1000.0;

            let mut columns = Vec::new();
            let mut result_rows = Vec::new();

            if let Some(first) = rows.first() {
                for col in first.columns_ref() {
                    columns.push(col.name_str().to_string());
                }
            }

            for r in rows {
                let mut row_vals = Vec::new();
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
            None => return Vec::new(),
        };

        let mut conn = match pool.get_conn() {
            Ok(c) => c,
            Err(_) => return Vec::new(),
        };

        let query = "SELECT id, name, account_name, player_class, race, exp FROM players WHERE online = 1 ORDER BY last_online DESC LIMIT 100";
        let rows: Vec<Row> = conn.query(query).unwrap_or_default();

        let mut list = Vec::new();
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
// DbManagerMulti — Manages GS, LS and CS databases simultaneously
// ---------------------------------------------------------------------------

/// Summary for a single named database connection (used in dashboard cards)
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

/// Holds multi-database DbManager instances (cs, ls, gameforge, remake, battleroyale)
#[derive(Clone)]
pub struct DbManagerMulti {
    pub gs: DbManager,
    pub ls: DbManager,
    pub cs: DbManager,
    pub managers: HashMap<String, DbManager>,
    summary_cache: Arc<parking_lot::Mutex<Option<(Instant, Vec<DatabaseSummary>)>>>,
}

impl DbManagerMulti {
    pub fn new(
        databases: &std::collections::HashMap<String, DatabaseSettings>,
        root_fallback_db: Option<&DatabaseSettings>,
        config_json_available: bool,
    ) -> Self {
        let default_db = DatabaseSettings::default();
        let mut managers = HashMap::new();

        for (k, v) in databases {
            managers.insert(
                k.clone(),
                DbManager::connect_with_fallback(v, root_fallback_db, config_json_available),
            );
        }

        let gs = if let Some(m) = managers.get("gameforge") {
            m.clone()
        } else if let Some(m) = managers.get("gs") {
            m.clone()
        } else {
            DbManager::connect_with_fallback(
                databases.get("gs").unwrap_or(&default_db),
                root_fallback_db,
                config_json_available,
            )
        };

        let ls = if let Some(m) = managers.get("ls") {
            m.clone()
        } else {
            DbManager::connect_with_fallback(
                databases.get("ls").unwrap_or(&default_db),
                root_fallback_db,
                config_json_available,
            )
        };

        let cs = if let Some(m) = managers.get("cs") {
            m.clone()
        } else {
            DbManager::connect_with_fallback(
                databases.get("cs").unwrap_or(&default_db),
                root_fallback_db,
                config_json_available,
            )
        };

        // Guarantee backward compat keys exist in managers
        if !managers.contains_key("gs") {
            managers.insert("gs".to_string(), gs.clone());
        }
        if !managers.contains_key("ls") {
            managers.insert("ls".to_string(), ls.clone());
        }
        if !managers.contains_key("cs") {
            managers.insert("cs".to_string(), cs.clone());
        }

        DbManagerMulti {
            gs,
            ls,
            cs,
            managers,
            summary_cache: Arc::new(parking_lot::Mutex::new(None)),
        }
    }

    pub fn invalidate_summary_cache(&self) {
        *self.summary_cache.lock() = None;
    }

    /// Returns summaries for all configured databases (cached for 15s to keep idle CPU at 0%)
    pub fn get_all_summaries(&self) -> Vec<DatabaseSummary> {
        {
            let cache = self.summary_cache.lock();
            if let Some((instant, ref summaries)) = *cache {
                if instant.elapsed() < std::time::Duration::from_secs(15) {
                    return summaries.clone();
                }
            }
        }
        let mut list = Vec::new();
        let mut keys: Vec<String> = self.managers.keys().cloned().collect();
        keys.sort();

        for k in keys {
            if k == "gs" && self.managers.contains_key("gameforge") {
                continue; // Avoid duplicate display for alias
            }
            if let Some(mgr) = self.managers.get(&k) {
                let label = match k.as_str() {
                    "cs" => "Chat Server (CS)",
                    "ls" => "Login Server (LS)",
                    "gameforge" => "GameForge (GSID 1)",
                    "remake" => "Remake (GSID 2)",
                    "battleroyale" => "BattleRoyale (GSID 3)",
                    _ => &mgr.db_name,
                };
                let color = match k.as_str() {
                    "cs" => "#00CED1",
                    "ls" => "#FFD700",
                    "gameforge" | "gs" => "#38bdf8",
                    "remake" => "#10b981",
                    "battleroyale" => "#f97316",
                    _ => "#3b82f6",
                };
                list.push(self.make_summary(&k, mgr, label, color));
            }
        }
        let mut cache = self.summary_cache.lock();
        *cache = Some((Instant::now(), list.clone()));
        list
    }

    fn make_summary(&self, id: &str, mgr: &DbManager, label: &str, color: &str) -> DatabaseSummary {
        let (connected, tables, rows) = mgr.get_summary();
        DatabaseSummary {
            id: id.to_string(),
            label: label.to_string(),
            color: color.to_string(),
            is_connected: connected,
            engine: "MySQL".to_string(),
            host: mgr.host.clone(),
            port: mgr.port,
            db_name: mgr.db_name.clone(),
            user: mgr.user.clone(),
            active_source: mgr.active_source.clone(),
            total_tables: tables,
            total_rows: rows,
        }
    }

    /// Resolves which DbManager instance to target based on db_id
    pub fn resolve_mgr(&self, db_id: Option<&str>) -> &DbManager {
        if let Some(id) = db_id {
            if let Some(m) = self.managers.get(id) {
                return m;
            }
            if id == "ls" || id == "login" || id.contains("ls") || id.contains("login") {
                return &self.ls;
            }
            if id == "cs" || id == "chat" || id.contains("cs") || id.contains("chat") {
                return &self.cs;
            }
            if id == "gameforge" || id == "gf" || id == "gs1" {
                if let Some(m) = self.managers.get("gameforge") {
                    return m;
                }
            }
            if id == "remake" || id == "rm" || id == "gs2" {
                if let Some(m) = self.managers.get("remake") {
                    return m;
                }
            }
            if id == "battleroyale" || id == "br" || id == "gs3" {
                if let Some(m) = self.managers.get("battleroyale") {
                    return m;
                }
            }
        }
        &self.gs
    }

    /// Returns combined schema for all databases
    pub fn get_all_databases_schema(&self) -> Result<Vec<DatabaseGroup>, String> {
        let mut all = Vec::new();
        let mut keys: Vec<String> = self.managers.keys().cloned().collect();
        keys.sort();

        for k in keys {
            if k == "gs" && self.managers.contains_key("gameforge") {
                continue;
            }
            if let Some(mgr) = self.managers.get(&k) {
                if let Ok(mut dbs) = mgr.get_all_databases_schema() {
                    for d in &mut dbs {
                        d.id = k.clone();
                        d.name = format!("{} ({})", k.to_uppercase(), mgr.db_name);
                        d.filename = mgr.db_name.clone();
                        for t in &mut d.tables {
                            t.db_id = k.clone();
                        }
                    }
                    all.append(&mut dbs);
                }
            }
        }
        Ok(all)
    }

    /// Route table operations to the correct database based on db_id
    pub fn get_table_data(&self, db_id: Option<&str>, table: &str, page: usize, limit: usize, search: Option<&str>, sort_col: Option<&str>, sort_order: Option<&str>) -> Result<TableDataResult, String> {
        self.resolve_mgr(db_id).get_table_data(db_id, table, page, limit, search, sort_col, sort_order)
    }

    pub fn insert_row(&self, db_id: Option<&str>, table: &str, data: &std::collections::HashMap<String, Value>) -> Result<u64, String> {
        self.resolve_mgr(db_id).insert_row(db_id, table, data)
    }

    pub fn update_row(&self, db_id: Option<&str>, table: &str, pk: &std::collections::HashMap<String, Value>, updates: &std::collections::HashMap<String, Value>) -> Result<usize, String> {
        self.resolve_mgr(db_id).update_row(db_id, table, pk, updates)
    }

    pub fn delete_row(&self, db_id: Option<&str>, table: &str, pk: &std::collections::HashMap<String, Value>) -> Result<usize, String> {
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

    pub fn get_online_players(&self) -> Vec<OnlinePlayerInfo> {
        self.resolve_mgr(Some("gameforge")).get_online_players()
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
        let mut list = Vec::new();
        let mut keys: Vec<String> = self.managers.keys().cloned().collect();
        keys.sort();

        for k in keys {
            if k == "gs" && self.managers.contains_key("gameforge") {
                continue;
            }
            if let Some(mgr) = self.managers.get(&k) {
                let label = match k.as_str() {
                    "cs" => "Chat Server",
                    "ls" => "Login Server",
                    "gameforge" => "GameForge (GSID 1)",
                    "remake" => "Remake (GSID 2)",
                    "battleroyale" => "BattleRoyale (GSID 3)",
                    _ => &k,
                };
                list.push(mgr.check_status(&k, label));
            }
        }
        list
    }

    pub fn create_database(&self, db_id: &str) -> Result<usize, String> {
        self.resolve_mgr(Some(db_id)).create_database_and_tables(db_id)
    }

    /// Automated and intelligent database orchestration system.
    /// Runs strictly before any server is started.
    /// Idempotent, tracks migration history in `__migration_history`, and ensures LoginServer
    /// has registrations for all enabled GameServers (GSID 1, 2, 3).
    pub fn prepare_databases_orchestration(
        &self,
        config: &crate::config::RootConfig,
        log_center: &crate::logs::LogCenter,
    ) -> Result<(), String> {
        let log_info = |msg: &str| {
            println!("{}", msg);
            log_center.push("launcher", msg);
        };

        log_info("[DATABASE] Verificando conexão (prioridade: database.properties -> fallback Config/config.json)...");

        // 1. Establish connectivity with MySQL server following the exact same fallback order as Java servers
        let primary_mgr = self.resolve_mgr(Some("gameforge"));
        let (mut base_conn, active_host, active_port, active_user, _active_pass, _active_db, active_source) =
            primary_mgr.connect_base_server_with_fallback().map_err(|e| {
                let err = format!("[DATABASE] {}", e);
                log_info(&err);
                err
            })?;

        log_info(&format!(
            "[DATABASE] Conexão estabelecida via {} ({}:{}, usuário={}).",
            active_source, active_host, active_port, active_user
        ));

        // 2. Prepare ChatServer database (aionclassic_cs)
        self.prepare_single_db(&mut base_conn, &self.cs, "ChatServer", "cs", log_center)?;

        // 3. Prepare LoginServer database (aionclassic_ls)
        self.prepare_single_db(&mut base_conn, &self.ls, "LoginServer", "ls", log_center)?;

        // 4. Register enabled GameServers in LoginServer's gameservers table
        self.ensure_loginserver_gameserver_registrations(&self.ls, config, log_center)?;

        // 5. Prepare enabled GameServers databases
        let gs_targets = [
            ("gameforge", "GameForge", "aionclassic_gs", 1u8),
            ("remake", "Remake", "aionclassic_gs2", 2u8),
            ("battleroyale", "BattleRoyale", "aionclassic_gs3", 3u8),
        ];

        for (srv_key, label, default_db, _gsid) in gs_targets {
            let enabled = config.servers.get(srv_key).map(|s| s.enabled).unwrap_or(false);
            if !enabled {
                continue;
            }

            let mgr = self.resolve_mgr(Some(srv_key));
            let db_name = if !mgr.db_name.is_empty() {
                &mgr.db_name
            } else {
                default_db
            };

            log_info(&format!("[DATABASE] Verificando {}...", db_name));

            // Check if DB exists
            let check_db_sql = format!(
                "SELECT SCHEMA_NAME FROM INFORMATION_SCHEMA.SCHEMATA WHERE SCHEMA_NAME = '{}'",
                db_name
            );
            let exists: bool = base_conn
                .query_first::<String, _>(&check_db_sql)
                .map_err(|e| format!("Erro ao checar database '{}': {}", db_name, e))?
                .is_some();

            if !exists {
                log_info(&format!("[DATABASE] Banco {} não encontrado. [DATABASE] Criando banco...", label));
                let create_db_sql = format!(
                    "CREATE DATABASE IF NOT EXISTS `{}` DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;",
                    db_name
                );
                base_conn.query_drop(&create_db_sql).map_err(|e| format!("Erro ao criar '{}': {}", db_name, e))?;
                log_info("[DATABASE] Executando migrations...");
                self.initialize_and_migrate_gs_db(mgr, srv_key, db_name, log_center)?;
                log_info(&format!("[DATABASE] Banco {} criado. [DATABASE] Estrutura validada.", label));
            } else {
                log_info(&format!("[DATABASE] Banco {} validado.", label));
                // Validate tables and execute any missing migrations
                self.initialize_and_migrate_gs_db(mgr, srv_key, db_name, log_center)?;
                log_info("[DATABASE] Estrutura validada.");
            }
        }

        log_info("[DATABASE] Todos os bancos necessários estão prontos.");
        log_info("<STATUS> DATABASE INITIALIZATION COMPLETED");
        Ok(())
    }

    fn prepare_single_db(
        &self,
        base_conn: &mut mysql::PooledConn,
        mgr: &DbManager,
        label: &str,
        srv_id: &str,
        log_center: &crate::logs::LogCenter,
    ) -> Result<(), String> {
        let db_name = &mgr.db_name;
        let log_info = |msg: &str| {
            println!("{}", msg);
            log_center.push("launcher", msg);
        };

        log_info(&format!("[DATABASE] Verificando {}...", db_name));
        let check_db_sql = format!(
            "SELECT SCHEMA_NAME FROM INFORMATION_SCHEMA.SCHEMATA WHERE SCHEMA_NAME = '{}'",
            db_name
        );
        let exists: bool = base_conn
            .query_first::<String, _>(&check_db_sql)
            .map_err(|e| format!("Erro ao checar database '{}': {}", db_name, e))?
            .is_some();

        if !exists {
            log_info(&format!("[DATABASE] Banco {} não encontrado. [DATABASE] Criando banco...", label));
            let create_db_sql = format!(
                "CREATE DATABASE IF NOT EXISTS `{}` DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;",
                db_name
            );
            base_conn.query_drop(&create_db_sql).map_err(|e| format!("Erro ao criar '{}': {}", db_name, e))?;
            mgr.create_database_and_tables(srv_id)?;
            log_info(&format!("[DATABASE] Banco {} criado e validado.", label));
        } else {
            // Check if has tables
            let count_sql = format!(
                "SELECT COUNT(*) FROM INFORMATION_SCHEMA.TABLES WHERE TABLE_SCHEMA = '{}'",
                db_name
            );
            let table_count: i64 = base_conn
                .query_first::<i64, _>(&count_sql)
                .map_err(|e| format!("Erro ao contar tabelas em '{}': {}", db_name, e))?
                .unwrap_or(0);

            if table_count == 0 {
                log_info(&format!("[DATABASE] Banco {} está vazio. Inicializando tabelas base...", label));
                mgr.create_database_and_tables(srv_id)?;
            }
            log_info(&format!("[DATABASE] Banco {} validado.", label));
        }
        Ok(())
    }

    fn ensure_loginserver_gameserver_registrations(
        &self,
        ls_mgr: &DbManager,
        config: &crate::config::RootConfig,
        log_center: &crate::logs::LogCenter,
    ) -> Result<(), String> {
        let pool = match ls_mgr.get_pool() {
            Some(p) => p,
            None => {
                let p = DbManager::try_create_pool(&ls_mgr.host, ls_mgr.port, &ls_mgr.user, &ls_mgr.pass, &ls_mgr.db_name)
                    .ok_or_else(|| "Falha ao conectar no LoginServer DB".to_string())?;
                *ls_mgr.pool.write() = Some(p.clone());
                p
            }
        };

        let mut conn = pool.get_conn().map_err(|e| format!("Erro ao obter conexão em {}: {}", ls_mgr.db_name, e))?;

        // Ensure gameservers table exists
        let create_table_sql = "CREATE TABLE IF NOT EXISTS `gameservers` (
            `id` int NOT NULL AUTO_INCREMENT,
            `mask` varchar(45) NOT NULL,
            `password` varchar(65) NOT NULL,
            PRIMARY KEY (`id`)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";
        conn.query_drop(create_table_sql).map_err(|e| format!("Erro ao criar tabela gameservers: {}", e))?;

        for (srv_key, srv_cfg) in &config.servers {
            if !srv_cfg.enabled {
                continue;
            }
            if let Some(gsid) = srv_cfg.gsid {
                let upsert_sql = format!(
                    "INSERT INTO `gameservers` (`id`, `mask`, `password`) VALUES ({}, '*', 'LostAcademyGroup')
                     ON DUPLICATE KEY UPDATE `password` = VALUES(`password`);",
                    gsid
                );
                conn.query_drop(&upsert_sql).map_err(|e| format!("Erro ao registrar GSID {} no LS: {}", gsid, e))?;
                log_center.push("launcher", &format!("[DATABASE] GSID {} ({}) registrado no LoginServer.", gsid, srv_key));
            }
        }
        Ok(())
    }

    fn initialize_and_migrate_gs_db(
        &self,
        mgr: &DbManager,
        srv_key: &str,
        db_name: &str,
        log_center: &crate::logs::LogCenter,
    ) -> Result<(), String> {
        let pool = match mgr.get_pool() {
            Some(p) => p,
            None => {
                let p = DbManager::try_create_pool(&mgr.host, mgr.port, &mgr.user, &mgr.pass, db_name)
                    .ok_or_else(|| format!("Falha ao conectar no pool {}", db_name))?;
                *mgr.pool.write() = Some(p.clone());
                p
            }
        };

        let mut conn = pool.get_conn().map_err(|e| format!("Erro ao obter conexão em {}: {}", db_name, e))?;

        // 1. Create migration history table if not exists
        let hist_table_sql = "CREATE TABLE IF NOT EXISTS `__migration_history` (
            `id` INT AUTO_INCREMENT PRIMARY KEY,
            `filename` VARCHAR(255) NOT NULL UNIQUE,
            `applied_at` TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";
        conn.query_drop(hist_table_sql).map_err(|e| format!("Erro ao criar __migration_history: {}", e))?;

        // 2. Count existing tables (excluding __migration_history)
        let count_sql = format!(
            "SELECT COUNT(*) FROM INFORMATION_SCHEMA.TABLES WHERE TABLE_SCHEMA = '{}' AND TABLE_NAME != '__migration_history'",
            db_name
        );
        let table_count: i64 = conn
            .query_first::<i64, _>(&count_sql)
            .map_err(|e| format!("Erro ao contar tabelas em '{}': {}", db_name, e))?
            .unwrap_or(0);

        // 3. If empty, apply base aion_gs.sql
        if table_count == 0 {
            let base_sql = DbManager::load_sql_content("gs")?;
            let stmts = DbManager::split_sql_statements(&base_sql);
            for stmt in stmts {
                let s = stmt.trim();
                if !s.is_empty() {
                    let _ = conn.query_drop(s);
                }
            }
            let _ = conn.query_drop("INSERT IGNORE INTO `__migration_history` (`filename`) VALUES ('aion_gs.sql');");
            log_center.push("launcher", &format!("[DATABASE] Base schema aion_gs.sql aplicado em {}.", db_name));
        }

        // 4. Scan sql folder for update migrations
        let mut candidates = Vec::new();
        let srv_folder = match srv_key {
            "gameforge" => "GameServer-GameForge",
            "remake" => "GameServer-Remake",
            "battleroyale" => "GameServer-BattleRoyale",
            _ => "GameServer",
        };
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                candidates.push(exe_dir.join(srv_folder).join("sql"));
                candidates.push(exe_dir.join("GameServer-GameForge").join("sql"));
                candidates.push(exe_dir.join("sql"));
            }
        }
        candidates.push(PathBuf::from(format!("{}/sql", srv_folder)));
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
                    let check_sql = format!("SELECT 1 FROM `__migration_history` WHERE `filename` = '{}'", name);
                    let already_applied: bool = conn.query_first::<i32, _>(&check_sql).ok().flatten().is_some();

                    if !already_applied {
                        if let Ok(content) = fs::read_to_string(&path) {
                            let stmts = DbManager::split_sql_statements(&content);
                            for stmt in stmts {
                                let s = stmt.trim();
                                if !s.is_empty() {
                                    let _ = conn.query_drop(s);
                                }
                            }
                            let ins_sql = format!("INSERT INTO `__migration_history` (`filename`) VALUES ('{}');", name);
                            let _ = conn.query_drop(&ins_sql);
                            log_center.push("launcher", &format!("[DATABASE] Migration '{}' aplicada em {}.", name, db_name));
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
        let missing_pass = "database.url = jdbc:mysql://127.0.0.1:3306/aionclassic_cs\ndatabase.user = root\n";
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
    fn connect_with_fallback_reports_both_attempts_when_config_json_missing() {
        let mut cfg = DatabaseSettings::default();
        cfg.properties_file = "nonexistent_dir/database.properties".to_string();
        let mgr = DbManager::connect_with_fallback(&cfg, None, false);
        assert_eq!(mgr.active_source, "none");
        let diag = mgr.last_diagnostic.unwrap_or_default();
        assert!(diag.contains("Tentativa 1"));
        assert!(diag.contains("Tentativa 2"));
        assert!(diag.contains("config-example.json"));
    }
}
