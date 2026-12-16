package com.aionemu.gameserver.world.geo;

import java.nio.file.Path;
import java.util.Collection;
import java.util.HashMap;
import java.util.Map;

import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.ai.poll.AIQuestion;
import com.aionemu.gameserver.configs.main.GeoDataConfig;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.geoEngine.GeoWorldLoader;
import com.aionemu.gameserver.geoEngine.collision.CollisionIntention;
import com.aionemu.gameserver.geoEngine.collision.CollisionResults;
import com.aionemu.gameserver.geoEngine.collision.IgnoreProperties;
import com.aionemu.gameserver.geoEngine.math.Vector3f;
import com.aionemu.gameserver.geoEngine.models.GeoMap;
import com.aionemu.gameserver.geoEngine.navigation.BlockedNodes;
import com.aionemu.gameserver.geoEngine.navigation.BlockedSnapshot;
import com.aionemu.gameserver.geoEngine.navigation.NavigationCache;
import com.aionemu.gameserver.geoEngine.navigation.NavigationSnapshot;
import com.aionemu.gameserver.geoEngine.navigation.model.Graph;
import com.aionemu.gameserver.geoEngine.navigation.movement.FlightRoute;
import com.aionemu.gameserver.geoEngine.navigation.movement.GeoGroundProbe;
import com.aionemu.gameserver.geoEngine.navigation.movement.MovementCheck;
import com.aionemu.gameserver.geoEngine.navigation.search.EdgeObstacles;
import com.aionemu.gameserver.geoEngine.navigation.search.LinkWalk;
import com.aionemu.gameserver.geoEngine.navigation.search.PathSearch;
import com.aionemu.gameserver.geoEngine.navigation.search.SearchResult;
import com.aionemu.gameserver.model.GameEngine;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.VisibleObject;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.templates.npc.NpcTemplate;
import com.aionemu.gameserver.utils.PositionUtil;
import com.aionemu.gameserver.world.World;
import com.aionemu.gameserver.world.WorldMap;
import com.aionemu.gameserver.world.WorldPosition;

/**
 * @author Lost Academy Team & Durak
 */
public class GeoService implements GameEngine {

	private static final float[] SURFACE_Z_OFFSETS = { 0f, -1.2f, 1.2f, -2.4f, 2.4f };

	private final Map<Integer, GeoMap> geoMaps = new HashMap<>();
	private volatile NavigationCache navigationCache;

	@Override
	public void init() {
		DataManager.WORLD_MAPS_DATA.forEach(map -> geoMaps.put(map.getMapId(), new GeoMap(map.getMapId())));
		if (GeoDataConfig.GEO_ENABLE) {
			GeoWorldLoader.load(geoMaps.values());
			if (GeoDataConfig.NAVIGATION_ENABLE) {
				NavigationCache cache = new NavigationCache(
					Path.of(GeoDataConfig.NAVIGATION_DIRECTORY),
					GeoDataConfig.NAVIGATION_LAZY_ENABLE,
					() -> GeoDataConfig.NAVIGATION_CACHE_MAX_MAPS,
					() -> Math.max(60, GeoDataConfig.NAVIGATION_CACHE_IDLE_UNLOAD_SECONDS) * 1000L,
					(worldId, masks) -> new BlockedNodes(
						masks,
						(type, id, instanceId) -> isDespawnableActive(worldId, type, id, instanceId),
						instanceId -> {
							WorldMap map = World.getInstance().getWorldMap(worldId);
							return map != null && map.getWorldMapInstance(instanceId) != null;
						}),
					worldId -> {
						WorldMap map = World.getInstance().getWorldMap(worldId);
						return map != null && map.hasRealPlayers();
					});
				cache.init(geoMaps.values());
				navigationCache = cache;
			}
		} else {
			LoggerFactory.getLogger(GeoService.class).warn("Geo data is disabled");
		}
	}

	/**
	 * @return The atomically paired navigation graph and blocked-node cache of the world, or null if unavailable or not loaded yet.
	 */
	public NavigationSnapshot getNavigation(int worldId) {
		NavigationCache cache = navigationCache;
		return cache != null ? cache.getNavigation(worldId) : null;
	}

	/**
	 * @return The navigation graph of the world, or null if it has none (navigation disabled, not loaded yet, or its file is missing or broken).
	 */
	public Graph getNavigationGraph(int worldId) {
		NavigationSnapshot snapshot = getNavigation(worldId);
		return snapshot != null ? snapshot.graph() : null;
	}

	/**
	 * @return The blocked nodes of the world's navigation graph, or null if it has none.
	 */
	public BlockedNodes getBlockedNodes(int worldId) {
		NavigationSnapshot snapshot = getNavigation(worldId);
		return snapshot != null ? snapshot.blockedNodes() : null;
	}

	/**
	 * @return True if the world has a usable navigation file indexed (lazy mode) or loaded (eager mode).
	 */
	public boolean hasNavigationForWorld(int worldId) {
		NavigationCache cache = navigationCache;
		return cache != null && cache.hasNavigationForWorld(worldId);
	}

	/**
	 * Signals that a real player is entering {@code worldId}, triggering non-blocking lazy navigation preload when enabled.
	 */
	public void onRealPlayerEnterWorld(int worldId) {
		NavigationCache cache = navigationCache;
		if (cache != null) {
			cache.onRealPlayerEnter(worldId);
		}
	}

	/**
	 * Signals that a real player left {@code worldId}, allowing idle eviction once the map stays empty.
	 */
	public void onRealPlayerLeaveWorld(int worldId) {
		NavigationCache cache = navigationCache;
		if (cache != null) {
			cache.onRealPlayerLeave(worldId);
		}
	}

	/**
	 * Cancels periodic navigation cache cleanup and releases cached navigation graphs on server shutdown.
	 */
	public void shutdown() {
		NavigationCache cache = navigationCache;
		if (cache != null) {
			cache.shutdown();
		}
	}

	/**
	 * @return True if the despawnable with the baked type and id is active in the instance, see {@link GeoMap#isDespawnableActive}.
	 */
	public boolean isDespawnableActive(int worldId, int type, int id, int instanceId) {
		GeoMap map = geoMaps.get(worldId);
		return map != null && map.isDespawnableActive(type, id, instanceId);
	}

	/**
	 * Resolves the walkable navigation graph surface height at (x, y) nearest to referenceZ, or {@link Float#NaN} if the map
	 * graph is not loaded or no walkable node exists near that elevation.
	 */
	public float getNavigationSurfaceZ(int worldId, float x, float y, float referenceZ) {
		if (!GeoDataConfig.NAVIGATION_ENABLE || !Float.isFinite(x) || !Float.isFinite(y) || !Float.isFinite(referenceZ)) {
			return Float.NaN;
		}
		Graph graph = getNavigationGraph(worldId);
		if (graph == null) {
			return Float.NaN;
		}
		float[] probe = new float[3];
		float[] out = new float[3];
		float bestZ = Float.NaN;
		float bestDiff = Float.MAX_VALUE;
		for (float dz : SURFACE_Z_OFFSETS) {
			probe[0] = x;
			probe[1] = y;
			probe[2] = referenceZ + dz;
			int node = graph.nodeAt(probe);
			if (node >= 0) {
				graph.writePosition(node, out);
				float diff = Math.abs(out[2] - referenceZ);
				if (diff < bestDiff) {
					bestDiff = diff;
					bestZ = out[2];
					if (dz == 0f) {
						return bestZ;
					}
				}
			}
		}
		return bestZ;
	}

	/**
	 * @return True if (x, y, z) resolves to a walkable, unblocked node in the loaded BANV v2 graph for this world/instance.
	 */
	public boolean isNavigationWalkable(int worldId, int instanceId, float x, float y, float z) {
		NavigationSnapshot snapshot = getNavigation(worldId);
		if (snapshot == null) {
			return true;
		}
		Graph graph = snapshot.graph();
		float[] point = { x, y, z };
		int node = graph.nodeAt(point);
		if (node < 0) {
			float surfaceZ = getNavigationSurfaceZ(worldId, x, y, z);
			if (Float.isNaN(surfaceZ)) {
				return false;
			}
			point[2] = surfaceZ;
			node = graph.nodeAt(point);
			if (node < 0) {
				return false;
			}
		}
		BlockedNodes blockedNodes = snapshot.blockedNodes();
		BlockedSnapshot blocked = blockedNodes == null ? null : blockedNodes.forInstance(instanceId);
		return blocked == null || !blocked.isBlocked(node);
	}

	/**
	 * @return True if the straight half-metre Bresenham line between the two points is walkable on the loaded BANV v2 graph.
	 */
	public boolean isStraightNavigationWalkable(int worldId, int instanceId, float x1, float y1, float z1, float x2, float y2, float z2) {
		NavigationSnapshot snapshot = getNavigation(worldId);
		if (snapshot == null) {
			return true;
		}
		BlockedNodes blockedNodes = snapshot.blockedNodes();
		BlockedSnapshot blocked = blockedNodes == null ? null : blockedNodes.forInstance(instanceId);
		EdgeObstacles obstacles = new EdgeObstacles() {
			@Override
			public boolean blocked(int node) {
				return blocked != null && blocked.isBlocked(node);
			}

			@Override
			public boolean creatureAt(float[] point) {
				return false;
			}
		};
		return LinkWalk.isWalkable(snapshot.graph(), obstacles, new float[] { x1, y1, z1 }, new float[] { x2, y2, z2 });
	}

	/**
	 * Computes a BANV v2 navigation path (or 3D flight route for flying NPCs) from {@code creature} to the requested target point.
	 *
	 * @return Array of {@code [x, y, z]} waypoints, or null if no route could be computed.
	 */
	public float[][] findNavigationRoute(Creature creature, float targetX, float targetY, float targetZ) {
		if (creature == null || !GeoDataConfig.NAVIGATION_ENABLE) {
			return null;
		}
		int worldId = creature.getWorldId();
		int instanceId = creature.getInstanceId();
		float[] start = { creature.getX(), creature.getY(), creature.getZ() };
		float[] goal = { targetX, targetY, targetZ };

		NavigationSnapshot snapshot = getNavigation(worldId);
		BlockedSnapshot blocked = (snapshot != null && snapshot.blockedNodes() != null)
			? snapshot.blockedNodes().forInstance(instanceId)
			: null;
		GeoGroundProbe probe = new GeoGroundProbe(this, worldId, instanceId, blocked);

		if (creature.isFlying()) {
			float npcHeight = creature.getObjectTemplate() != null ? creature.getObjectTemplate().getBoundRadius().getUpper() : 2.0f;
			float targetHeight = FlightRoute.DEFAULT_TARGET_HEIGHT;
			float range2 = (float) PositionUtil.getDistance(start[0], start[1], goal[0], goal[1]);
			FlightRoute route = FlightRoute.decide(probe, start, goal, range2 * range2, npcHeight, targetHeight, targetHeight, false);
			if (route.path() != null && route.path().length >= 2) {
				return route.path();
			}
			float[] adjustedGoal = route.goal();
			if (adjustedGoal != null && probe.nearestHit(start, adjustedGoal, 0, 0.05f) == null) {
				return new float[][] { start, adjustedGoal };
			}
			return null;
		}

		if (snapshot == null) {
			return null;
		}
		SearchResult result = PathSearch.findRoute(snapshot.graph(), worldId, start, goal, 0, probe, new MovementCheck(probe, worldId));
		float[][] points = result.points();
		return (points != null && points.length > 0) ? points : null;
	}

	/**
	 * Validates whether {@code effector} can safely pull {@code effected} using line-of-sight and BANV v2 navigation reachability.
	 */
	public boolean canPullTarget(Creature effected, Creature effector) {
		if (effected == null || effector == null) {
			return false;
		}
		if (!canSee(effected, effector)) {
			return false;
		}
		if (!GeoDataConfig.NAVIGATION_ENABLE || effected.isFlying() || effector.isFlying()) {
			return true;
		}
		int worldId = effector.getWorldId();
		int instanceId = effector.getInstanceId();
		NavigationSnapshot snapshot = getNavigation(worldId);
		if (snapshot == null) {
			return true;
		}
		if (isStraightNavigationWalkable(worldId, instanceId, effected.getX(), effected.getY(), effected.getZ(),
			effector.getX(), effector.getY(), effector.getZ())) {
			return true;
		}
		float[][] route = findNavigationRoute(effected, effector.getX(), effector.getY(), effector.getZ());
		return route != null && route.length > 0;
	}

	/**
	 * @return The surface Z coordinate at the objects position, nearest to the given zMax value at the given position or {@link Float#NaN} if not found
	 *         / less than zMin.
	 */
	public float getZ(VisibleObject object, float zMax, float zMin) {
		return getZ(object.getWorldId(), object.getX(), object.getY(), zMax, zMin, object.getInstanceId());
	}

	/**
	 * @return The surface Z coordinate nearest to the given Z value at the given position or {@link Float#NaN} if not found.
	 */
	public float getZ(int worldId, float x, float y, float z, int instanceId) {
		return getZ(worldId, x, y, z + 2, z - 2, instanceId);
	}

	/**
	 * @return The surface Z coordinate nearest to the given zMax value at the given position or {@link Float#NaN} if not found / less than zMin.
	 */
	public float getZ(int worldId, float x, float y, float zMax, float zMin, int instanceId) {
		GeoMap map = geoMaps.get(worldId);
		return map == null ? Float.NaN : map.getZ(x, y, zMax, zMin, instanceId);
	}

	/**
	 * @return The upward unit normal of the surface {@link #getZ(int, float, float, float, float, int)} finds, or null if there is none.
	 */
	public Vector3f getSurfaceNormal(int worldId, float x, float y, float zMax, float zMin, int instanceId) {
		GeoMap map = geoMaps.get(worldId);
		return map == null ? null : map.getSurfaceNormal(x, y, zMax, zMin, instanceId);
	}

	/**
	 * @return The ground height at the position that is closest to checkZ, see {@link GeoMap#getBestGroundZ}, or {@link Float#NaN} if none.
	 */
	public float getBestGroundZ(int worldId, float x, float y, float checkZ, float maxDistance, int instanceId) {
		GeoMap map = geoMaps.get(worldId);
		return map == null ? Float.NaN : map.getBestGroundZ(x, y, checkZ, maxDistance, instanceId);
	}

	/**
	 * @return The contact point of the nearest hit on the segment, see {@link GeoMap#getNearestCollisionPoint}, or null if the segment is free.
	 */
	public Vector3f getNearestCollisionPoint(int worldId, float x, float y, float z, float targetX, float targetY, float targetZ, int instanceId,
		byte intentions, IgnoreProperties ignoreProperties) {
		GeoMap map = geoMaps.get(worldId);
		return map == null ? null : map.getNearestCollisionPoint(x, y, z, targetX, targetY, targetZ, instanceId, intentions, ignoreProperties);
	}

	public float getZ(int worldId, float x, float y) {
		GeoMap map = geoMaps.get(worldId);
		if (map == null)
			return 0;
		return map.getZ(x, y);
	}

	/**
	 * @return z of the terrain heightmap only (no meshes) at x/y, NaN without terrain.
	 */
	public float getTerrainHeight(int worldId, float x, float y) {
		GeoMap map = geoMaps.get(worldId);
		return map == null ? Float.NaN : map.getTerrainHeight(x, y);
	}

	/**
	 * Resolves valid ground height near currentZ using expanding vertical search windows.
	 */
	public float getValidGroundZ(int worldId, float x, float y, float currentZ, int instanceId) {
		GeoMap map = geoMaps.get(worldId);
		if (map == null)
			return Float.NaN;

		float z = map.getZ(x, y, currentZ + 2.0f, currentZ - 3.0f, instanceId);
		if (!Float.isNaN(z))
			return z;

		z = map.getZ(x, y, currentZ + 6.0f, currentZ - 10.0f, instanceId);
		if (!Float.isNaN(z))
			return z;

		z = map.getZ(x, y, currentZ + 15.0f, currentZ - 25.0f, instanceId);
		if (!Float.isNaN(z))
			return z;

		if (currentZ <= 0.1f) {
			return map.getZ(x, y, 4000, 0, instanceId);
		}
		return Float.NaN;
	}

	public CollisionResults getCollisions(VisibleObject object, float x, float y, float z, byte intentions, IgnoreProperties ignoreProperties) {
		GeoMap map = geoMaps.get(object.getWorldId());
		return map == null ? null : map.getCollisions(object.getX(), object.getY(), object.getZ() + getSeeCheckOffset(object), x, y, z,
			object.getInstanceId(), intentions, ignoreProperties);
	}

	/**
	 * @return True if object has unobstructed view on its target.
	 */
	public boolean canSee(VisibleObject object, VisibleObject target) {
		if (!GeoDataConfig.CANSEE_ENABLE)
			return true;

		GeoMap map = geoMaps.get(object.getWorldId());
		if (map == null)
			return true;

		float objectSeeCheckZ = object.getZ() + getSeeCheckOffset(object);
		float targetSeeCheckZ = target.getZ() + getSeeCheckOffset(target);
		float x = object.getX();
		float y = object.getY();
		float targetX = target.getX();
		float targetY = target.getY();
		if (object instanceof Npc npc && npc.getAi().ask(AIQuestion.CONSIDER_BOUNDS_IN_CAN_SEE_CHECK_WHEN_ATTACKING)) {
			double rad = Math.toRadians(PositionUtil.calculateAngleFrom(object, target));
			x += (float) (Math.cos(rad) * object.getObjectTemplate().getBoundRadius().getMaxOfFrontAndSide());
			y += (float) (Math.sin(rad) * object.getObjectTemplate().getBoundRadius().getMaxOfFrontAndSide());
		}
		if (target instanceof Npc npc && npc.getAi().ask(AIQuestion.CONSIDER_BOUNDS_IN_CAN_SEE_CHECK_WHEN_ATTACKED)) {
			double rad = Math.toRadians(PositionUtil.calculateAngleFrom(target, object));
			targetX += (float) (Math.cos(rad) * target.getObjectTemplate().getBoundRadius().getMaxOfFrontAndSide());
			targetY += (float) (Math.sin(rad) * target.getObjectTemplate().getBoundRadius().getMaxOfFrontAndSide());
		}
		Race race = null;
		int staticId = -1;
		if (target.getSpawn() != null) {
			staticId = target.getSpawn().getStaticId();
		}
		if (object instanceof Creature creature) {
			race = creature.getRace();
		}
		IgnoreProperties ignoreProperties = IgnoreProperties.of(race, staticId);
		return map.canSee(x, y, objectSeeCheckZ, targetX, targetY, targetSeeCheckZ, object.getInstanceId(), ignoreProperties);
	}

	public boolean canSee(VisibleObject object, float targetX, float targetY, float targetZ, IgnoreProperties ignoreProperties) {
		GeoMap map = geoMaps.get(object.getWorldId());
		if (map == null)
			return true;
		float zOffset = getSeeCheckOffset(object);
		return map.canSee(object.getX(), object.getY(), object.getZ() + zOffset, targetX, targetY, targetZ + zOffset,
			object.getInstanceId(), ignoreProperties);
	}

	public boolean canPass(VisibleObject object, VisibleObject target) {
		float limit = (float) (PositionUtil.getDistance(object, target) - target.getObjectTemplate().getBoundRadius().getCollision());
		if (limit <= 0)
			return true;

		float upperTarget = target.getObjectTemplate().getBoundRadius().getUpper() / 2;
		if (upperTarget > 2.2f)
			upperTarget = 2.2f;

		float objectUp = object.getObjectTemplate().getBoundRadius().getUpper() / 2;
		if (object instanceof Player)
			objectUp = 1.5f;
		else if (target instanceof Player)
			upperTarget = 1.5f;

		return canPass(object.getWorldId(), object.getX(), object.getY(),
				object.getZ() + objectUp, target.getX(), target.getY(),
				target.getZ() + upperTarget, limit, object.getInstanceId());
	}

	public boolean canPass(int worldId, float x, float y, float z, float x1, float y1, float z1, float limit, int instanceId) {
		GeoMap map = geoMaps.get(worldId);
		if (map == null)
			return true;
		return map.canPass(x, y, z, x1, y1, z1, limit, instanceId);
	}

	public boolean hasPhysicalGeometries(int worldId, float x, float y) {
		GeoMap map = geoMaps.get(worldId);
		return map != null && map.hasPhysicalGeometries(x, y);
	}

	public boolean canPassPhysical(int worldId, float x, float y, float z, float x1, float y1, float z1, float limit, int instanceId) {
		GeoMap map = geoMaps.get(worldId);
		if (map == null)
			return true;
		return map.canPassPhysical(x, y, z, x1, y1, z1, limit, instanceId);
	}

	private float getSeeCheckOffset(VisibleObject object) {
		float height = object.getObjectTemplate().getBoundRadius().getUpper();
		if (object instanceof Player p && p.isTransformed() && p.getTransformModel().cantMove()) {
			NpcTemplate t = DataManager.NPC_DATA.getNpcTemplate(p.getTransformModel().getModelId());
			if (t != null)
				return t.getBoundRadius().getUpper();
		}
		return height > 2.5f ? height / 2 : 1.25f;
	}

	public Vector3f getClosestCollision(Creature object, float x, float y, float z) {
		return getClosestCollision(object, x, y, z, true, CollisionIntention.DEFAULT_COLLISIONS.getId(), IgnoreProperties.ANY_RACE);
	}

	public Vector3f getClosestCollision(Creature object, float x, float y, float z, boolean atNearGroundZ, byte intentions, IgnoreProperties ignoreProperties) {
		return geoMaps.get(object.getWorldId()).getClosestCollision(object.getX(), object.getY(), object.getZ(), x, y, z, atNearGroundZ,
			object.getInstanceId(), intentions, ignoreProperties);
	}

	/**
	 * Terrain agnostic check. It will move along the terrain and only return collisions which are actual obstacles, like trees, walls or steep hills.
	 */
	public Vector3f findMovementCollision(Creature creature, float directionAngle, float maxDistance) {
		double rad = Math.toRadians(directionAngle);
		float x1 = (float) (Math.cos(rad) * maxDistance);
		float y1 = (float) (Math.sin(rad) * maxDistance);
		Vector3f startPos;
		GeoMap map = geoMaps.get(creature.getWorldId());
		if (creature instanceof Player player) {
			startPos = calculateCurrentGeoPosition(player);
			if (creature.isFlying())
				return map.getClosestCollision(startPos.getX(), startPos.getY(), startPos.getZ(), startPos.getX() + x1, startPos.getY() + y1,
					startPos.getZ(), false, creature.getInstanceId(), CollisionIntention.DEFAULT_COLLISIONS.getId(), IgnoreProperties.ANY_RACE);
		} else
			startPos = new Vector3f(creature.getX(), creature.getY(), creature.getZ());
		return map.findMovementCollision(startPos, startPos.getX() + x1, startPos.getY() + y1, creature.getInstanceId());
	}

	private Vector3f calculateCurrentGeoPosition(Player player) {
		WorldPosition approximatePos = player.getPosition();
		WorldPosition lastPos = player.getMoveController().getLastPositionFromClient();
		if (lastPos == null)
			return new Vector3f(approximatePos.getX(), approximatePos.getY(), approximatePos.getZ());
		GeoMap geoMap = geoMaps.get(approximatePos.getMapId());
		if (geoMap == null)
			return new Vector3f(approximatePos.getX(), approximatePos.getY(), approximatePos.getZ());
		return geoMap.getClosestCollision(lastPos.getX(), lastPos.getY(), lastPos.getZ(), approximatePos.getX(),
			approximatePos.getY(), approximatePos.getZ(), true, approximatePos.getInstanceId(), CollisionIntention.DEFAULT_COLLISIONS.getId(),
			IgnoreProperties.ANY_RACE);
	}

	public void spawnPlaceableObject(int worldId, int instanceId, int staticId) {
		GeoMap geoMap = geoMaps.get(worldId);
		if (geoMap != null)
			geoMap.spawnPlaceableObject(instanceId, staticId);
		invalidateBlockedNodes(worldId, instanceId);
	}

	public void despawnPlaceableObject(int worldId, int instanceId, int staticId) {
		GeoMap geoMap = geoMaps.get(worldId);
		if (geoMap != null)
			geoMap.despawnPlaceableObject(instanceId, staticId);
		invalidateBlockedNodes(worldId, instanceId);
	}

	public void setDoorState(int worldId, int instanceId, int doorId, boolean open) {
		GeoMap geoMap = geoMaps.get(worldId);
		if (geoMap != null)
			geoMap.setDoorState(instanceId, doorId, open);
		invalidateBlockedNodes(worldId, instanceId);
	}

	private void invalidateBlockedNodes(int worldId, int instanceId) {
		NavigationCache cache = navigationCache;
		if (cache != null)
			cache.invalidateInstance(worldId, instanceId);
	}

	/**
	 * Releases the cached state of an instance that was destroyed.
	 */
	public void removeInstance(int worldId, int instanceId) {
		NavigationCache cache = navigationCache;
		if (cache != null)
			cache.removeInstance(worldId, instanceId);
		GeoMap map = geoMaps.get(worldId);
		if (map != null)
			map.removeInstance(instanceId);
	}

	/**
	 * Invalidates the blocked-node cache of every instance of every world (e.g. when the active event theme changes).
	 */
	public void invalidateBlockedNodes() {
		NavigationCache cache = navigationCache;
		if (cache != null)
			cache.invalidateAll();
	}

	public GeoMap getMap(int worldId) {
		return geoMaps.get(worldId);
	}

	public Collection<GeoMap> getAllMaps() {
		return geoMaps.values();
	}

	public boolean worldHasTerrainMaterials(int worldId) {
		GeoMap geoMap = geoMaps.get(worldId);
		return GeoDataConfig.GEO_MATERIALS_ENABLE && geoMap != null && geoMap.hasTerrainMaterials();
	}

	public int getTerrainMaterialAt(int worldId, float x, float y, float z, int instanceId) {
		GeoMap geoMap = geoMaps.get(worldId);
		return (GeoDataConfig.GEO_MATERIALS_ENABLE && geoMap != null) ? geoMap.getTerrainMaterialAt(x, y, z, instanceId) : 0;
	}

	public static GeoService getInstance() {
		return SingletonHolder.instance;
	}

	private static final class SingletonHolder {

		protected static final GeoService instance = new GeoService();
	}
}
