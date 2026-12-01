-- Generated from Aion Classic 5.0 MySQL [aionclassic_gs] for SQLite HA Fallback
CREATE TABLE IF NOT EXISTS "abyss_rank" (
  "player_id" INTEGER NOT NULL,
  "daily_ap" INTEGER NOT NULL,
  "weekly_ap" INTEGER NOT NULL,
  "ap" INTEGER NOT NULL,
  "rank" INTEGER NOT NULL DEFAULT '1',
  "max_rank" INTEGER NOT NULL DEFAULT '1',
  "rank_pos" INTEGER NOT NULL DEFAULT '0',
  "old_rank_pos" INTEGER NOT NULL DEFAULT '0',
  "daily_kill" INTEGER NOT NULL,
  "weekly_kill" INTEGER NOT NULL,
  "all_kill" INTEGER NOT NULL DEFAULT '0',
  "last_kill" INTEGER NOT NULL,
  "last_ap" INTEGER NOT NULL,
  "last_update" REAL NOT NULL,
  "rank_ap" INTEGER NOT NULL DEFAULT '0',
  "daily_gp" INTEGER NOT NULL DEFAULT '0',
  "weekly_gp" INTEGER NOT NULL DEFAULT '0',
  "gp" INTEGER NOT NULL DEFAULT '0',
  "last_gp" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("player_id")
);
CREATE INDEX IF NOT EXISTS "idx_abyss_rank_rank_1" ON "abyss_rank" ("rank");
CREATE INDEX IF NOT EXISTS "idx_abyss_rank_rank_pos_2" ON "abyss_rank" ("rank_pos");
CREATE INDEX IF NOT EXISTS "idx_abyss_rank_gp_3" ON "abyss_rank" ("gp");
CREATE TABLE IF NOT EXISTS "account_blackcloud_goods" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "account_id" INTEGER NOT NULL,
  "name" TEXT NOT NULL,
  "item_id" INTEGER NOT NULL,
  "item_count" INTEGER NOT NULL,
  "register_time" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  "received_player_id" INTEGER NULL DEFAULT NULL,
  "received_time" TEXT NULL DEFAULT NULL
);
CREATE INDEX IF NOT EXISTS "idx_account_blackcloud_goods_account_pending_1" ON "account_blackcloud_goods" ("account_id", "received_time");
CREATE TABLE IF NOT EXISTS "account_quna" (
  "account_id" INTEGER NOT NULL,
  "quna" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("account_id")
);
CREATE TABLE IF NOT EXISTS "announcements" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "announce" TEXT NOT NULL,
  "faction" TEXT NOT NULL DEFAULT 'ALL',
  "type" TEXT NOT NULL DEFAULT 'SYSTEM',
  "delay" INTEGER NOT NULL DEFAULT '1800'
);
CREATE TABLE IF NOT EXISTS "blocks" (
  "player" INTEGER NOT NULL,
  "blocked_player" INTEGER NOT NULL,
  "reason" TEXT NOT NULL DEFAULT '',
  PRIMARY KEY ("player", "blocked_player")
);
CREATE INDEX IF NOT EXISTS "idx_blocks_blocked_player_1" ON "blocks" ("blocked_player");
CREATE TABLE IF NOT EXISTS "bookmark" (
  "player_id" INTEGER NOT NULL,
  "name" TEXT NOT NULL,
  "world_id" INTEGER NOT NULL,
  "x" REAL NOT NULL,
  "y" REAL NOT NULL,
  "z" REAL NOT NULL,
  PRIMARY KEY ("player_id", "name")
);
CREATE TABLE IF NOT EXISTS "broker" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "item_pointer" INTEGER NOT NULL DEFAULT '0',
  "item_id" INTEGER NOT NULL,
  "item_count" INTEGER NOT NULL,
  "item_creator" TEXT DEFAULT NULL,
  "price" INTEGER NOT NULL DEFAULT '0',
  "broker_race" TEXT NOT NULL,
  "expire_time" TEXT NOT NULL DEFAULT '2010-01-01 02:00:00',
  "settle_time" TEXT NOT NULL DEFAULT '2010-01-01 02:00:00',
  "seller_id" INTEGER NOT NULL,
  "is_sold" INTEGER NOT NULL,
  "is_settled" INTEGER NOT NULL,
  "splitting_available" INTEGER NOT NULL DEFAULT '0'
);
CREATE INDEX IF NOT EXISTS "idx_broker_seller_id_1" ON "broker" ("seller_id");
CREATE TABLE IF NOT EXISTS "commands_access" (
  "player_id" INTEGER NOT NULL,
  "command" TEXT NOT NULL,
  PRIMARY KEY ("player_id", "command")
);
CREATE TABLE IF NOT EXISTS "craft_cooldowns" (
  "player_id" INTEGER NOT NULL,
  "delay_id" INTEGER NOT NULL,
  "reuse_time" INTEGER NOT NULL,
  PRIMARY KEY ("player_id", "delay_id")
);
CREATE TABLE IF NOT EXISTS "custom_instance" (
  "player_id" INTEGER NOT NULL,
  "rank" INTEGER NOT NULL,
  "last_entry" TEXT NOT NULL,
  "max_rank" INTEGER NOT NULL,
  "dps" INTEGER NOT NULL,
  PRIMARY KEY ("player_id")
);
CREATE INDEX IF NOT EXISTS "idx_custom_instance_rank_1" ON "custom_instance" ("rank");
CREATE INDEX IF NOT EXISTS "idx_custom_instance_last_entry_2" ON "custom_instance" ("last_entry");
CREATE TABLE IF NOT EXISTS "custom_instance_records" (
  "player_id" INTEGER NOT NULL,
  "timestamp" TEXT NOT NULL,
  "skill_id" INTEGER NOT NULL,
  "player_class_id" INTEGER NOT NULL,
  "player_hp_percentage" REAL NOT NULL,
  "player_mp_percentage" REAL NOT NULL,
  "player_is_rooted" INTEGER NOT NULL,
  "player_is_silenced" INTEGER NOT NULL,
  "player_is_bound" INTEGER NOT NULL,
  "player_is_stunned" INTEGER NOT NULL,
  "player_is_aetherhold" INTEGER NOT NULL,
  "player_buff_count" INTEGER NOT NULL,
  "player_debuff_count" INTEGER NOT NULL,
  "player_is_shielded" INTEGER NOT NULL,
  "target_hp_percentage" REAL NULL,
  "target_mp_percentage" REAL NULL,
  "target_focuses_player" INTEGER NULL,
  "distance" REAL NULL,
  "target_is_rooted" INTEGER NULL,
  "target_is_silenced" INTEGER NULL,
  "target_is_bound" INTEGER NULL,
  "target_is_stunned" INTEGER NULL,
  "target_is_aetherhold" INTEGER NULL,
  "target_buff_count" INTEGER NULL,
  "target_debuff_count" INTEGER NULL,
  "target_is_shielded" INTEGER NULL
);
CREATE TABLE IF NOT EXISTS "event" (
  "event_name" TEXT NOT NULL,
  "buff_index" INTEGER NOT NULL,
  "buff_active_pool_ids" TEXT DEFAULT NULL,
  "buff_allowed_days" TEXT DEFAULT NULL,
  "last_change" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY ("event_name", "buff_index")
);
CREATE TABLE IF NOT EXISTS "friends" (
  "player" INTEGER NOT NULL,
  "friend" INTEGER NOT NULL,
  "memo" TEXT NOT NULL DEFAULT '',
  PRIMARY KEY ("player", "friend")
);
CREATE INDEX IF NOT EXISTS "idx_friends_friend_1" ON "friends" ("friend");
CREATE TABLE IF NOT EXISTS "global_trade_listings" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "seller_id" INTEGER NOT NULL,
  "item_unique_id" INTEGER NOT NULL,
  "item_id" INTEGER NOT NULL,
  "item_count" INTEGER NOT NULL,
  "price" INTEGER NOT NULL,
  "currency" INTEGER NOT NULL,
  "category" INTEGER NOT NULL,
  "register_fee" INTEGER NOT NULL DEFAULT 0,
  "register_time" TEXT NOT NULL,
  "expire_time" TEXT NOT NULL,
  "state" TEXT NOT NULL,
  "buyer_id" INTEGER NULL DEFAULT NULL,
  "sold_time" TEXT NULL DEFAULT NULL,
  "sale_fee" INTEGER NOT NULL DEFAULT 0,
  "collected_time" TEXT NULL DEFAULT NULL
);
CREATE INDEX IF NOT EXISTS "idx_global_trade_listings_state_seller_1" ON "global_trade_listings" ("state", "seller_id");
CREATE TABLE IF NOT EXISTS "guides" (
  "guide_id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "player_id" INTEGER NOT NULL,
  "title" TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS "idx_guides_player_id_1" ON "guides" ("player_id");
CREATE TABLE IF NOT EXISTS "inventory" (
  "item_unique_id" INTEGER NOT NULL,
  "item_id" INTEGER NOT NULL,
  "item_count" INTEGER NOT NULL DEFAULT '0',
  "item_color" INTEGER DEFAULT NULL,
  "color_expires" INTEGER NOT NULL DEFAULT '0',
  "item_creator" TEXT DEFAULT NULL,
  "expire_time" INTEGER NOT NULL DEFAULT '0',
  "activation_count" INTEGER NOT NULL DEFAULT '0',
  "item_owner" INTEGER NOT NULL,
  "is_equipped" INTEGER NOT NULL DEFAULT '0',
  "is_soul_bound" INTEGER NOT NULL DEFAULT '0',
  "slot" INTEGER NOT NULL DEFAULT '0',
  "item_location" INTEGER DEFAULT '0',
  "enchant" INTEGER NOT NULL DEFAULT '0',
  "enchant_bonus" INTEGER NOT NULL DEFAULT '0',
  "item_skin" INTEGER NOT NULL DEFAULT '0',
  "wardrobe_skin" INTEGER NOT NULL DEFAULT '0',
  "fusioned_item" INTEGER NOT NULL DEFAULT '0',
  "optional_socket" INTEGER NOT NULL DEFAULT '0',
  "optional_fusion_socket" INTEGER NOT NULL DEFAULT '0',
  "charge" INTEGER NOT NULL DEFAULT '0',
  "tune_count" INTEGER NOT NULL DEFAULT '0',
  "rnd_bonus" INTEGER NOT NULL DEFAULT '0',
  "fusion_rnd_bonus" INTEGER NOT NULL DEFAULT '0',
  "fusion_enchant" INTEGER NOT NULL DEFAULT '0',
  "tempering" INTEGER NOT NULL DEFAULT '0',
  "pack_count" INTEGER NOT NULL DEFAULT '0',
  "is_amplified" INTEGER NOT NULL DEFAULT '0',
  "buff_skill" INTEGER NOT NULL DEFAULT '0',
  "rnd_plume_bonus" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("item_unique_id")
);
CREATE INDEX IF NOT EXISTS "idx_inventory_item_location_1" ON "inventory" ("item_location");
CREATE INDEX IF NOT EXISTS "idx_inventory_index3_2" ON "inventory" ("item_owner", "item_location", "is_equipped");
CREATE TABLE IF NOT EXISTS "item_cooldowns" (
  "player_id" INTEGER NOT NULL,
  "delay_id" INTEGER NOT NULL,
  "use_delay" INTEGER NOT NULL,
  "reuse_time" INTEGER NOT NULL,
  PRIMARY KEY ("player_id", "delay_id")
);
CREATE TABLE IF NOT EXISTS "item_stones" (
  "item_unique_id" INTEGER NOT NULL,
  "item_id" INTEGER NOT NULL,
  "slot" INTEGER NOT NULL,
  "category" INTEGER NOT NULL DEFAULT '0',
  "polishNumber" INTEGER NOT NULL,
  "polishCharge" INTEGER NOT NULL,
  "proc_count" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("item_unique_id", "slot", "category")
);
CREATE TABLE IF NOT EXISTS "legion_announcement_list" (
  "legion_id" INTEGER NOT NULL,
  "announcement" TEXT NOT NULL,
  "date" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX IF NOT EXISTS "idx_legion_announcement_list_legion_id_1" ON "legion_announcement_list" ("legion_id");
CREATE TABLE IF NOT EXISTS "legion_craft" (
  "legion_id" INTEGER NOT NULL,
  "recipe_id" INTEGER NOT NULL,
  "donated" TEXT NOT NULL DEFAULT '',
  "craft_start" INTEGER NOT NULL DEFAULT 0,
  "crafting" INTEGER NOT NULL DEFAULT 0,
  "bookmark" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("legion_id", "recipe_id")
);
CREATE TABLE IF NOT EXISTS "legion_donation" (
  "legion_id" INTEGER NOT NULL,
  "day" TEXT NOT NULL,
  "selection" TEXT NOT NULL DEFAULT '',
  "points" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("legion_id")
);
CREATE TABLE IF NOT EXISTS "legion_growth" (
  "legion_id" INTEGER NOT NULL,
  "level" INTEGER NOT NULL DEFAULT 1,
  "exp" INTEGER NOT NULL DEFAULT 0,
  "essence" INTEGER NOT NULL DEFAULT 0,
  "essence_piece" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("legion_id")
);
CREATE TABLE IF NOT EXISTS "legion_mission" (
  "owner_type" INTEGER NOT NULL,
  "owner_id" INTEGER NOT NULL,
  "mission_id" INTEGER NOT NULL,
  "instance_id" INTEGER NOT NULL,
  "last_instance_id" INTEGER NOT NULL,
  "period_start" INTEGER NOT NULL,
  "last_update" INTEGER NOT NULL,
  "rewarded_stages" INTEGER NOT NULL DEFAULT 0,
  "actions" TEXT NOT NULL DEFAULT '',
  PRIMARY KEY ("owner_type", "owner_id", "mission_id")
);
CREATE TABLE IF NOT EXISTS "legion_emblems" (
  "legion_id" INTEGER NOT NULL,
  "emblem_id" INTEGER NOT NULL DEFAULT '0',
  "color_a" INTEGER NOT NULL DEFAULT '0',
  "color_r" INTEGER NOT NULL DEFAULT '0',
  "color_g" INTEGER NOT NULL DEFAULT '0',
  "color_b" INTEGER NOT NULL DEFAULT '0',
  "emblem_type" TEXT NOT NULL DEFAULT 'DEFAULT',
  "emblem_data" BLOB,
  PRIMARY KEY ("legion_id")
);
CREATE TABLE IF NOT EXISTS "legion_applicant" (
  "player_id" INTEGER NOT NULL,
  "legion_id" INTEGER NOT NULL,
  "name" TEXT NOT NULL,
  "player_class" INTEGER NOT NULL,
  "gender" INTEGER NOT NULL,
  "level" INTEGER NOT NULL,
  "intro" TEXT NOT NULL DEFAULT '',
  "apply_time" INTEGER NOT NULL,
  "refused" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("player_id")
);
CREATE INDEX IF NOT EXISTS "idx_legion_applicant_legion_id_1" ON "legion_applicant" ("legion_id");
CREATE TABLE IF NOT EXISTS "legion_history" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "legion_id" INTEGER NOT NULL,
  "date" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  "history_type" TEXT NOT NULL,
  "name" TEXT NOT NULL,
  "description" TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS "idx_legion_history_legion_id_1" ON "legion_history" ("legion_id");
CREATE TABLE IF NOT EXISTS "legion_members" (
  "legion_id" INTEGER NOT NULL,
  "player_id" INTEGER NOT NULL,
  "nickname" TEXT NOT NULL DEFAULT '',
  "rank" TEXT NOT NULL DEFAULT 'VOLUNTEER',
  "selfintro" TEXT DEFAULT '',
  PRIMARY KEY ("player_id")
);
CREATE INDEX IF NOT EXISTS "idx_legion_members_player_id_1" ON "legion_members" ("player_id");
CREATE INDEX IF NOT EXISTS "idx_legion_members_legion_id_2" ON "legion_members" ("legion_id");
CREATE TABLE IF NOT EXISTS "legions" (
  "id" INTEGER NOT NULL,
  "name" TEXT NOT NULL,
  "level" INTEGER NOT NULL DEFAULT '1',
  "contribution_points" INTEGER NOT NULL DEFAULT '0',
  "deputy_permission" INTEGER NOT NULL DEFAULT '32268',
  "centurion_permission" INTEGER NOT NULL DEFAULT '7176',
  "legionary_permission" INTEGER NOT NULL DEFAULT '6144',
  "volunteer_permission" INTEGER NOT NULL DEFAULT '2048',
  "disband_time" INTEGER NOT NULL DEFAULT '0',
  "rank_pos" INTEGER NOT NULL DEFAULT '0',
  "old_rank_pos" INTEGER NOT NULL DEFAULT '0',
  "join_type" INTEGER NOT NULL DEFAULT '0',
  "join_min_level" INTEGER NOT NULL DEFAULT '0',
  "join_intro" TEXT NOT NULL DEFAULT '',
  "campaign_activity" INTEGER NOT NULL DEFAULT '0',
  "legion_activity" INTEGER NOT NULL DEFAULT '0',
  "campaign_change_time" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX IF NOT EXISTS "idx_legions_name_unique_1" ON "legions" ("name");
CREATE INDEX IF NOT EXISTS "idx_legions_rank_pos_2" ON "legions" ("rank_pos");
CREATE TABLE IF NOT EXISTS "mail" (
  "mail_unique_id" INTEGER NOT NULL,
  "mail_recipient_id" INTEGER NOT NULL,
  "sender_name" TEXT NOT NULL,
  "mail_title" TEXT NOT NULL,
  "mail_message" TEXT NOT NULL,
  "unread" INTEGER NOT NULL DEFAULT '1',
  "attached_item_id" INTEGER NOT NULL,
  "attached_kinah_count" INTEGER NOT NULL,
  "express" INTEGER NOT NULL DEFAULT '0',
  "recieved_time" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY ("mail_unique_id")
);
CREATE INDEX IF NOT EXISTS "idx_mail_mail_recipient_id_1" ON "mail" ("mail_recipient_id");
CREATE TABLE IF NOT EXISTS "old_names" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "player_id" INTEGER NOT NULL,
  "old_name" TEXT NOT NULL,
  "new_name" TEXT NOT NULL,
  "renamed_date" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX IF NOT EXISTS "idx_old_names_player_id_1" ON "old_names" ("player_id");
CREATE INDEX IF NOT EXISTS "idx_old_names_renamed_date_2" ON "old_names" ("renamed_date");
CREATE TABLE IF NOT EXISTS "player_appearance" (
  "player_id" INTEGER NOT NULL,
  "face" INTEGER NOT NULL,
  "hair" INTEGER NOT NULL,
  "deco" INTEGER NOT NULL,
  "tattoo" INTEGER NOT NULL,
  "face_contour" INTEGER NOT NULL,
  "expression" INTEGER NOT NULL,
  "face_expression" INTEGER NOT NULL DEFAULT '0',
  "jaw_line" INTEGER NOT NULL,
  "skin_rgb" INTEGER NOT NULL,
  "hair_rgb" INTEGER NOT NULL,
  "lip_rgb" INTEGER NOT NULL,
  "eye_rgb" INTEGER NOT NULL,
  "face_shape" INTEGER NOT NULL,
  "forehead" INTEGER NOT NULL,
  "eye_height" INTEGER NOT NULL,
  "eye_space" INTEGER NOT NULL,
  "eye_width" INTEGER NOT NULL,
  "eye_size" INTEGER NOT NULL,
  "eye_shape" INTEGER NOT NULL,
  "eye_angle" INTEGER NOT NULL,
  "brow_height" INTEGER NOT NULL,
  "brow_angle" INTEGER NOT NULL,
  "brow_shape" INTEGER NOT NULL,
  "nose" INTEGER NOT NULL,
  "nose_bridge" INTEGER NOT NULL,
  "nose_width" INTEGER NOT NULL,
  "nose_tip" INTEGER NOT NULL,
  "cheek" INTEGER NOT NULL,
  "lip_height" INTEGER NOT NULL,
  "mouth_size" INTEGER NOT NULL,
  "lip_size" INTEGER NOT NULL,
  "smile" INTEGER NOT NULL,
  "lip_shape" INTEGER NOT NULL,
  "jaw_height" INTEGER NOT NULL,
  "chin_jut" INTEGER NOT NULL,
  "ear_shape" INTEGER NOT NULL,
  "head_size" INTEGER NOT NULL,
  "neck" INTEGER NOT NULL,
  "neck_length" INTEGER NOT NULL,
  "shoulders" INTEGER NOT NULL,
  "shoulder_size" INTEGER NOT NULL,
  "torso" INTEGER NOT NULL,
  "chest" INTEGER NOT NULL,
  "waist" INTEGER NOT NULL,
  "hips" INTEGER NOT NULL,
  "arm_thickness" INTEGER NOT NULL,
  "arm_length" INTEGER NOT NULL,
  "hand_size" INTEGER NOT NULL,
  "leg_thickness" INTEGER NOT NULL,
  "leg_length" INTEGER NOT NULL,
  "foot_size" INTEGER NOT NULL,
  "facial_rate" INTEGER NOT NULL,
  "voice" INTEGER NOT NULL,
  "height" REAL NOT NULL,
  PRIMARY KEY ("player_id")
);
CREATE TABLE IF NOT EXISTS "player_bind_point" (
  "player_id" INTEGER NOT NULL,
  "map_id" INTEGER NOT NULL,
  "x" REAL NOT NULL,
  "y" REAL NOT NULL,
  "z" REAL NOT NULL,
  "heading" INTEGER NOT NULL,
  PRIMARY KEY ("player_id")
);
CREATE TABLE IF NOT EXISTS "player_cooldowns" (
  "player_id" INTEGER NOT NULL,
  "cooldown_id" INTEGER NOT NULL,
  "reuse_delay" INTEGER NOT NULL,
  PRIMARY KEY ("player_id", "cooldown_id")
);
CREATE TABLE IF NOT EXISTS "player_effects" (
  "player_id" INTEGER NOT NULL,
  "skill_id" INTEGER NOT NULL,
  "skill_lvl" INTEGER NOT NULL,
  "remaining_time" INTEGER NOT NULL,
  "end_time" INTEGER NOT NULL,
  "force_type" TEXT DEFAULT NULL,
  PRIMARY KEY ("player_id", "skill_id")
);
CREATE TABLE IF NOT EXISTS "player_emotions" (
  "player_id" INTEGER NOT NULL,
  "emotion" INTEGER NOT NULL,
  "remaining" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("player_id", "emotion")
);
CREATE TABLE IF NOT EXISTS "player_life_stats" (
  "player_id" INTEGER NOT NULL,
  "hp" INTEGER NOT NULL DEFAULT '1',
  "mp" INTEGER NOT NULL DEFAULT '1',
  "fp" INTEGER NOT NULL DEFAULT '1',
  "sp" INTEGER NOT NULL DEFAULT '0',
  "ep" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("player_id")
);
CREATE TABLE IF NOT EXISTS "player_macrosses" (
  "player_id" INTEGER NOT NULL,
  "order" INTEGER NOT NULL,
  "macro" TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS "idx_player_macrosses_main_1" ON "player_macrosses" ("player_id", "order");
CREATE TABLE IF NOT EXISTS "player_motions" (
  "player_id" INTEGER NOT NULL,
  "motion_id" INTEGER NOT NULL,
  "time" INTEGER NOT NULL DEFAULT '0',
  "active" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("player_id", "motion_id")
);
CREATE TABLE IF NOT EXISTS "player_npc_factions" (
  "player_id" INTEGER NOT NULL,
  "faction_id" INTEGER NOT NULL,
  "active" INTEGER NOT NULL,
  "time" INTEGER NOT NULL,
  "state" TEXT NOT NULL DEFAULT 'NOTING',
  "quest_id" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("player_id", "faction_id")
);
CREATE TABLE IF NOT EXISTS "player_passkey" (
  "account_id" INTEGER NOT NULL,
  "passkey" TEXT NOT NULL DEFAULT '',
  PRIMARY KEY ("account_id", "passkey")
);
CREATE TABLE IF NOT EXISTS "player_pets" (
  "id" INTEGER NOT NULL,
  "player_id" INTEGER NOT NULL,
  "template_id" INTEGER NOT NULL,
  "decoration" INTEGER NOT NULL,
  "name" TEXT NOT NULL,
  "hungry_level" INTEGER NOT NULL DEFAULT '0',
  "feed_progress" INTEGER NOT NULL DEFAULT '0',
  "reuse_time" INTEGER NOT NULL DEFAULT '0',
  "birthday" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  "mood_started" INTEGER NOT NULL DEFAULT '0',
  "counter" INTEGER NOT NULL DEFAULT '0',
  "mood_cd_started" INTEGER NOT NULL DEFAULT '0',
  "gift_cd_started" INTEGER NOT NULL DEFAULT '0',
  "dopings" TEXT DEFAULT NULL,
  "despawn_time" TEXT NULL DEFAULT NULL,
  "expire_time" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("id")
);
CREATE INDEX IF NOT EXISTS "idx_player_pets_player_id_1" ON "player_pets" ("player_id");
CREATE TABLE IF NOT EXISTS "player_punishments" (
  "player_id" INTEGER NOT NULL,
  "punishment_type" TEXT NOT NULL,
  "start_time" INTEGER DEFAULT '0',
  "duration" INTEGER DEFAULT '0',
  "reason" TEXT,
  PRIMARY KEY ("player_id", "punishment_type")
);
CREATE TABLE IF NOT EXISTS "player_quests" (
  "player_id" INTEGER NOT NULL,
  "quest_id" INTEGER NOT NULL DEFAULT '0',
  "status" TEXT NOT NULL,
  "quest_vars" INTEGER NOT NULL DEFAULT '0',
  "flags" INTEGER NOT NULL DEFAULT '0',
  "complete_count" INTEGER NOT NULL DEFAULT '0',
  "next_repeat_time" TEXT NULL DEFAULT NULL,
  "reward" INTEGER DEFAULT NULL,
  "complete_time" TEXT NULL DEFAULT NULL,
  PRIMARY KEY ("player_id", "quest_id")
);
CREATE TABLE IF NOT EXISTS "player_recipes" (
  "player_id" INTEGER NOT NULL,
  "recipe_id" INTEGER NOT NULL,
  PRIMARY KEY ("player_id", "recipe_id")
);
CREATE TABLE IF NOT EXISTS "player_settings" (
  "player_id" INTEGER NOT NULL,
  "settings_type" INTEGER NOT NULL,
  "settings" BLOB NOT NULL,
  PRIMARY KEY ("player_id", "settings_type")
);
CREATE TABLE IF NOT EXISTS "player_skills" (
  "player_id" INTEGER NOT NULL,
  "skill_id" INTEGER NOT NULL,
  "skill_level" INTEGER NOT NULL DEFAULT '1',
  PRIMARY KEY ("player_id", "skill_id")
);
CREATE TABLE IF NOT EXISTS "player_titles" (
  "player_id" INTEGER NOT NULL,
  "title_id" INTEGER NOT NULL,
  "remaining" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("player_id", "title_id")
);
CREATE TABLE IF NOT EXISTS "player_combat_talent_rewards" (
  "player_id" INTEGER NOT NULL,
  "claimed_mask" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("player_id")
);
CREATE TABLE IF NOT EXISTS "players" (
  "id" INTEGER NOT NULL,
  "name" TEXT NOT NULL,
  "account_id" INTEGER NOT NULL,
  "account_name" TEXT NOT NULL,
  "exp" INTEGER NOT NULL DEFAULT '0',
  "recoverexp" INTEGER NOT NULL DEFAULT '0',
  "old_level" INTEGER NOT NULL DEFAULT '0',
  "x" REAL NOT NULL,
  "y" REAL NOT NULL,
  "z" REAL NOT NULL,
  "heading" INTEGER NOT NULL,
  "world_id" INTEGER NOT NULL,
  "world_owner" INTEGER NOT NULL DEFAULT '0',
  "gender" TEXT NOT NULL,
  "race" TEXT NOT NULL,
  "player_class" TEXT NOT NULL,
  "creation_date" TEXT NULL DEFAULT NULL,
  "deletion_date" TEXT NULL DEFAULT NULL,
  "last_online" TEXT NULL DEFAULT NULL,
  "quest_expands" INTEGER NOT NULL DEFAULT '0',
  "npc_expands" INTEGER NOT NULL DEFAULT '0',
  "item_expands" INTEGER NOT NULL DEFAULT '0',
  "wh_npc_expands" INTEGER NOT NULL DEFAULT '0',
  "wh_bonus_expands" INTEGER NOT NULL DEFAULT '0',
  "wardrobe_size" INTEGER NOT NULL DEFAULT '1',
  "mailbox_letters" INTEGER NOT NULL DEFAULT '0',
  "title_id" INTEGER NOT NULL DEFAULT '-1',
  "bonus_title_id" INTEGER NOT NULL DEFAULT '-1',
  "dp" INTEGER NOT NULL DEFAULT '0',
  "soul_sickness" INTEGER NOT NULL DEFAULT '0',
  "reposte_energy" INTEGER NOT NULL DEFAULT '0',
  "online" INTEGER NOT NULL DEFAULT '0',
  "note" TEXT,
  "mentor_flag_time" INTEGER NOT NULL DEFAULT '0',
  "last_transfer_time" REAL NOT NULL DEFAULT '0',
  "hairstyle_size" INTEGER NOT NULL DEFAULT 1,
  PRIMARY KEY ("id")
);
CREATE UNIQUE INDEX IF NOT EXISTS "idx_players_name_unique_1" ON "players" ("name");
CREATE INDEX IF NOT EXISTS "idx_players_account_id_2" ON "players" ("account_id");
CREATE TABLE IF NOT EXISTS "portal_cooldowns" (
  "player_id" INTEGER NOT NULL,
  "world_id" INTEGER NOT NULL,
  "reuse_time" INTEGER NOT NULL,
  "entry_count" INTEGER NOT NULL,
  PRIMARY KEY ("player_id", "world_id")
);
CREATE TABLE IF NOT EXISTS "server_variables" (
  "key" TEXT NOT NULL,
  "value" TEXT NOT NULL,
  PRIMARY KEY ("key")
);
CREATE TABLE IF NOT EXISTS "siege_locations" (
  "id" INTEGER NOT NULL,
  "race" TEXT NOT NULL,
  "legion_id" INTEGER NOT NULL,
  "occupy_count" INTEGER NOT NULL DEFAULT '0',
  "faction_balance" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("id")
);
CREATE TABLE IF NOT EXISTS "surveys" (
  "unique_id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "owner_id" INTEGER NOT NULL,
  "item_id" INTEGER NOT NULL,
  "item_count" REAL NOT NULL DEFAULT '1',
  "html_text" TEXT NOT NULL,
  "html_radio" TEXT NOT NULL DEFAULT 'accept',
  "used" INTEGER NOT NULL DEFAULT '0',
  "used_time" TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS "idx_surveys_owner_id_1" ON "surveys" ("owner_id");
CREATE TABLE IF NOT EXISTS "player_legion_donation" (
  "player_id" INTEGER NOT NULL,
  "day" TEXT NULL,
  "count_today" INTEGER NOT NULL DEFAULT 0,
  "points_today" INTEGER NOT NULL DEFAULT 0,
  "points_total" INTEGER NOT NULL DEFAULT 0,
  "streak" INTEGER NOT NULL DEFAULT 0,
  "last_production_day" TEXT NULL,
  "coins" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("player_id")
);
CREATE TABLE IF NOT EXISTS "player_wardrobe" (
  "object_id" INTEGER NOT NULL,
  "player_id" INTEGER NOT NULL,
  "item_id" INTEGER NOT NULL,
  "color" INTEGER NOT NULL DEFAULT 0,
  "like" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("object_id")
);
CREATE INDEX IF NOT EXISTS "idx_player_wardrobe_player_id_1" ON "player_wardrobe" ("player_id");
CREATE TABLE IF NOT EXISTS "player_equipment_setting" (
  "player_id" INTEGER NOT NULL,
  "macross_id" INTEGER NOT NULL,
  "item_unique_id_1" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_2" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_3" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_4" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_5" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_6" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_7" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_8" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_9" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_10" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_11" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_12" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_13" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_14" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_15" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_16" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_17" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_18" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_19" INTEGER NOT NULL DEFAULT '0',
  "item_unique_id_20" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("player_id", "macross_id")
);
CREATE TABLE IF NOT EXISTS "player_battle_pass" (
  "id" INTEGER NOT NULL,
  "player_id" INTEGER NOT NULL,
  "level" INTEGER NOT NULL DEFAULT '1',
  "exp" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("id", "player_id")
);
CREATE INDEX IF NOT EXISTS "idx_player_battle_pass_player_id_1" ON "player_battle_pass" ("player_id");
CREATE TABLE IF NOT EXISTS "player_battle_pass_quest" (
  "object_id" INTEGER NOT NULL,
  "id" INTEGER NOT NULL,
  "player_id" INTEGER NOT NULL,
  "state" INTEGER NOT NULL DEFAULT '0',
  "step" INTEGER NOT NULL DEFAULT '0',
  "start_date" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  "end_date" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  "type" INTEGER NOT NULL DEFAULT '0',
  PRIMARY KEY ("object_id")
);
CREATE INDEX IF NOT EXISTS "idx_player_battle_pass_quest_player_id_1" ON "player_battle_pass_quest" ("player_id");
CREATE TABLE IF NOT EXISTS "player_battle_pass_reward" (
  "id" INTEGER NOT NULL,
  "player_id" INTEGER NOT NULL,
  "rewarded" INTEGER NOT NULL DEFAULT '0',
  "unlockReward" INTEGER NOT NULL DEFAULT '0',
  "season_id" INTEGER NOT NULL,
  PRIMARY KEY ("id", "player_id", "season_id")
);
CREATE INDEX IF NOT EXISTS "idx_player_battle_pass_reward_player_id_1" ON "player_battle_pass_reward" ("player_id");
CREATE TABLE IF NOT EXISTS "player_siel_anvil" (
  "player_id" INTEGER NOT NULL,
  "recipe_id" INTEGER NOT NULL,
  "points" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("player_id", "recipe_id")
);
CREATE TABLE IF NOT EXISTS "appearance_cooldown" (
  "player_id" INTEGER NOT NULL,
  "last_appearance_ms" INTEGER NOT NULL DEFAULT 0,
  "last_gender_ms" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("player_id")
);
CREATE TABLE IF NOT EXISTS "daeva_pass_season_state" (
  "id" INTEGER NOT NULL,
  "cycle_index" INTEGER NOT NULL,
  "season_id" INTEGER NOT NULL,
  "seed" INTEGER NOT NULL,
  "start_sec" INTEGER NOT NULL,
  "end_sec" INTEGER NOT NULL,
  "generated_at" INTEGER NOT NULL,
  PRIMARY KEY ("id")
);
CREATE TABLE IF NOT EXISTS "daeva_pass_seasons" (
  "season_id" INTEGER NOT NULL,
  "name" TEXT NOT NULL,
  "max_level" INTEGER NOT NULL DEFAULT 40,
  "duration_days" INTEGER NOT NULL DEFAULT 30,
  "enabled" INTEGER NOT NULL DEFAULT 1,
  PRIMARY KEY ("season_id")
);
CREATE TABLE IF NOT EXISTS "daeva_pass_missions" (
  "event_id" INTEGER NOT NULL,
  "season_id" INTEGER NOT NULL,
  "category" TEXT NOT NULL,
  "mission_type" TEXT NOT NULL,
  "target_count" INTEGER NOT NULL DEFAULT 1,
  "window_seconds" INTEGER NOT NULL DEFAULT 0,
  "map_id" INTEGER NOT NULL DEFAULT 0,
  "target_item_id" INTEGER NOT NULL DEFAULT 0,
  "complete_exp" INTEGER NOT NULL DEFAULT 25,
  "title_en" TEXT NOT NULL,
  "desc_en" TEXT NOT NULL,
  "title_pt" TEXT NOT NULL,
  "desc_pt" TEXT NOT NULL,
  "enabled" INTEGER NOT NULL DEFAULT 1,
  PRIMARY KEY ("event_id")
);
CREATE INDEX IF NOT EXISTS "idx_daeva_pass_missions_idx_dp_missions_season_1" ON "daeva_pass_missions" ("season_id", "category", "enabled");
CREATE TABLE IF NOT EXISTS "daeva_pass_rewards" (
  "reward_id" INTEGER NOT NULL,
  "season_id" INTEGER NOT NULL,
  "pass_level" INTEGER NOT NULL,
  "basic_item1" INTEGER NOT NULL DEFAULT 0,
  "basic_count1" INTEGER NOT NULL DEFAULT 0,
  "basic_item2" INTEGER NOT NULL DEFAULT 0,
  "basic_count2" INTEGER NOT NULL DEFAULT 0,
  "unlock_item1" INTEGER NOT NULL DEFAULT 0,
  "unlock_count1" INTEGER NOT NULL DEFAULT 0,
  "unlock_item2" INTEGER NOT NULL DEFAULT 0,
  "unlock_count2" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("reward_id")
);
CREATE UNIQUE INDEX IF NOT EXISTS "idx_daeva_pass_rewards_uk_dp_rewards_season_lvl_1" ON "daeva_pass_rewards" ("season_id", "pass_level");
CREATE TABLE IF NOT EXISTS "aionlook_shop" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "item_id" INTEGER NOT NULL,
  "item_count" INTEGER NOT NULL DEFAULT 1,
  "price" INTEGER NOT NULL DEFAULT 100,
  "category" INTEGER NOT NULL DEFAULT 1,
  "sub_type" TEXT NOT NULL DEFAULT 'SKIN',
  "label" INTEGER NOT NULL DEFAULT 0,
  "race" TEXT NOT NULL DEFAULT 'ALL',
  "gender" TEXT NOT NULL DEFAULT 'ALL',
  "player_class" TEXT NOT NULL DEFAULT 'ALL',
  "display_name" TEXT NOT NULL DEFAULT '',
  "visible" INTEGER NOT NULL DEFAULT 1,
  "sold" INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_aionlook_shop_idx_shop_visible_cat_1" ON "aionlook_shop" ("visible", "category", "sub_type");
CREATE INDEX IF NOT EXISTS "idx_aionlook_shop_idx_shop_race_gender_2" ON "aionlook_shop" ("race", "gender");
CREATE TABLE IF NOT EXISTS "aionlook_shop_rotation" (
  "id" INTEGER NOT NULL,
  "cycle_index" INTEGER NOT NULL,
  "cycle_start_ms" INTEGER NOT NULL,
  "seed" INTEGER NOT NULL,
  PRIMARY KEY ("id")
);
CREATE TABLE IF NOT EXISTS "player_combat_power" (
  "player_id" INTEGER NOT NULL,
  "combat_power" INTEGER NOT NULL DEFAULT 0,
  "last_update" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY ("player_id")
);
CREATE TABLE IF NOT EXISTS "player_moros" (
  "player_id" INTEGER NOT NULL,
  "level" INTEGER NOT NULL DEFAULT 1,
  "points" INTEGER NOT NULL DEFAULT 0,
  "restore_times" TEXT NOT NULL DEFAULT '',
  PRIMARY KEY ("player_id")
);
CREATE TABLE IF NOT EXISTS "player_storybook_items" (
  "player_id" INTEGER NOT NULL,
  "storybook_id" INTEGER NOT NULL,
  "item_id" INTEGER NOT NULL,
  "item_count" INTEGER NOT NULL,
  "register_order" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("player_id", "storybook_id", "item_id")
);
CREATE INDEX IF NOT EXISTS "idx_player_storybook_items_register_order_1" ON "player_storybook_items" ("register_order");
CREATE TABLE IF NOT EXISTS "player_storybook_finished" (
  "player_id" INTEGER NOT NULL,
  "storybook_id" INTEGER NOT NULL,
  "finish_time" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY ("player_id", "storybook_id")
);
CREATE TABLE IF NOT EXISTS "player_hairstyle" (
  "object_id" INTEGER NOT NULL,
  "player_id" INTEGER NOT NULL,
  "item_id" INTEGER NOT NULL,
  "like" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("object_id")
);
CREATE INDEX IF NOT EXISTS "idx_player_hairstyle_player_id_1" ON "player_hairstyle" ("player_id");
CREATE TABLE IF NOT EXISTS "player_participation_points" (
  "account_id" INTEGER NOT NULL,
  "points" INTEGER NOT NULL DEFAULT 0,
  "last_update" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY ("account_id")
);
CREATE TABLE IF NOT EXISTS "player_hits" (
  "account_id" INTEGER NOT NULL,
  "player_id" INTEGER NOT NULL,
  "cumulative_reward" INTEGER NOT NULL DEFAULT 0,
  "better_amount_hits" INTEGER NOT NULL DEFAULT 0,
  "daily_hits" INTEGER NOT NULL DEFAULT 0,
  "weekly_hits" INTEGER NOT NULL DEFAULT 0,
  "monthly_hits" INTEGER NOT NULL DEFAULT 0,
  "year_hits" INTEGER NOT NULL DEFAULT 0,
  "total_hits" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("account_id", "player_id")
);
CREATE TABLE IF NOT EXISTS "player_secure_area_log" (
  "id" INTEGER PRIMARY KEY AUTOINCREMENT,
  "player_id" INTEGER NOT NULL DEFAULT 0,
  "account_id" INTEGER NOT NULL DEFAULT 0,
  "player_name" TEXT NOT NULL DEFAULT '',
  "action" TEXT NOT NULL DEFAULT '',
  "world_id" INTEGER NOT NULL DEFAULT 0,
  "x" REAL NOT NULL DEFAULT 0,
  "y" REAL NOT NULL DEFAULT 0,
  "z" REAL NOT NULL DEFAULT 0,
  "points_spent" INTEGER NOT NULL DEFAULT 0,
  "active" INTEGER NOT NULL DEFAULT 0,
  "toggled_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  "timestamp" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX IF NOT EXISTS "idx_player_secure_area_log_idx_player_1" ON "player_secure_area_log" ("player_id");
CREATE INDEX IF NOT EXISTS "idx_player_secure_area_log_idx_account_2" ON "player_secure_area_log" ("account_id");
CREATE TABLE IF NOT EXISTS "player_alter_stats" (
  "player_id" INTEGER NOT NULL,
  "alter_kills" INTEGER NOT NULL DEFAULT 0,
  "alter_points" INTEGER NOT NULL DEFAULT 0,
  "daily_kills" INTEGER NOT NULL DEFAULT 0,
  "weekly_kills" INTEGER NOT NULL DEFAULT 0,
  "last_kill_time" TEXT NULL DEFAULT NULL,
  "last_reset_time" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY ("player_id")
);
CREATE TABLE IF NOT EXISTS "player_appearance_cooldown" (
  "player_id" INTEGER NOT NULL,
  "last_appearance_ms" INTEGER NOT NULL DEFAULT 0,
  "last_gender_ms" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("player_id")
);
CREATE TABLE IF NOT EXISTS "br_appearance_cooldown" (
  "player_id" INTEGER NOT NULL,
  "last_appearance_ms" INTEGER NOT NULL DEFAULT 0,
  "last_gender_ms" INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY ("player_id")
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
