use chrono::{DateTime, Utc};
use eg_core::{
    AnalysisSession, AppConfig, ClientProfile, CompatibilityProfile, DiffDecision, EgError,
    EgResult, EmulatorProfile, GameVersionProfile, PipelineCheckpoint, ReverseEngineeringSession,
    StageStatus, StagedAiProposal, StagedProposalStatus,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinaryCacheEntry {
    pub sha256: String,
    pub binary_path: String,
    pub file_size: u64,
    pub tool_version: String,
    pub status: String,
    pub packed_detected: bool,
    pub payload_json: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffDecisionRecord {
    pub diff_id: String,
    pub decision: DiffDecision,
    pub note: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionHistoryRecord {
    pub tx_id: String,
    pub target_path: String,
    pub backup_path: String,
    pub action: String,
    pub simulated: bool,
    pub rolled_back: bool,
    pub status: String,
    pub summary: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiCacheRecord {
    pub prompt_hash: String,
    pub model: String,
    pub response_text: String,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub estimated_cost_usd: f64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationHistoryEntry {
    pub id: i64,
    pub category: String,
    pub action: String,
    pub status: String,
    pub details: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReDllInventoryRecord {
    pub sha256: String,
    pub dll_name: String,
    pub dll_path: String,
    pub file_size: u64,
    pub entropy: f64,
    pub packed: bool,
    pub rtti_class_count: usize,
    pub quest_class_count: usize,
    pub instance_class_count: usize,
    pub ghidra_status: String,
    pub notes: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReEvidenceRecord {
    pub id: i64,
    pub entity_kind: String, // "QUEST" | "INSTANCE" | "NPC" | "PROTOCOL"
    pub entity_id: u64,
    pub dll_name: String,
    pub dll_sha256: String,
    pub symbol_name: String,
    pub address: String,
    pub evidence_kind: String, // "RTTI_CLASS" | "GHIDRA_FUNCTION" | "GHIDRA_XREF" | "GHIDRA_PSEUDOCODE" | "CONSTANT_MATCH"
    pub certainty: String,     // "DIRECT" | "INDIRECT" | "PARTIAL" | "INFERRED" | "UNIDENTIFIED"
    pub snippet: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainAuditHistoryRecord {
    pub id: i64,
    pub domain: String,
    pub action: String,
    pub records_affected: usize,
    pub status: String,
    pub details_json: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationManifestRecord {
    pub id: String,
    pub client_version: String,
    pub output_dir: String,
    pub compile_ok: bool,
    pub boot_errors: usize,
    pub boot_warns: usize,
    pub manifest_json: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct Database {
    path: PathBuf,
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: &Path) -> EgResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| EgError::io(parent, e))?;
        }
        let conn = Connection::open(path).map_err(|e| EgError::Database(e.to_string()))?;
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.pragma_update(None, "busy_timeout", 5000)
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.pragma_update(None, "synchronous", "NORMAL")
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.pragma_update(None, "foreign_keys", "ON")
            .map_err(|e| EgError::Database(e.to_string()))?;

        let db = Self {
            path: path.to_path_buf(),
            conn: Arc::new(Mutex::new(conn)),
        };
        db.migrate()?;
        Ok(db)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn migrate(&self) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS app_config (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS profiles (
                kind TEXT NOT NULL,
                id TEXT NOT NULL,
                name TEXT NOT NULL,
                json TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                PRIMARY KEY (kind, id)
            );

            CREATE TABLE IF NOT EXISTS analysis_sessions (
                id TEXT PRIMARY KEY,
                kind TEXT NOT NULL,
                client_profile_id TEXT NOT NULL,
                emulator_profile_id TEXT NOT NULL,
                status TEXT NOT NULL,
                files_analyzed INTEGER NOT NULL,
                divergences_found INTEGER NOT NULL,
                missing_files INTEGER NOT NULL,
                corrections_available INTEGER NOT NULL,
                components_generated INTEGER NOT NULL,
                json TEXT NOT NULL,
                started_at TEXT NOT NULL,
                finished_at TEXT
            );

            CREATE TABLE IF NOT EXISTS re_sessions (
                id TEXT PRIMARY KEY,
                client_profile_id TEXT NOT NULL,
                binary_sha256 TEXT NOT NULL,
                status TEXT NOT NULL,
                json TEXT NOT NULL,
                started_at TEXT NOT NULL,
                finished_at TEXT
            );

            CREATE TABLE IF NOT EXISTS binary_cache (
                sha256 TEXT NOT NULL,
                tool_version TEXT NOT NULL,
                binary_path TEXT NOT NULL,
                file_size INTEGER NOT NULL,
                status TEXT NOT NULL,
                packed_detected INTEGER NOT NULL,
                payload_json TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                PRIMARY KEY (sha256, tool_version)
            );

            CREATE TABLE IF NOT EXISTS diff_decisions (
                diff_id TEXT PRIMARY KEY,
                decision TEXT NOT NULL,
                note TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS correction_history (
                tx_id TEXT PRIMARY KEY,
                target_path TEXT NOT NULL,
                backup_path TEXT NOT NULL,
                action TEXT NOT NULL,
                simulated INTEGER NOT NULL,
                rolled_back INTEGER NOT NULL,
                status TEXT NOT NULL,
                summary TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS ai_cache (
                prompt_hash TEXT PRIMARY KEY,
                model TEXT NOT NULL,
                response_text TEXT NOT NULL,
                prompt_tokens INTEGER NOT NULL,
                completion_tokens INTEGER NOT NULL,
                estimated_cost_usd REAL NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS operation_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                category TEXT NOT NULL,
                action TEXT NOT NULL,
                status TEXT NOT NULL,
                details TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS pipeline_checkpoints (
                stage_key TEXT PRIMARY KEY,
                status TEXT NOT NULL,
                fingerprint TEXT NOT NULL,
                summary TEXT NOT NULL,
                payload_json TEXT NOT NULL,
                duration_ms INTEGER NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS ai_staged_proposals (
                proposal_id TEXT PRIMARY KEY,
                prompt_hash TEXT NOT NULL,
                trigger_kind TEXT NOT NULL,
                status TEXT NOT NULL,
                target_relative_path TEXT NOT NULL,
                json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS ai_daily_budget (
                day TEXT PRIMARY KEY,
                calls_used INTEGER NOT NULL,
                cost_usd REAL NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS re_dll_inventory (
                sha256 TEXT PRIMARY KEY,
                dll_name TEXT NOT NULL,
                dll_path TEXT NOT NULL,
                file_size INTEGER NOT NULL,
                entropy REAL NOT NULL,
                packed INTEGER NOT NULL,
                rtti_class_count INTEGER NOT NULL,
                quest_class_count INTEGER NOT NULL,
                instance_class_count INTEGER NOT NULL,
                ghidra_status TEXT NOT NULL,
                notes TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS re_evidence_index (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                entity_kind TEXT NOT NULL,
                entity_id INTEGER NOT NULL,
                dll_name TEXT NOT NULL,
                dll_sha256 TEXT NOT NULL,
                symbol_name TEXT NOT NULL,
                address TEXT NOT NULL,
                evidence_kind TEXT NOT NULL,
                certainty TEXT NOT NULL,
                snippet TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_re_evidence_entity
                ON re_evidence_index(entity_kind, entity_id);
            CREATE INDEX IF NOT EXISTS idx_re_evidence_dll
                ON re_evidence_index(dll_sha256, entity_kind);

            CREATE TABLE IF NOT EXISTS domain_audit_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                domain TEXT NOT NULL,
                action TEXT NOT NULL,
                records_affected INTEGER NOT NULL,
                status TEXT NOT NULL,
                details_json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS generation_manifests (
                id TEXT PRIMARY KEY,
                client_version TEXT NOT NULL,
                output_dir TEXT NOT NULL,
                compile_ok INTEGER NOT NULL,
                boot_errors INTEGER NOT NULL,
                boot_warns INTEGER NOT NULL,
                manifest_json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            "#,
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn load_config(&self) -> EgResult<Option<AppConfig>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let raw: Option<String> = conn
            .query_row("SELECT json FROM app_config WHERE id = 1", [], |r| r.get(0))
            .optional()
            .map_err(|e| EgError::Database(e.to_string()))?;
        match raw {
            Some(s) => Ok(Some(serde_json::from_str(&s)?)),
            None => Ok(None),
        }
    }

    pub fn save_config(&self, cfg: &AppConfig) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let json = serde_json::to_string(cfg)?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO app_config (id, json, updated_at) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET json = excluded.json, updated_at = excluded.updated_at",
            params![json, now],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn upsert_profile<T: Serialize>(&self, kind: &str, id: &str, name: &str, value: &T) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let json = serde_json::to_string(value)?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO profiles (kind, id, name, json, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(kind, id) DO UPDATE SET name = excluded.name, json = excluded.json, updated_at = excluded.updated_at",
            params![kind, id, name, json, now],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list_profiles<T: for<'de> Deserialize<'de>>(&self, kind: &str) -> EgResult<Vec<T>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut stmt = conn
            .prepare("SELECT json FROM profiles WHERE kind = ?1 ORDER BY updated_at DESC")
            .map_err(|e| EgError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![kind], |r| r.get::<_, String>(0))
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            let s = row.map_err(|e| EgError::Database(e.to_string()))?;
            out.push(serde_json::from_str(&s)?);
        }
        Ok(out)
    }

    pub fn delete_profile(&self, kind: &str, id: &str) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.execute(
            "DELETE FROM profiles WHERE kind = ?1 AND id = ?2",
            params![kind, id],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn seed_default_profiles(
        &self,
        client_path: &str,
        emulator_path: &str,
    ) -> EgResult<()> {
        if self.list_profiles::<ClientProfile>("client")?.is_empty() {
            let p = ClientProfile::default_gameforge_50(client_path);
            self.upsert_profile("client", &p.id, &p.name, &p)?;
        }
        if self.list_profiles::<EmulatorProfile>("emulator")?.is_empty() {
            let p = EmulatorProfile::default_gameforge_gs(emulator_path);
            self.upsert_profile("emulator", &p.id, &p.name, &p)?;
        }
        if self.list_profiles::<GameVersionProfile>("version")?.is_empty() {
            let p = GameVersionProfile::aion_classic_50_eu();
            self.upsert_profile("version", &p.id, &p.display_name, &p)?;
        }
        if self
            .list_profiles::<CompatibilityProfile>("compatibility")?
            .is_empty()
        {
            let p = CompatibilityProfile::default_profile();
            self.upsert_profile("compatibility", &p.id, &p.name, &p)?;
        }
        Ok(())
    }

    pub fn save_analysis_session(&self, session: &AnalysisSession) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let json = serde_json::to_string(session)?;
        conn.execute(
            "INSERT INTO analysis_sessions (
                id, kind, client_profile_id, emulator_profile_id, status,
                files_analyzed, divergences_found, missing_files,
                corrections_available, components_generated, json, started_at, finished_at
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)
             ON CONFLICT(id) DO UPDATE SET
                status = excluded.status,
                files_analyzed = excluded.files_analyzed,
                divergences_found = excluded.divergences_found,
                missing_files = excluded.missing_files,
                corrections_available = excluded.corrections_available,
                components_generated = excluded.components_generated,
                json = excluded.json,
                finished_at = excluded.finished_at",
            params![
                session.id,
                session.kind,
                session.client_profile_id,
                session.emulator_profile_id,
                session.status,
                session.files_analyzed as i64,
                session.divergences_found as i64,
                session.missing_files as i64,
                session.corrections_available as i64,
                session.components_generated as i64,
                json,
                session.started_at.to_rfc3339(),
                session.finished_at.map(|d| d.to_rfc3339()),
            ],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list_analysis_sessions(&self, limit: usize) -> EgResult<Vec<AnalysisSession>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut stmt = conn
            .prepare("SELECT json FROM analysis_sessions ORDER BY started_at DESC LIMIT ?1")
            .map_err(|e| EgError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![limit as i64], |r| r.get::<_, String>(0))
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(
                &row.map_err(|e| EgError::Database(e.to_string()))?,
            )?);
        }
        Ok(out)
    }

    pub fn save_re_session(&self, session: &ReverseEngineeringSession) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let json = serde_json::to_string(session)?;
        conn.execute(
            "INSERT INTO re_sessions (id, client_profile_id, binary_sha256, status, json, started_at, finished_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(id) DO UPDATE SET status=excluded.status, json=excluded.json, finished_at=excluded.finished_at",
            params![
                session.id,
                session.client_profile_id,
                session.binary_sha256,
                session.status,
                json,
                session.started_at.to_rfc3339(),
                session.finished_at.map(|d| d.to_rfc3339()),
            ],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list_re_sessions(&self, limit: usize) -> EgResult<Vec<ReverseEngineeringSession>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut stmt = conn
            .prepare("SELECT json FROM re_sessions ORDER BY started_at DESC LIMIT ?1")
            .map_err(|e| EgError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![limit as i64], |r| r.get::<_, String>(0))
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(
                &row.map_err(|e| EgError::Database(e.to_string()))?,
            )?);
        }
        Ok(out)
    }

    pub fn get_binary_cache(
        &self,
        sha256: &str,
        tool_version: &str,
    ) -> EgResult<Option<BinaryCacheEntry>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.query_row(
            "SELECT sha256, binary_path, file_size, tool_version, status, packed_detected, payload_json, updated_at
             FROM binary_cache WHERE sha256 = ?1 AND tool_version = ?2",
            params![sha256, tool_version],
            |r| {
                let ts: String = r.get(7)?;
                Ok(BinaryCacheEntry {
                    sha256: r.get(0)?,
                    binary_path: r.get(1)?,
                    file_size: r.get::<_, i64>(2)? as u64,
                    tool_version: r.get(3)?,
                    status: r.get(4)?,
                    packed_detected: r.get::<_, i64>(5)? != 0,
                    payload_json: r.get(6)?,
                    updated_at: DateTime::parse_from_rfc3339(&ts)
                        .map(|d| d.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            },
        )
        .optional()
        .map_err(|e| EgError::Database(e.to_string()))
    }

    pub fn put_binary_cache(&self, entry: &BinaryCacheEntry) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.execute(
            "INSERT INTO binary_cache (sha256, tool_version, binary_path, file_size, status, packed_detected, payload_json, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)
             ON CONFLICT(sha256, tool_version) DO UPDATE SET
                binary_path=excluded.binary_path,
                file_size=excluded.file_size,
                status=excluded.status,
                packed_detected=excluded.packed_detected,
                payload_json=excluded.payload_json,
                updated_at=excluded.updated_at",
            params![
                entry.sha256,
                entry.tool_version,
                entry.binary_path,
                entry.file_size as i64,
                entry.status,
                if entry.packed_detected { 1 } else { 0 },
                entry.payload_json,
                entry.updated_at.to_rfc3339(),
            ],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn invalidate_binary_cache_by_path(&self, binary_path: &str) -> EgResult<usize> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.execute(
            "DELETE FROM binary_cache WHERE binary_path = ?1",
            params![binary_path],
        )
        .map_err(|e| EgError::Database(e.to_string()))
    }

    pub fn set_diff_decision(&self, diff_id: &str, decision: DiffDecision, note: &str) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let dec_json = serde_json::to_string(&decision)?;
        conn.execute(
            "INSERT INTO diff_decisions (diff_id, decision, note, updated_at) VALUES (?1,?2,?3,?4)
             ON CONFLICT(diff_id) DO UPDATE SET decision=excluded.decision, note=excluded.note, updated_at=excluded.updated_at",
            params![diff_id, dec_json, note, Utc::now().to_rfc3339()],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn load_all_diff_decisions(&self) -> EgResult<Vec<DiffDecisionRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut stmt = conn
            .prepare("SELECT diff_id, decision, note, updated_at FROM diff_decisions")
            .map_err(|e| EgError::Database(e.to_string()))?;
        let rows = stmt
            .query_map([], |r| {
                let d: String = r.get(1)?;
                let ts: String = r.get(3)?;
                Ok((r.get::<_, String>(0)?, d, r.get::<_, String>(2)?, ts))
            })
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            let (diff_id, dec_s, note, ts) = row.map_err(|e| EgError::Database(e.to_string()))?;
            let decision: DiffDecision = serde_json::from_str(&dec_s)?;
            let updated_at = DateTime::parse_from_rfc3339(&ts)
                .map(|x| x.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());
            out.push(DiffDecisionRecord {
                diff_id,
                decision,
                note,
                updated_at,
            });
        }
        Ok(out)
    }

    pub fn record_correction(&self, rec: &CorrectionHistoryRecord) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.execute(
            "INSERT INTO correction_history (tx_id, target_path, backup_path, action, simulated, rolled_back, status, summary, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)
             ON CONFLICT(tx_id) DO UPDATE SET rolled_back=excluded.rolled_back, status=excluded.status, summary=excluded.summary",
            params![
                rec.tx_id,
                rec.target_path,
                rec.backup_path,
                rec.action,
                if rec.simulated { 1 } else { 0 },
                if rec.rolled_back { 1 } else { 0 },
                rec.status,
                rec.summary,
                rec.created_at.to_rfc3339(),
            ],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list_corrections(&self, limit: usize) -> EgResult<Vec<CorrectionHistoryRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut stmt = conn
            .prepare(
                "SELECT tx_id, target_path, backup_path, action, simulated, rolled_back, status, summary, created_at
                 FROM correction_history ORDER BY created_at DESC LIMIT ?1",
            )
            .map_err(|e| EgError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                let ts: String = r.get(8)?;
                Ok(CorrectionHistoryRecord {
                    tx_id: r.get(0)?,
                    target_path: r.get(1)?,
                    backup_path: r.get(2)?,
                    action: r.get(3)?,
                    simulated: r.get::<_, i64>(4)? != 0,
                    rolled_back: r.get::<_, i64>(5)? != 0,
                    status: r.get(6)?,
                    summary: r.get(7)?,
                    created_at: DateTime::parse_from_rfc3339(&ts)
                        .map(|d| d.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            })
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| EgError::Database(e.to_string()))?);
        }
        Ok(out)
    }

    pub fn get_ai_cache(&self, prompt_hash: &str) -> EgResult<Option<AiCacheRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.query_row(
            "SELECT prompt_hash, model, response_text, prompt_tokens, completion_tokens, estimated_cost_usd, created_at
             FROM ai_cache WHERE prompt_hash = ?1",
            params![prompt_hash],
            |r| {
                let ts: String = r.get(6)?;
                Ok(AiCacheRecord {
                    prompt_hash: r.get(0)?,
                    model: r.get(1)?,
                    response_text: r.get(2)?,
                    prompt_tokens: r.get::<_, i64>(3)? as u64,
                    completion_tokens: r.get::<_, i64>(4)? as u64,
                    estimated_cost_usd: r.get(5)?,
                    created_at: DateTime::parse_from_rfc3339(&ts)
                        .map(|d| d.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            },
        )
        .optional()
        .map_err(|e| EgError::Database(e.to_string()))
    }

    pub fn put_ai_cache(&self, rec: &AiCacheRecord) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.execute(
            "INSERT INTO ai_cache (prompt_hash, model, response_text, prompt_tokens, completion_tokens, estimated_cost_usd, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(prompt_hash) DO UPDATE SET response_text=excluded.response_text, created_at=excluded.created_at",
            params![
                rec.prompt_hash,
                rec.model,
                rec.response_text,
                rec.prompt_tokens as i64,
                rec.completion_tokens as i64,
                rec.estimated_cost_usd,
                rec.created_at.to_rfc3339(),
            ],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn ai_daily_cost_usd(&self) -> EgResult<f64> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let today_prefix = format!("{}%", Utc::now().format("%Y-%m-%d"));
        let sum: f64 = conn
            .query_row(
                "SELECT COALESCE(SUM(estimated_cost_usd), 0.0) FROM ai_cache WHERE created_at LIKE ?1",
                params![today_prefix],
                |r| r.get(0),
            )
            .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(sum)
    }

    pub fn record_operation(
        &self,
        category: &str,
        action: &str,
        status: &str,
        details: &str,
    ) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let safe_details = eg_core::redact_secrets(details);
        conn.execute(
            "INSERT INTO operation_history (category, action, status, details, created_at) VALUES (?1,?2,?3,?4,?5)",
            params![category, action, status, safe_details, Utc::now().to_rfc3339()],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list_operations(&self, limit: usize) -> EgResult<Vec<OperationHistoryEntry>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, category, action, status, details, created_at
                 FROM operation_history ORDER BY id DESC LIMIT ?1",
            )
            .map_err(|e| EgError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                let ts: String = r.get(5)?;
                Ok(OperationHistoryEntry {
                    id: r.get(0)?,
                    category: r.get(1)?,
                    action: r.get(2)?,
                    status: r.get(3)?,
                    details: r.get(4)?,
                    created_at: DateTime::parse_from_rfc3339(&ts)
                        .map(|d| d.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            })
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| EgError::Database(e.to_string()))?);
        }
        Ok(out)
    }

    // -------------------------------------------------------------------------
    // v2: Pipeline Checkpoints (Composite DAG Fingerprint Cache)
    // -------------------------------------------------------------------------

    pub fn get_pipeline_checkpoint(&self, stage_key: &str) -> EgResult<Option<PipelineCheckpoint>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.query_row(
            "SELECT stage_key, status, fingerprint, summary, payload_json, duration_ms, updated_at
             FROM pipeline_checkpoints WHERE stage_key = ?1",
            params![stage_key],
            |r| {
                let status_str: String = r.get(1)?;
                let ts: String = r.get(6)?;
                let status = parse_stage_status(&status_str);
                Ok(PipelineCheckpoint {
                    stage_key: r.get(0)?,
                    status,
                    fingerprint: r.get(2)?,
                    summary: r.get(3)?,
                    payload_json: r.get(4)?,
                    duration_ms: r.get::<_, i64>(5)? as u64,
                    updated_at: DateTime::parse_from_rfc3339(&ts)
                        .map(|d| d.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            },
        )
        .optional()
        .map_err(|e| EgError::Database(e.to_string()))
    }

    pub fn put_pipeline_checkpoint(&self, cp: &PipelineCheckpoint) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.execute(
            "INSERT INTO pipeline_checkpoints (stage_key, status, fingerprint, summary, payload_json, duration_ms, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(stage_key) DO UPDATE SET
               status=excluded.status,
               fingerprint=excluded.fingerprint,
               summary=excluded.summary,
               payload_json=excluded.payload_json,
               duration_ms=excluded.duration_ms,
               updated_at=excluded.updated_at",
            params![
                cp.stage_key,
                cp.status.as_str(),
                cp.fingerprint,
                cp.summary,
                cp.payload_json,
                cp.duration_ms as i64,
                cp.updated_at.to_rfc3339(),
            ],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn invalidate_pipeline_checkpoints(&self, stage_keys: &[&str]) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        for k in stage_keys {
            conn.execute(
                "DELETE FROM pipeline_checkpoints WHERE stage_key = ?1",
                params![k],
            )
            .map_err(|e| EgError::Database(e.to_string()))?;
        }
        Ok(())
    }

    pub fn clear_all_pipeline_checkpoints(&self) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.execute("DELETE FROM pipeline_checkpoints", [])
            .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    // -------------------------------------------------------------------------
    // v2: Autonomous Gemini Staged Proposals & Pessimistic Daily Budget Ledger
    // -------------------------------------------------------------------------

    pub fn upsert_staged_ai_proposal(&self, p: &StagedAiProposal) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let json = serde_json::to_string(p)?;
        conn.execute(
            "INSERT INTO ai_staged_proposals (proposal_id, prompt_hash, trigger_kind, status, target_relative_path, json, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(proposal_id) DO UPDATE SET
               status=excluded.status,
               json=excluded.json",
            params![
                p.proposal_id,
                p.prompt_hash,
                p.trigger_kind.as_str(),
                p.status.as_str(),
                p.target_relative_path,
                json,
                p.created_at.to_rfc3339(),
            ],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn get_staged_ai_proposal_by_hash(
        &self,
        prompt_hash: &str,
    ) -> EgResult<Option<StagedAiProposal>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT json FROM ai_staged_proposals WHERE prompt_hash = ?1 ORDER BY created_at DESC LIMIT 1",
                params![prompt_hash],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| EgError::Database(e.to_string()))?;
        match raw {
            Some(s) => Ok(Some(serde_json::from_str(&s)?)),
            None => Ok(None),
        }
    }

    pub fn list_staged_ai_proposals(&self, limit: usize) -> EgResult<Vec<StagedAiProposal>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut stmt = conn
            .prepare("SELECT json FROM ai_staged_proposals ORDER BY created_at DESC LIMIT ?1")
            .map_err(|e| EgError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![limit as i64], |r| r.get::<_, String>(0))
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            let s = row.map_err(|e| EgError::Database(e.to_string()))?;
            if let Ok(p) = serde_json::from_str::<StagedAiProposal>(&s) {
                out.push(p);
            }
        }
        Ok(out)
    }

    pub fn update_staged_ai_proposal_status(
        &self,
        proposal_id: &str,
        status: StagedProposalStatus,
    ) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT json FROM ai_staged_proposals WHERE proposal_id = ?1",
                params![proposal_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| EgError::Database(e.to_string()))?;
        if let Some(s) = raw {
            if let Ok(mut p) = serde_json::from_str::<StagedAiProposal>(&s) {
                p.status = status;
                let updated = serde_json::to_string(&p)?;
                conn.execute(
                    "UPDATE ai_staged_proposals SET status = ?1, json = ?2 WHERE proposal_id = ?3",
                    params![status.as_str(), updated, proposal_id],
                )
                .map_err(|e| EgError::Database(e.to_string()))?;
            }
        }
        Ok(())
    }

    /// Pessimistically reserves 1 autonomous Gemini API call slot inside a `BEGIN IMMEDIATE` transaction
    /// so concurrent callers can never exceed daily call or USD cost budgets.
    pub fn reserve_ai_budget_slot(
        &self,
        max_daily_calls: usize,
        max_daily_cost_usd: f64,
        est_cost_usd: f64,
    ) -> EgResult<bool> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let today = Utc::now().format("%Y-%m-%d").to_string();
        let now = Utc::now().to_rfc3339();

        conn.execute_batch("BEGIN IMMEDIATE;")
            .map_err(|e| EgError::Database(e.to_string()))?;

        let res: EgResult<bool> = (|| {
            let existing: Option<(i64, f64)> = conn
                .query_row(
                    "SELECT calls_used, cost_usd FROM ai_daily_budget WHERE day = ?1",
                    params![today],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
                .map_err(|e| EgError::Database(e.to_string()))?;
            let (calls, cost) = existing.unwrap_or((0, 0.0));
            if max_daily_calls > 0 && (calls as usize) >= max_daily_calls {
                return Ok(false);
            }
            if max_daily_cost_usd > 0.0 && (cost + est_cost_usd) > max_daily_cost_usd {
                return Ok(false);
            }
            conn.execute(
                "INSERT INTO ai_daily_budget (day, calls_used, cost_usd, updated_at)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(day) DO UPDATE SET calls_used=excluded.calls_used, cost_usd=excluded.cost_usd, updated_at=excluded.updated_at",
                params![today, calls + 1, cost + est_cost_usd, now],
            )
            .map_err(|e| EgError::Database(e.to_string()))?;
            Ok(true)
        })();

        match res {
            Ok(allowed) => {
                conn.execute_batch("COMMIT;")
                    .map_err(|e| EgError::Database(e.to_string()))?;
                Ok(allowed)
            }
            Err(e) => {
                let _ = conn.execute_batch("ROLLBACK;");
                Err(e)
            }
        }
    }

    pub fn reconcile_ai_budget_cost(&self, est_cost_usd: f64, actual_cost_usd: f64) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let today = Utc::now().format("%Y-%m-%d").to_string();
        let delta = actual_cost_usd - est_cost_usd;
        conn.execute(
            "UPDATE ai_daily_budget SET cost_usd = MAX(0.0, cost_usd + ?1), updated_at = ?2 WHERE day = ?3",
            params![delta, Utc::now().to_rfc3339(), today],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn get_ai_daily_usage(&self) -> EgResult<(usize, f64)> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let today = Utc::now().format("%Y-%m-%d").to_string();
        let row: Option<(i64, f64)> = conn
            .query_row(
                "SELECT calls_used, cost_usd FROM ai_daily_budget WHERE day = ?1",
                params![today],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let cache_cost = self.ai_daily_cost_usd_inner(&conn)?;
        let (calls, ledger_cost) = row.unwrap_or((0, 0.0));
        Ok((calls as usize, ledger_cost.max(cache_cost)))
    }

    fn ai_daily_cost_usd_inner(&self, conn: &Connection) -> EgResult<f64> {
        let today_prefix = format!("{}%", Utc::now().format("%Y-%m-%d"));
        conn.query_row(
            "SELECT COALESCE(SUM(estimated_cost_usd), 0.0) FROM ai_cache WHERE created_at LIKE ?1",
            params![today_prefix],
            |r| r.get(0),
        )
        .map_err(|e| EgError::Database(e.to_string()))
    }

    // -------------------------------------------------------------------------
    // v3 Reverse Engineering Evidence Index, Domain Audit History & Manifests
    // -------------------------------------------------------------------------

    pub fn upsert_re_dll_inventory(&self, rec: &ReDllInventoryRecord) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.execute(
            "INSERT INTO re_dll_inventory
             (sha256, dll_name, dll_path, file_size, entropy, packed, rtti_class_count, quest_class_count, instance_class_count, ghidra_status, notes, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT(sha256) DO UPDATE SET
               dll_name=excluded.dll_name, dll_path=excluded.dll_path, file_size=excluded.file_size,
               entropy=excluded.entropy, packed=excluded.packed, rtti_class_count=excluded.rtti_class_count,
               quest_class_count=excluded.quest_class_count, instance_class_count=excluded.instance_class_count,
               ghidra_status=excluded.ghidra_status, notes=excluded.notes, updated_at=excluded.updated_at",
            params![
                rec.sha256,
                rec.dll_name,
                rec.dll_path,
                rec.file_size as i64,
                rec.entropy,
                if rec.packed { 1i64 } else { 0i64 },
                rec.rtti_class_count as i64,
                rec.quest_class_count as i64,
                rec.instance_class_count as i64,
                rec.ghidra_status,
                rec.notes,
                rec.updated_at.to_rfc3339(),
            ],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list_re_dll_inventory(&self) -> EgResult<Vec<ReDllInventoryRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut stmt = conn
            .prepare(
                "SELECT sha256, dll_name, dll_path, file_size, entropy, packed, rtti_class_count, quest_class_count, instance_class_count, ghidra_status, notes, updated_at
                 FROM re_dll_inventory ORDER BY dll_name ASC",
            )
            .map_err(|e| EgError::Database(e.to_string()))?;
        let rows = stmt
            .query_map([], |r| {
                let ts: String = r.get(11)?;
                Ok(ReDllInventoryRecord {
                    sha256: r.get(0)?,
                    dll_name: r.get(1)?,
                    dll_path: r.get(2)?,
                    file_size: r.get::<_, i64>(3)?.max(0) as u64,
                    entropy: r.get(4)?,
                    packed: r.get::<_, i64>(5)? != 0,
                    rtti_class_count: r.get::<_, i64>(6)?.max(0) as usize,
                    quest_class_count: r.get::<_, i64>(7)?.max(0) as usize,
                    instance_class_count: r.get::<_, i64>(8)?.max(0) as usize,
                    ghidra_status: r.get(9)?,
                    notes: r.get(10)?,
                    updated_at: DateTime::parse_from_rfc3339(&ts)
                        .map(|d| d.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            })
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| EgError::Database(e.to_string()))?);
        }
        Ok(out)
    }

    /// Replaces all evidence rows for a given DLL SHA-256 atomically in a single SQLite transaction.
    pub fn replace_re_evidence_for_dll(
        &self,
        dll_sha256: &str,
        records: &[ReEvidenceRecord],
    ) -> EgResult<usize> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let tx = conn
            .transaction()
            .map_err(|e| EgError::Database(e.to_string()))?;
        tx.execute(
            "DELETE FROM re_evidence_index WHERE dll_sha256 = ?1",
            params![dll_sha256],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        {
            let mut stmt = tx
                .prepare(
                    "INSERT INTO re_evidence_index
                     (entity_kind, entity_id, dll_name, dll_sha256, symbol_name, address, evidence_kind, certainty, snippet, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                )
                .map_err(|e| EgError::Database(e.to_string()))?;
            for rec in records {
                stmt.execute(params![
                    rec.entity_kind,
                    rec.entity_id as i64,
                    rec.dll_name,
                    rec.dll_sha256,
                    rec.symbol_name,
                    rec.address,
                    rec.evidence_kind,
                    rec.certainty,
                    rec.snippet,
                    rec.updated_at.to_rfc3339(),
                ])
                .map_err(|e| EgError::Database(e.to_string()))?;
            }
        }
        tx.commit().map_err(|e| EgError::Database(e.to_string()))?;
        Ok(records.len())
    }

    pub fn query_re_evidence(
        &self,
        entity_kind: &str,
        entity_id: u64,
    ) -> EgResult<Vec<ReEvidenceRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, entity_kind, entity_id, dll_name, dll_sha256, symbol_name, address, evidence_kind, certainty, snippet, updated_at
                 FROM re_evidence_index
                 WHERE entity_kind = ?1 AND entity_id = ?2
                 ORDER BY id ASC",
            )
            .map_err(|e| EgError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![entity_kind, entity_id as i64], |r| {
                let ts: String = r.get(10)?;
                Ok(ReEvidenceRecord {
                    id: r.get(0)?,
                    entity_kind: r.get(1)?,
                    entity_id: r.get::<_, i64>(2)?.max(0) as u64,
                    dll_name: r.get(3)?,
                    dll_sha256: r.get(4)?,
                    symbol_name: r.get(5)?,
                    address: r.get(6)?,
                    evidence_kind: r.get(7)?,
                    certainty: r.get(8)?,
                    snippet: r.get(9)?,
                    updated_at: DateTime::parse_from_rfc3339(&ts)
                        .map(|d| d.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            })
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| EgError::Database(e.to_string()))?);
        }
        Ok(out)
    }

    pub fn count_re_evidence_by_kind(&self) -> EgResult<(usize, usize, usize)> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let total: i64 = conn
            .query_row("SELECT COUNT(*) FROM re_evidence_index", [], |r| r.get(0))
            .unwrap_or(0);
        let quests: i64 = conn
            .query_row(
                "SELECT COUNT(DISTINCT entity_id) FROM re_evidence_index WHERE entity_kind = 'QUEST'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let instances: i64 = conn
            .query_row(
                "SELECT COUNT(DISTINCT entity_id) FROM re_evidence_index WHERE entity_kind = 'INSTANCE'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        Ok((total as usize, quests as usize, instances as usize))
    }

    pub fn record_domain_audit_action(
        &self,
        domain: &str,
        action: &str,
        records_affected: usize,
        status: &str,
        details_json: &str,
    ) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.execute(
            "INSERT INTO domain_audit_history (domain, action, records_affected, status, details_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                domain,
                action,
                records_affected as i64,
                status,
                eg_core::redact_secrets(details_json),
                Utc::now().to_rfc3339(),
            ],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list_domain_audit_history(
        &self,
        domain: Option<&str>,
        limit: usize,
    ) -> EgResult<Vec<DomainAuditHistoryRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut out = Vec::new();
        if let Some(dom) = domain {
            let mut stmt = conn
                .prepare(
                    "SELECT id, domain, action, records_affected, status, details_json, created_at
                     FROM domain_audit_history WHERE domain = ?1 ORDER BY id DESC LIMIT ?2",
                )
                .map_err(|e| EgError::Database(e.to_string()))?;
            let rows = stmt
                .query_map(params![dom, limit as i64], map_domain_history_row)
                .map_err(|e| EgError::Database(e.to_string()))?;
            for r in rows {
                out.push(r.map_err(|e| EgError::Database(e.to_string()))?);
            }
        } else {
            let mut stmt = conn
                .prepare(
                    "SELECT id, domain, action, records_affected, status, details_json, created_at
                     FROM domain_audit_history ORDER BY id DESC LIMIT ?1",
                )
                .map_err(|e| EgError::Database(e.to_string()))?;
            let rows = stmt
                .query_map(params![limit as i64], map_domain_history_row)
                .map_err(|e| EgError::Database(e.to_string()))?;
            for r in rows {
                out.push(r.map_err(|e| EgError::Database(e.to_string()))?);
            }
        }
        Ok(out)
    }

    pub fn save_generation_manifest(&self, rec: &GenerationManifestRecord) -> EgResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        conn.execute(
            "INSERT INTO generation_manifests
             (id, client_version, output_dir, compile_ok, boot_errors, boot_warns, manifest_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
               client_version=excluded.client_version, output_dir=excluded.output_dir,
               compile_ok=excluded.compile_ok, boot_errors=excluded.boot_errors,
               boot_warns=excluded.boot_warns, manifest_json=excluded.manifest_json,
               created_at=excluded.created_at",
            params![
                rec.id,
                rec.client_version,
                rec.output_dir,
                if rec.compile_ok { 1i64 } else { 0i64 },
                rec.boot_errors as i64,
                rec.boot_warns as i64,
                rec.manifest_json,
                rec.created_at.to_rfc3339(),
            ],
        )
        .map_err(|e| EgError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list_generation_manifests(&self, limit: usize) -> EgResult<Vec<GenerationManifestRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, client_version, output_dir, compile_ok, boot_errors, boot_warns, manifest_json, created_at
                 FROM generation_manifests ORDER BY created_at DESC LIMIT ?1",
            )
            .map_err(|e| EgError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                let ts: String = r.get(7)?;
                Ok(GenerationManifestRecord {
                    id: r.get(0)?,
                    client_version: r.get(1)?,
                    output_dir: r.get(2)?,
                    compile_ok: r.get::<_, i64>(3)? != 0,
                    boot_errors: r.get::<_, i64>(4)?.max(0) as usize,
                    boot_warns: r.get::<_, i64>(5)?.max(0) as usize,
                    manifest_json: r.get(6)?,
                    created_at: DateTime::parse_from_rfc3339(&ts)
                        .map(|d| d.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            })
            .map_err(|e| EgError::Database(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| EgError::Database(e.to_string()))?);
        }
        Ok(out)
    }
}

fn map_domain_history_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<DomainAuditHistoryRecord> {
    let ts: String = r.get(6)?;
    Ok(DomainAuditHistoryRecord {
        id: r.get(0)?,
        domain: r.get(1)?,
        action: r.get(2)?,
        records_affected: r.get::<_, i64>(3)?.max(0) as usize,
        status: r.get(4)?,
        details_json: r.get(5)?,
        created_at: DateTime::parse_from_rfc3339(&ts)
            .map(|d| d.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now()),
    })
}

fn parse_stage_status(s: &str) -> StageStatus {
    match s {
        "RUNNING" => StageStatus::Running,
        "COMPLETED" => StageStatus::Completed,
        "CACHED" => StageStatus::CachedReused,
        "DEGRADED" => StageStatus::Degraded,
        "SKIPPED" => StageStatus::Skipped,
        "PAUSED" => StageStatus::Paused,
        "FAILED" => StageStatus::Failed,
        _ => StageStatus::Pending,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn sqlite_persistence_roundtrip() {
        let dir = tempdir().unwrap();
        let db = Database::open(&dir.path().join("test.sqlite")).unwrap();
        db.seed_default_profiles(r"D:\GameForge\aionclassic", r"D:\Emu")
            .unwrap();
        assert_eq!(db.list_profiles::<ClientProfile>("client").unwrap().len(), 1);
        assert_eq!(db.list_profiles::<EmulatorProfile>("emulator").unwrap().len(), 1);

        let entry = BinaryCacheEntry {
            sha256: "abc123".into(),
            binary_path: "Game.dll".into(),
            file_size: 4096,
            tool_version: "ghidra-12.1.4".into(),
            status: "COMPLETED".into(),
            packed_detected: true,
            payload_json: r#"{"ok":true}"#.into(),
            updated_at: Utc::now(),
        };
        db.put_binary_cache(&entry).unwrap();
        let hit = db.get_binary_cache("abc123", "ghidra-12.1.4").unwrap().unwrap();
        assert!(hit.packed_detected);

        db.set_diff_decision("diff-1", DiffDecision::IntentionalCustom, "Custom PT-BR")
            .unwrap();
        let decs = db.load_all_diff_decisions().unwrap();
        assert_eq!(decs.len(), 1);
        assert_eq!(decs[0].decision, DiffDecision::IntentionalCustom);

        db.record_operation("TEST", "audit", "OK", "Scanned with key AIzaSySecret12345678901234567890")
            .unwrap();
        let ops = db.list_operations(10).unwrap();
        assert!(!ops[0].details.contains("AIzaSySecret"));
    }
}
