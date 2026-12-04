package com.lostacademy.nav;

import com.lostacademy.nativepath.PathDatService;
import java.util.ArrayList;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.configs.main.GeoDataConfig;
import com.aionemu.gameserver.world.geo.GeoService;
import com.aionemu.gameserver.geoEngine.bounding.BoundingBox;
import com.aionemu.gameserver.geoEngine.collision.CollisionResult;
import com.aionemu.gameserver.geoEngine.collision.CollisionResults;
import com.aionemu.gameserver.geoEngine.math.Ray;
import com.aionemu.gameserver.geoEngine.math.Vector3f;
import com.aionemu.gameserver.geoEngine.models.GeoMap;
import com.aionemu.gameserver.geoEngine.scene.NavGeometry;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.utils.PositionUtil;

/**
 * Ponto de entrada para consultas de navegação e pathfinding via NavMesh.
 *
 * @author KAMIDAKI
 */
public final class NavService {

	private static final Logger LOG = LoggerFactory.getLogger(NavService.class);
	private final NavData navData = NavData.getInstance();

	public static final java.util.concurrent.atomic.AtomicLong totalQueries = new java.util.concurrent.atomic.AtomicLong(0);
	public static final java.util.concurrent.atomic.AtomicLong totalQueryTimeNs = new java.util.concurrent.atomic.AtomicLong(0);
	public static final java.util.concurrent.atomic.AtomicInteger queriesInFlight = new java.util.concurrent.atomic.AtomicInteger(0);
	public static final java.util.concurrent.atomic.AtomicLong lastQueryTimeNs = new java.util.concurrent.atomic.AtomicLong(0);

	private static final java.util.concurrent.atomic.AtomicLong queriesInLastSecond = new java.util.concurrent.atomic.AtomicLong(0);
	private static volatile double queriesPerSecond = 0.0;
	private static volatile long lastQpsResetTime = System.currentTimeMillis();

	public static synchronized double getQueriesPerSecond() {
		long now = System.currentTimeMillis();
		long delta = now - lastQpsResetTime;
		if (delta >= 1000) {
			queriesPerSecond = (double) queriesInLastSecond.getAndSet(0) / (delta / 1000.0);
			lastQpsResetTime = now;
		}
		return queriesPerSecond;
	}

	private static void recordQuery(long startTimeNs) {
		queriesInFlight.decrementAndGet();
		long duration = System.nanoTime() - startTimeNs;
		totalQueryTimeNs.addAndGet(duration);
		lastQueryTimeNs.set(duration);
	}

	private NavService() {}

	public void initializeNav() {
		if (!GeoDataConfig.GEO_NAV_ENABLE) {
			LOG.info("NavMesh está desativado.");
			return;
		}

		LOG.info("Sistema de navegação NavMesh está habilitado. Malhas serão carregadas sob demanda ao primeiro acesso de jogador.");
	}

	public boolean canPullTarget(Creature creature, Creature target) {
		long start = System.nanoTime();
		queriesInFlight.incrementAndGet();
		totalQueries.incrementAndGet();
		queriesInLastSecond.incrementAndGet();
		try {
			if (creature == null || target == null) return true;
			if (target.isFlying()) return true;
			// mapa com grade oficial (path.dat): reta andável pela grade + visão; a navmesh antiga não decide
			if (PathDatService.getInstance().temGrade(creature.getWorldId()))
				return PathDatService.getInstance().retaAndavel(target, creature)
					&& (!GeoDataConfig.GEO_ENABLE || GeoService.getInstance().canSee(creature, target));
			if (!GeoDataConfig.GEO_NAV_ENABLE) return true;
			float x1 = creature.getX(), y1 = creature.getY(), z1 = creature.getZ();
			int worldId = creature.getWorldId();
			NavGeometry tile1 = getNavTile(worldId, x1, y1, z1);
			if (tile1 == null) {
				tile1 = getNavTileWithBox(worldId, x1, y1, z1);
				if (tile1 == null) return false;
			}
			float x2 = target.getX(), y2 = target.getY(), z2 = target.getZ();
			int targetWorldId = target.getWorldId();
			NavGeometry tile2 = getNavTile(targetWorldId, x2, y2, z2);
			if (tile2 == null) {
				tile2 = getNavTileWithBox(targetWorldId, x2, y2, z2);
				if (tile2 == null) return false;
			}
			float[][] path = attemptStraightLinePath(targetWorldId, tile2, tile1, x2, y2, z2, x1, y1, z1);
			if (path != null && path.length == 1) {
				// GeoService auxilia o NavMesh verificando portas dinâmicas fechadas e obstruções físicas
				if (GeoDataConfig.GEO_ENABLE) {
					return GeoService.getInstance().canSee(creature, target);
				}
				return true;
			}
			return false;
		} finally {
			recordQuery(start);
		}
	}

	private float[][] attemptStraightLinePath(int worldId, NavGeometry tile1, NavGeometry tile2, float x1, float y1, float z1, float x2, float y2, float z2) {
		assert tile1 != null : "NavService#validateStraightLinePath() tile1 is null!";
		if (tile2 == null) return null;
		if (tile1 == tile2) return new float[][] {{x2, y2, z2}};

		float[] targetDir = new float[] {x2 - x1, y2 - y1};
		NavGeometry last = tile1;
		NavGeometry current;
		if (last.isFunnelTowardsEdge((byte) 1, targetDir, x1, y1)) {
			current = last.getEdge1();
		} else if (last.isFunnelTowardsEdge((byte) 2, targetDir, x1, y1)) {
			current = last.getEdge2();
		} else if (last.isFunnelTowardsEdge((byte) 3, targetDir, x1, y1)) {
			current = last.getEdge3();
		} else {
			return null;
		}

		int triCount = 0;
		while (triCount < 50 && current != tile2 && current != null) {
			triCount++;
			switch (current.getEdgeMatching(last)) {
				case 0:
					return null;
				case 1:
					if (current.isFunnelTowardsEdge((byte) 2, targetDir, x1, y1)) {
						last = current;
						current = current.getEdge2();
						continue;
					}
					if (current.isFunnelTowardsEdge((byte) 3, targetDir, x1, y1)) {
						last = current;
						current = current.getEdge3();
						continue;
					}
					break;
				case 2:
					if (current.isFunnelTowardsEdge((byte) 1, targetDir, x1, y1)) {
						last = current;
						current = current.getEdge1();
						continue;
					}
					if (current.isFunnelTowardsEdge((byte) 3, targetDir, x1, y1)) {
						last = current;
						current = current.getEdge3();
						continue;
					}
					break;
				case 3:
					if (current.isFunnelTowardsEdge((byte) 1, targetDir, x1, y1)) {
						last = current;
						current = current.getEdge1();
						continue;
					}
					if (current.isFunnelTowardsEdge((byte) 2, targetDir, x1, y1)) {
						last = current;
						current = current.getEdge2();
						continue;
					}
					break;
			}
			return null;
		}

		if (current == tile2) {
			return funnelPathway(worldId, new NavPathway[] {new NavPathway(current, current.getEdgeMatching(last))}, true, x1, y1, z1, x2, y2, z2);
		}
		return null;
	}

	public float[][] navigateToTarget(Creature pathOwner, Creature target) {
		long start = System.nanoTime();
		queriesInFlight.incrementAndGet();
		totalQueries.incrementAndGet();
		queriesInLastSecond.incrementAndGet();
		try {
			if (pathOwner == null) return null;
			if (pathOwner.getLifeStats().isDead()) return null;
			if (target == null) return null;
			if (pathOwner.getWorldId() != target.getWorldId()) return null;
			if (!pathOwner.isFlying() && PathDatService.getInstance().temGrade(pathOwner.getWorldId()))
				return PathDatService.getInstance().caminhoAteAlvo(pathOwner, target.getX(), target.getY(), target.getZ());
			if (!GeoDataConfig.GEO_NAV_ENABLE) return null;

			int worldId = pathOwner.getWorldId();
			float x1 = pathOwner.getX(), y1 = pathOwner.getY(), z1 = pathOwner.getZ();
			float x2 = target.getX(), y2 = target.getY(), z2 = target.getZ();

			return navigateFromLocationToLocation(worldId, null, null, x1, y1, z1, x2, y2, z2);
		} finally {
			recordQuery(start);
		}
	}

	public float[][] navigateToLocation(Creature pathOwner, float x, float y, float z) {
		long start = System.nanoTime();
		queriesInFlight.incrementAndGet();
		totalQueries.incrementAndGet();
		queriesInLastSecond.incrementAndGet();
		try {
			if (pathOwner == null) return null;
			if (pathOwner.getLifeStats().isDead()) return null;
			if (!pathOwner.isFlying() && PathDatService.getInstance().temGrade(pathOwner.getWorldId()))
				return PathDatService.getInstance().caminho(pathOwner, x, y, z);
			if (!GeoDataConfig.GEO_NAV_ENABLE) return null;
			int worldId = pathOwner.getWorldId();
			float x1 = pathOwner.getX(), y1 = pathOwner.getY(), z1 = pathOwner.getZ();

			return navigateFromLocationToLocation(worldId, null, null, x1, y1, z1, x, y, z);
		} finally {
			recordQuery(start);
		}
	}

	public float getNavSurfaceZ(int worldId, float x, float y, float z) {
		long start = System.nanoTime();
		queriesInFlight.incrementAndGet();
		totalQueries.incrementAndGet();
		queriesInLastSecond.incrementAndGet();
		try {
			// mapa com grade oficial (path.dat): piso livre da célula; célula sem piso (parede) cai no geo, sem passar pela navmesh antiga
			if (PathDatService.getInstance().temGrade(worldId)) {
				float g = PathDatService.getInstance().pisoZ(worldId, x, y, z);
				if (!Float.isNaN(g))
					return g;
				return GeoDataConfig.GEO_ENABLE ? GeoService.getInstance().getValidGroundZ(worldId, x, y, z, 0) : Float.NaN;
			}
			if (!GeoDataConfig.GEO_NAV_ENABLE) {
				// Fallback auxiliar para GeoService caso NavMesh esteja desativado
				if (GeoDataConfig.GEO_ENABLE) {
					return GeoService.getInstance().getValidGroundZ(worldId, x, y, z, 0);
				}
				return Float.NaN;
			}
			NavGeometry tile = getNavTile(worldId, x, y, z);
			if (tile == null) {
				tile = getNavTileWithBox(worldId, x, y, z);
			}
			if (tile != null) {
				float exactZ = tile.getExactSurfaceZ(x, y);
				if (!Float.isNaN(exactZ)) {
					return exactZ;
				}
				float[] point = tile.getClosestPoint(x, y, z);
				if (point != null && !Float.isNaN(point[2])) {
					return point[2];
				}
			}
			// NAVMESH falhou ou sem malha no ponto? FALLBACK auxiliar para GeoService
			if (GeoDataConfig.GEO_ENABLE) {
				float geoZ = GeoService.getInstance().getValidGroundZ(worldId, x, y, z, 0);
				if (!Float.isNaN(geoZ)) {
					return geoZ;
				}
			}
			return Float.NaN;
		} finally {
			recordQuery(start);
		}
	}
	
	private float[][] navigateFromLocationToLocation(int worldId, NavGeometry tile, NavGeometry tile2, float x1, float y1, float z1, float x2, float y2, float z2) {
		boolean boxed = false;
		if (tile == null) {
			tile = getNavTile(worldId, x1, y1, z1);
		}
		if (tile == null) {
			tile = getNavTileWithBox(worldId, x1, y1, z1);
			if (tile == null) return null;
			boxed = true;
		}
		if (tile2 == null) {
			tile2 = getNavTile(worldId, x2, y2, z2);
		}
		if (tile2 == null) {
			tile2 = getNavTileWithBox(worldId, x2, y2, z2);
		}
		if (tile == tile2) {
			return new float[][] {{x2, y2, z2}};
		}
		if (boxed) {
			float[] p = tile.getClosestPoint(x1, y1, z1);
			float[][] pathFromP = null;
			if (Math.abs(z2 - z1) <= 2.0f) {
				pathFromP = attemptStraightLinePath(worldId, tile, tile2, x1, y1, z1, x2, y2, z2);
			}
			if (pathFromP == null) {
				NavHelper helper = new NavHelper(tile, tile2, p[0], p[1], p[2], x2, y2, z2);
				NavPathway[] pathway = helper.createPathway();
				helper.destroy();
				pathFromP = funnelPathway(worldId, pathway, tile2 != null, p[0], p[1], p[2], x2, y2, z2);
			}
			float[][] ret = new float[pathFromP.length + 1][];
			ret[0] = p;
			System.arraycopy(pathFromP, 0, ret, 1, pathFromP.length);
			return ret;
		}
		float[][] straightLinePath = null;
		if (Math.abs(z2 - z1) <= 2.0f) {
			straightLinePath = attemptStraightLinePath(worldId, tile, tile2, x1, y1, z1, x2, y2, z2);
		}
		if (straightLinePath != null) {
			return straightLinePath;
		}
		NavHelper helper = new NavHelper(tile, tile2, x1, y1, z1, x2, y2, z2);
		NavPathway[] pathway = helper.createPathway();
		helper.destroy();
		return funnelPathway(worldId, pathway, tile2 != null, x1, y1, z1, x2, y2, z2);
	}

	private static float[][] funnelPathway(int worldId, NavPathway[] pathway, boolean includeTargetPoint, float x1, float y1, float z1, float x2, float y2, float z2) {
		if (pathway == null) return null;
		if (pathway.length == 0) return new float[][] {{x1, y1, z1}};
		if (pathway.length == 1 && pathway[0].edge == 0) return new float[][] {{x2, y2, z2}};

		ArrayList<float[]> ret = new ArrayList<float[]>();
		for (int i = pathway.length - 1; i >= 0;) {
			float[][] endpoints = pathway[i--].getEndpoints();
			float[] p;
			if (ret.size() == 0) {
				p = new float[] {x1, y1, z1};
			} else {
				p = ret.get(ret.size() - 1);
				while ((areEqualPoints(p, endpoints[0]) || areEqualPoints(p, endpoints[1])) && i >= 0) {
					endpoints = pathway[i--].getEndpoints();
				}
				if (i < 0 && (areEqualPoints(p, endpoints[0]) || areEqualPoints(p, endpoints[1]))) {
					if (includeTargetPoint) {
						ret.add(new float[]{x2, y2, z2});
					} else {
						ret.add(pathway[0].tile.getClosestPoint(x2, y2, z2));
					}
					break;
				}
			}
			float[] vec1 = new float[] {endpoints[0][0] - p[0], endpoints[0][1] - p[1], endpoints[0][2] - p[2]};
			float[] end1 = endpoints[0];
			int end1i = i;
			float[] pointer1 = endpoints[0];
			float[] vec2 = new float[] {endpoints[1][0] - p[0], endpoints[1][1] - p[1], endpoints[1][2] - p[2]};
			float[] end2 = endpoints[1];
			int end2i = i;
			float[] pointer2 = endpoints[1];
			boolean positive = crossZ(vec1, vec2) > 0;
			boolean done = false;
			while (!done && i >= 0) {
				endpoints = pathway[i].getEndpoints();
				boolean v1 = false;
				if (areEqualPoints(pointer1, endpoints[0]) || areEqualPoints(pointer1, endpoints[1])) {
					v1 = true;
				}
				if (v1) {
					float[] vec2p;
					if (areEqualPoints(pointer1, endpoints[0])) {
						vec2p = new float[] {endpoints[1][0] - p[0], endpoints[1][1] - p[1], endpoints[1][2] - p[2]};
						pointer2 = endpoints[1];
					} else {
						assert areEqualPoints(pointer1, endpoints[1]);
						vec2p = new float[] {endpoints[0][0] - p[0], endpoints[0][1] - p[1], endpoints[0][2] - p[2]};
						pointer2 = endpoints[0];
					}
					if (compareFunnelCross(crossZ(vec2p, vec2), positive, true)) {
						if (compareFunnelCross(crossZ(vec1, vec2p), positive, false)) {
							vec2 = vec2p;
							end2 = pointer2;
							end2i = i;
							i--;
							continue;
						}
						ret.add(end1);
						i = end1i;
						done = true;
						break;
					}
					i--;
				} else {
					float[] vec1p;
					if (areEqualPoints(pointer2, endpoints[0])) {
						vec1p = new float[] {endpoints[1][0] - p[0], endpoints[1][1] - p[1], endpoints[1][2] - p[2]};
						pointer1 = endpoints[1];
					} else {
						assert areEqualPoints(pointer2, endpoints[1]);
						vec1p = new float[] {endpoints[0][0] - p[0], endpoints[0][1] - p[1], endpoints[0][2] - p[2]};
						pointer1 = endpoints[0];
					}
					if (compareFunnelCross(crossZ(vec1, vec1p), positive, true)) {
						if (compareFunnelCross(crossZ(vec1p, vec2), positive, false)) {
							vec1 = vec1p;
							end1 = pointer1;
							end1i = i;
							i--;
							continue;
						}
						ret.add(end2);
						i = end2i;
						done = true;
						break;
					}
					i--;
				}
			}
			if (!done) {
				float[] vec1p = new float[] {x2 - p[0], y2 - p[1], z2 - p[2]};
				if (compareFunnelCross(crossZ(vec1, vec1p), positive, true)) {
					if (compareFunnelCross(crossZ(vec1p, vec2), positive, false)) {
						if (includeTargetPoint) {
							ret.add(new float[]{x2, y2, z2});
						} else {
							ret.add(pathway[0].tile.getClosestPoint(x2, y2, z2));
						}
					} else {
						ret.add(end2);
						if (includeTargetPoint) {
							ret.add(new float[]{x2, y2, z2});
						} else {
							ret.add(pathway[0].tile.getClosestPoint(x2, y2, z2));
						}
					}
				} else {
					ret.add(end1);
					if (includeTargetPoint) {
						ret.add(new float[]{x2, y2, z2});
					} else {
						ret.add(pathway[0].tile.getClosestPoint(x2, y2, z2));
					}
				}
				break;
			}
		}

		// Valida e ajusta Z dos waypoints na geometria NavMesh/GeoEngine e remove duplicatas
		ArrayList<float[]> cleaned = new ArrayList<>(ret.size());
		float[] prev = null;
		for (float[] pt : ret) {
			if (pt == null || Float.isNaN(pt[0]) || Float.isNaN(pt[1])) continue;
			if (prev != null && PositionUtil.getDistance(prev[0], prev[1], prev[2], pt[0], pt[1], pt[2]) < 0.2f) {
				continue;
			}
			float surfaceZ = getInstance().getNavSurfaceZ(worldId, pt[0], pt[1], pt[2]);
			if (!Float.isNaN(surfaceZ)) {
				pt[2] = surfaceZ;
			}
			cleaned.add(pt);
			prev = pt;
		}
		if (cleaned.isEmpty()) {
			return new float[][] {{x2, y2, z2}};
		}
		return cleaned.toArray(new float[0][]);
	}

	private static boolean areEqualPoints(float[] p1, float[] p2) {
		assert p1.length == 3 && p2.length == 3;
		return p1[0] == p2[0] && p1[1] == p2[1] && p1[2] == p2[2];
	}

	private static boolean compareFunnelCross(float crossZ, boolean positive, boolean zeroAllowed) {
		if (crossZ == 0) return zeroAllowed;
		if (positive) {
			return crossZ > 0;
		} else {
			return crossZ < 0;
		}
	}

	private static float crossZ(float[] vec1, float[] vec2) {
		return ((vec1[0] * vec2[1]) - (vec1[1] * vec2[0]));
	}

	private NavGeometry getNavTile(int worldId, float x, float y, float z) {
		GeoMap navMap = navData.getNavMap(worldId);
		if (navMap == null) return null;
		Vector3f pos = new Vector3f(x, y, z + 1.5F);
		Vector3f dir = new Vector3f(0, 0, -1F);
		Ray ray = new Ray(pos, dir);
		ray.setLimit(5.5F);
		CollisionResults results = new CollisionResults((byte) 1, 0);
		int collisionCount = navMap.collideWith(ray, results);
		if (collisionCount == 0 && GeoDataConfig.GEO_ENABLE) {
			// GeoService auxilia o NavMesh fornecendo o ground Z exato caso o Z passado esteja desviado
			float geoZ = GeoService.getInstance().getValidGroundZ(worldId, x, y, z, 0);
			if (!Float.isNaN(geoZ) && Math.abs(geoZ - z) > 0.3f) {
				pos = new Vector3f(x, y, geoZ + 1.5F);
				ray = new Ray(pos, dir);
				ray.setLimit(5.5F);
				results.clear();
				collisionCount = navMap.collideWith(ray, results);
			}
		}
		if (collisionCount == 0) return null;
		CollisionResult closestCollision = results.getClosestCollision();
		if (closestCollision != null && closestCollision.getGeometry() instanceof NavGeometry navGeom) {
			return navGeom;
		}
		return null;
	}

	private NavGeometry getNavTileWithBox(int worldId, float x, float y, float z) {
		GeoMap navMap = navData.getNavMap(worldId);
		if (navMap == null) return null;
		Vector3f min = new Vector3f(x - 1.2F, y - 1.2F, z - 3.5F);
		Vector3f max = new Vector3f(x + 1.2F, y + 1.2F, z + 2.5F);
		Vector3f center = new Vector3f(x, y, z);
		BoundingBox box = new BoundingBox(min, max);
		box.setCenter(center);
		CollisionResults results = new CollisionResults((byte) 1, 0);
		int collisionCount = navMap.collideWith(box, results);
		if (collisionCount == 0) return null;

		NavGeometry bestTile = null;
		float minZDiff = Float.MAX_VALUE;
		for (CollisionResult cr : results) {
			if (cr.getGeometry() instanceof NavGeometry ng) {
				float sz = ng.getExactSurfaceZ(x, y);
				float diff = Math.abs(sz - z);
				if (diff < minZDiff) {
					minZDiff = diff;
					bestTile = ng;
				}
			}
		}
		return bestTile;
	}

	static class NavPathway {
		NavGeometry tile;
		byte edge;

		NavPathway(NavGeometry tile, byte edge) {
			this.tile = tile;
			this.edge = edge;
		}

		float[][] getEndpoints() {
			float[][] ret;
			switch (edge) {
				case 0:
					return null;
				case 1:
				case 2:
				case 3:
					ret = tile.getEndpoints(edge);
					break;
				default:
					assert false : "Incorrect NavPathway Creation";
					return null;
			}
			return ret;
		}
	}

	public boolean hasNavMap(int worldId) {
		return GeoDataConfig.GEO_NAV_ENABLE && navData.getNavMap(worldId) != null;
	}

	/**
	 * Verifica se o ponto (x, y, z) repousa sobre uma superfície caminhável no NavMesh do mapa.
	 */
	public boolean isWalkablePoint(int worldId, float x, float y, float z) {
		if (!GeoDataConfig.GEO_NAV_ENABLE)
			return true;
		GeoMap navMap = navData.getNavMap(worldId);
		if (navMap == null)
			return true;
		NavGeometry tile = getNavTile(worldId, x, y, z);
		if (tile == null)
			return false;
		float surfaceZ = tile.getExactSurfaceZ(x, y);
		return !Float.isNaN(surfaceZ) && Math.abs(surfaceZ - z) <= 1.5f;
	}

	public static NavService getInstance() {
		return SingletonHolder.INSTANCE;
	}

	private static final class SingletonHolder {
		protected static final NavService INSTANCE = new NavService();
	}
}