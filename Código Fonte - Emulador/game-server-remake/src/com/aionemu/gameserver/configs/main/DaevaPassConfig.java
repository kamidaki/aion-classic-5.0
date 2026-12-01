package com.aionemu.gameserver.configs.main;

import com.aionemu.commons.configuration.Property;

/**
 * Configuration for the auto-generated 30-day Standard Daeva Pass system.
 * Supports configurable min/max bounds for Kinah-only and Quna-only reward tiers,
 * randomized Daily/Weekly gameplay missions, and exclusively PvP Season missions.
 */
public final class DaevaPassConfig {

	@Property(key = "gameserver.daevapass.mode", defaultValue = "STANDARD")
	public static String MODE = "STANDARD";

	@Property(key = "gameserver.daevapass.season.duration_days", defaultValue = "30")
	public static int SEASON_DURATION_DAYS = 30;

	@Property(key = "gameserver.daevapass.season.max_level", defaultValue = "40")
	public static int MAX_LEVEL = 40;

	@Property(key = "gameserver.daevapass.reward.kinah.min", defaultValue = "50000")
	public static int REWARD_KINAH_MIN = 50_000;

	@Property(key = "gameserver.daevapass.reward.kinah.max", defaultValue = "100000")
	public static int REWARD_KINAH_MAX = 100_000;

	@Property(key = "gameserver.daevapass.reward.quna.min", defaultValue = "2")
	public static int REWARD_QUNA_MIN = 2;

	@Property(key = "gameserver.daevapass.reward.quna.max", defaultValue = "5")
	public static int REWARD_QUNA_MAX = 5;

	@Property(key = "gameserver.daevapass.reward.quna_level_percent", defaultValue = "40")
	public static int REWARD_QUNA_LEVEL_PERCENT = 40;

	@Property(key = "gameserver.daevapass.missions.daily.min", defaultValue = "4")
	public static int DAILY_MISSIONS_MIN = 4;

	@Property(key = "gameserver.daevapass.missions.daily.max", defaultValue = "5")
	public static int DAILY_MISSIONS_MAX = 5;

	@Property(key = "gameserver.daevapass.missions.weekly.min", defaultValue = "4")
	public static int WEEKLY_MISSIONS_MIN = 4;

	@Property(key = "gameserver.daevapass.missions.weekly.max", defaultValue = "5")
	public static int WEEKLY_MISSIONS_MAX = 5;

	@Property(key = "gameserver.daevapass.missions.season_pvp.min", defaultValue = "4")
	public static int SEASON_PVP_MISSIONS_MIN = 4;

	@Property(key = "gameserver.daevapass.missions.season_pvp.max", defaultValue = "5")
	public static int SEASON_PVP_MISSIONS_MAX = 5;

	@Property(key = "gameserver.daevapass.pvp.antifeed_cooldown_sec", defaultValue = "300")
	public static int PVP_ANTIFEED_COOLDOWN_SEC = 300;

	public static boolean isBattleRoyaleMode() {
		return "BATTLE_ROYALE".equalsIgnoreCase(MODE);
	}
}
