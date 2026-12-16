package admincommands;

import com.aionemu.gameserver.geoEngine.navigation.NavigationSnapshot;
import com.aionemu.gameserver.geoEngine.navigation.debug.NavigationDebug;
import com.aionemu.gameserver.geoEngine.navigation.search.SearchResult;
import com.aionemu.gameserver.model.gameobjects.VisibleObject;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.utils.chathandlers.AdminCommand;
import com.aionemu.gameserver.world.WorldMapInstance;
import com.aionemu.gameserver.world.geo.GeoService;

/**
 * Inspects BANV v2 navigation searches and route diagnostics.
 *
 * @author Lost Academy Group
 */
public class NavDebug extends AdminCommand {

	public NavDebug() {
		super("navdebug", "Inspects BANV v2 navigation routes.");
		setSyntaxInfo(
			"path - Searches from your position to the selected target.",
			"path <destination> - Searches from your position to the destination.",
			"path <start> <destination> - Searches between two endpoints (me, target, or x y z).",
			"path clear - Clears the path preview state."
		);
	}

	@Override
	public void execute(Player admin, String... params) {
		if (params.length == 0) {
			sendInfo(admin);
			return;
		}
		if ("path".equalsIgnoreCase(params[0])) {
			renderPath(admin, params);
			return;
		}
		sendInfo(admin);
	}

	private void renderPath(Player admin, String[] params) {
		if (params.length == 2 && "clear".equalsIgnoreCase(params[1])) {
			NavigationDebug.clear(admin);
			return;
		}

		WorldMapInstance instance = admin.getWorldMapInstance();
		int worldId = instance.getMapId();
		NavigationSnapshot navigation = GeoService.getInstance().getNavigation(worldId);
		if (navigation == null) {
			if (GeoService.getInstance().hasNavigationForWorld(worldId)) {
				GeoService.getInstance().onRealPlayerEnterWorld(worldId);
				sendInfo(admin, "Navigation for this map is loading asynchronously. Retry in a moment.");
			} else {
				sendInfo(admin, "This map has no loaded navigation graph.");
			}
			return;
		}

		float[] start = positionOf(admin);
		float[] goal;
		if (params.length == 1) {
			goal = targetPosition(admin, instance);
		} else {
			Endpoint first = parseEndpoint(admin, instance, params, 1);
			if (first.next() == params.length) {
				goal = first.point();
			} else {
				int next = first.next();
				if ("->".equals(params[next])) {
					next++;
				}
				Endpoint second = parseEndpoint(admin, instance, params, next);
				if (second.next() != params.length) {
					throw new IllegalArgumentException("Expected two endpoints. Use me, target, or x y z.");
				}
				start = first.point();
				goal = second.point();
			}
		}

		SearchResult route = NavigationDebug.findRoute(navigation, worldId, instance.getInstanceId(), start, goal);
		if (!admin.isSpawned() || admin.getWorldMapInstance() != instance) {
			return;
		}
		int shown = NavigationDebug.render(admin, route.points());
		if (shown == 0) {
			sendInfo(admin, "No route found (" + route.status() + ").");
		} else {
			sendInfo(admin, "Route " + route.status() + " with " + shown + " points.");
		}
	}

	private static Endpoint parseEndpoint(Player admin, WorldMapInstance instance, String[] params, int index) {
		if (index < params.length) {
			if ("me".equalsIgnoreCase(params[index])) {
				return new Endpoint(positionOf(admin), index + 1);
			}
			if ("target".equalsIgnoreCase(params[index])) {
				return new Endpoint(targetPosition(admin, instance), index + 1);
			}
			if (index + 2 < params.length) {
				return new Endpoint(new float[] { coordinate(params[index]), coordinate(params[index + 1]), coordinate(params[index + 2]) }, index + 3);
			}
		}
		throw new IllegalArgumentException("Expected an endpoint. Use me, target, or x y z.");
	}

	private static float coordinate(String value) {
		float coordinate;
		try {
			coordinate = Float.parseFloat(value);
		} catch (NumberFormatException e) {
			throw new IllegalArgumentException("Invalid coordinate: " + value);
		}
		if (!Float.isFinite(coordinate)) {
			throw new IllegalArgumentException("Invalid coordinate: " + value);
		}
		return coordinate;
	}

	private static float[] targetPosition(Player admin, WorldMapInstance instance) {
		VisibleObject target = admin.getTarget();
		if (target == null || !target.isSpawned() || target.getWorldMapInstance() != instance) {
			throw new IllegalArgumentException("Select a target in your current instance.");
		}
		return positionOf(target);
	}

	private static float[] positionOf(VisibleObject object) {
		return new float[] { object.getX(), object.getY(), object.getZ() };
	}

	private record Endpoint(float[] point, int next) {
	}
}
