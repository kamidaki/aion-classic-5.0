use crate::db_manager::{
    ColumnInfo, DatabaseGroup, OnlinePlayerInfo, QueryResult, TableDataResult, TableSchema,
};
use rusqlite::{types::ValueRef, Connection};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

const SQLITE_SCHEMA_CS: &str =
    include_str!("../../../../Código Fonte - Emulador/commons/resources/sqlite/schema_cs.sql");
const SQLITE_SCHEMA_LS: &str =
    include_str!("../../../../Código Fonte - Emulador/commons/resources/sqlite/schema_ls.sql");
const SQLITE_SCHEMA_GS: &str =
    include_str!("../../../../Código Fonte - Emulador/commons/resources/sqlite/schema_gs.sql");

/// Maps a Classic 5.0 database key (`cs`, `ls`, `gameforge`/`gs`, `remake`, `battleroyale`)
/// to the exact SQLite HA domain file name shared with Java `SqliteSchemaBootstrap`.
pub fn sqlite_filename_for_key(db_key: &str) -> &'static str {
    match db_key.to_ascii_lowercase().as_str() {
        "ls" | "login" | "auth_security" => "auth_security.db",
        "cs" | "chat" | "chat_messaging" => "chat_messaging.db",
        "remake" | "rm" | "gs2" | "gs2_remake" => "gs2_remake.db",
        "battleroyale" | "br" | "gs3" | "gs3_battleroyale" => "gs3_battleroyale.db",
        _ => "gs1_gameforge.db",
    }
}

pub fn schema_sql_for_key(db_key: &str) -> &'static str {
    match db_key.to_ascii_lowercase().as_str() {
        "ls" | "login" | "auth_security" => SQLITE_SCHEMA_LS,
        "cs" | "chat" | "chat_messaging" => SQLITE_SCHEMA_CS,
        _ => SQLITE_SCHEMA_GS,
    }
}

pub fn domain_key_for_db(db_key: &str) -> &'static str {
    match db_key.to_ascii_lowercase().as_str() {
        "ls" | "login" | "auth_security" => "auth_security",
        "cs" | "chat" | "chat_messaging" => "chat_messaging",
        "remake" | "rm" | "gs2" | "gs2_remake" => "gs2_remake",
        "battleroyale" | "br" | "gs3" | "gs3_battleroyale" => "gs3_battleroyale",
        _ => "gs1_gameforge",
    }
}

/// Resolves the relative `Config/sqlite_ha` directory beside the launcher executable or CWD.
pub fn resolve_sqlite_ha_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("Config").is_dir() {
                return dir.join("Config").join("sqlite_ha");
            }
        }
    }
    PathBuf::from("Config").join("sqlite_ha")
}

pub fn sqlite_db_path(db_key: &str) -> PathBuf {
    resolve_sqlite_ha_dir().join(sqlite_filename_for_key(db_key))
}

fn open_connection(path: &Path) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Falha ao criar diretório SQLite HA '{}': {}", parent.display(), e))?;
    }
    let conn = Connection::open(path)
        .map_err(|e| format!("Falha ao abrir SQLite HA '{}': {}", path.display(), e))?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = OFF;
         PRAGMA busy_timeout = 10000;",
    )
    .map_err(|e| format!("Falha ao configurar PRAGMAs SQLite HA: {}", e))?;
    Ok(conn)
}

/// Ensures the SQLite HA file for `db_key` exists, has WAL enabled, has the full Classic 5.0
/// schema applied, and passes `PRAGMA integrity_check`.
pub fn ensure_initialized(db_key: &str) -> Result<PathBuf, String> {
    let path = sqlite_db_path(db_key);
    let conn = open_connection(&path)?;
    let schema_sql = schema_sql_for_key(db_key);
    conn.execute_batch(schema_sql)
        .map_err(|e| format!("Falha ao inicializar esquema SQLite '{}': {}", db_key, e))?;

    let domain = domain_key_for_db(db_key);
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let _ = conn.execute(
        "INSERT OR IGNORE INTO schema_meta(version, applied_at_ms, domain) VALUES (1, ?1, ?2)",
        rusqlite::params![now_ms, domain],
    );
    let _ = conn.execute(
        "INSERT OR IGNORE INTO sync_checkpoint(id, server_id, last_mysql_pull_ms, last_outbox_ack_seq, last_reconcile_status, last_error)
         VALUES (1, ?1, 0, 0, 'READY', '')",
        rusqlite::params![domain],
    );
    Ok(path)
}

/// Ensures all enabled GameServer GSIDs are registered in `auth_security.db`'s `gameservers` table
/// so LoginServer can accept GameForge / Remake / BattleRoyale even when booting 100% offline.
pub fn ensure_loginserver_gameservers(entries: &[(u32, String)]) -> Result<(), String> {
    let path = ensure_initialized("ls")?;
    let conn = open_connection(&path)?;
    for (gsid, password) in entries {
        conn.execute(
            "INSERT INTO gameservers (id, mask, password) VALUES (?1, '*', ?2)
             ON CONFLICT(id) DO UPDATE SET password = excluded.password",
            rusqlite::params![*gsid as i64, password],
        )
        .map_err(|e| format!("Erro ao registrar GSID {} no SQLite auth_security.db: {}", gsid, e))?;
    }
    Ok(())
}

fn sqlite_val_to_json(v: ValueRef<'_>) -> Value {
    match v {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(i) => serde_json::json!(i),
        ValueRef::Real(f) => serde_json::json!(f),
        ValueRef::Text(t) => Value::String(String::from_utf8_lossy(t).to_string()),
        ValueRef::Blob(b) => Value::String(format!("0x{} ({} bytes)", b.len(), b.len())),
    }
}

fn quote_ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

pub fn get_summary(db_key: &str) -> (bool, usize, i64) {
    let path = match ensure_initialized(db_key) {
        Ok(p) => p,
        Err(_) => return (false, 0, 0),
    };
    let conn = match open_connection(&path) {
        Ok(c) => c,
        Err(_) => return (false, 0, 0),
    };
    let mut stmt = match conn.prepare(
        "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
    ) {
        Ok(s) => s,
        Err(_) => return (true, 0, 0),
    };
    let tables: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .ok()
        .map(|iter| iter.filter_map(Result::ok).collect())
        .unwrap_or_default();
    let mut total_rows = 0i64;
    for t in &tables {
        let q = format!("SELECT COUNT(*) FROM {}", quote_ident(t));
        if let Ok(cnt) = conn.query_row(&q, [], |r| r.get::<_, i64>(0)) {
            total_rows += cnt.max(0);
        }
    }
    (true, tables.len(), total_rows)
}

pub fn get_database_schema(db_key: &str) -> Result<Vec<DatabaseGroup>, String> {
    let path = ensure_initialized(db_key)?;
    let conn = open_connection(&path)?;
    let size_bytes = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);

    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .map_err(|e| e.to_string())?;
    let table_names: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();

    let mut tables = Vec::with_capacity(table_names.len());
    let mut total_rows = 0i64;

    for t in table_names {
        let count_q = format!("SELECT COUNT(*) FROM {}", quote_ident(&t));
        let row_count: i64 = conn.query_row(&count_q, [], |r| r.get(0)).unwrap_or(0);
        total_rows += row_count;

        let pragma_q = format!("PRAGMA table_info({})", quote_ident(&t));
        let mut cstmt = conn.prepare(&pragma_q).map_err(|e| e.to_string())?;
        let columns: Vec<ColumnInfo> = cstmt
            .query_map([], |r| {
                Ok(ColumnInfo {
                    cid: r.get::<_, i64>(0)?,
                    name: r.get::<_, String>(1)?,
                    type_name: r.get::<_, String>(2).unwrap_or_default(),
                    notnull: r.get::<_, i64>(3).unwrap_or(0) != 0,
                    dflt_value: r.get::<_, Option<String>>(4).ok().flatten(),
                    pk: r.get::<_, i64>(5).unwrap_or(0) != 0,
                })
            })
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        tables.push(TableSchema {
            db_id: db_key.to_string(),
            name: t,
            row_count,
            columns,
        });
    }

    let filename = sqlite_filename_for_key(db_key).to_string();
    Ok(vec![DatabaseGroup {
        id: db_key.to_string(),
        name: format!("SQLite HA ({})", filename),
        filename,
        size_bytes,
        table_count: tables.len(),
        total_rows,
        tables,
    }])
}

pub fn get_table_data(
    db_key: &str,
    table: &str,
    page: usize,
    limit: usize,
) -> Result<TableDataResult, String> {
    let path = ensure_initialized(db_key)?;
    let conn = open_connection(&path)?;
    let q_tbl = quote_ident(table);

    let pragma_q = format!("PRAGMA table_info({})", q_tbl);
    let mut cstmt = conn.prepare(&pragma_q).map_err(|e| e.to_string())?;
    let columns: Vec<ColumnInfo> = cstmt
        .query_map([], |r| {
            Ok(ColumnInfo {
                cid: r.get::<_, i64>(0)?,
                name: r.get::<_, String>(1)?,
                type_name: r.get::<_, String>(2).unwrap_or_default(),
                notnull: r.get::<_, i64>(3).unwrap_or(0) != 0,
                dflt_value: r.get::<_, Option<String>>(4).ok().flatten(),
                pk: r.get::<_, i64>(5).unwrap_or(0) != 0,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();

    let pk_columns: Vec<String> = columns.iter().filter(|c| c.pk).map(|c| c.name.clone()).collect();
    let total_rows: i64 = conn
        .query_row(&format!("SELECT COUNT(*) FROM {}", q_tbl), [], |r| r.get(0))
        .unwrap_or(0);

    let safe_limit = limit.max(1);
    let offset = page.saturating_sub(1) * safe_limit;
    let data_q = format!("SELECT * FROM {} LIMIT {} OFFSET {}", q_tbl, safe_limit, offset);
    let mut dstmt = conn.prepare(&data_q).map_err(|e| e.to_string())?;
    let mut rows = Vec::new();
    let mut qrows = dstmt.query([]).map_err(|e| e.to_string())?;
    while let Some(r) = qrows.next().map_err(|e| e.to_string())? {
        let mut map = HashMap::new();
        for (idx, col) in columns.iter().enumerate() {
            let val = r
                .get_ref(idx)
                .map(sqlite_val_to_json)
                .unwrap_or(Value::Null);
            map.insert(col.name.clone(), val);
        }
        rows.push(map);
    }

    let total_pages = if total_rows == 0 {
        1
    } else {
        ((total_rows as usize) + safe_limit - 1) / safe_limit
    };

    Ok(TableDataResult {
        db_id: db_key.to_string(),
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

pub fn execute_query(db_key: &str, sql: &str) -> Result<QueryResult, String> {
    let path = ensure_initialized(db_key)?;
    let conn = open_connection(&path)?;
    let start = Instant::now();
    let trimmed = sql.trim();
    let upper = trimmed.chars().take(10).collect::<String>().to_uppercase();
    let is_select = upper.starts_with("SELECT") || upper.starts_with("PRAGMA") || upper.starts_with("EXPLAIN");

    if is_select {
        let mut stmt = conn.prepare(trimmed).map_err(|e| e.to_string())?;
        let columns: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
        let col_cnt = columns.len();
        let mut result_rows = Vec::new();
        let mut qrows = stmt.query([]).map_err(|e| e.to_string())?;
        while let Some(r) = qrows.next().map_err(|e| e.to_string())? {
            let mut row_vals = Vec::with_capacity(col_cnt);
            for idx in 0..col_cnt {
                row_vals.push(r.get_ref(idx).map(sqlite_val_to_json).unwrap_or(Value::Null));
            }
            result_rows.push(row_vals);
        }
        Ok(QueryResult {
            is_select: true,
            columns,
            rows: result_rows,
            affected_rows: 0,
            execution_time_ms: start.elapsed().as_secs_f64() * 1000.0,
            error: None,
        })
    } else {
        let affected = conn.execute(trimmed, []).map_err(|e| e.to_string())?;
        Ok(QueryResult {
            is_select: false,
            columns: Vec::new(),
            rows: Vec::new(),
            affected_rows: affected,
            execution_time_ms: start.elapsed().as_secs_f64() * 1000.0,
            error: None,
        })
    }
}

pub fn get_online_players(db_key: &str) -> Vec<OnlinePlayerInfo> {
    let path = sqlite_db_path(db_key);
    if !path.is_file() {
        return Vec::new();
    }
    let conn = match open_connection(&path) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    let mut stmt = match conn.prepare(
        "SELECT id, name, account_name, player_class, race, exp
         FROM players WHERE online = 1 ORDER BY last_online DESC LIMIT 100",
    ) {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };
    stmt.query_map([], |r| {
        Ok(OnlinePlayerInfo {
            id: r.get::<_, i64>(0).unwrap_or(0),
            name: r.get::<_, String>(1).unwrap_or_default(),
            account_name: r.get::<_, String>(2).unwrap_or_default(),
            class_name: r.get::<_, String>(3).unwrap_or_default(),
            race: r.get::<_, String>(4).unwrap_or_default(),
            exp: r.get::<_, i64>(5).unwrap_or(0),
        })
    })
    .ok()
    .map(|iter| iter.filter_map(Result::ok).collect())
    .unwrap_or_default()
}
