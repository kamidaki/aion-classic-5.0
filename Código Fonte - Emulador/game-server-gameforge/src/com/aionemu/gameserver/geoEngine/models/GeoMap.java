package com.aionemu.gameserver.geoEngine.models;

import java.util.*;
import java.util.stream.Stream;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.configs.main.GeoDataConfig;
import com.aionemu.gameserver.geoEngine.collision.CollisionIntention;
import com.aionemu.gameserver.geoEngine.collision.CollisionResult;
import com.aionemu.gameserver.geoEngine.collision.CollisionResults;
import com.aionemu.gameserver.geoEngine.collision.IgnoreProperties;
import com.aionemu.gameserver.geoEngine.math.Ray;
import com.aionemu.gameserver.geoEngine.math.Vector2f;
import com.aionemu.gameserver.geoEngine.math.Vector3f;
import com.aionemu.gameserver.geoEngine.scene.DespawnableNode;
import com.aionemu.gameserver.geoEngine.scene.DespawnableNode.DespawnableType;
import com.aionemu.gameserver.geoEngine.scene.Geometry;
import com.aionemu.gameserver.geoEngine.scene.Node;
import com.aionemu.gameserver.geoEngine.scene.Spatial;
import com.aionemu.gameserver.geoEngine.utils.TempVars;
import com.aionemu.gameserver.world.RegionUtil;
import com.aionemu.gameserver.world.WorldMapType;

/**
 * @author Lost Academy Team & Durak
 */
public class GeoMap extends Node {

	private static final Logger log = LoggerFactory.getLogger(GeoMap.class);
	public static final float COLLISION_CHECK_Z_OFFSET = 1;
	private static final float COLLISION_BOUND_OFFSET = 0.5f;
	private static final float GROUND_ABOVE_TOLERANCE = 0.1f;
	private static final float GROUND_ABOVE_PENALTY = 10000f;
	private static final int NODE_CHUNK_SIZE = 256;
	private static final Vector3f DOWN = new Vector3f(0, 0, -1);

	/**
	 * Pool de CollisionResults por thread para canPassPhysical — elimina alocação de heap em hot path.
	 * Inicializado com intenção PHYSICAL, instanceId=0; reinicializado antes de cada uso via reset().
	 */
	private static final ThreadLocal<CollisionResults> PHYSICAL_RESULTS_POOL =
		ThreadLocal.withInitial(() -> new CollisionResults(CollisionIntention.PHYSICAL.getId(), 0, true, IgnoreProperties.ANY_RACE));


	private Terrain terrain;
	private final Map<Integer, Node> chunkById = new HashMap<>();

	private final Map<Integer, DespawnableNode> despawnables = new HashMap<>();
	private final Map<Integer, List<DespawnableNode>> despawnableTownObjects = new HashMap<>();
	private final Map<Integer, DespawnableNode> despawnableHouseDoors = new HashMap<>();
	private final Map<Integer, DespawnableNode[]> despawnableDoors = new HashMap<>();
	private final int mapId;

	public GeoMap(int mapId) {
		super(null);
		this.mapId = mapId;
	}

	public int getMapId() {
		return mapId;
	}

	@Override
	public int attachChild(Spatial child) {
		if (child instanceof DespawnableNode desp) {
			switch (desp.type) {
				case EVENT: // event object
					break;
				case PLACEABLE: // placeable
					despawnables.put(desp.id, desp);
					break;
				case HOUSE: // house
					break;
				case HOUSE_DOOR: // house door
					despawnableHouseDoors.put(desp.id, desp);
					break;
				case TOWN_OBJECT: // town object
					despawnableTownObjects.computeIfAbsent(desp.id, k -> new ArrayList<>()).add(desp);
					break;
				case DOOR_STATE1: // normal door state 1 (closed)
				case DOOR_STATE2: // normal door state 2 (opened)
					DespawnableNode[] doorStates = despawnableDoors.computeIfAbsent(desp.id, k -> new DespawnableNode[2]);
					doorStates[desp.type == DespawnableType.DOOR_STATE1 ? 0 : 1] = desp;
					break;
				default:
					throw new IllegalArgumentException(desp.type + " is not implemented");
			}
		}
		getOrCreateChunk(child).attachChild(child);
		return 0;
	}

	public boolean hasTerrain() {
		return terrain != null;
	}

	public boolean hasTerrainMaterials() {
		return terrain != null && terrain.hasMaterials();
	}

	/**
	 * @return z of the terrain heightmap at x/y (no meshes), NaN without terrain
	 */
	public float getTerrainHeight(float x, float y) {
		return terrain == null ? Float.NaN : terrain.getHeight(x, y);
	}

	public void setTerrain(Terrain terrain) {
		this.terrain = terrain;
	}

	public Terrain getTerrain() {
		return terrain;
	}

	private Node getOrCreateChunk(Spatial child) {
		// Guard against null worldBound (e.g. Geometry with 0 vertices / empty stub mesh)
		if (child.getWorldBound() == null) {
            return chunkById.computeIfAbsent(-1, k -> {
                Node n = new Node("");
                super.attachChild(n);
                return n;
            });
		}
		int chunkId = RegionUtil.get2DRegionId(NODE_CHUNK_SIZE, child.getWorldBound().getCenter().x, child.getWorldBound().getCenter().y);
		Node node = chunkById.get(chunkId);
		if (node == null) {
			node = new Node("");
			chunkById.put(chunkId, node);
			super.attachChild(node);
		}
		return node;
	}

	public int getEntityCount() {
		return chunkById.values().stream().mapToInt(m->m.getChildren().size()).sum();
	}

	public float getZ(float x, float y) {
		return getZ(x, y, 4000, 0, 0);
	}

	/**
	 * @return The surface Z coordinate nearest to the given zMax value at the given position or {@link Float#NaN} if not found / less than zMin.
	 */
	public float getZ(float x, float y, float zMax, float zMin, int instanceId) {
		return getZ(x, y, zMax, zMin, instanceId, false);
	}

	/**
	 * @return The surface Z coordinate nearest to the given zMax value at the given position or {@link Float#NaN} if not found / less than zMin.
	 * Also returns {@link Float#NaN} if ignoreSlopingSurface is true and the surface angle is >45° (too steep to safely stand on).
	 */
	public float getZ(float x, float y, float zMax, float zMin, int instanceId, boolean ignoreSlopingSurface) {
		if (zMax < zMin)
			return Float.NaN;
		CollisionResults results = new CollisionResults(CollisionIntention.PHYSICAL.getId(), instanceId);
		results.setInvalidateSlopingSurface(ignoreSlopingSurface);
		Ray r = new Ray(new Vector3f(x, y, zMax), DOWN);
		r.setLimit(zMax - zMin);
		collideWith(r, results);
		if (terrain != null)
			terrain.collideAtOrigin(r, results);
		CollisionResult closestCollision = results.getClosestCollision();
		return closestCollision == null ? Float.NaN : closestCollision.getContactPoint().z;
	}

	/**
	 * @return The upward unit normal of the surface whose z {@link #getZ(float, float, float, float, int)} returns, or null if none.
	 */
	public Vector3f getSurfaceNormal(float x, float y, float zMax, float zMin, int instanceId) {
		if (zMax < zMin)
			return null;
		CollisionResults results = new CollisionResults(CollisionIntention.PHYSICAL.getId(), instanceId);
		results.setCollectSurfaceNormals(true);
		Ray r = new Ray(new Vector3f(x, y, zMax), DOWN);
		r.setLimit(zMax - zMin);
		collideWith(r, results);
		if (terrain != null)
			terrain.collideAtOrigin(r, results);
		CollisionResult closestCollision = results.getClosestCollision();
		return closestCollision == null ? null : closestCollision.getSurfaceNormal();
	}

	/**
	 * Ground height at (x, y) that is closest to checkZ (preferring surfaces at or below checkZ).
	 */
	public float getBestGroundZ(float x, float y, float checkZ, float maxDistance, int instanceId) {
		CollisionResults results = new CollisionResults(
			(byte) (CollisionIntention.PHYSICAL.getId() | CollisionIntention.PHYSICAL_SEE_THROUGH.getId()),
			instanceId, IgnoreProperties.ANY_RACE);
		Ray r = new Ray(new Vector3f(x, y, checkZ + maxDistance), DOWN);
		r.setLimit(2 * maxDistance);
		collideWith(r, results);

		float best = Float.NaN;
		float bestScore = 0f;
		float terrainHeight = terrain == null ? Float.NaN : terrain.getBilinearZAt(x, y);
		if (!Float.isNaN(terrainHeight) && Math.abs(checkZ - terrainHeight) <= maxDistance) {
			best = terrainHeight;
			bestScore = groundScore(checkZ, terrainHeight);
		}
		for (CollisionResult result : results) {
			float h = result.getContactPoint().z;
			float score = groundScore(checkZ, h);
			if (Float.isNaN(best) || score < bestScore) {
				best = h;
				bestScore = score;
			}
		}
		return best;
	}

	private static float groundScore(float checkZ, float height) {
		float d = checkZ - height;
		float score = d;
		if (d < 0) {
			score = -d;
			if (score > GROUND_ABOVE_TOLERANCE)
				score += GROUND_ABOVE_PENALTY;
		}
		return score;
	}

	/**
	 * Nearest hit on the segment from (x, y, z) to (targetX, targetY, targetZ).
	 */
	public Vector3f getNearestCollisionPoint(float x, float y, float z, float targetX, float targetY, float targetZ, int instanceId, byte intentions,
		IgnoreProperties ignoreProperties) {
		CollisionResult closestCollision = getCollisions(x, y, z, targetX, targetY, targetZ, instanceId, intentions, ignoreProperties).getClosestCollision();
		return closestCollision == null ? null : closestCollision.getContactPoint();
	}

	public Vector3f getClosestCollision(float x, float y, float z, float targetX, float targetY, float targetZ, boolean atNearGroundZ, int instanceId,
		byte intentions, IgnoreProperties ignoreProperties) {
		Vector3f origin = new Vector3f(x, y, z + COLLISION_CHECK_Z_OFFSET);
		CollisionResult closestCollision = getCollisions(origin, targetX, targetY, targetZ + COLLISION_CHECK_Z_OFFSET, instanceId, intentions, ignoreProperties).getClosestCollision();
		if (closestCollision == null) {
			Vector3f end = new Vector3f(targetX, targetY, targetZ);
			if (atNearGroundZ) {
				float geoZ = getZ(end.x, end.y, end.z + 1, end.z - 2, instanceId);
				if (!Float.isNaN(geoZ))
					end.z = geoZ;
			}
			return end;
		} else if (closestCollision.getDistance() <= COLLISION_BOUND_OFFSET + 0.05f) { // avoid climbing steep hills or passing through walls
			return new Vector3f(x, y, z);
		}
		Vector3f contactPoint = closestCollision.getContactPoint();
		applyCollisionCheckOffsets(contactPoint, origin, instanceId);
		return contactPoint;
	}

	private void applyCollisionCheckOffsets(Vector3f pos, Vector3f direction, int instanceId) {
		applyCollisionCheckOffsets(pos, direction, instanceId, false);
	}

	private void applyCollisionCheckOffsets(Vector3f pos, Vector3f direction, int instanceId, boolean allowNaN) {
		if (direction != null) {
			Vector3f dir = pos.subtract(direction).normalizeLocal();
			pos.subtractLocal(dir.multLocal(COLLISION_BOUND_OFFSET)); // set contact point back for proper ground calculation
			float geoZ = getZ(pos.x, pos.y, pos.z, pos.z - COLLISION_CHECK_Z_OFFSET * 3, instanceId);
			if (allowNaN || !Float.isNaN(geoZ)) {
				pos.z = geoZ;
			} else {
				pos.z -= COLLISION_CHECK_Z_OFFSET;
			}
		} else {
			pos.z -= COLLISION_CHECK_Z_OFFSET;
		}
	}

	public Vector3f findMovementCollision(Vector3f origin, float targetX, float targetY, int instanceId) {
		// check if we have an obstacle 1m in target direction
		origin.setZ(origin.getZ() + COLLISION_CHECK_Z_OFFSET);
		Vector2f targetXY = new Vector2f(targetX, targetY);
		Vector2f xyOffset = targetXY.subtract(origin.getX(), origin.getY()).normalizeLocal().multLocal(COLLISION_CHECK_Z_OFFSET);
		float nextX = origin.getX() + xyOffset.getX(), nextY = origin.getY() + xyOffset.getY();
		if (xyOffset.getX() >= 0 && nextX > targetX || xyOffset.getX() < 0 && nextX < targetX)
			nextX = targetX;
		if (xyOffset.getY() >= 0 && nextY > targetY || xyOffset.getY() < 0 && nextY < targetY)
			nextY = targetY;
		if (origin.getX() != nextX || origin.getY() != nextY) {
			CollisionResult closestCollision = getCollisions(origin, nextX, nextY, origin.getZ(), instanceId, CollisionIntention.DEFAULT_COLLISIONS.getId(), IgnoreProperties.ANY_RACE).getClosestCollision();
			if (closestCollision != null) { // obstacle found within 1m in target direction, return 0.5m offset position or origin of there's no ground
				Vector3f targetPoint = closestCollision.getContactPoint();
				applyCollisionCheckOffsets(targetPoint, origin, instanceId, true);
				if (!Float.isNaN(targetPoint.getZ()))
					return targetPoint;
			} else { // no obstacle 1m in target direction, now check if there's ground to stand on
				float geoZ = getZ(nextX, nextY, origin.getZ(), origin.getZ() - COLLISION_CHECK_Z_OFFSET * 2.5f, instanceId, true);
				if (!Float.isNaN(geoZ)) // there is ground, so we set our origin to the 1m offset position and start over
					return findMovementCollision(origin.set(nextX, nextY, geoZ), targetX, targetY, instanceId);
			}
		}
		return origin.setZ(origin.getZ() - COLLISION_CHECK_Z_OFFSET);
	}

	public CollisionResults getCollisions(float x, float y, float z, float targetX, float targetY, float targetZ, int instanceId, byte intentions, IgnoreProperties ignoreProperties) {
		return getCollisions(new Vector3f(x, y, z), targetX, targetY, targetZ, instanceId, intentions, ignoreProperties);
	}

	public CollisionResults getCollisions(Vector3f origin, float targetX, float targetY, float targetZ, int instanceId, byte intentions, IgnoreProperties ignoreProperties) {
		CollisionResults results = new CollisionResults(intentions, instanceId, ignoreProperties);
		Vector3f target = new Vector3f(targetX, targetY, targetZ);
		float limit = origin.distance(target);
		target.subtractLocal(origin).normalizeLocal(); // convert to direction vector
		Ray r = new Ray(origin, target);
		r.setLimit(limit);
		if (terrain != null) {
			terrain.collide(r, targetX, targetY, results);
		}
		collideWith(r, results);
		return results;
	}

	public boolean canSee(float x, float y, float z, float targetX, float targetY, float targetZ, int instanceId, IgnoreProperties ignoreProperties) {
		Vector3f origin = new Vector3f(x, y, z);
		Vector3f target = new Vector3f(targetX, targetY, targetZ);
		float distance = origin.distance(target);
		if (distance > 80f)
			return false;
		target.subtractLocal(origin).normalizeLocal(); // convert to direction vector
		Ray ray = new Ray(origin, target);
		ray.setLimit(distance);
		if (terrain != null && terrain.collide(ray, targetX, targetY, null))
			return false;
		CollisionResults results = new CollisionResults(CollisionIntention.CANT_SEE_COLLISIONS.getId(), instanceId, true, ignoreProperties);
		return collideWith(ray, results) == 0;
	}

	public boolean canPass(float x, float y, float z, float targetX, float targetY, float targetZ, float limit, int instanceId) {
		float x2 = x - targetX;
		float y2 = y - targetY;
		float distance = (float) Math.sqrt(x2 * x2 + y2 * y2);
		if (distance > 70f) {
			return false;
		}

		Vector3f pos = new Vector3f(x, y, z);
		Vector3f dir = new Vector3f(targetX, targetY, targetZ);
		dir.subtractLocal(pos).normalizeLocal();
		Ray r = new Ray(pos, dir);
		r.setLimit(limit);

		if (terrain != null && terrain.collide(r, targetX, targetY, null))
			return false;

		CollisionResults results = new CollisionResults(CollisionIntention.PHYSICAL.getId(), instanceId, true, IgnoreProperties.ANY_RACE);
		int collisions = this.collideWith(r, results);
		return (results.size() == 0 && collisions == 0);
	}

	public boolean hasPhysicalGeometries(float x, float y) {
		int chunkId = RegionUtil.get2DRegionId(NODE_CHUNK_SIZE, x, y);
		Node chunk = chunkById.get(chunkId);
		return chunk != null && !chunk.getChildren().isEmpty();
	}

	/**
	 * Validação física 3D estrita contra objetos geométricos da GeoEngine (casas, estruturas,
	 * muralhas, portões, árvores, barricadas) com zero alocação de objetos em heap via TempVars
	 * e CollisionResults poolado por thread (ThreadLocal).
	 */
	public boolean canPassPhysical(float x, float y, float z, float targetX, float targetY, float targetZ, float limit, int instanceId) {
		if (chunkById.isEmpty()) {
			return true;
		}

		float dx = targetX - x;
		float dy = targetY - y;
		float dz = targetZ - z;
		float distSq = dx * dx + dy * dy + dz * dz;
		if (distSq < 0.0001f) {
			return true;
		}
		float distance = (float) Math.sqrt(distSq);
		if (distance > 100f) {
			return false;
		}

		int startChunk = RegionUtil.get2DRegionId(NODE_CHUNK_SIZE, x, y);
		int endChunk = RegionUtil.get2DRegionId(NODE_CHUNK_SIZE, targetX, targetY);
		if (startChunk == endChunk) {
			Node chunk = chunkById.get(startChunk);
			if (chunk == null || chunk.getChildren().isEmpty()) {
				return true;
			}
			TempVars vars = TempVars.get();
			try {
				Vector3f pos = vars.vect1.set(x, y, z);
				Vector3f dir = vars.vect2.set(dx / distance, dy / distance, dz / distance);
				Ray r = new Ray(pos, dir);
				r.setLimit(limit > 0 ? limit : distance);
				CollisionResults results = PHYSICAL_RESULTS_POOL.get();
				results.reset(CollisionIntention.PHYSICAL.getId(), instanceId, true, IgnoreProperties.ANY_RACE);
				int collisions = chunk.collideWith(r, results);
				return (collisions == 0 && results.size() == 0);
			} finally {
				vars.release();
			}
		}

		TempVars vars = TempVars.get();
		try {
			Vector3f pos = vars.vect1.set(x, y, z);
			Vector3f dir = vars.vect2.set(dx / distance, dy / distance, dz / distance);
			Ray r = new Ray(pos, dir);
			r.setLimit(limit > 0 ? limit : distance);
			CollisionResults results = PHYSICAL_RESULTS_POOL.get();
			results.reset(CollisionIntention.PHYSICAL.getId(), instanceId, true, IgnoreProperties.ANY_RACE);
			int collisions = this.collideWith(r, results);
			return (collisions == 0 && results.size() == 0);
		} finally {
			vars.release();
		}
	}


	/**
	 * @return The terrain materialId at given position if no obstacle is in between, otherwise 0
	 */
	public int getTerrainMaterialAt(float x, float y, float z, int instanceId) {
		int matId = terrain == null ? 0 : terrain.getTerrainMaterialAt(x, y);
		if (matId > 0) {
			CollisionResults results = new CollisionResults(CollisionIntention.PHYSICAL.getId(), instanceId);
			float zMax = z + 1;
			float zMin = z - 1;
			Vector3f origin = new Vector3f(x, y, zMax);
			Vector3f target = new Vector3f(x, y, zMin);
			target.subtractLocal(origin).normalizeLocal(); // convert to direction vector
			Ray r = new Ray(origin, target);
			r.setLimit(zMax - zMin);
			terrain.collideAtOrigin(r, results);
			CollisionResult terrainCollision = results.getClosestCollision();
			if (terrainCollision != null && (collideWith(r, results) == 0 || results.getClosestCollision().equals(terrainCollision))) {
				return matId;
			}
		}
		return 0;
	}

	public void spawnPlaceableObject(int instanceId, int staticId) {
		DespawnableNode node = despawnables.get(staticId);
		if (node != null) {
			node.setActive(instanceId, true);
		}
	}

	public void despawnPlaceableObject(int instanceId, int staticId) {
		DespawnableNode node = despawnables.get(staticId);
		if (node != null) {
			node.setActive(instanceId, false);
		}
	}

	/**
	 * Clears the despawnable states of a destroyed instance.
	 */
	public void removeInstance(int instanceId) {
		for (DespawnableNode node : despawnables.values())
			node.setActive(instanceId, false);
		for (DespawnableNode node : despawnableHouseDoors.values())
			node.setActive(instanceId, false);
		for (DespawnableNode[] doors : despawnableDoors.values()) {
			for (DespawnableNode door : doors) {
				if (door != null)
					door.setActive(instanceId, false);
			}
		}
	}

	/**
	 * Whether the despawnable with the baked type and id is active for the instance.
	 */
	public boolean isDespawnableActive(int type, int id, int instanceId) {
		return switch (type) {
			case 1 -> com.aionemu.gameserver.services.event.EventService.getInstance().getEventTheme().getId() == id;
			case 2 -> {
				DespawnableNode placeable = despawnables.get(id);
				yield placeable != null && placeable.isActive(instanceId);
			}
			case 4 -> {
				DespawnableNode houseDoor = despawnableHouseDoors.get(id);
				yield houseDoor != null && houseDoor.isActive(instanceId);
			}
			case 6, 7 -> {
				DespawnableNode[] doors = despawnableDoors.get(id);
				DespawnableNode door = doors == null ? null : doors[type == 6 ? 0 : 1];
				yield door != null && door.isActive(instanceId);
			}
			default -> false;
		};
	}

	public void setDoorState(int instanceId, int doorId, boolean open) {
		DespawnableNode[] doors = despawnableDoors.get(doorId);
		if (doors == null) {
			if (GeoDataConfig.GEO_ENABLE && !getIgnorableDoorIds().contains(doorId))
				log.warn("No geometry found for door " + doorId + " in world " + mapId);
		} else {
			if (doors[0] != null) {
				doors[0].setActive(instanceId, !open);
			} else {
				log.warn("Door state 1 not available for door " + doorId + " in world " + mapId);
			}
			if (doors[1] != null) {
				doors[1].setActive(instanceId, open);
			} else {
				log.warn("Door state 2 not available for door " + doorId + " in world " + mapId);
			}
		}
	}

	private Set<Integer> getIgnorableDoorIds() {
		return switch (WorldMapType.getWorld(mapId)) {
			// TODO mesh is excluded on purpose in geobuilder due to incorrect collision data: objects/npc/level_object/idyun_bridge/idyun_bridge_01a.cga
			case RENTUS_BASE, OCCUPIED_RENTUS_BASE -> Set.of(145);
			// all of the following doors have no collision mesh in the game client (you can walk right through them)
			case ABYSSAL_SPLINTER, UNSTABLE_SPLINTER -> Set.of(15, 16, 18, 69);
			case ATURAM_SKY_FORTRESS -> Set.of(128, 138, 308, 307);
			case ESOTERRACE -> Set.of(78);
			case Test_MRT_IDZone -> Set.of(49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 73);
			case RAKSANG_RUINS -> Set.of(219);
			case KAMAR_BATTLEFIELD -> Set.of(5, 144);
			default -> Set.of();
		};
	}

	public Stream<Geometry> getGeometries() {
		return getGeometries(getChildren());
	}

	private static Stream<Geometry> getGeometries(List<Spatial> spatials) {
		return spatials.stream().mapMulti((child, consumer) -> {
			if (child instanceof Geometry geometry)
				consumer.accept(geometry);
			else if (child instanceof Node node)
				getGeometries(node.getChildren()).forEach(consumer);
		});
	}

	public void cleanUp() {
		for (Node chunk : chunkById.values()) {
			if (chunk != null) {
				chunk.cleanUp();
			}
		}
		chunkById.clear();
		super.cleanUp();
		despawnables.clear();
		despawnableTownObjects.clear();
		despawnableHouseDoors.clear();
		despawnableDoors.clear();
		terrain = null;
	}
}
