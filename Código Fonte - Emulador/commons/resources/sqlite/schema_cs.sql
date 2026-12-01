-- Generated from Aion Classic 5.0 MySQL [aionclassic_cs] for SQLite HA Fallback
CREATE TABLE IF NOT EXISTS "chatlog" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "sender" TEXT default NULL,
  "message" TEXT NOT NULL,
  "type" TEXT default NULL
);
CREATE TABLE IF NOT EXISTS schema_meta (
  version INTEGER PRIMARY KEY,
  applied_at_ms INTEGER NOT NULL,
  domain TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS sync_checkpoint (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  server_id TEXT NOT NULL,
  last_mysql_pull_ms INTEGER NOT NULL,
  last_outbox_ack_seq INTEGER NOT NULL,
  last_reconcile_status TEXT NOT NULL,
  last_error TEXT
);
CREATE TABLE IF NOT EXISTS local_outbox (
  op_seq INTEGER PRIMARY KEY AUTOINCREMENT,
  op_uuid TEXT NOT NULL UNIQUE,
  target_schema TEXT NOT NULL,
  entity_scope TEXT NOT NULL,
  op_type TEXT NOT NULL CHECK (op_type IN ('DML', 'BATCH_DML')),
  mysql_sql TEXT NOT NULL,
  params_json TEXT NOT NULL,
  created_at_ms INTEGER NOT NULL,
  attempts INTEGER NOT NULL DEFAULT 0,
  status TEXT NOT NULL CHECK (status IN ('PENDING', 'APPLIED', 'CONFLICT', 'DEAD_LETTER'))
);
CREATE INDEX IF NOT EXISTS idx_outbox_status_seq ON local_outbox(status, op_seq);
CREATE INDEX IF NOT EXISTS idx_outbox_scope_seq ON local_outbox(entity_scope, status, op_seq);
CREATE TABLE IF NOT EXISTS reconcile_conflicts (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  op_uuid TEXT NOT NULL,
  op_seq INTEGER NOT NULL,
  entity_scope TEXT NOT NULL,
  mysql_sql TEXT NOT NULL,
  params_json TEXT NOT NULL,
  reason TEXT NOT NULL,
  resolved INTEGER NOT NULL DEFAULT 0,
  detected_at_ms INTEGER NOT NULL
);
