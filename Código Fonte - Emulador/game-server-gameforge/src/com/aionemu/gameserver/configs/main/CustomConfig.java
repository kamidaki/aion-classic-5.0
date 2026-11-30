package com.aionemu.gameserver.configs.main;

import java.util.Set;

import org.quartz.CronExpression;

import com.aionemu.commons.configuration.Property;

public class CustomConfig {

	/**
	 * Enables challenge tasks
	 */
	@Property(key = "gameserver.challenge.tasks.enabled", defaultValue = "false")
	public static boolean CHALLENGE_TASKS_ENABLED;

	/**
	 * Announce when a player successfully enchants an item to +15 or +20
	 */
	@Property(key = "gameserver.enchant.announce.enable", defaultValue = "true")
	public static boolean ENABLE_ENCHANT_ANNOUNCE;

	/**
	 * Enable speaking between factions
	 */
	@Property(key = "gameserver.chat.factions.enable", defaultValue = "false")
	public static boolean SPEAKING_BETWEEN_FACTIONS;

	/**
	 * Minimum level to use whisper
	 */
	@Property(key = "gameserver.chat.whisper.level", defaultValue = "10")
	public static int LEVEL_TO_WHISPER;

	/**
	 * Time in days after which an item in broker will be unregistered (client cannot display more than 255 days)
	 */
	@Property(key = "gameserver.broker.registration_expiration_days", defaultValue = "8")
	public static int BROKER_REGISTRATION_EXPIRATION_DAYS;

	/**
	 * Factions search mode
	 */
	@Property(key = "gameserver.search.factions.mode", defaultValue = "false")
	public static boolean FACTIONS_SEARCH_MODE;

	/**
	 * list gm when search players
	 */
	@Property(key = "gameserver.search.gm.list", defaultValue = "false")
	public static boolean SEARCH_GM_LIST;

	/**
	 * Minimum level to use search
	 */
	@Property(key = "gameserver.search.player.level", defaultValue = "10")
	public static int LEVEL_TO_SEARCH;

	/**
	 * Allow opposite factions to bind in enemy territories
	 */
	@Property(key = "gameserver.cross.faction.binding", defaultValue = "false")
	public static boolean ENABLE_CROSS_FACTION_BINDING;

	/**
	 * Enable second class change without quest
	 */
	@Property(key = "gameserver.simple.secondclass.enable", defaultValue = "false")
	public static boolean ENABLE_SIMPLE_2NDCLASS;

	/**
	 * Disable chain trigger rate (chain skill with 100% success)
	 */
	@Property(key = "gameserver.skill.chain.disable_triggerrate", defaultValue = "false")
	public static boolean SKILL_CHAIN_DISABLE_TRIGGERRATE;

	/**
	 * Base Fly Time
	 */
	@Property(key = "gameserver.base.flytime", defaultValue = "60")
	public static int BASE_FLYTIME;


	@Property(key = "gameserver.friendlist.gm_restrict", defaultValue = "false")
	public static boolean FRIENDLIST_GM_RESTRICT;

	/**
	 * Friendlist size
	 */
	@Property(key = "gameserver.friendlist.size", defaultValue = "90")
	public static int FRIENDLIST_SIZE;

	/**
	 * Basic Quest limit size
	 */
	@Property(key = "gameserver.basic.questsize.limit", defaultValue = "40")
	public static int BASIC_QUEST_SIZE_LIMIT;

	/**
	 * Total number of allowed cube expansions
	 */
	@Property(key = "gameserver.cube.expansion_limit", defaultValue = "11")
	public static int CUBE_EXPANSION_LIMIT;

	/**
	 * Npc Cube Expands limit size
	 */
	@Property(key = "gameserver.npcexpands.limit", defaultValue = "5")
	public static int NPC_CUBE_EXPANDS_SIZE_LIMIT;

	/**
	 * Enable Kinah cap
	 */
	@Property(key = "gameserver.enable.kinah.cap", defaultValue = "false")
	public static boolean ENABLE_KINAH_CAP;

	/**
	 * Kinah cap value
	 */
	@Property(key = "gameserver.kinah.cap.value", defaultValue = "999999999")
	public static long KINAH_CAP_VALUE;

	/**
	 * Enable AP cap
	 */
	@Property(key = "gameserver.enable.ap.cap", defaultValue = "false")
	public static boolean ENABLE_AP_CAP;

	/**
	 * AP cap value
	 */
	@Property(key = "gameserver.ap.cap.value", defaultValue = "1000000")
	public static long AP_CAP_VALUE;

	/**
	 * Enable no AP in mentored group.
	 */
	@Property(key = "gameserver.noap.mentor.group", defaultValue = "false")
	public static boolean MENTOR_GROUP_AP;

	/**
	 * .faction cfg
	 */
	@Property(key = "gameserver.faction.price", defaultValue = "10000")
	public static int FACTION_USE_PRICE;

	@Property(key = "gameserver.faction.cmdchannel", defaultValue = "true")
	public static boolean FACTION_CMD_CHANNEL;

	@Property(key = "gameserver.faction.chatchannels", defaultValue = "false")
	public static boolean FACTION_CHAT_CHANNEL;

	/**
	 * Time in milliseconds in which players are limited for killing one player
	 */
	@Property(key = "gameserver.pvp.dayduration", defaultValue = "86400000")
	public static long PVP_DAY_DURATION;

	/**
	 * Allowed Kills in configuered time for full AP. Move to separate config when more pvp options.
	 */
	@Property(key = "gameserver.pvp.maxkills", defaultValue = "5")
	public static int MAX_DAILY_PVP_KILLS;

	/**
	 * Add a reward to player for pvp kills
	 */
	@Property(key = "gameserver.kill.reward.enable", defaultValue = "false")
	public static boolean ENABLE_KILL_REWARD;

	/**
	 * Keep buffs when getting killed in Sanctum's Coliseum or Pandaemonium's Triniel Coliseum
	 */
	@Property(key = "gameserver.coliseum.keep_buffs", defaultValue = "false")
	public static boolean KEEP_BUFFS_IN_COLISEUM;

	/**
	 * Enable one kisk restriction
	 */
	@Property(key = "gameserver.kisk.restriction.enable", defaultValue = "true")
	public static boolean ENABLE_KISK_RESTRICTION;

	@Property(key = "gameserver.rift.enable", defaultValue = "true")
	public static boolean RIFT_ENABLED;
	@Property(key = "gameserver.rift.duration", defaultValue = "1")
	public static int RIFT_DURATION;

	@Property(key = "gameserver.vortex.enable", defaultValue = "true")
	public static boolean VORTEX_ENABLED;
	@Property(key = "gameserver.vortex.brusthonin.schedule", defaultValue = "0 0 16 ? * SAT")
	public static CronExpression VORTEX_BRUSTHONIN_SCHEDULE;
	@Property(key = "gameserver.vortex.theobomos.schedule", defaultValue = "0 0 16 ? * SUN")
	public static CronExpression VORTEX_THEOBOMOS_SCHEDULE;
	@Property(key = "gameserver.vortex.duration", defaultValue = "1")
	public static int VORTEX_DURATION;

	/**
	 * Limits Config
	 */
	@Property(key = "gameserver.limits.enable", defaultValue = "true")
	public static boolean LIMITS_ENABLED;

	@Property(key = "gameserver.limits.enable_dynamic_cap", defaultValue = "false")
	public static boolean LIMITS_ENABLE_DYNAMIC_CAP;

	@Property(key = "gameserver.limits.update", defaultValue = "0 0 0 ? * *")
	public static CronExpression LIMITS_UPDATE;

	@Property(key = "gameserver.abyssxform.afterlogout", defaultValue = "false")
	public static boolean ABYSSXFORM_LOGOUT;

	/**
	 * Enables sell apitems
	 */
	@Property(key = "gameserver.selling.apitems.enabled", defaultValue = "true")
	public static boolean SELLING_APITEMS_ENABLED;

	@Property(key = "character.deletion.time.minutes", defaultValue = "5")
	public static int CHARACTER_DELETION_TIME_MINUTES;

	/**
	 * Minimum level required to apply character deletion delay.
	 * Characters below this level are deleted immediately.
	 * Default: 20
	 */
	@Property(key = "character.deletion.min.level", defaultValue = "20")
	public static int CHARACTER_DELETION_MIN_LEVEL;

	/**
	 * Don't consume potions when already at full HP/MP
	 */
	@Property(key = "gameserver.items.ignore_potions_at_full_health", defaultValue = "false")
	public static boolean IGNORE_POTIONS_AT_FULL_HEALTH;

	/**
	 * Cancel a running item use when the player selects another target, as the retail server does
	 */
	@Property(key = "gameserver.items.cancel_use_on_target_change", defaultValue = "true")
	public static boolean CANCEL_ITEM_USE_ON_TARGET_CHANGE;

	/**
	 * Custom Reward Packages
	 */
	@Property(key = "gameserver.custom.starter_kit.enable", defaultValue = "false")
	public static boolean ENABLE_STARTER_KIT;

	@Property(key = "gameserver.pvpmap.enable", defaultValue = "false")
	public static boolean PVP_MAP_ENABLED;

	@Property(key = "gameserver.pvpmap.apmultiplier", defaultValue = "2")
	public static float PVP_MAP_AP_MULTIPLIER;

	@Property(key = "gameserver.pvpmap.pve.apmultiplier", defaultValue = "1")
	public static float PVP_MAP_PVE_AP_MULTIPLIER;

	@Property(key = "gameserver.pvpmap.random_boss.rate", defaultValue = "40")
	public static int PVP_MAP_RANDOM_BOSS_BASE_RATE;

	@Property(key = "gameserver.pvpmap.random_boss.time", defaultValue = "0 30 14,18,21 ? * *")
	public static CronExpression PVP_MAP_RANDOM_BOSS_SCHEDULE;

	@Property(key = "gameserver.rates.godstone.activation.rate", defaultValue = "1.0")
	public static float GODSTONE_ACTIVATION_RATE;

	@Property(key = "gameserver.rates.godstone.evaluation.cooldown_millis", defaultValue = "750")
	public static int GODSTONE_EVALUATION_COOLDOWN_MILLIS;

	/**
	 * Count summon-applied abnormal effects for cumulative resist.
	 */
	@Property(key = "gameserver.pvp.cumulative_resist.count_summon_effects", defaultValue = "false")
	public static boolean COUNT_SUMMON_EFFECTS_FOR_CUMULATIVE_RESIST;

	/**
	 * Legacy weapon fusion mode.
	 */
	@Property(key = "gameserver.weapon.fusion.legacy", defaultValue = "false")
	public static boolean LEGACY_WEAPON_FUSION;

	/**
	 * Undo the fusions stored by the pre 5.0 system on login, handing the secondary
	 * weapon and its manastones back to the player.
	 */
	@Property(key = "gameserver.weapon.fusion.split.stored", defaultValue = "false")
	public static boolean SPLIT_STORED_WEAPON_FUSIONS;

	/**
	 * LostSocket Telemetry WebSocket Server Configuration (optional, disabled by default)
	 */
	@Property(key = "gameserver.telemetry.websocket.enable", defaultValue = "false")
	public static boolean TELEMETRY_WEBSOCKET_ENABLE;

	@Property(key = "gameserver.telemetry.websocket.port", defaultValue = "2130")
	public static int TELEMETRY_WEBSOCKET_PORT;

	@Property(key = "gameserver.telemetry.websocket.token", defaultValue = "LostAcademyGroup")
	public static String TELEMETRY_WEBSOCKET_TOKEN;

	/**
	 * Enable Secure Area / Battle Zone HUD UI for regular players (Staff always sees it)
	 */
	@Property(key = "gameserver.securearea.ui.enable", defaultValue = "false")
	public static boolean SECURE_AREA_UI_ENABLE;

	/**
	 * Allow free flight everywhere (removes fly zone / cooldown / FP consumption limits).
	 */
	@Property(key = "gameserver.freefly.enable", defaultValue = "true")
	public static boolean FREE_FLY_EVERYWHERE;

	/**
	 * Free Modify Appearance & Change Gender edits with per-character DB cooldown.
	 */
	@Property(key = "gameserver.appearance.free_edit.enable", defaultValue = "true")
	public static boolean FREE_APPEARANCE_EDIT_ENABLE;

	@Property(key = "gameserver.appearance.cooldown_hours", defaultValue = "5")
	public static int APPEARANCE_EDIT_COOLDOWN_HOURS;

	/**
	 * Database-backed Aion Look [SHIFT+R -> SHOP] rotation parameters (identical across all GameServers).
	 */
	@Property(key = "gameserver.aionlook.shop.rotation_hours", defaultValue = "12")
	public static int AIONLOOK_SHOP_ROTATION_HOURS;

	@Property(key = "gameserver.aionlook.shop.skins_per_rotation", defaultValue = "15")
	public static int AIONLOOK_SHOP_SKINS_PER_ROTATION;

	@Property(key = "gameserver.aionlook.shop.candies_per_rotation", defaultValue = "15")
	public static int AIONLOOK_SHOP_CANDIES_PER_ROTATION;

	@Property(key = "gameserver.aionlook.shop.pets_per_rotation", defaultValue = "15")
	public static int AIONLOOK_SHOP_PETS_PER_ROTATION;
}
