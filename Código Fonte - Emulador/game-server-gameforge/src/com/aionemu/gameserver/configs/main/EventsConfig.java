package com.aionemu.gameserver.configs.main;

import java.util.Set;

import com.aionemu.commons.configuration.Property;

/**
 * @author Lost Academy Team & Durak
 */
public class EventsConfig {

	@Property(key = "gameserver.event.service.disabled_events")
	public static Set<String> DISABLED_EVENTS;

	/**
	 * World Raid
	 */
	@Property(key = "gameserver.worldraid.enable", defaultValue = "true")
	public static boolean ENABLE_WORLDRAID;

	@Property(key = "gameserver.worldraid.use_spawn_msg", defaultValue = "true")
	public static boolean WORLDRAID_ENABLE_SPAWNMSG;
}
