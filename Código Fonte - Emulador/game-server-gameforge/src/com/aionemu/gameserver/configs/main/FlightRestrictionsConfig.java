package com.aionemu.gameserver.configs.main;

import com.aionemu.commons.configuration.Property;

/**
 * Server-side configurable flight and gliding restrictions by full map ID and/or specific map region/zone.
 * Loaded automatically from {@code config/main/flight_restrictions.properties}.
 *
 * @author Lost Academy Group
 */
public class FlightRestrictionsConfig {

	@Property(key = "gameserver.flight.restrictions.enabled", defaultValue = "true")
	public static boolean ENABLED = true;

	@Property(key = "gameserver.flight.restrictions.maps.enabled", defaultValue = "true")
	public static boolean MAPS_ENABLED = true;

	@Property(key = "gameserver.flight.restrictions.regions.enabled", defaultValue = "true")
	public static boolean REGIONS_ENABLED = true;

	@Property(key = "gameserver.flight.restrictions.maps", defaultValue = "390000000")
	public static String RESTRICTED_MAPS = "390000000";

	@Property(key = "gameserver.flight.restrictions.regions", defaultValue = "")
	public static String RESTRICTED_REGIONS = "";

	@Property(key = "gameserver.flight.restrictions.disabled", defaultValue = "")
	public static String DISABLED_RULES = "";

	@Property(key = "gameserver.flight.restrictions.block_activation", defaultValue = "true")
	public static boolean BLOCK_ACTIVATION = true;

	@Property(key = "gameserver.flight.restrictions.block_gliding", defaultValue = "true")
	public static boolean BLOCK_GLIDING = true;

	@Property(key = "gameserver.flight.restrictions.cancel_active_flight", defaultValue = "true")
	public static boolean CANCEL_ACTIVE_FLIGHT = true;
}
