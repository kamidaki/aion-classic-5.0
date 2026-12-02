-- =============================================================================
-- Migration: Daeva Pass & Aion Look Shop -> 100% static_data (Single Source of Truth)
-- =============================================================================
-- 1. Preserves ALL individual player progress/claim/quest rows while adding
--    season_cycle (YYYYMM in America/Sao_Paulo) isolation and meta persistence.
-- 2. Drops retired static-content tables (content now resides exclusively in
--    /data/static_data/battle_pass/ and /data/static_data/aion_look_shop/).
-- Safe to run multiple times (idempotent on MariaDB / MySQL 8+).
-- =============================================================================

CREATE TABLE IF NOT EXISTS player_battle_pass (
  id INT NOT NULL,
  player_id INT NOT NULL,
  season_cycle INT NOT NULL DEFAULT 0,
  level INT NOT NULL DEFAULT 1,
  exp BIGINT NOT NULL DEFAULT 0,
  PRIMARY KEY (id, player_id, season_cycle),
  KEY idx_pbp_player_cycle (player_id, season_cycle)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS player_battle_pass_reward (
  id INT NOT NULL,
  player_id INT NOT NULL,
  rewarded TINYINT(1) NOT NULL DEFAULT 0,
  unlockReward TINYINT(1) NOT NULL DEFAULT 0,
  season_id INT NOT NULL,
  season_cycle INT NOT NULL DEFAULT 0,
  PRIMARY KEY (id, player_id, season_id, season_cycle),
  KEY idx_pbpr_player_cycle (player_id, season_cycle)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS player_battle_pass_quest (
  object_id INT NOT NULL,
  id INT NOT NULL,
  player_id INT NOT NULL,
  season_cycle INT NOT NULL DEFAULT 0,
  state INT NOT NULL DEFAULT 0,
  step INT NOT NULL DEFAULT 0,
  meta VARCHAR(512) NOT NULL DEFAULT '',
  start_date TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  end_date TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  type INT NOT NULL DEFAULT 0,
  PRIMARY KEY (object_id),
  KEY idx_pbpq_player_cycle (player_id, season_cycle)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Drop retired static-content & DB rotation tables (moved exclusively to static_data XML)
DROP TABLE IF EXISTS daeva_pass_seasons;
DROP TABLE IF EXISTS daeva_pass_missions;
DROP TABLE IF EXISTS daeva_pass_rewards;
DROP TABLE IF EXISTS daeva_pass_season_state;
DROP TABLE IF EXISTS aionlook_shop;
DROP TABLE IF EXISTS aionlook_shop_rotation;
