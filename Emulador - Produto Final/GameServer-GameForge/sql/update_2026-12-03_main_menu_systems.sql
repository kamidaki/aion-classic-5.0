-- Main Menu Classic 5.0 Systems Consolidation Migration (2026-12-03)
-- Idempotent migration for existing databases (MySQL 8+ / MariaDB 10+).

CREATE TABLE IF NOT EXISTS `player_moros` (
  `player_id` INT NOT NULL,
  `level` SMALLINT UNSIGNED NOT NULL DEFAULT 1,
  `points` INT UNSIGNED NOT NULL DEFAULT 0,
  `restore_times` VARCHAR(512) NOT NULL DEFAULT '',
  PRIMARY KEY (`player_id`),
  CONSTRAINT `player_moros_player_fk` FOREIGN KEY (`player_id`)
    REFERENCES `players` (`id`) ON DELETE CASCADE ON UPDATE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS `player_storybook_finished` (
  `player_id` INT NOT NULL,
  `storybook_id` INT NOT NULL,
  `finish_time` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`player_id`, `storybook_id`),
  CONSTRAINT `player_storybook_finished_player_fk` FOREIGN KEY (`player_id`)
    REFERENCES `players` (`id`) ON DELETE CASCADE ON UPDATE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS `player_storybook_items` (
  `player_id` INT NOT NULL,
  `storybook_id` INT NOT NULL,
  `item_id` INT NOT NULL,
  `item_count` INT UNSIGNED NOT NULL,
  `register_order` BIGINT NOT NULL AUTO_INCREMENT,
  PRIMARY KEY (`player_id`, `storybook_id`, `item_id`),
  KEY `register_order` (`register_order`),
  CONSTRAINT `player_storybook_items_player_fk` FOREIGN KEY (`player_id`)
    REFERENCES `players` (`id`) ON DELETE CASCADE ON UPDATE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS `player_combat_power` (
  `player_id` INT NOT NULL,
  `combat_power` INT NOT NULL DEFAULT 0,
  `last_update` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (`player_id`),
  CONSTRAINT `player_combat_power_player_fk` FOREIGN KEY (`player_id`)
    REFERENCES `players` (`id`) ON DELETE CASCADE ON UPDATE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS `ranking_comments` (
  `player_id` INT NOT NULL,
  `comment` VARCHAR(64) NOT NULL DEFAULT '',
  `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (`player_id`),
  CONSTRAINT `ranking_comments_player_fk` FOREIGN KEY (`player_id`)
    REFERENCES `players` (`id`) ON DELETE CASCADE ON UPDATE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS `legion_buff_trees` (
  `legion_id` INT NOT NULL,
  `tree_id` INT NOT NULL,
  `step_id` INT NOT NULL,
  `choice_id` INT NOT NULL DEFAULT 1,
  `enchant_level` INT NOT NULL DEFAULT 1,
  `is_active_tree` TINYINT(1) NOT NULL DEFAULT 0,
  PRIMARY KEY (`legion_id`, `tree_id`, `step_id`),
  CONSTRAINT `legion_buff_trees_legion_fk` FOREIGN KEY (`legion_id`)
    REFERENCES `legions` (`id`) ON DELETE CASCADE ON UPDATE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS `player_legion_buffs` (
  `player_id` INT NOT NULL,
  `tree_id` INT NOT NULL,
  `step_id` INT NOT NULL,
  `choice_id` INT NOT NULL DEFAULT 1,
  `enchant_level` INT NOT NULL DEFAULT 1,
  `expire_time` BIGINT NOT NULL,
  PRIMARY KEY (`player_id`, `tree_id`, `step_id`),
  CONSTRAINT `player_legion_buffs_player_fk` FOREIGN KEY (`player_id`)
    REFERENCES `players` (`id`) ON DELETE CASCADE ON UPDATE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

CREATE TABLE IF NOT EXISTS `player_login_event` (
  `account_id` INT NOT NULL,
  `event_id` INT NOT NULL,
  `attend_type` TINYINT NOT NULL DEFAULT 4,
  `claimed_days` INT NOT NULL DEFAULT 0,
  `last_claim_date` VARCHAR(16) NOT NULL DEFAULT '',
  `replenish_used` INT NOT NULL DEFAULT 0,
  `inarow_claimed` INT NOT NULL DEFAULT 0,
  PRIMARY KEY (`account_id`, `event_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
