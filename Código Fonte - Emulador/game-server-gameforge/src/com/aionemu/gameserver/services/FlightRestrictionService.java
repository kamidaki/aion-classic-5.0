package com.aionemu.gameserver.services;

import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.configs.main.FlightRestrictionsConfig;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.world.MapRegion;
import com.aionemu.gameserver.world.zone.ZoneInstance;
import com.aionemu.gameserver.world.zone.ZoneName;

/**
 * Evaluates and enforces configurable server-side flight and gliding restrictions configured via
 * {@code config/main/flight_restrictions.properties} ({@link FlightRestrictionsConfig}).
 * <p>
 * Supports:
 * <ul>
 *   <li>Full map restrictions ({@code MAP_ID})</li>
 *   <li>Specific region/zone restrictions ({@code MAP_ID:REGION_ID} where {@code REGION_ID} is a {@link ZoneName}
 *       or numeric {@link MapRegion#getRegionId()})</li>
 *   <li>Independent global, category, and per-entry enable/disable controls</li>
 *   <li>Blocking activation and cancelling active flight/gliding upon entering a restricted area</li>
 * </ul>
 *
 * @author Lost Academy Group
 */
public final class FlightRestrictionService {

	private static final Logger log = LoggerFactory.getLogger(FlightRestrictionService.class);

	private static volatile ParsedRules cachedRules;
	private static volatile String cachedSignature = "";

	private record ParsedRules(Set<Integer> maps, Map<Integer, Set<String>> regions, Set<String> disabled) {
	}

	private FlightRestrictionService() {
	}

	private static ParsedRules getRules() {
		String sig = safe(FlightRestrictionsConfig.RESTRICTED_MAPS) + "|"
			+ safe(FlightRestrictionsConfig.RESTRICTED_REGIONS) + "|"
			+ safe(FlightRestrictionsConfig.DISABLED_RULES);
		ParsedRules rules = cachedRules;
		if (rules == null || !sig.equals(cachedSignature)) {
			rules = parseRules(FlightRestrictionsConfig.RESTRICTED_MAPS, FlightRestrictionsConfig.RESTRICTED_REGIONS,
				FlightRestrictionsConfig.DISABLED_RULES);
			cachedRules = rules;
			cachedSignature = sig;
		}
		return rules;
	}

	private static String safe(String s) {
		return s == null ? "" : s;
	}

	static ParsedRules parseRules(String mapsCfg, String regionsCfg, String disabledCfg) {
		Set<String> disabled = new HashSet<>();
		if (disabledCfg != null && !disabledCfg.isBlank()) {
			for (String raw : disabledCfg.split("[,;]")) {
				String token = raw.trim().toUpperCase(Locale.ROOT);
				if (!token.isEmpty()) {
					disabled.add(token);
				}
			}
		}

		Set<Integer> maps = new HashSet<>();
		if (mapsCfg != null && !mapsCfg.isBlank()) {
			for (String raw : mapsCfg.split("[,;]")) {
				String token = raw.trim();
				if (token.isEmpty()) {
					continue;
				}
				try {
					int mapId = Integer.parseInt(token);
					if (!disabled.contains(Integer.toString(mapId))) {
						maps.add(mapId);
					}
				} catch (NumberFormatException e) {
					log.warn("Invalid map ID '{}' in gameserver.flight.restrictions.maps", token);
				}
			}
		}

		Map<Integer, Set<String>> regions = new HashMap<>();
		if (regionsCfg != null && !regionsCfg.isBlank()) {
			for (String raw : regionsCfg.split("[,;]")) {
				String token = raw.trim();
				if (token.isEmpty()) {
					continue;
				}
				int sep = token.indexOf(':');
				if (sep <= 0 || sep >= token.length() - 1) {
					log.warn("Invalid region rule '{}' in gameserver.flight.restrictions.regions (expected MAP_ID:REGION_ID)", token);
					continue;
				}
				String mapPart = token.substring(0, sep).trim();
				String regionPart = token.substring(sep + 1).trim().toUpperCase(Locale.ROOT);
				try {
					int mapId = Integer.parseInt(mapPart);
					String normalizedKey = mapId + ":" + regionPart;
					if (!disabled.contains(normalizedKey)) {
						regions.computeIfAbsent(mapId, _ -> new HashSet<>()).add(regionPart);
					}
				} catch (NumberFormatException e) {
					log.warn("Invalid map ID in region rule '{}' in gameserver.flight.restrictions.regions", token);
				}
			}
		}

		return new ParsedRules(Collections.unmodifiableSet(maps), Collections.unmodifiableMap(regions), Collections.unmodifiableSet(disabled));
	}

	/**
	 * Clears cached parsed rules (useful after runtime config reload or tests).
	 */
	public static void invalidateCache() {
		cachedRules = null;
		cachedSignature = "";
	}

	/**
	 * Checks whether flight is restricted for the given map ID and optional region/zone identifiers.
	 */
	public static boolean isRestrictedLocation(int mapId, String regionOrZoneId) {
		if (!FlightRestrictionsConfig.ENABLED) {
			return false;
		}
		ParsedRules rules = getRules();
		if (FlightRestrictionsConfig.MAPS_ENABLED && rules.maps().contains(mapId)) {
			return true;
		}
		if (FlightRestrictionsConfig.REGIONS_ENABLED && regionOrZoneId != null && !regionOrZoneId.isBlank()) {
			Set<String> restrictedRegions = rules.regions().get(mapId);
			if (restrictedRegions != null && restrictedRegions.contains(regionOrZoneId.trim().toUpperCase(Locale.ROOT))) {
				return true;
			}
		}
		return false;
	}

	/**
	 * Checks whether the player is currently inside any restricted map or restricted region/zone.
	 */
	public static boolean isFlightRestricted(Player player) {
		if (player == null || !FlightRestrictionsConfig.ENABLED) {
			return false;
		}
		int mapId = player.getWorldId();
		ParsedRules rules = getRules();
		if (FlightRestrictionsConfig.MAPS_ENABLED && rules.maps().contains(mapId)) {
			return true;
		}
		if (FlightRestrictionsConfig.REGIONS_ENABLED) {
			Set<String> restrictedRegions = rules.regions().get(mapId);
			if (restrictedRegions != null && !restrictedRegions.isEmpty()) {
				MapRegion mapRegion = player.getPosition() != null ? player.getPosition().getMapRegion() : null;
				if (mapRegion != null && restrictedRegions.contains(Integer.toString(mapRegion.getRegionId()))) {
					return true;
				}
				List<ZoneInstance> zones = player.findZones();
				if (zones != null) {
					for (ZoneInstance zone : zones) {
						if (zone != null && matchesZone(zone, restrictedRegions)) {
							return true;
						}
					}
				}
			}
		}
		return false;
	}

	private static boolean matchesZone(ZoneInstance zone, Set<String> restrictedRegions) {
		ZoneName zn = zone.getAreaTemplate() != null ? zone.getAreaTemplate().getZoneName() : null;
		if (zn != null && restrictedRegions.contains(zn.name().toUpperCase(Locale.ROOT))) {
			return true;
		}
		String xmlName = zone.getZoneTemplate() != null ? zone.getZoneTemplate().getXmlName() : null;
		return xmlName != null && restrictedRegions.contains(xmlName.trim().toUpperCase(Locale.ROOT));
	}

	/**
	 * Checks whether full-map flight activation is restricted for {@code mapId}.
	 */
	public static boolean isMapRestricted(int mapId) {
		return FlightRestrictionsConfig.ENABLED && FlightRestrictionsConfig.MAPS_ENABLED
			&& FlightRestrictionsConfig.BLOCK_ACTIVATION && getRules().maps().contains(mapId);
	}

	/**
	 * Checks whether full-map gliding is restricted for {@code mapId}.
	 */
	public static boolean isMapGlidingRestricted(int mapId) {
		return FlightRestrictionsConfig.ENABLED && FlightRestrictionsConfig.MAPS_ENABLED
			&& FlightRestrictionsConfig.BLOCK_GLIDING && getRules().maps().contains(mapId);
	}

	/**
	 * Server-side gate for flight activation (called from {@code FlyController.canFly}).
	 */
	public static boolean isFlightActivationBlocked(Player player) {
		return FlightRestrictionsConfig.ENABLED && FlightRestrictionsConfig.BLOCK_ACTIVATION && isFlightRestricted(player);
	}

	/**
	 * Server-side gate for gliding activation (called from {@code FlyController.canGlide}).
	 */
	public static boolean isGlidingBlocked(Player player) {
		return FlightRestrictionsConfig.ENABLED && FlightRestrictionsConfig.BLOCK_GLIDING && isFlightRestricted(player);
	}

	/**
	 * Cancels active flight or gliding if the player is inside a restricted map/region and cancellation is enabled.
	 *
	 * @return true if active flight/gliding was cancelled
	 */
	public static boolean enforceOnPlayer(Player player) {
		if (player == null || !FlightRestrictionsConfig.ENABLED || !FlightRestrictionsConfig.CANCEL_ACTIVE_FLIGHT) {
			return false;
		}
		boolean flying = player.isInFlyingState();
		boolean gliding = player.isInGlidingState();
		if (!flying && !gliding) {
			return false;
		}
		boolean shouldCancel = (flying && FlightRestrictionsConfig.BLOCK_ACTIVATION)
			|| (gliding && FlightRestrictionsConfig.BLOCK_GLIDING);
		if (!shouldCancel || !isFlightRestricted(player)) {
			return false;
		}
		if (player.getFlyController() != null) {
			player.getFlyController().endFly(true);
		}
		PacketSendUtility.sendPacket(player,
			flying ? SM_SYSTEM_MESSAGE.STR_FLYING_FORBIDDEN_HERE() : SM_SYSTEM_MESSAGE.STR_MSG_NOGLIDE_AREA_STOP());
		return true;
	}

	/**
	 * Checks and cancels active flight/gliding when entering a specific zone.
	 */
	public static boolean enforceOnEnterZone(Player player, ZoneInstance zone) {
		if (player == null || zone == null || !FlightRestrictionsConfig.ENABLED || !FlightRestrictionsConfig.CANCEL_ACTIVE_FLIGHT) {
			return false;
		}
		boolean flying = player.isInFlyingState();
		boolean gliding = player.isInGlidingState();
		if (!flying && !gliding) {
			return false;
		}
		boolean shouldCancel = (flying && FlightRestrictionsConfig.BLOCK_ACTIVATION)
			|| (gliding && FlightRestrictionsConfig.BLOCK_GLIDING);
		if (!shouldCancel) {
			return false;
		}
		int mapId = player.getWorldId();
		ParsedRules rules = getRules();
		boolean restricted = FlightRestrictionsConfig.MAPS_ENABLED && rules.maps().contains(mapId);
		if (!restricted && FlightRestrictionsConfig.REGIONS_ENABLED) {
			Set<String> restrictedRegions = rules.regions().get(mapId);
			if (restrictedRegions != null && matchesZone(zone, restrictedRegions)) {
				restricted = true;
			}
		}
		if (!restricted) {
			return false;
		}
		if (player.getFlyController() != null) {
			player.getFlyController().endFly(true);
		}
		PacketSendUtility.sendPacket(player,
			flying ? SM_SYSTEM_MESSAGE.STR_FLYING_FORBIDDEN_HERE() : SM_SYSTEM_MESSAGE.STR_MSG_NOGLIDE_AREA_STOP());
		return true;
	}
}
