-- Generated from Aion Classic 5.0 MySQL [aionclassic_ls] for SQLite HA Fallback
CREATE TABLE IF NOT EXISTS "account_data" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "name" TEXT DEFAULT NULL,
  "ext_auth_name" TEXT DEFAULT NULL,
  "password" TEXT NOT NULL,
  "creation_date" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  "activated" INTEGER NOT NULL DEFAULT TRUE,
  "access_level" INTEGER NOT NULL DEFAULT '0',
  "last_server" INTEGER NOT NULL DEFAULT '-1',
  "last_ip" TEXT DEFAULT NULL,
  "last_mac" TEXT NOT NULL DEFAULT 'xx-xx-xx-xx-xx-xx',
  "last_hdd_serial" TEXT DEFAULT NULL,
  "allowed_hdd_serial" TEXT DEFAULT NULL,
  "ip_force" TEXT DEFAULT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS "idx_account_data_name_1" ON "account_data" ("name");
CREATE UNIQUE INDEX IF NOT EXISTS "idx_account_data_ext_auth_name_2" ON "account_data" ("ext_auth_name");
CREATE TABLE IF NOT EXISTS "account_time" (
  "account_id" INTEGER NOT NULL,
  "last_active" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  "expiration_time" TEXT NULL DEFAULT NULL,
  "session_duration" INTEGER DEFAULT '0',
  "accumulated_online" INTEGER DEFAULT '0',
  "accumulated_rest" INTEGER DEFAULT '0',
  "penalty_end" TEXT NULL DEFAULT NULL,
  PRIMARY KEY ("account_id")
);
CREATE TABLE IF NOT EXISTS "banned_ip" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "mask" TEXT NOT NULL,
  "time_end" TEXT NULL DEFAULT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS "idx_banned_ip_mask_1" ON "banned_ip" ("mask");
CREATE TABLE IF NOT EXISTS "gameservers" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "mask" TEXT NOT NULL,
  "password" TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS "banned_mac" (
  "uniId" INTEGER PRIMARY KEY AUTOINCREMENT,
  "address" TEXT NOT NULL,
  "time" TEXT NOT NULL,
  "details" TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS "player_transfers" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "source_server" INTEGER NOT NULL,
  "target_server" INTEGER NOT NULL,
  "source_account_id" INTEGER NOT NULL,
  "target_account_id" INTEGER NOT NULL,
  "player_id" INTEGER NOT NULL,
  "status" INTEGER NOT NULL DEFAULT '0',
  "time_added" TEXT DEFAULT NULL,
  "time_performed" TEXT DEFAULT NULL,
  "time_done" TEXT DEFAULT NULL,
  "comment" TEXT
);
CREATE TABLE IF NOT EXISTS "banned_hdd" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "serial" TEXT NOT NULL,
  "time" TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS "account_login_history" (
  "account_id" INTEGER NOT NULL,
  "gameserver_id" INTEGER NOT NULL,
  "date" TEXT NOT NULL,
  "ip" TEXT DEFAULT NULL,
  "mac" TEXT DEFAULT NULL,
  "hdd_serial" TEXT DEFAULT NULL,
  PRIMARY KEY ("account_id", "date")
);
CREATE TABLE IF NOT EXISTS "account_creation_log" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "account_id" INTEGER NOT NULL,
  "account_name" TEXT NOT NULL,
  "ip" TEXT NOT NULL DEFAULT '',
  "mac" TEXT NOT NULL DEFAULT '',
  "hdd_serial" TEXT NOT NULL DEFAULT '',
  "machine_id" TEXT NOT NULL DEFAULT '',
  "machine_guid" TEXT NOT NULL DEFAULT '',
  "smbios_uuid" TEXT NOT NULL DEFAULT '',
  "cpu_sig" TEXT NOT NULL DEFAULT '',
  "product_id" TEXT NOT NULL DEFAULT '',
  "created_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX IF NOT EXISTS "idx_account_creation_log_idx_acl_created_1" ON "account_creation_log" ("created_at");
CREATE INDEX IF NOT EXISTS "idx_account_creation_log_idx_acl_account_2" ON "account_creation_log" ("account_id");
CREATE INDEX IF NOT EXISTS "idx_account_creation_log_idx_acl_ip_3" ON "account_creation_log" ("ip");
CREATE INDEX IF NOT EXISTS "idx_account_creation_log_idx_acl_mac_4" ON "account_creation_log" ("mac");
CREATE INDEX IF NOT EXISTS "idx_account_creation_log_idx_acl_hdd_5" ON "account_creation_log" ("hdd_serial");
CREATE INDEX IF NOT EXISTS "idx_account_creation_log_idx_acl_mid_6" ON "account_creation_log" ("machine_id");
CREATE INDEX IF NOT EXISTS "idx_account_creation_log_idx_acl_guid_7" ON "account_creation_log" ("machine_guid");
CREATE INDEX IF NOT EXISTS "idx_account_creation_log_idx_acl_smbios_8" ON "account_creation_log" ("smbios_uuid");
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
