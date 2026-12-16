package com.aionemu.gameserver.configs.main;

import com.aionemu.commons.configuration.Property;

/**
 * @author Lost Academy Group
 */
public class GeoDataConfig {

	/**
	 * Geodata enable
	 */
	@Property(key = "gameserver.geodata.enable", defaultValue = "true")
	public static boolean GEO_ENABLE;

	/**
	 * Enable canSee checks using geodata.
	 */
	@Property(key = "gameserver.geodata.cansee.enable", defaultValue = "true")
	public static boolean CANSEE_ENABLE;

	/**
	 * Enable Fear skill using geodata.
	 */
	@Property(key = "gameserver.geodata.fear.enable", defaultValue = "true")
	public static boolean FEAR_ENABLE;

	/**
	 * Enable Geo checks during npc movement (prevent flying mobs)
	 */
	@Property(key = "gameserver.geodata.npc.move", defaultValue = "true")
	public static boolean GEO_NPC_MOVE;

	/**
	 * Enable geo materials using skills
	 */
	@Property(key = "gameserver.geodata.materials.enable", defaultValue = "true")
	public static boolean GEO_MATERIALS_ENABLE;

	/**
	 * Show collision zone name and skill id
	 */
	@Property(key = "gameserver.geodata.materials.showdetails", defaultValue = "false")
	public static boolean GEO_MATERIALS_SHOWDETAILS;

	/**
	 * Enable geo shields
	 */
	@Property(key = "gameserver.geodata.shields.enable", defaultValue = "true")
	public static boolean GEO_SHIELDS_ENABLE;

	/**
	 * Enable BANV v2 navigation graphs ({@code data/navigation/<mapId>.nav}) for NPC pathfinding and movement.
	 */
	@Property(key = "gameserver.navigation.enable", defaultValue = "true")
	public static boolean NAVIGATION_ENABLE;

	/**
	 * Directory containing BANV v2 {@code <mapId>.nav} navigation graph files.
	 */
	@Property(key = "gameserver.navigation.directory", defaultValue = "data/navigation")
	public static String NAVIGATION_DIRECTORY;

	/**
	 * Load navigation graphs lazily when real players enter a map and evict idle empty maps automatically.
	 */
	@Property(key = "gameserver.navigation.lazy.enable", defaultValue = "true")
	public static boolean NAVIGATION_LAZY_ENABLE;

	/**
	 * Maximum number of decoded navigation maps retained simultaneously in the LRU cache (active maps are never evicted).
	 */
	@Property(key = "gameserver.navigation.cache.max_maps", defaultValue = "30")
	public static int NAVIGATION_CACHE_MAX_MAPS;

	/**
	 * Idle timeout in seconds before an empty map's navigation graph is unloaded from memory (minimum 60s).
	 */
	@Property(key = "gameserver.navigation.cache.idle_unload_seconds", defaultValue = "300")
	public static int NAVIGATION_CACHE_IDLE_UNLOAD_SECONDS;
}
