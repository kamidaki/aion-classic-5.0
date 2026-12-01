-- Daeva Pass Unified Schema (Standard Pass Only — Automatic 30-Day Season Generator)
-- Return Pass (42004) and Novice Pass (32002) are permanently removed.
-- Unlock Premium is permanently unlocked for all players from Level 1.
-- Seasons, mutually exclusive Kinah-only/Quna-only reward tiers, Daily/Weekly missions,
-- and exclusively PvP Season missions are auto-generated every 30 days by DaevaPassGenerator.

CREATE TABLE IF NOT EXISTS `daeva_pass_season_state` (
  `id` INT NOT NULL,
  `cycle_index` BIGINT NOT NULL,
  `season_id` INT NOT NULL,
  `seed` BIGINT NOT NULL,
  `start_sec` BIGINT NOT NULL,
  `end_sec` BIGINT NOT NULL,
  `generated_at` BIGINT NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS `daeva_pass_seasons` (
  `season_id` INT NOT NULL,
  `name` VARCHAR(64) NOT NULL,
  `max_level` INT NOT NULL DEFAULT 40,
  `duration_days` INT NOT NULL DEFAULT 30,
  `enabled` TINYINT(1) NOT NULL DEFAULT 1,
  PRIMARY KEY (`season_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS `daeva_pass_missions` (
  `event_id` INT NOT NULL,
  `season_id` INT NOT NULL,
  `category` VARCHAR(16) NOT NULL,
  `mission_type` VARCHAR(32) NOT NULL,
  `target_count` INT NOT NULL DEFAULT 1,
  `window_seconds` INT NOT NULL DEFAULT 0,
  `map_id` INT NOT NULL DEFAULT 0,
  `target_item_id` INT NOT NULL DEFAULT 0,
  `complete_exp` INT NOT NULL DEFAULT 25,
  `title_en` VARCHAR(120) NOT NULL,
  `desc_en` VARCHAR(255) NOT NULL,
  `title_pt` VARCHAR(120) NOT NULL,
  `desc_pt` VARCHAR(255) NOT NULL,
  `enabled` TINYINT(1) NOT NULL DEFAULT 1,
  PRIMARY KEY (`event_id`),
  KEY `idx_dp_missions_season` (`season_id`, `category`, `enabled`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS `daeva_pass_rewards` (
  `reward_id` INT NOT NULL,
  `season_id` INT NOT NULL,
  `pass_level` INT NOT NULL,
  `basic_item1` INT NOT NULL DEFAULT 0,
  `basic_count1` INT NOT NULL DEFAULT 0,
  `basic_item2` INT NOT NULL DEFAULT 0,
  `basic_count2` INT NOT NULL DEFAULT 0,
  `unlock_item1` INT NOT NULL DEFAULT 0,
  `unlock_count1` INT NOT NULL DEFAULT 0,
  `unlock_item2` INT NOT NULL DEFAULT 0,
  `unlock_count2` INT NOT NULL DEFAULT 0,
  PRIMARY KEY (`reward_id`),
  UNIQUE KEY `uk_dp_rewards_season_lvl` (`season_id`, `pass_level`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Reset legacy 3-pass / mixed-currency / spend-mission rows so BattlePassService auto-generates cleanly on boot
DELETE FROM `daeva_pass_season_state`;
DELETE FROM `daeva_pass_missions`;
DELETE FROM `daeva_pass_rewards`;
DELETE FROM `daeva_pass_seasons`;
DELETE FROM `player_battle_pass_quest`;
DELETE FROM `player_battle_pass_reward`;
DELETE FROM `player_battle_pass`;
