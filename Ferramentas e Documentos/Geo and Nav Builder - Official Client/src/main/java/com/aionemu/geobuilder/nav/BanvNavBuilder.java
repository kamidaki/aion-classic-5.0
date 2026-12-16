package com.aionemu.geobuilder.nav;

import com.aionemu.geobuilder.LevelData;
import com.aionemu.geobuilder.Terrain;
import com.aionemu.geobuilder.entries.*;
import com.aionemu.geobuilder.meshData.CollisionIntention;
import com.aionemu.geobuilder.meshData.MeshData;
import com.aionemu.geobuilder.meshData.MeshFace;
import com.aionemu.geobuilder.utils.Matrix4f;
import com.aionemu.geobuilder.utils.Vector3;
import org.recast4j.recast.*;

import java.io.BufferedOutputStream;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.*;
import java.util.function.Predicate;
import java.util.logging.Logger;
import java.util.stream.IntStream;

/**
 * Builds BANV v2 navigation graphs ({@code <worldId>.nav}) directly from client terrain and static/dynamic
 * collision meshes, producing the exact binary structure consumed by the server's
 * {@code com.aionemu.gameserver.geoEngine.navigation} system.
 *
 * <p>Pipeline:
 * <ol>
 *   <li>Determines map tile grid {@code tiles} ({@code 16 m} sectors, {@code 32 x 32} cells of {@code 0.5 m}).</li>
 *   <li>Separates static world meshes ({@code NONE}, {@code HOUSE}, {@code TOWN}) from dynamic despawnable
 *       obstacles ({@code EVENT=1}, {@code PLACEABLE=2}, {@code HOUSE_DOOR=4}, {@code DOOR=6}, {@code DOOR2=7}).</li>
 *   <li>Bins static meshes into {@code 8 x 8} sector macro-chunks ({@code 128 m x 128 m}):
 *       pure-terrain chunks evaluate {@link Terrain#getBilinearZAt} directly, while geometry chunks voxelize
 *       via Recast4j {@link Heightfield} + {@link CompactHeightfield} at exact {@code 0.5 m} BANV cell alignment.</li>
 *   <li>Packs walkable spans into sorted {@code UNIFORM} / {@code DENSE} / {@code SPARSE} sectors, wires all
 *       cardinal intra-sector and cross-sector links, and bakes dynamic despawnable {@code type:id} blocked-node masks.</li>
 *   <li>Encodes and writes the Big-Endian BANV v2 container via {@link BanvCodec}.</li>
 * </ol>
 */
public final class BanvNavBuilder {

  private static final Logger log = Logger.getLogger("GeoBuilder");

  public static final float CELL_SIZE = 0.5f;
  public static final float SECTOR_SIZE = BanvCodec.CELLS_PER_SIDE * CELL_SIZE; // 16.0 m
  private static final float VOXEL_HEIGHT = 0.05f; // 5 cm vertical resolution
  private static final float AGENT_HEIGHT = 2.0f;
  private static final float AGENT_MAX_CLIMB = 1.5f; // matches MovementCheck.MAX_RISE = 1.5f (< Graph.MAX_LINK_STEP_METRES = 2.0f)
  private static final float AGENT_MAX_SLOPE_DEG = 50.0f;
  private static final float COS_MAX_SLOPE = (float) Math.cos(Math.toRadians(AGENT_MAX_SLOPE_DEG));
  private static final float TERRAIN_SNAP_TOLERANCE = 0.20f;
  private static final float MAX_LINK_STEP = 1.5f;
  private static final float LINK_MATCH_TOLERANCE = 0.35f;

  private static final int CHUNK_SECTORS = 8; // 8 x 8 sectors = 256 x 256 cells = 128 m x 128 m
  private static final int CHUNK_CELLS = CHUNK_SECTORS * BanvCodec.CELLS_PER_SIDE;
  private static final float CHUNK_METRES = CHUNK_SECTORS * SECTOR_SIZE;
  private static final int BORDER_CELLS = 4; // 2.0 m padding around each macro-chunk

  private static final int DENSE_MIN_WALKABLE_CELLS = 160;
  private static final int MIN_COMPONENT_NODES = 16; // prune isolated < 4 m^2 slivers (pillar/wall/statue tops, hollow cavities)
  private static final int SEED_SNAP_RADIUS_CELLS = 3; // +/- 1.5 m XY search when snapping spawn/portal seeds
  private static final float SEED_SNAP_MAX_DZ = 3.5f; // max Z tolerance when snapping spawn/portal seeds
  private static final int WALKABLE_AREA = 63;

  // BANV direction d (0:+X, 1:+Y, 2:-X, 3:-Y) -> Recast direction (0:-X, 1:+Y, 2:+X, 3:-Y)
  private static final int[] BANV_TO_RECAST_DIR = { 2, 1, 0, 3 };
  private static final int[] DX = { 1, 0, -1, 0 };
  private static final int[] DY = { 0, 1, 0, -1 };

  private static final float OBSTACLE_HALF_EXTENT = 0.40f;
  private static final float OBSTACLE_MIN_Z_OFFSET = 0.15f;
  private static final float OBSTACLE_MAX_Z_OFFSET = 1.85f;

  private static final int STATIC_NAV_MASK =
      CollisionIntention.PHYSICAL.getId()
          | CollisionIntention.WALK.getId()
          | CollisionIntention.PHYSICAL_SEE_THROUGH.getId();

  private static final int WALKABLE_SURFACE_MASK =
      CollisionIntention.PHYSICAL.getId()
          | CollisionIntention.PHYSICAL_SEE_THROUGH.getId();

  private static final int DYNAMIC_BLOCK_MASK =
      CollisionIntention.PHYSICAL.getId()
          | CollisionIntention.WALK.getId()
          | CollisionIntention.DOOR.getId()
          | CollisionIntention.PHYSICAL_SEE_THROUGH.getId();

  private BanvNavBuilder() {
  }

  /**
   * Generates a BANV v2 {@code <levelId>.nav} file for {@code level} and writes it to {@code navFile}.
   *
   * @return {@code true} if a non-empty BANV v2 container was generated and written, {@code false} if no walkable surface exists.
   */
  public static boolean buildAndWrite(
      LevelData level,
      Map<String, List<MeshData>> availableMeshes,
      Predicate<String> shouldSkipMesh,
      Path navFile) throws IOException {
    return buildAndWrite(level, availableMeshes, shouldSkipMesh, null, navFile);
  }

  public static boolean buildAndWrite(
      LevelData level,
      Map<String, List<MeshData>> availableMeshes,
      Predicate<String> shouldSkipMesh,
      List<float[]> seeds,
      Path navFile) throws IOException {
    BanvCodec.BanvContainer container = build(level, availableMeshes, shouldSkipMesh, seeds);
    if (container == null || container.nodeCount() == 0) {
      return false;
    }
    try (BufferedOutputStream out = new BufferedOutputStream(Files.newOutputStream(navFile), 65536)) {
      BanvCodec.write(container, out);
    }
    return true;
  }

  /**
   * Builds an in-memory {@link BanvCodec.BanvContainer} for {@code level}.
   */
  public static BanvCodec.BanvContainer build(
      LevelData level,
      Map<String, List<MeshData>> availableMeshes,
      Predicate<String> shouldSkipMesh) {
    return build(level, availableMeshes, shouldSkipMesh, null);
  }

  public static BanvCodec.BanvContainer build(
      LevelData level,
      Map<String, List<MeshData>> availableMeshes,
      Predicate<String> shouldSkipMesh,
      List<float[]> seeds) {
    // 1. Collect static mesh triangles (in Recast space [X, Z, Y]) and dynamic despawnable obstacles (in Aion space [X, Y, Z])
    FloatList staticVerts = new FloatList(1 << 16);
    IntList staticTris = new IntList(1 << 17);
    ByteList staticWalkable = new ByteList(1 << 15);
    List<DespawnableObstacle> dynamicObstacles = new ArrayList<>();

    collectStaticAndDynamicMeshes(level, availableMeshes, shouldSkipMesh, staticVerts, staticTris, staticWalkable, dynamicObstacles);

    boolean hasTerrain = level.useTerrain && level.terrain != null && level.terrain.heightmap != null
        && level.terrain.heightmapXSize > 0 && level.terrain.heightmapYSize > 0 && level.terrain.heightmapUnitSize > 0;

    if (!hasTerrain && staticTris.size() == 0) {
      return null;
    }

    int tiles = computeTiles(level, staticVerts);
    int mapCells = tiles * BanvCodec.CELLS_PER_SIDE;
    int chunksPerSide = (tiles + CHUNK_SECTORS - 1) / CHUNK_SECTORS;
    int totalChunks = chunksPerSide * chunksPerSide;

    float[] meshVertsArr = staticVerts.toArray();
    int[] meshTrisArr = staticTris.toArray();
    byte[] meshWalkArr = staticWalkable.toArray();
    staticVerts = null;
    staticTris = null;
    staticWalkable = null;

    // 2. Spatial bin static mesh triangles into 8x8 sector macro-chunks
    IntList[] chunkTriBins = binTrianglesToChunks(meshVertsArr, meshTrisArr, chunksPerSide, tiles);

    // 3. Extract walkable cell spans per macro-chunk in parallel and pack tiles directly into sectorsByTile
    int totalTiles = tiles * tiles;
    @SuppressWarnings("unchecked")
    List<PendingSector>[] sectorsByTile = new List[totalTiles];

    float[] finalVerts = meshVertsArr;
    int[] finalTris = meshTrisArr;
    byte[] finalWalk = meshWalkArr;

    IntStream.range(0, totalChunks).parallel().forEach(chunkIdx -> {
      int cx = chunkIdx % chunksPerSide;
      int cy = chunkIdx / chunksPerSide;
      IntList bin = chunkTriBins[chunkIdx];
      chunkTriBins[chunkIdx] = null; // release bin reference immediately
      boolean hasMeshes = bin != null && bin.size() > 0;
      if (!hasMeshes && !hasTerrain) {
        return;
      }
      if (!hasMeshes) {
        extractPureTerrainChunk(level.terrain, cx, cy, tiles, mapCells, sectorsByTile);
      } else {
        extractVoxelizedChunk(level.terrain, hasTerrain, finalVerts, finalTris, finalWalk, bin, cx, cy, tiles, mapCells, sectorsByTile);
      }
    });

    // Release heavy static mesh buffers before pruning and finalizing sectors
    meshVertsArr = null;
    meshTrisArr = null;
    meshWalkArr = null;

    // 4. Collect all packed sectors in deterministic tile order
    List<PendingSector> pendingSectors = new ArrayList<>();
    for (int tileIdx = 0; tileIdx < totalTiles; tileIdx++) {
      List<PendingSector> built = sectorsByTile[tileIdx];
      if (built != null && !built.isEmpty()) {
        pendingSectors.addAll(built);
      }
    }

    if (pendingSectors.isEmpty()) {
      return null;
    }

    // 4b. Prune unreachable components (BFS from real spawn/portal/teleport seeds when available, else tiny-island pruning)
    if (seeds != null && !seeds.isEmpty()) {
      pendingSectors = pruneBySeedsOrFallback(level.levelId, pendingSectors, sectorsByTile, tiles, mapCells, seeds);
    } else {
      pendingSectors = pruneTinyComponents(pendingSectors, sectorsByTile, tiles, mapCells);
    }
    if (pendingSectors.isEmpty()) {
      return null;
    }

    // Sort sectors strictly by NavigationModel.key(tileX, tileY, layer)
    pendingSectors.sort(Comparator.comparingLong(s -> BanvCodec.sectorKey(s.tileX, s.tileY, s.layer)));

    // Assign contiguous firstNodeId across all sorted sectors
    long totalNodesLong = 0;
    for (PendingSector ps : pendingSectors) {
      ps.firstNodeId = (int) totalNodesLong;
      totalNodesLong += ps.size;
      if (totalNodesLong > Integer.MAX_VALUE) {
        throw new IllegalStateException("Map " + level.levelId + " exceeds Integer.MAX_VALUE navigation nodes");
      }
    }
    int nodeCount = (int) totalNodesLong;

    // 5. Wire all intra-sector and cross-sector cardinal links + finalize SectorData records
    List<BanvCodec.SectorData> finalSectors = new ArrayList<>(pendingSectors.size());
    for (PendingSector ps : pendingSectors) {
      finalSectors.add(finalizeSector(ps, sectorsByTile, tiles, mapCells));
    }

    // 6. Bake dynamic despawnable blocked-node masks (type:id -> sorted int[])
    List<BanvCodec.BlockedEntry> blockedEntries = bakeBlockedNodes(dynamicObstacles, sectorsByTile, tiles, mapCells);

    // 7. Compute deterministic 64-bit fingerprint
    long fingerprint = computeFingerprint(level.levelId, tiles, finalSectors.size(), nodeCount, blockedEntries.size());
    return new BanvCodec.BanvContainer(tiles, fingerprint, nodeCount, finalSectors, blockedEntries);
  }

  private static int computeTiles(LevelData level, FloatList staticVerts) {
    int worldSize = level.worldSize;
    if (worldSize <= 0 && level.terrain != null && level.terrain.heightmapXSize > 0 && level.terrain.heightmapUnitSize > 0) {
      worldSize = Math.max(level.terrain.heightmapXSize, level.terrain.heightmapYSize) * level.terrain.heightmapUnitSize;
    }
    if (worldSize <= 0) {
      float maxCoord = 0f;
      int n = staticVerts.size();
      for (int i = 0; i < n; i += 3) {
        float x = staticVerts.get(i);
        float y = staticVerts.get(i + 2); // Recast Z = Aion Y
        if (x > maxCoord) maxCoord = x;
        if (y > maxCoord) maxCoord = y;
      }
      worldSize = (int) Math.ceil(maxCoord);
    }
    int tiles = (worldSize + (int) SECTOR_SIZE - 1) / (int) SECTOR_SIZE;
    return Math.max(1, Math.min(1024, tiles));
  }

  private static void collectStaticAndDynamicMeshes(
      LevelData level,
      Map<String, List<MeshData>> availableMeshes,
      Predicate<String> shouldSkipMesh,
      FloatList staticVerts,
      IntList staticTris,
      ByteList staticWalkable,
      List<DespawnableObstacle> dynamicObstacles) {

    // Brushes
    if (level.brushMeshData != null) {
      for (BrushEntry entry : level.brushMeshData.brushEntries) {
        String meshFileName = level.brushMeshData.meshFileNames.get(entry.meshIndex);
        if (shouldSkipMesh.test(meshFileName)) {
          continue;
        }
        List<MeshData> meshes = availableMeshes.get(meshFileName);
        if (meshes == null) {
          continue;
        }
        float[] m = entry.matrix;
        byte typeId = entry.type.getId();
        if (typeId == EntryType.NONE.getId()) {
          appendStaticBrushMeshes(meshes, m, staticVerts, staticTris, staticWalkable);
        } else if (isDynamicBlockedType(typeId) && entry.eventType != 0) {
          appendDynamicBrushMeshes(meshes, m, typeId, (short) entry.eventType, dynamicObstacles);
        }
      }
    }

    // Vegetation / Objects (always EntryType.NONE)
    if (level.objectMeshData != null) {
      for (ObjectEntry entry : level.objectMeshData.objectEntries) {
        String meshFileName = level.objectMeshData.meshFiles.get(entry.meshIndex);
        if (shouldSkipMesh.test(meshFileName)) {
          continue;
        }
        List<MeshData> meshes = availableMeshes.get(meshFileName);
        if (meshes == null) {
          continue;
        }
        Matrix4f rot = Matrix4f.createRotationMatrix(entry.rotX, entry.rotY, entry.rotZ);
        appendStaticEntityMeshes(meshes, rot, entry.x, entry.y, entry.z, entry.scale, entry.scale, entry.scale,
            staticVerts, staticTris, staticWalkable);
      }
    }

    // Mission Entities
    if (level.entityEntries != null) {
      for (EntityEntry entry : level.entityEntries) {
        if (entry instanceof HouseEntry houseEntry) {
          Matrix4f rot = houseEntry.getMatrix();
          for (String mesh : houseEntry.meshes) {
            if (shouldSkipMesh.test(mesh)) {
              continue;
            }
            List<MeshData> meshes = availableMeshes.get(mesh);
            if (meshes == null) {
              continue;
            }
            boolean isHouseDoor = mesh.equalsIgnoreCase(houseEntry.mesh);
            if (isHouseDoor) {
              if (houseEntry.address > 0) {
                appendDynamicEntityMeshes(meshes, rot, houseEntry.pos, houseEntry.scale,
                    EntryType.HOUSE_DOOR.getId(), houseEntry.address, dynamicObstacles);
              }
            } else {
              appendStaticEntityMeshes(meshes, rot, houseEntry.pos.x, houseEntry.pos.y, houseEntry.pos.z,
                  houseEntry.scale.x, houseEntry.scale.y, houseEntry.scale.z, staticVerts, staticTris, staticWalkable);
            }
          }
        } else {
          String meshKey = entry instanceof DoorEntry doorEntry ? entry.mesh + doorEntry.suffix : entry.mesh;
          if (shouldSkipMesh.test(entry.mesh) || (!meshKey.equals(entry.mesh) && shouldSkipMesh.test(meshKey))) {
            continue;
          }
          List<MeshData> meshes = availableMeshes.get(meshKey);
          if (meshes == null) {
            continue;
          }
          byte typeId = entry.type.getId();
          Matrix4f rot = entry.getMatrix();
          if (typeId == EntryType.NONE.getId() || typeId == EntryType.TOWN.getId() || typeId == EntryType.HOUSE.getId()) {
            appendStaticEntityMeshes(meshes, rot, entry.pos.x, entry.pos.y, entry.pos.z,
                entry.scale.x, entry.scale.y, entry.scale.z, staticVerts, staticTris, staticWalkable);
          } else if (isDynamicBlockedType(typeId) && entry.entityId != 0) {
            appendDynamicEntityMeshes(meshes, rot, entry.pos, entry.scale, typeId, (short) entry.entityId, dynamicObstacles);
          }
        }
      }
    }
  }

  private static boolean isDynamicBlockedType(byte typeId) {
    return typeId == EntryType.EVENT.getId()
        || typeId == EntryType.PLACEABLE.getId()
        || typeId == EntryType.HOUSE_DOOR.getId()
        || typeId == EntryType.DOOR.getId()
        || typeId == EntryType.DOOR2.getId();
  }

  private static boolean isShieldMesh(List<MeshData> meshes) {
    for (MeshData m : meshes) {
      if (m.materialId == 11) {
        return true;
      }
    }
    return false;
  }

  private static void appendStaticBrushMeshes(
      List<MeshData> meshes,
      float[] matrix,
      FloatList verts,
      IntList tris,
      ByteList walkable) {
    for (MeshData mesh : meshes) {
      if (mesh.materialId == 11 || (mesh.collisionIntention & STATIC_NAV_MASK) == 0) {
        continue;
      }
      byte isWalk = (mesh.collisionIntention & WALKABLE_SURFACE_MASK) != 0 ? (byte) 1 : (byte) 0;
      int vStart = verts.size() / 3;
      for (Vector3 v : mesh.vertices) {
        float wx = matrix[0] * v.x + matrix[1] * v.y + matrix[2] * v.z + matrix[3];
        float wy = matrix[4] * v.x + matrix[5] * v.y + matrix[6] * v.z + matrix[7];
        float wz = matrix[8] * v.x + matrix[9] * v.y + matrix[10] * v.z + matrix[11];
        verts.add(wx);
        verts.add(wz); // Recast Y = Aion Z
        verts.add(wy); // Recast Z = Aion Y
      }
      addOrientedTriangles(verts, vStart, mesh.faces, isWalk, tris, walkable);
    }
  }

  private static void appendStaticEntityMeshes(
      List<MeshData> meshes,
      Matrix4f m,
      float px, float py, float pz,
      float sx, float sy, float sz,
      FloatList verts,
      IntList tris,
      ByteList walkable) {
    for (MeshData mesh : meshes) {
      if (mesh.materialId == 11 || (mesh.collisionIntention & STATIC_NAV_MASK) == 0) {
        continue;
      }
      byte isWalk = (mesh.collisionIntention & WALKABLE_SURFACE_MASK) != 0 ? (byte) 1 : (byte) 0;
      int vStart = verts.size() / 3;
      for (Vector3 v : mesh.vertices) {
        float vx = v.x * sx;
        float vy = v.y * sy;
        float vz = v.z * sz;
        float wx = m.m11 * vx + m.m21 * vy + m.m31 * vz + px;
        float wy = m.m12 * vx + m.m22 * vy + m.m32 * vz + py;
        float wz = m.m13 * vx + m.m23 * vy + m.m33 * vz + pz;
        verts.add(wx);
        verts.add(wz);
        verts.add(wy);
      }
      addOrientedTriangles(verts, vStart, mesh.faces, isWalk, tris, walkable);
    }
  }

  /**
   * Ensures every static mesh triangle has {@code normal.y >= 0} in Recast space so that two-sided Aion
   * collision meshes remain walkable even after {@link MeshData#sort()} normalizes face vertex order.
   */
  private static void addOrientedTriangles(
      FloatList verts,
      int vStart,
      List<MeshFace> faces,
      byte isWalk,
      IntList tris,
      ByteList walkable) {
    for (MeshFace f : faces) {
      int i0 = vStart + f.v0;
      int i1 = vStart + f.v1;
      int i2 = vStart + f.v2;
      float ax = verts.get(i0 * 3), az = verts.get(i0 * 3 + 2);
      float bx = verts.get(i1 * 3), bz = verts.get(i1 * 3 + 2);
      float cx = verts.get(i2 * 3), cz = verts.get(i2 * 3 + 2);
      // Y-component of (B - A) x (C - A) in Recast (X, Y, Z): (bz - az)*(cx - ax) - (bx - ax)*(cz - az)
      float ny = (bz - az) * (cx - ax) - (bx - ax) * (cz - az);
      if (ny < 0f) {
        tris.add(i0);
        tris.add(i2);
        tris.add(i1);
      } else {
        tris.add(i0);
        tris.add(i1);
        tris.add(i2);
      }
      walkable.add(isWalk);
    }
  }

  private static void appendDynamicBrushMeshes(
      List<MeshData> meshes,
      float[] matrix,
      byte typeId,
      short id,
      List<DespawnableObstacle> out) {
    if (isShieldMesh(meshes)) {
      return;
    }
    FloatList triCoords = new FloatList(256);
    float minX = Float.POSITIVE_INFINITY, minY = Float.POSITIVE_INFINITY, minZ = Float.POSITIVE_INFINITY;
    float maxX = Float.NEGATIVE_INFINITY, maxY = Float.NEGATIVE_INFINITY, maxZ = Float.NEGATIVE_INFINITY;
    for (MeshData mesh : meshes) {
      if ((mesh.collisionIntention & DYNAMIC_BLOCK_MASK) == 0) {
        continue;
      }
      float[] tv = new float[mesh.vertices.size() * 3];
      for (int i = 0; i < mesh.vertices.size(); i++) {
        Vector3 v = mesh.vertices.get(i);
        float wx = matrix[0] * v.x + matrix[1] * v.y + matrix[2] * v.z + matrix[3];
        float wy = matrix[4] * v.x + matrix[5] * v.y + matrix[6] * v.z + matrix[7];
        float wz = matrix[8] * v.x + matrix[9] * v.y + matrix[10] * v.z + matrix[11];
        tv[i * 3] = wx; tv[i * 3 + 1] = wy; tv[i * 3 + 2] = wz;
        if (wx < minX) minX = wx; if (wx > maxX) maxX = wx;
        if (wy < minY) minY = wy; if (wy > maxY) maxY = wy;
        if (wz < minZ) minZ = wz; if (wz > maxZ) maxZ = wz;
      }
      for (MeshFace f : mesh.faces) {
        triCoords.add(tv[f.v0 * 3]); triCoords.add(tv[f.v0 * 3 + 1]); triCoords.add(tv[f.v0 * 3 + 2]);
        triCoords.add(tv[f.v1 * 3]); triCoords.add(tv[f.v1 * 3 + 1]); triCoords.add(tv[f.v1 * 3 + 2]);
        triCoords.add(tv[f.v2 * 3]); triCoords.add(tv[f.v2 * 3 + 1]); triCoords.add(tv[f.v2 * 3 + 2]);
      }
    }
    if (triCoords.size() > 0) {
      out.add(new DespawnableObstacle(typeId, id, minX, minY, minZ, maxX, maxY, maxZ, triCoords.toArray()));
    }
  }

  private static void appendDynamicEntityMeshes(
      List<MeshData> meshes,
      Matrix4f m,
      Vector3 pos,
      Vector3 scale,
      byte typeId,
      short id,
      List<DespawnableObstacle> out) {
    if (isShieldMesh(meshes)) {
      return;
    }
    FloatList triCoords = new FloatList(256);
    float minX = Float.POSITIVE_INFINITY, minY = Float.POSITIVE_INFINITY, minZ = Float.POSITIVE_INFINITY;
    float maxX = Float.NEGATIVE_INFINITY, maxY = Float.NEGATIVE_INFINITY, maxZ = Float.NEGATIVE_INFINITY;
    for (MeshData mesh : meshes) {
      if ((mesh.collisionIntention & DYNAMIC_BLOCK_MASK) == 0) {
        continue;
      }
      float[] tv = new float[mesh.vertices.size() * 3];
      for (int i = 0; i < mesh.vertices.size(); i++) {
        Vector3 v = mesh.vertices.get(i);
        float vx = v.x * scale.x;
        float vy = v.y * scale.y;
        float vz = v.z * scale.z;
        float wx = m.m11 * vx + m.m21 * vy + m.m31 * vz + pos.x;
        float wy = m.m12 * vx + m.m22 * vy + m.m32 * vz + pos.y;
        float wz = m.m13 * vx + m.m23 * vy + m.m33 * vz + pos.z;
        tv[i * 3] = wx; tv[i * 3 + 1] = wy; tv[i * 3 + 2] = wz;
        if (wx < minX) minX = wx; if (wx > maxX) maxX = wx;
        if (wy < minY) minY = wy; if (wy > maxY) maxY = wy;
        if (wz < minZ) minZ = wz; if (wz > maxZ) maxZ = wz;
      }
      for (MeshFace f : mesh.faces) {
        triCoords.add(tv[f.v0 * 3]); triCoords.add(tv[f.v0 * 3 + 1]); triCoords.add(tv[f.v0 * 3 + 2]);
        triCoords.add(tv[f.v1 * 3]); triCoords.add(tv[f.v1 * 3 + 1]); triCoords.add(tv[f.v1 * 3 + 2]);
        triCoords.add(tv[f.v2 * 3]); triCoords.add(tv[f.v2 * 3 + 1]); triCoords.add(tv[f.v2 * 3 + 2]);
      }
    }
    if (triCoords.size() > 0) {
      out.add(new DespawnableObstacle(typeId, id, minX, minY, minZ, maxX, maxY, maxZ, triCoords.toArray()));
    }
  }

  private static IntList[] binTrianglesToChunks(float[] verts, int[] tris, int chunksPerSide, int tiles) {
    IntList[] bins = new IntList[chunksPerSide * chunksPerSide];
    float pad = BORDER_CELLS * CELL_SIZE;
    float mapMax = tiles * SECTOR_SIZE;
    int triCount = tris.length / 3;
    for (int t = 0; t < triCount; t++) {
      int v0 = tris[t * 3] * 3;
      int v1 = tris[t * 3 + 1] * 3;
      int v2 = tris[t * 3 + 2] * 3;
      float xMin = Math.min(verts[v0], Math.min(verts[v1], verts[v2])) - pad;
      float xMax = Math.max(verts[v0], Math.max(verts[v1], verts[v2])) + pad;
      float yMin = Math.min(verts[v0 + 2], Math.min(verts[v1 + 2], verts[v2 + 2])) - pad;
      float yMax = Math.max(verts[v0 + 2], Math.max(verts[v1 + 2], verts[v2 + 2])) + pad;
      if (xMax < 0f || yMax < 0f || xMin >= mapMax || yMin >= mapMax) {
        continue;
      }
      int minCX = Math.max(0, Math.min(chunksPerSide - 1, (int) Math.floor(xMin / CHUNK_METRES)));
      int maxCX = Math.max(0, Math.min(chunksPerSide - 1, (int) Math.floor(xMax / CHUNK_METRES)));
      int minCY = Math.max(0, Math.min(chunksPerSide - 1, (int) Math.floor(yMin / CHUNK_METRES)));
      int maxCY = Math.max(0, Math.min(chunksPerSide - 1, (int) Math.floor(yMax / CHUNK_METRES)));
      for (int cy = minCY; cy <= maxCY; cy++) {
        for (int cx = minCX; cx <= maxCX; cx++) {
          int idx = cy * chunksPerSide + cx;
          if (bins[idx] == null) {
            bins[idx] = new IntList(128);
          }
          bins[idx].add(t);
        }
      }
    }
    return bins;
  }

  /**
   * Fast path for pure-terrain macro-chunks with zero overlapping static meshes.
   * Evaluates exact {@link Terrain#getBilinearZAt(float, float)} heights and terrain slope directly.
   */
  private static void extractPureTerrainChunk(
      Terrain terrain,
      int chunkX,
      int chunkY,
      int tiles,
      int mapCells,
      List<PendingSector>[] sectorsByTile) {
    int startTX = chunkX * CHUNK_SECTORS;
    int endTX = Math.min(tiles, startTX + CHUNK_SECTORS);
    int startTY = chunkY * CHUNK_SECTORS;
    int endTY = Math.min(tiles, startTY + CHUNK_SECTORS);

    for (int ty = startTY; ty < endTY; ty++) {
      for (int tx = startTX; tx < endTX; tx++) {
        RawSpan[] grid = new RawSpan[BanvCodec.CELLS_PER_SECTOR];
        int count = 0;
        int baseCX = tx * BanvCodec.CELLS_PER_SIDE;
        int baseCY = ty * BanvCodec.CELLS_PER_SIDE;

        for (int ly = 0; ly < BanvCodec.CELLS_PER_SIDE; ly++) {
          int cellY = baseCY + ly;
          if (cellY >= mapCells) continue;
          float wy = cellY * CELL_SIZE + CELL_SIZE * 0.5f;
          for (int lx = 0; lx < BanvCodec.CELLS_PER_SIDE; lx++) {
            int cellX = baseCX + lx;
            if (cellX >= mapCells) continue;
            float wx = cellX * CELL_SIZE + CELL_SIZE * 0.5f;
            float z = terrain.getBilinearZAt(wx, wy);
            if (!Float.isFinite(z)) {
              continue;
            }
            if (!isTerrainCellWalkable(terrain, wx, wy)) {
              continue;
            }
            grid[ly * BanvCodec.CELLS_PER_SIDE + lx] = new RawSpan(BanvCodec.NODE_TERRAIN, z, true);
            count++;
          }
        }
        if (count > 0) {
          int kind = (count == BanvCodec.CELLS_PER_SECTOR) ? BanvCodec.KIND_UNIFORM
              : (count >= DENSE_MIN_WALKABLE_CELLS ? BanvCodec.KIND_DENSE : BanvCodec.KIND_SPARSE);
          sectorsByTile[ty * tiles + tx] = Collections.singletonList(new PendingSector(tx, ty, 0, kind, grid, count));
        }
      }
    }
  }

  private static boolean isTerrainCellWalkable(Terrain terrain, float wx, float wy) {
    // Check slope across the enclosing 2m terrain triangle (maxZ - minZ <= 2.38m corresponds to <= 50 deg)
    int unit = terrain.heightmapUnitSize;
    int gx = (int) (wx / unit);
    int gy = (int) (wy / unit);
    if (gx < 0 || gy < 0 || gx >= terrain.heightmapXSize || gy >= terrain.heightmapYSize) {
      return false;
    }
    float z00 = sampleTerrainVertex(terrain, gx, gy);
    float z01 = sampleTerrainVertex(terrain, gx, gy + 1);
    float z10 = sampleTerrainVertex(terrain, gx + 1, gy);
    float z11 = sampleTerrainVertex(terrain, gx + 1, gy + 1);
    if (!Float.isFinite(z00) || !Float.isFinite(z01) || !Float.isFinite(z10) || !Float.isFinite(z11)) {
      return false;
    }
    float minZ = Math.min(Math.min(z00, z01), Math.min(z10, z11));
    float maxZ = Math.max(Math.max(z00, z01), Math.max(z10, z11));
    // tan(50 deg) * unitSize (~2.38 m for 2 m grid)
    return (maxZ - minZ) <= unit * 1.192f;
  }

  private static float sampleTerrainVertex(Terrain terrain, int xIndex, int yIndex) {
    if (xIndex < 0 || yIndex < 0 || xIndex > terrain.heightmapXSize || yIndex > terrain.heightmapYSize) {
      return Float.NaN;
    }
    if (xIndex == 0 || yIndex == 0 || xIndex == terrain.heightmapXSize || yIndex == terrain.heightmapYSize) {
      return 0f;
    }
    short raw = terrain.heightmap.get(yIndex + xIndex * terrain.heightmapYSize);
    return raw == -1 ? Float.NaN : (Short.toUnsignedInt(raw) & 0xFFFC) * 2048f / 65536.0f;
  }

  /**
   * Voxelizes one {@code 8 x 8} sector macro-chunk ({@code 128 m x 128 m} + {@code 2 m} border) using Recast4j's
   * {@link Heightfield} and {@link CompactHeightfield} at exact {@code 0.5 m} BANV cell alignment.
   */
  private static void extractVoxelizedChunk(
      Terrain terrain,
      boolean hasTerrain,
      float[] srcVerts,
      int[] srcTris,
      byte[] srcWalkable,
      IntList bin,
      int chunkX,
      int chunkY,
      int tiles,
      int mapCells,
      List<PendingSector>[] sectorsByTile) {
    int startTX = chunkX * CHUNK_SECTORS;
    int endTX = Math.min(tiles, startTX + CHUNK_SECTORS);
    int startTY = chunkY * CHUNK_SECTORS;
    int endTY = Math.min(tiles, startTY + CHUNK_SECTORS);

    int chunkCellsX = (endTX - startTX) * BanvCodec.CELLS_PER_SIDE;
    int chunkCellsY = (endTY - startTY) * BanvCodec.CELLS_PER_SIDE;
    if (chunkCellsX <= 0 || chunkCellsY <= 0) {
      return;
    }

    float minX = startTX * SECTOR_SIZE - BORDER_CELLS * CELL_SIZE;
    float maxX = endTX * SECTOR_SIZE + BORDER_CELLS * CELL_SIZE;
    float minY = startTY * SECTOR_SIZE - BORDER_CELLS * CELL_SIZE;
    float maxY = endTY * SECTOR_SIZE + BORDER_CELLS * CELL_SIZE;

    // Collect local clipped static mesh triangles + local terrain triangles
    int binSize = bin.size();
    FloatList localVerts = new FloatList(Math.max(1024, binSize * 9));
    IntList localTris = new IntList(Math.max(512, binSize * 3));
    IntList localAreas = new IntList(Math.max(256, binSize));

    float minZ = Float.POSITIVE_INFINITY;
    float maxZ = Float.NEGATIVE_INFINITY;

    // 1. Add static mesh triangles overlapping this chunk
    for (int i = 0; i < binSize; i++) {
      int t = bin.get(i);
      int i0 = srcTris[t * 3] * 3;
      int i1 = srcTris[t * 3 + 1] * 3;
      int i2 = srcTris[t * 3 + 2] * 3;
      float x0 = srcVerts[i0], y0 = srcVerts[i0 + 1], z0 = srcVerts[i0 + 2];
      float x1 = srcVerts[i1], y1 = srcVerts[i1 + 1], z1 = srcVerts[i1 + 2];
      float x2 = srcVerts[i2], y2 = srcVerts[i2 + 1], z2 = srcVerts[i2 + 2];
      if (Math.max(x0, Math.max(x1, x2)) < minX || Math.min(x0, Math.min(x1, x2)) > maxX
          || Math.max(z0, Math.max(z1, z2)) < minY || Math.min(z0, Math.min(z1, z2)) > maxY) {
        continue;
      }
      int baseV = localVerts.size() / 3;
      localVerts.add(x0); localVerts.add(y0); localVerts.add(z0);
      localVerts.add(x1); localVerts.add(y1); localVerts.add(z1);
      localVerts.add(x2); localVerts.add(y2); localVerts.add(z2);
      localTris.add(baseV); localTris.add(baseV + 1); localTris.add(baseV + 2);

      int area = 0;
      if (srcWalkable[t] != 0) {
        // Compute normal in Recast space (Y is up)
        float e1x = x1 - x0, e1y = y1 - y0, e1z = z1 - z0;
        float e2x = x2 - x0, e2y = y2 - y0, e2z = z2 - z0;
        float nx = e1y * e2z - e1z * e2y;
        float ny = e1z * e2x - e1x * e2z;
        float nz = e1x * e2y - e1y * e2x;
        float lenSq = nx * nx + ny * ny + nz * nz;
        if (lenSq > 1e-12f && ny > 0f && (ny * ny) >= (COS_MAX_SLOPE * COS_MAX_SLOPE) * lenSq) {
          area = WALKABLE_AREA;
        }
      }
      localAreas.add(area);

      float triMinY = Math.min(y0, Math.min(y1, y2));
      float triMaxY = Math.max(y0, Math.max(y1, y2));
      if (triMinY < minZ) minZ = triMinY;
      if (triMaxY > maxZ) maxZ = triMaxY;
    }

    // 2. Add local terrain triangles covering [minX..maxX, minY..maxY]
    if (hasTerrain) {
      int unit = terrain.heightmapUnitSize;
      int gxMin = Math.max(0, (int) Math.floor(minX / unit));
      int gxMax = Math.min(terrain.heightmapXSize - 1, (int) Math.ceil(maxX / unit));
      int gyMin = Math.max(0, (int) Math.floor(minY / unit));
      int gyMax = Math.min(terrain.heightmapYSize - 1, (int) Math.ceil(maxY / unit));
      if (gxMax >= gxMin && gyMax >= gyMin) {
        int gw = gxMax - gxMin + 2;
        int gh = gyMax - gyMin + 2;
        int[] vGrid = new int[gw * gh];
        Arrays.fill(vGrid, -1);
        for (int gx = gxMin; gx <= gxMax + 1; gx++) {
          for (int gy = gyMin; gy <= gyMax + 1; gy++) {
            float tz = sampleTerrainVertex(terrain, gx, gy);
            if (!Float.isFinite(tz)) {
              continue;
            }
            int vIdx = localVerts.size() / 3;
            vGrid[(gx - gxMin) * gh + (gy - gyMin)] = vIdx;
            localVerts.add(gx * unit);
            localVerts.add(tz); // Recast Y = height
            localVerts.add(gy * unit); // Recast Z = Aion Y
            if (tz < minZ) minZ = tz;
            if (tz > maxZ) maxZ = tz;
          }
        }
        float maxSlopeZDiff = unit * 1.192f;
        for (int gx = gxMin; gx <= gxMax; gx++) {
          for (int gy = gyMin; gy <= gyMax; gy++) {
            int i00 = vGrid[(gx - gxMin) * gh + (gy - gyMin)];
            int i01 = vGrid[(gx - gxMin) * gh + (gy + 1 - gyMin)];
            int i10 = vGrid[(gx + 1 - gxMin) * gh + (gy - gyMin)];
            int i11 = vGrid[(gx + 1 - gxMin) * gh + (gy + 1 - gyMin)];
            if (i00 != -1 && i01 != -1 && i10 != -1) {
              float z0 = localVerts.get(i00 * 3 + 1);
              float z1 = localVerts.get(i01 * 3 + 1);
              float z2 = localVerts.get(i10 * 3 + 1);
              int area = (Math.max(z0, Math.max(z1, z2)) - Math.min(z0, Math.min(z1, z2)) <= maxSlopeZDiff) ? WALKABLE_AREA : 0;
              localTris.add(i00); localTris.add(i01); localTris.add(i10);
              localAreas.add(area);
            }
            if (i11 != -1 && i01 != -1 && i10 != -1) {
              float z0 = localVerts.get(i11 * 3 + 1);
              float z1 = localVerts.get(i10 * 3 + 1);
              float z2 = localVerts.get(i01 * 3 + 1);
              int area = (Math.max(z0, Math.max(z1, z2)) - Math.min(z0, Math.min(z1, z2)) <= maxSlopeZDiff) ? WALKABLE_AREA : 0;
              localTris.add(i11); localTris.add(i10); localTris.add(i01);
              localAreas.add(area);
            }
          }
        }
      }
    }

    int numTris = localAreas.size();
    if (numTris == 0 || !Float.isFinite(minZ)) {
      return;
    }

    // Pad vertical bounds slightly and ensure ch stays within Recast's 20-bit span height
    float bminY = (float) Math.floor(minZ) - 1.0f;
    float bmaxY = (float) Math.ceil(maxZ) + AGENT_HEIGHT + 2.0f;
    float ch = VOXEL_HEIGHT;
    if ((bmaxY - bminY) / ch > 900_000f) {
      ch = (bmaxY - bminY) / 900_000f;
    }

    int hfWidth = chunkCellsX + 2 * BORDER_CELLS;
    int hfHeight = chunkCellsY + 2 * BORDER_CELLS;
    float[] bmin = { minX, bminY, minY };
    float[] bmax = { maxX, bmaxY, maxY };

    int walkableHeight = Math.max(1, (int) Math.ceil(AGENT_HEIGHT / ch));
    int walkableClimb = Math.max(1, (int) Math.floor(AGENT_MAX_CLIMB / ch));

    Telemetry ctx = new Telemetry();
    Heightfield hf = new Heightfield(hfWidth, hfHeight, bmin, bmax, CELL_SIZE, ch, BORDER_CELLS);
    RecastRasterization.rasterizeTriangles(hf, localVerts.toArray(), localTris.toArray(), localAreas.toArray(), numTris, walkableClimb, ctx);
    localVerts = null;
    localTris = null;
    localAreas = null;

    RecastFilter.filterLowHangingWalkableObstacles(ctx, walkableClimb, hf);
    RecastFilter.filterLedgeSpans(ctx, walkableHeight, walkableClimb, hf);
    RecastFilter.filterWalkableLowHeightSpans(ctx, walkableHeight, hf);

    CompactHeightfield chf = RecastCompact.buildCompactHeightfield(ctx, walkableHeight, walkableClimb, hf);
    hf = null; // release solid heightfield immediately

    // Extract interior walkable spans into tileColumns
    int baseChunkCellX = startTX * BanvCodec.CELLS_PER_SIDE;
    int baseChunkCellY = startTY * BanvCodec.CELLS_PER_SIDE;

    for (int ty = startTY; ty < endTY; ty++) {
      for (int tx = startTX; tx < endTX; tx++) {
        @SuppressWarnings("unchecked")
        List<RawSpan>[] cols = new List[BanvCodec.CELLS_PER_SECTOR];
        boolean any = false;

        int tileBaseCX = tx * BanvCodec.CELLS_PER_SIDE;
        int tileBaseCY = ty * BanvCodec.CELLS_PER_SIDE;

        for (int ly = 0; ly < BanvCodec.CELLS_PER_SIDE; ly++) {
          int cellY = tileBaseCY + ly;
          if (cellY >= mapCells) continue;
          int hz = (cellY - baseChunkCellY) + BORDER_CELLS;
          float wy = cellY * CELL_SIZE + CELL_SIZE * 0.5f;

          for (int lx = 0; lx < BanvCodec.CELLS_PER_SIDE; lx++) {
            int cellX = tileBaseCX + lx;
            if (cellX >= mapCells) continue;
            int hx = (cellX - baseChunkCellX) + BORDER_CELLS;
            CompactCell cell = chf.cells[hx + hz * chf.width];
            if (cell == null || cell.count == 0) {
              continue;
            }

            float wx = cellX * CELL_SIZE + CELL_SIZE * 0.5f;
            float terrainZ = hasTerrain ? terrain.getBilinearZAt(wx, wy) : Float.NaN;

            // Collect walkable spans in this column
            List<RawSpan> colSpans = null;
            int bestTerrainSpanIdx = -1;
            float bestTerrainDiff = TERRAIN_SNAP_TOLERANCE;

            for (int si = cell.index, end = cell.index + cell.count; si < end; si++) {
              if (chf.areas[si] == 0) {
                continue;
              }
              CompactSpan sp = chf.spans[si];
              float rawZ = chf.bmin[1] + sp.y * chf.ch;
              float snappedExactZ = Math.round(rawZ * 100f) / 100f;
              RawSpan rs = new RawSpan(BanvCodec.NODE_EXACT, snappedExactZ, false);

              // Capture Recast cardinal connection target heights for intra-chunk neighbors
              for (int d = 0; d < 4; d++) {
                int rDir = BANV_TO_RECAST_DIR[d];
                int con = (sp.con >> (rDir * 6)) & 0x3F;
                if (con == RecastConstants.RC_NOT_CONNECTED) {
                  rs.conTargetZ[d] = Float.NaN;
                } else {
                  int nhx = hx + DX[d];
                  int nhz = hz + DY[d];
                  if (nhx >= 0 && nhz >= 0 && nhx < chf.width && nhz < chf.height) {
                    CompactCell nCell = chf.cells[nhx + nhz * chf.width];
                    int nSpanIdx = nCell.index + con;
                    if (nSpanIdx >= nCell.index && nSpanIdx < nCell.index + nCell.count && chf.areas[nSpanIdx] != 0) {
                      rs.conTargetZ[d] = chf.bmin[1] + chf.spans[nSpanIdx].y * chf.ch;
                    } else {
                      rs.conTargetZ[d] = Float.NaN;
                    }
                  } else {
                    rs.conTargetZ[d] = Float.NaN;
                  }
                }
              }

              // Mark chunk-boundary directions so cross-chunk stitching resolves them against the neighboring chunk
              if (hx == BORDER_CELLS) rs.chunkBoundaryMask |= (1 << 2);
              if (hx == BORDER_CELLS + chunkCellsX - 1) rs.chunkBoundaryMask |= (1 << 0);
              if (hz == BORDER_CELLS) rs.chunkBoundaryMask |= (1 << 3);
              if (hz == BORDER_CELLS + chunkCellsY - 1) rs.chunkBoundaryMask |= (1 << 1);

              if (colSpans == null) {
                colSpans = new ArrayList<>(cell.count);
              }
              if (Float.isFinite(terrainZ)) {
                float diff = Math.abs(rawZ - terrainZ);
                if (diff <= bestTerrainDiff) {
                  bestTerrainDiff = diff;
                  bestTerrainSpanIdx = colSpans.size();
                }
              }
              colSpans.add(rs);
            }

            if (colSpans != null && !colSpans.isEmpty()) {
              if (bestTerrainSpanIdx >= 0) {
                RawSpan terrainSpan = colSpans.get(bestTerrainSpanIdx);
                terrainSpan.nodeType = BanvCodec.NODE_TERRAIN;
                terrainSpan.height = terrainZ;
              }
              cols[ly * BanvCodec.CELLS_PER_SIDE + lx] = colSpans;
              any = true;
            }
          }
        }

        if (any) {
          List<PendingSector> built = packTileIntoSectors(tx, ty, cols);
          if (!built.isEmpty()) {
            sectorsByTile[ty * tiles + tx] = built;
          }
        }
      }
    }
  }

  /**
   * Assigns columns inside one 16m x 16m tile to stacked layers (0..127) using 2D connected-component
   * layer packing so continuous surfaces (terrain, bridges, upper floors) remain on a single layer
   * instead of triggering unnecessary SPARSE promotions, then selects {@code UNIFORM}, {@code DENSE},
   * or {@code SPARSE} per layer.
   */
  private static List<PendingSector> packTileIntoSectors(int tileX, int tileY, List<RawSpan>[] cols) {
    // 1. Enumerate all spans inside this tile
    int totalSpans = 0;
    for (int c = 0; c < BanvCodec.CELLS_PER_SECTOR; c++) {
      List<RawSpan> col = cols[c];
      if (col != null) {
        totalSpans += col.size();
      }
    }
    if (totalSpans == 0) {
      return Collections.emptyList();
    }

    RawSpan[] spans = new RawSpan[totalSpans];
    short[] spanCell = new short[totalSpans];
    int[] colStart = new int[BanvCodec.CELLS_PER_SECTOR];
    int[] colEnd = new int[BanvCodec.CELLS_PER_SECTOR];
    int idx = 0;
    for (int c = 0; c < BanvCodec.CELLS_PER_SECTOR; c++) {
      colStart[c] = idx;
      List<RawSpan> col = cols[c];
      if (col != null) {
        for (int k = 0; k < col.size(); k++) {
          spans[idx] = col.get(k);
          spanCell[idx] = (short) c;
          idx++;
        }
      }
      colEnd[c] = idx;
    }

    // 2. Group spans into 2D connected components within this tile
    int[] compId = new int[totalSpans];
    Arrays.fill(compId, -1);
    int[] bfsQueue = new int[totalSpans];
    List<int[]> components = new ArrayList<>();
    IntList compTerrainCounts = new IntList(8);

    for (int start = 0; start < totalSpans; start++) {
      if (compId[start] != -1) {
        continue;
      }
      int cid = components.size();
      int head = 0, tail = 0;
      bfsQueue[tail++] = start;
      compId[start] = cid;
      int terrainCount = 0;

      while (head < tail) {
        int cur = bfsQueue[head++];
        RawSpan curSpan = spans[cur];
        if (curSpan.nodeType == BanvCodec.NODE_TERRAIN) {
          terrainCount++;
        }
        int cell = spanCell[cur] & 0xFFFF;
        int lx = cell % BanvCodec.CELLS_PER_SIDE;
        int ly = cell / BanvCodec.CELLS_PER_SIDE;

        for (int d = 0; d < 4; d++) {
          int nlx = lx + DX[d];
          int nly = ly + DY[d];
          if (nlx < 0 || nly < 0 || nlx >= BanvCodec.CELLS_PER_SIDE || nly >= BanvCodec.CELLS_PER_SIDE) {
            continue;
          }
          int nCell = nly * BanvCodec.CELLS_PER_SIDE + nlx;
          int opp = (d + 2) & 3;
          for (int nb = colStart[nCell], end = colEnd[nCell]; nb < end; nb++) {
            if (compId[nb] != -1) {
              continue;
            }
            RawSpan nbSpan = spans[nb];
            if (isSpanLinked(curSpan, nbSpan, d) || isSpanLinked(nbSpan, curSpan, opp)) {
              compId[nb] = cid;
              bfsQueue[tail++] = nb;
            }
          }
        }
      }
      components.add(Arrays.copyOf(bfsQueue, tail));
      compTerrainCounts.add(terrainCount);
    }

    // 3. Sort components: terrain-bearing components first, then largest component first
    Integer[] order = new Integer[components.size()];
    for (int i = 0; i < order.length; i++) {
      order[i] = i;
    }
    Arrays.sort(order, (a, b) -> {
      int ta = compTerrainCounts.get(a);
      int tb = compTerrainCounts.get(b);
      if ((ta > 0) != (tb > 0)) return ta > 0 ? -1 : 1;
      if (ta != tb) return Integer.compare(tb, ta);
      return Integer.compare(components.get(b).length, components.get(a).length);
    });

    // 4. Pack each component into the lowest layer with zero cell collisions
    List<RawSpan[]> layerGrids = new ArrayList<>(4);
    boolean[] seenCellInComp = new boolean[BanvCodec.CELLS_PER_SECTOR];

    for (int cid : order) {
      int[] members = components.get(cid);
      boolean selfOverlaps = false;
      for (int m : members) {
        int cell = spanCell[m] & 0xFFFF;
        if (seenCellInComp[cell]) {
          selfOverlaps = true;
          break;
        }
        seenCellInComp[cell] = true;
      }
      for (int m : members) {
        seenCellInComp[spanCell[m] & 0xFFFF] = false;
      }

      if (!selfOverlaps) {
        int chosenLayer = -1;
        for (int l = 0; l < layerGrids.size(); l++) {
          RawSpan[] g = layerGrids.get(l);
          boolean fits = true;
          for (int m : members) {
            if (g[spanCell[m] & 0xFFFF] != null) {
              fits = false;
              break;
            }
          }
          if (fits) {
            chosenLayer = l;
            break;
          }
        }
        if (chosenLayer < 0) {
          if (layerGrids.size() > BanvCodec.MAX_LAYER) {
            continue;
          }
          chosenLayer = layerGrids.size();
          layerGrids.add(new RawSpan[BanvCodec.CELLS_PER_SECTOR]);
        }
        RawSpan[] targetGrid = layerGrids.get(chosenLayer);
        for (int m : members) {
          targetGrid[spanCell[m] & 0xFFFF] = spans[m];
        }
      } else {
        // Rare self-overlapping component (e.g. tight spiral ramp inside one 16m tile):
        // assign each span sorted by terrain-first, ascending height to lowest available layer.
        Integer[] sorted = new Integer[members.length];
        for (int k = 0; k < members.length; k++) sorted[k] = members[k];
        Arrays.sort(sorted, (a, b) -> {
          RawSpan sa = spans[a], sb = spans[b];
          if (sa.nodeType == BanvCodec.NODE_TERRAIN && sb.nodeType != BanvCodec.NODE_TERRAIN) return -1;
          if (sb.nodeType == BanvCodec.NODE_TERRAIN && sa.nodeType != BanvCodec.NODE_TERRAIN) return 1;
          return Float.compare(sa.height, sb.height);
        });
        for (int m : sorted) {
          int cell = spanCell[m] & 0xFFFF;
          int chosenLayer = -1;
          for (int l = 0; l < layerGrids.size(); l++) {
            if (layerGrids.get(l)[cell] == null) {
              chosenLayer = l;
              break;
            }
          }
          if (chosenLayer < 0) {
            if (layerGrids.size() > BanvCodec.MAX_LAYER) {
              continue;
            }
            chosenLayer = layerGrids.size();
            layerGrids.add(new RawSpan[BanvCodec.CELLS_PER_SECTOR]);
          }
          layerGrids.get(chosenLayer)[cell] = spans[m];
        }
      }
    }

    // 5. Build PendingSector per populated layer
    List<PendingSector> result = new ArrayList<>(layerGrids.size());
    for (int layer = 0; layer < layerGrids.size(); layer++) {
      RawSpan[] grid = layerGrids.get(layer);
      int count = 0;
      boolean allTerrain = true;
      boolean allSameExact = true;
      int firstExactCm = Integer.MIN_VALUE;

      for (int c = 0; c < BanvCodec.CELLS_PER_SECTOR; c++) {
        RawSpan sp = grid[c];
        if (sp != null) {
          count++;
          if (sp.nodeType != BanvCodec.NODE_TERRAIN) {
            allTerrain = false;
            int cm = Math.round(sp.height * 100f);
            if (firstExactCm == Integer.MIN_VALUE) {
              firstExactCm = cm;
            } else if (cm != firstExactCm) {
              allSameExact = false;
            }
          } else {
            allSameExact = false;
          }
        }
      }

      if (count == 0) {
        continue;
      }

      int kind;
      if (count == BanvCodec.CELLS_PER_SECTOR && (allTerrain || allSameExact)) {
        kind = BanvCodec.KIND_UNIFORM;
      } else if (count >= DENSE_MIN_WALKABLE_CELLS) {
        kind = BanvCodec.KIND_DENSE;
      } else {
        kind = BanvCodec.KIND_SPARSE;
      }

      result.add(new PendingSector(tileX, tileY, layer, kind, grid, count));
    }

    // 6. Only promote layers that genuinely have an interior cross-layer link (e.g. spiral ramp)
    if (result.size() > 1) {
      for (int i = 0; i < result.size(); i++) {
        PendingSector ps = result.get(i);
        if (ps.kind == BanvCodec.KIND_SPARSE) {
          continue;
        }
        if (hasCrossLayerInteriorLink(ps, result)) {
          result.set(i, new PendingSector(ps.tileX, ps.tileY, ps.layer, BanvCodec.KIND_SPARSE, ps.grid, ps.walkableCount));
        }
      }
    }
    return result;
  }

  private static boolean hasCrossLayerInteriorLink(PendingSector ps, List<PendingSector> tileSectors) {
    for (int ly = 0; ly < BanvCodec.CELLS_PER_SIDE; ly++) {
      for (int lx = 0; lx < BanvCodec.CELLS_PER_SIDE; lx++) {
        int local = ly * BanvCodec.CELLS_PER_SIDE + lx;
        RawSpan sp = ps.grid[local];
        if (sp == null) {
          continue;
        }
        for (int d = 0; d < 4; d++) {
          int nlx = lx + DX[d];
          int nly = ly + DY[d];
          if (nlx < 0 || nly < 0 || nlx >= BanvCodec.CELLS_PER_SIDE || nly >= BanvCodec.CELLS_PER_SIDE) {
            continue;
          }
          int nLocal = nly * BanvCodec.CELLS_PER_SIDE + nlx;
          RawSpan sameLayer = ps.grid[nLocal];
          if (sameLayer != null && isSpanLinked(sp, sameLayer, d)) {
            continue;
          }
          for (PendingSector other : tileSectors) {
            if (other == ps) continue;
            RawSpan otherSpan = other.grid[nLocal];
            if (otherSpan != null && isSpanLinked(sp, otherSpan, d)) {
              return true;
            }
          }
        }
      }
    }
    return false;
  }

  /**
   * Keeps all walkable components reachable via BFS from real spawn/portal/teleport seed coordinates,
   * eliminating unreachable exterior terrain under dungeons, hollow rock interiors, ceilings, and
   * unplayable mountain borders. Falls back to {@link #pruneTinyComponents} if no seed snaps onto
   * the graph so empty/unseeded maps are never wiped out.
   */
  private static List<PendingSector> pruneBySeedsOrFallback(
      String levelId,
      List<PendingSector> pendingSectors,
      List<PendingSector>[] sectorsByTile,
      int tiles,
      int mapCells,
      List<float[]> seeds) {
    int totalWalkable = 0;
    for (PendingSector ps : pendingSectors) {
      for (int c = 0; c < BanvCodec.CELLS_PER_SECTOR; c++) {
        if (ps.grid[c] != null) {
          ps.grid[c].tempId = totalWalkable++;
        }
      }
    }
    if (totalWalkable == 0) {
      return pendingSectors;
    }

    PendingSector[] ownerSector = new PendingSector[totalWalkable];
    short[] ownerLocal = new short[totalWalkable];
    for (PendingSector ps : pendingSectors) {
      for (int c = 0; c < BanvCodec.CELLS_PER_SECTOR; c++) {
        RawSpan sp = ps.grid[c];
        if (sp != null) {
          ownerSector[sp.tempId] = ps;
          ownerLocal[sp.tempId] = (short) c;
        }
      }
    }

    byte[] keep = new byte[totalWalkable]; // 0=drop, 1=keep
    int[] queue = new int[Math.min(totalWalkable, 65536)];
    int head = 0, tail = 0;
    int matchedSeeds = 0;

    for (float[] seed : seeds) {
      int cx0 = (int) Math.floor(seed[0] / CELL_SIZE);
      int cy0 = (int) Math.floor(seed[1] / CELL_SIZE);
      float sz = seed[2];
      RawSpan best = null;
      float bestScore = Float.POSITIVE_INFINITY;

      for (int dy = -SEED_SNAP_RADIUS_CELLS; dy <= SEED_SNAP_RADIUS_CELLS; dy++) {
        int cy = cy0 + dy;
        if (cy < 0 || cy >= mapCells) continue;
        int ty = cy / BanvCodec.CELLS_PER_SIDE;
        int ly = cy % BanvCodec.CELLS_PER_SIDE;
        for (int dx = -SEED_SNAP_RADIUS_CELLS; dx <= SEED_SNAP_RADIUS_CELLS; dx++) {
          int cx = cx0 + dx;
          if (cx < 0 || cx >= mapCells) continue;
          int tx = cx / BanvCodec.CELLS_PER_SIDE;
          List<PendingSector> tileSectors = sectorsByTile[ty * tiles + tx];
          if (tileSectors == null) continue;
          int local = ly * BanvCodec.CELLS_PER_SIDE + (cx % BanvCodec.CELLS_PER_SIDE);
          float xyDist = (float) Math.hypot(dx * CELL_SIZE, dy * CELL_SIZE);
          for (PendingSector ps : tileSectors) {
            RawSpan sp = ps.grid[local];
            if (sp == null) continue;
            float dz = Math.abs(sp.height - sz);
            if (dz <= SEED_SNAP_MAX_DZ) {
              float score = dz + xyDist * 0.5f;
              if (score < bestScore) {
                bestScore = score;
                best = sp;
              }
            }
          }
        }
      }
      if (best != null) {
        matchedSeeds++;
        if (keep[best.tempId] == 0) {
          keep[best.tempId] = 1;
          if (tail == queue.length) {
            queue = Arrays.copyOf(queue, Math.min(totalWalkable, queue.length * 2));
          }
          queue[tail++] = best.tempId;
        }
      }
    }

    if (tail == 0) {
      log.fine("[" + levelId + "] Seed BFS matched 0/" + seeds.size() + " seeds; falling back to tiny-island pruning");
      return pruneTinyComponents(pendingSectors, sectorsByTile, tiles, mapCells);
    }

    while (head < tail) {
      int cur = queue[head++];
      PendingSector ps = ownerSector[cur];
      int local = ownerLocal[cur] & 0xFFFF;
      int lx = local % BanvCodec.CELLS_PER_SIDE;
      int ly = local / BanvCodec.CELLS_PER_SIDE;
      RawSpan sp = ps.grid[local];

      for (int d = 0; d < 4; d++) {
        int nlx = lx + DX[d];
        int nly = ly + DY[d];
        RawSpan neighbor;
        if (nlx >= 0 && nly >= 0 && nlx < BanvCodec.CELLS_PER_SIDE && nly < BanvCodec.CELLS_PER_SIDE) {
          RawSpan cand = ps.grid[nly * BanvCodec.CELLS_PER_SIDE + nlx];
          if (cand != null && isSpanLinked(sp, cand, d)) {
            neighbor = cand;
          } else {
            neighbor = findNeighborSpan(ps, lx, ly, sp, d, sectorsByTile, tiles, mapCells);
          }
        } else {
          neighbor = findNeighborSpan(ps, lx, ly, sp, d, sectorsByTile, tiles, mapCells);
        }
        if (neighbor != null && keep[neighbor.tempId] == 0) {
          keep[neighbor.tempId] = 1;
          if (tail == queue.length) {
            queue = Arrays.copyOf(queue, Math.min(totalWalkable, queue.length * 2));
          }
          queue[tail++] = neighbor.tempId;
        }
      }
    }

    int keptCount = tail;
    if (keptCount == totalWalkable) {
      return pendingSectors;
    }

    log.fine("[" + levelId + "] Seed BFS matched " + matchedSeeds + "/" + seeds.size()
        + " seeds, kept " + keptCount + "/" + totalWalkable + " walkable cells ("
        + String.format(Locale.US, "%.1f%%", (keptCount * 100.0) / totalWalkable) + ")");

    boolean[] dirtyTile = new boolean[tiles * tiles];
    for (int id = 0; id < totalWalkable; id++) {
      if (keep[id] == 0) {
        PendingSector ps = ownerSector[id];
        ps.grid[ownerLocal[id] & 0xFFFF] = null;
        dirtyTile[ps.tileY * tiles + ps.tileX] = true;
      }
    }

    List<PendingSector> rebuilt = new ArrayList<>(pendingSectors.size());
    for (int tileIdx = 0; tileIdx < sectorsByTile.length; tileIdx++) {
      List<PendingSector> existing = sectorsByTile[tileIdx];
      if (existing == null) {
        continue;
      }
      if (!dirtyTile[tileIdx]) {
        rebuilt.addAll(existing);
        continue;
      }
      @SuppressWarnings("unchecked")
      List<RawSpan>[] cols = new List[BanvCodec.CELLS_PER_SECTOR];
      boolean any = false;
      for (PendingSector ps : existing) {
        for (int c = 0; c < BanvCodec.CELLS_PER_SECTOR; c++) {
          RawSpan sp = ps.grid[c];
          if (sp != null) {
            if (cols[c] == null) {
              cols[c] = new ArrayList<>(2);
            }
            cols[c].add(sp);
            any = true;
          }
        }
      }
      if (!any) {
        sectorsByTile[tileIdx] = null;
      } else {
        int tx = tileIdx % tiles;
        int ty = tileIdx / tiles;
        List<PendingSector> packed = packTileIntoSectors(tx, ty, cols);
        sectorsByTile[tileIdx] = packed.isEmpty() ? null : packed;
        rebuilt.addAll(packed);
      }
    }
    return rebuilt;
  }

  /**
   * Prunes disconnected walkable components smaller than {@link #MIN_COMPONENT_NODES} cells
   * (eliminating unreachable pillar caps, statue tops, wall tops, and hollow building cavities).
   * Preserves all components if every component on a tiny test map is smaller than the threshold.
   */
  private static List<PendingSector> pruneTinyComponents(
      List<PendingSector> pendingSectors,
      List<PendingSector>[] sectorsByTile,
      int tiles,
      int mapCells) {
    // Assign temporary compact indices to all walkable spans
    int totalWalkable = 0;
    for (PendingSector ps : pendingSectors) {
      for (int c = 0; c < BanvCodec.CELLS_PER_SECTOR; c++) {
        if (ps.grid[c] != null) {
          ps.grid[c].tempId = totalWalkable++;
        }
      }
    }
    if (totalWalkable < MIN_COMPONENT_NODES) {
      return pendingSectors;
    }

    PendingSector[] ownerSector = new PendingSector[totalWalkable];
    short[] ownerLocal = new short[totalWalkable];
    for (PendingSector ps : pendingSectors) {
      for (int c = 0; c < BanvCodec.CELLS_PER_SECTOR; c++) {
        RawSpan sp = ps.grid[c];
        if (sp != null) {
          ownerSector[sp.tempId] = ps;
          ownerLocal[sp.tempId] = (short) c;
        }
      }
    }

    byte[] state = new byte[totalWalkable]; // 0=unvisited, 1=keep, 2=drop
    int[] queue = new int[Math.min(totalWalkable, 65536)];
    int droppedCount = 0;

    for (int start = 0; start < totalWalkable; start++) {
      if (state[start] != 0) {
        continue;
      }
      int head = 0, tail = 0;
      queue[tail++] = start;
      state[start] = 1;
      boolean reachedThreshold = false;

      while (head < tail) {
        int cur = queue[head++];
        PendingSector ps = ownerSector[cur];
        int local = ownerLocal[cur] & 0xFFFF;
        int lx = local % BanvCodec.CELLS_PER_SIDE;
        int ly = local / BanvCodec.CELLS_PER_SIDE;
        RawSpan sp = ps.grid[local];

        for (int d = 0; d < 4; d++) {
          int nlx = lx + DX[d];
          int nly = ly + DY[d];
          RawSpan neighbor = null;
          if (nlx >= 0 && nly >= 0 && nlx < BanvCodec.CELLS_PER_SIDE && nly < BanvCodec.CELLS_PER_SIDE) {
            RawSpan cand = ps.grid[nly * BanvCodec.CELLS_PER_SIDE + nlx];
            if (cand != null && isSpanLinked(sp, cand, d)) {
              neighbor = cand;
            } else {
              neighbor = findNeighborSpan(ps, lx, ly, sp, d, sectorsByTile, tiles, mapCells);
            }
          } else {
            neighbor = findNeighborSpan(ps, lx, ly, sp, d, sectorsByTile, tiles, mapCells);
          }
          if (neighbor != null && state[neighbor.tempId] == 0) {
            state[neighbor.tempId] = 1;
            if (tail == queue.length) {
              queue = Arrays.copyOf(queue, Math.min(totalWalkable, queue.length * 2));
            }
            queue[tail++] = neighbor.tempId;
            if (tail >= MIN_COMPONENT_NODES) {
              reachedThreshold = true;
            }
          }
        }
      }

      if (!reachedThreshold && tail < MIN_COMPONENT_NODES) {
        for (int k = 0; k < tail; k++) {
          state[queue[k]] = 2;
        }
        droppedCount += tail;
      }
    }

    if (droppedCount == 0 || droppedCount == totalWalkable) {
      return pendingSectors;
    }

    // Remove dropped spans and repack affected tiles cleanly so layer indices remain contiguous from 0
    boolean[] dirtyTile = new boolean[tiles * tiles];
    for (int id = 0; id < totalWalkable; id++) {
      if (state[id] == 2) {
        PendingSector ps = ownerSector[id];
        ps.grid[ownerLocal[id] & 0xFFFF] = null;
        dirtyTile[ps.tileY * tiles + ps.tileX] = true;
      }
    }

    List<PendingSector> rebuilt = new ArrayList<>(pendingSectors.size());
    for (int tileIdx = 0; tileIdx < sectorsByTile.length; tileIdx++) {
      List<PendingSector> existing = sectorsByTile[tileIdx];
      if (existing == null) {
        continue;
      }
      if (!dirtyTile[tileIdx]) {
        rebuilt.addAll(existing);
        continue;
      }
      @SuppressWarnings("unchecked")
      List<RawSpan>[] cols = new List[BanvCodec.CELLS_PER_SECTOR];
      boolean any = false;
      for (PendingSector ps : existing) {
        for (int c = 0; c < BanvCodec.CELLS_PER_SECTOR; c++) {
          RawSpan sp = ps.grid[c];
          if (sp != null) {
            if (cols[c] == null) {
              cols[c] = new ArrayList<>(2);
            }
            cols[c].add(sp);
            any = true;
          }
        }
      }
      if (!any) {
        sectorsByTile[tileIdx] = null;
      } else {
        int tx = tileIdx % tiles;
        int ty = tileIdx / tiles;
        List<PendingSector> packed = packTileIntoSectors(tx, ty, cols);
        sectorsByTile[tileIdx] = packed.isEmpty() ? null : packed;
        rebuilt.addAll(packed);
      }
    }
    return rebuilt;
  }

  private static RawSpan findNeighborSpan(
      PendingSector ps,
      int lx,
      int ly,
      RawSpan sp,
      int dir,
      List<PendingSector>[] sectorsByTile,
      int tiles,
      int mapCells) {
    int nCellX = ps.tileX * BanvCodec.CELLS_PER_SIDE + lx + DX[dir];
    int nCellY = ps.tileY * BanvCodec.CELLS_PER_SIDE + ly + DY[dir];
    if (nCellX < 0 || nCellY < 0 || nCellX >= mapCells || nCellY >= mapCells) {
      return null;
    }
    int nTileX = nCellX / BanvCodec.CELLS_PER_SIDE;
    int nTileY = nCellY / BanvCodec.CELLS_PER_SIDE;
    List<PendingSector> candidates = sectorsByTile[nTileY * tiles + nTileX];
    if (candidates == null) {
      return null;
    }
    int nLocal = (nCellY % BanvCodec.CELLS_PER_SIDE) * BanvCodec.CELLS_PER_SIDE + (nCellX % BanvCodec.CELLS_PER_SIDE);
    boolean useRecastTarget = !sp.pureTerrain && (sp.chunkBoundaryMask & (1 << dir)) == 0;
    float wantedZ = useRecastTarget ? sp.conTargetZ[dir] : sp.height;
    if (!Float.isFinite(wantedZ)) {
      return null;
    }
    float maxMatchDiff = useRecastTarget ? LINK_MATCH_TOLERANCE : MAX_LINK_STEP;
    RawSpan best = null;
    float bestDiff = Float.POSITIVE_INFINITY;
    for (PendingSector cand : candidates) {
      RawSpan nSpan = cand.grid[nLocal];
      if (nSpan == null || Math.abs(nSpan.height - sp.height) > MAX_LINK_STEP) {
        continue;
      }
      float diff = Math.abs(nSpan.height - wantedZ);
      if (diff <= maxMatchDiff && diff < bestDiff) {
        bestDiff = diff;
        best = nSpan;
      }
    }
    return best;
  }

  private static BanvCodec.SectorData finalizeSector(
      PendingSector ps,
      List<PendingSector>[] sectorsByTile,
      int tiles,
      int mapCells) {
    if (ps.kind == BanvCodec.KIND_SPARSE) {
      int size = ps.size;
      int[] rx = new int[size];
      int[] ry = new int[size];
      int[] rz = new int[size];
      int[] links = new int[size * 4];
      Arrays.fill(links, -1);

      int baseCX = ps.tileX * BanvCodec.CELLS_PER_SIDE;
      int baseCY = ps.tileY * BanvCodec.CELLS_PER_SIDE;
      for (int j = 0; j < size; j++) {
        int local = ps.sparseLocalCell[j];
        int lx = local % BanvCodec.CELLS_PER_SIDE;
        int ly = local / BanvCodec.CELLS_PER_SIDE;
        RawSpan sp = ps.grid[local];
        rx[j] = baseCX + lx;
        ry[j] = baseCY + ly;
        rz[j] = Math.round(sp.height * 100f);
        for (int d = 0; d < 4; d++) {
          links[j * 4 + d] = resolveNeighborNodeId(ps, lx, ly, sp, d, sectorsByTile, tiles, mapCells);
        }
      }
      return new BanvCodec.SectorData(
          ps.tileX, ps.tileY, ps.layer, BanvCodec.KIND_SPARSE, 0, ps.firstNodeId, size,
          null, null, null, links, rx, ry, rz);
    }

    // UNIFORM or DENSE
    byte[] intraLinks = new byte[BanvCodec.CELLS_PER_SECTOR];
    int[] edgeLinks = new int[BanvCodec.EDGE_LINKS];
    Arrays.fill(edgeLinks, -1);

    boolean allIntraConnected = true;

    for (int ly = 0; ly < BanvCodec.CELLS_PER_SIDE; ly++) {
      for (int lx = 0; lx < BanvCodec.CELLS_PER_SIDE; lx++) {
        int local = ly * BanvCodec.CELLS_PER_SIDE + lx;
        RawSpan sp = ps.grid[local];
        if (sp == null) {
          allIntraConnected = false;
          continue;
        }
        int mask = 0;
        for (int d = 0; d < 4; d++) {
          int nlx = lx + DX[d];
          int nly = ly + DY[d];
          if (nlx >= 0 && nly >= 0 && nlx < BanvCodec.CELLS_PER_SIDE && nly < BanvCodec.CELLS_PER_SIDE) {
            int nLocal = nly * BanvCodec.CELLS_PER_SIDE + nlx;
            RawSpan nSpan = ps.grid[nLocal];
            if (nSpan != null && isSpanLinked(sp, nSpan, d)) {
              mask |= (1 << d);
            } else {
              allIntraConnected = false;
            }
          } else {
            // Edge link leaving this 16m sector
            int n = (d % 2 == 0) ? ly : lx;
            int idx = d * BanvCodec.CELLS_PER_SIDE + n;
            edgeLinks[idx] = resolveNeighborNodeId(ps, lx, ly, sp, d, sectorsByTile, tiles, mapCells);
          }
        }
        intraLinks[local] = (byte) mask;
      }
    }

    if (ps.kind == BanvCodec.KIND_UNIFORM) {
      RawSpan sample = ps.grid[0];
      byte[] kinds = { sample.nodeType };
      float[] heights = { sample.nodeType == BanvCodec.NODE_TERRAIN ? Float.NaN : (Math.round(sample.height * 100f) / 100f) };
      int rules = allIntraConnected ? BanvCodec.RULE_OPEN : 0;
      if (sample.nodeType == BanvCodec.NODE_EXACT) {
        rules |= BanvCodec.RULE_WHOLE_CENTIMETRES;
      }
      return new BanvCodec.SectorData(
          ps.tileX, ps.tileY, ps.layer, BanvCodec.KIND_UNIFORM, rules, ps.firstNodeId, BanvCodec.CELLS_PER_SECTOR,
          kinds, heights, intraLinks, edgeLinks, null, null, null);
    }

    // DENSE
    byte[] kinds = new byte[BanvCodec.CELLS_PER_SECTOR];
    float[] heights = new float[BanvCodec.CELLS_PER_SECTOR];
    for (int c = 0; c < BanvCodec.CELLS_PER_SECTOR; c++) {
      RawSpan sp = ps.grid[c];
      if (sp == null) {
        kinds[c] = BanvCodec.NODE_BLOCKED;
        heights[c] = Float.NaN;
      } else if (sp.nodeType == BanvCodec.NODE_TERRAIN) {
        kinds[c] = BanvCodec.NODE_TERRAIN;
        heights[c] = Float.NaN;
      } else {
        kinds[c] = BanvCodec.NODE_EXACT;
        heights[c] = Math.round(sp.height * 100f) / 100f;
      }
    }
    return new BanvCodec.SectorData(
        ps.tileX, ps.tileY, ps.layer, BanvCodec.KIND_DENSE, 0, ps.firstNodeId, BanvCodec.CELLS_PER_SECTOR,
        kinds, heights, intraLinks, edgeLinks, null, null, null);
  }

  private static boolean isSpanLinked(RawSpan from, RawSpan to, int dir) {
    float dz = Math.abs(from.height - to.height);
    if (dz > MAX_LINK_STEP) {
      return false;
    }
    if (from.pureTerrain || (from.chunkBoundaryMask & (1 << dir)) != 0) {
      return true;
    }
    float targetZ = from.conTargetZ[dir];
    if (!Float.isFinite(targetZ)) {
      return false;
    }
    return Math.abs(to.height - targetZ) <= LINK_MATCH_TOLERANCE;
  }

  private static int resolveNeighborNodeId(
      PendingSector ps,
      int lx,
      int ly,
      RawSpan sp,
      int dir,
      List<PendingSector>[] sectorsByTile,
      int tiles,
      int mapCells) {
    int nCellX = ps.tileX * BanvCodec.CELLS_PER_SIDE + lx + DX[dir];
    int nCellY = ps.tileY * BanvCodec.CELLS_PER_SIDE + ly + DY[dir];
    if (nCellX < 0 || nCellY < 0 || nCellX >= mapCells || nCellY >= mapCells) {
      return -1;
    }
    int nTileX = nCellX / BanvCodec.CELLS_PER_SIDE;
    int nTileY = nCellY / BanvCodec.CELLS_PER_SIDE;
    List<PendingSector> candidates = sectorsByTile[nTileY * tiles + nTileX];
    if (candidates == null) {
      return -1;
    }
    int nLocal = (nCellY % BanvCodec.CELLS_PER_SIDE) * BanvCodec.CELLS_PER_SIDE + (nCellX % BanvCodec.CELLS_PER_SIDE);

    boolean useRecastTarget = !sp.pureTerrain && (sp.chunkBoundaryMask & (1 << dir)) == 0;
    float wantedZ = useRecastTarget ? sp.conTargetZ[dir] : sp.height;
    if (!Float.isFinite(wantedZ)) {
      return -1;
    }
    float maxMatchDiff = useRecastTarget ? LINK_MATCH_TOLERANCE : MAX_LINK_STEP;

    int bestNodeId = -1;
    float bestDiff = Float.POSITIVE_INFINITY;
    for (PendingSector cand : candidates) {
      RawSpan nSpan = cand.grid[nLocal];
      if (nSpan == null) {
        continue;
      }
      if (Math.abs(nSpan.height - sp.height) > MAX_LINK_STEP) {
        continue;
      }
      float diff = Math.abs(nSpan.height - wantedZ);
      if (diff <= maxMatchDiff && diff < bestDiff) {
        int nodeId = cand.nodeIdOfLocal(nLocal);
        if (nodeId >= 0) {
          bestDiff = diff;
          bestNodeId = nodeId;
        }
      }
    }
    return bestNodeId;
  }

  /**
   * Computes sorted blocked node IDs for every dynamic despawnable obstacle ({@code type:id}).
   */
  private static List<BanvCodec.BlockedEntry> bakeBlockedNodes(
      List<DespawnableObstacle> obstacles,
      List<PendingSector>[] sectorsByTile,
      int tiles,
      int mapCells) {
    if (obstacles.isEmpty()) {
      return Collections.emptyList();
    }
    Map<Integer, IntSet> blockedByKey = new TreeMap<>();
    float[] boxCenter = new float[3];
    float[] boxHalf = { OBSTACLE_HALF_EXTENT, OBSTACLE_HALF_EXTENT, (OBSTACLE_MAX_Z_OFFSET - OBSTACLE_MIN_Z_OFFSET) * 0.5f };

    for (DespawnableObstacle obs : obstacles) {
      int key = ((obs.type & 0xFF) << 16) | (obs.id & 0xFFFF);
      float[] tri = obs.worldTriVerts;
      int triCount = tri.length / 9;

      for (int t = 0; t < triCount; t++) {
        int base = t * 9;
        float ax = tri[base],     ay = tri[base + 1], az = tri[base + 2];
        float bx = tri[base + 3], by = tri[base + 4], bz = tri[base + 5];
        float cx = tri[base + 6], cy = tri[base + 7], cz = tri[base + 8];

        float tMinX = Math.min(ax, Math.min(bx, cx)) - OBSTACLE_HALF_EXTENT;
        float tMaxX = Math.max(ax, Math.max(bx, cx)) + OBSTACLE_HALF_EXTENT;
        float tMinY = Math.min(ay, Math.min(by, cy)) - OBSTACLE_HALF_EXTENT;
        float tMaxY = Math.max(ay, Math.max(by, cy)) + OBSTACLE_HALF_EXTENT;
        float tMinZ = Math.min(az, Math.min(bz, cz));
        float tMaxZ = Math.max(az, Math.max(bz, cz));

        int cMinX = Math.max(0, (int) Math.floor(tMinX / CELL_SIZE));
        int cMaxX = Math.min(mapCells - 1, (int) Math.floor(tMaxX / CELL_SIZE));
        int cMinY = Math.max(0, (int) Math.floor(tMinY / CELL_SIZE));
        int cMaxY = Math.min(mapCells - 1, (int) Math.floor(tMaxY / CELL_SIZE));
        if (cMinX > cMaxX || cMinY > cMaxY) {
          continue;
        }

        for (int cellY = cMinY; cellY <= cMaxY; cellY++) {
          int tileY = cellY / BanvCodec.CELLS_PER_SIDE;
          int ly = cellY % BanvCodec.CELLS_PER_SIDE;
          float wy = cellY * CELL_SIZE + CELL_SIZE * 0.5f;
          for (int cellX = cMinX; cellX <= cMaxX; cellX++) {
            int tileX = cellX / BanvCodec.CELLS_PER_SIDE;
            List<PendingSector> tileSectors = sectorsByTile[tileY * tiles + tileX];
            if (tileSectors == null) {
              continue;
            }
            int lx = cellX % BanvCodec.CELLS_PER_SIDE;
            int local = ly * BanvCodec.CELLS_PER_SIDE + lx;
            float wx = cellX * CELL_SIZE + CELL_SIZE * 0.5f;

            for (PendingSector ps : tileSectors) {
              RawSpan sp = ps.grid[local];
              if (sp == null) {
                continue;
              }
              float zMin = sp.height + OBSTACLE_MIN_Z_OFFSET;
              float zMax = sp.height + OBSTACLE_MAX_Z_OFFSET;
              if (tMaxZ < zMin || tMinZ > zMax) {
                continue;
              }
              boxCenter[0] = wx;
              boxCenter[1] = wy;
              boxCenter[2] = (zMin + zMax) * 0.5f;
              if (triBoxOverlap(boxCenter, boxHalf, ax, ay, az, bx, by, bz, cx, cy, cz)) {
                int nodeId = ps.nodeIdOfLocal(local);
                if (nodeId >= 0) {
                  blockedByKey.computeIfAbsent(key, k -> new IntSet(32)).add(nodeId);
                }
              }
            }
          }
        }
      }
    }

    if (blockedByKey.isEmpty()) {
      return Collections.emptyList();
    }
    List<BanvCodec.BlockedEntry> entries = new ArrayList<>(blockedByKey.size());
    for (Map.Entry<Integer, IntSet> e : blockedByKey.entrySet()) {
      int k = e.getKey();
      byte type = (byte) ((k >>> 16) & 0xFF);
      short id = (short) (k & 0xFFFF);
      int[] sorted = e.getValue().toSortedArray();
      if (sorted.length > 0) {
        entries.add(new BanvCodec.BlockedEntry(type, id, sorted));
      }
    }
    return entries;
  }

  /**
   * Exact 3D AABB-vs-triangle overlap test (Tomas Akenine-Möller SAT algorithm).
   */
  private static boolean triBoxOverlap(
      float[] boxCenter, float[] boxHalf,
      float ax, float ay, float az,
      float bx, float by, float bz,
      float cx, float cy, float cz) {
    float v0x = ax - boxCenter[0], v0y = ay - boxCenter[1], v0z = az - boxCenter[2];
    float v1x = bx - boxCenter[0], v1y = by - boxCenter[1], v1z = bz - boxCenter[2];
    float v2x = cx - boxCenter[0], v2y = cy - boxCenter[1], v2z = cz - boxCenter[2];
    float hx = boxHalf[0], hy = boxHalf[1], hz = boxHalf[2];

    // 1. AABB axes
    if (Math.min(v0x, Math.min(v1x, v2x)) > hx || Math.max(v0x, Math.max(v1x, v2x)) < -hx) return false;
    if (Math.min(v0y, Math.min(v1y, v2y)) > hy || Math.max(v0y, Math.max(v1y, v2y)) < -hy) return false;
    if (Math.min(v0z, Math.min(v1z, v2z)) > hz || Math.max(v0z, Math.max(v1z, v2z)) < -hz) return false;

    float e0x = v1x - v0x, e0y = v1y - v0y, e0z = v1z - v0z;
    float e1x = v2x - v1x, e1y = v2y - v1y, e1z = v2z - v1z;
    float e2x = v0x - v2x, e2y = v0y - v2y, e2z = v0z - v2z;

    // 2. 9 cross-product axes
    if (!axisTestX(e0z, e0y, v0y, v0z, v2y, v2z, hy, hz)) return false;
    if (!axisTestY(e0z, e0x, v0x, v0z, v2x, v2z, hx, hz)) return false;
    if (!axisTestZ(e0y, e0x, v1x, v1y, v2x, v2y, hx, hy)) return false;

    if (!axisTestX(e1z, e1y, v0y, v0z, v2y, v2z, hy, hz)) return false;
    if (!axisTestY(e1z, e1x, v0x, v0z, v2x, v2z, hx, hz)) return false;
    if (!axisTestZ(e1y, e1x, v0x, v0y, v1x, v1y, hx, hy)) return false;

    if (!axisTestX(e2z, e2y, v0y, v0z, v1y, v1z, hy, hz)) return false;
    if (!axisTestY(e2z, e2x, v0x, v0z, v1x, v1z, hx, hz)) return false;
    if (!axisTestZ(e2y, e2x, v1x, v1y, v2x, v2y, hx, hy)) return false;

    // 3. Triangle plane vs AABB
    float nx = e0y * e1z - e0z * e1y;
    float ny = e0z * e1x - e0x * e1z;
    float nz = e0x * e1y - e0y * e1x;
    float d = -(nx * v0x + ny * v0y + nz * v0z);
    float r = hx * Math.abs(nx) + hy * Math.abs(ny) + hz * Math.abs(nz);
    return Math.abs(d) <= r;
  }

  private static boolean axisTestX(float a, float b, float v0y, float v0z, float v2y, float v2z, float hy, float hz) {
    float p0 = a * v0y - b * v0z;
    float p2 = a * v2y - b * v2z;
    float min = Math.min(p0, p2);
    float max = Math.max(p0, p2);
    float rad = Math.abs(a) * hy + Math.abs(b) * hz;
    return !(min > rad || max < -rad);
  }

  private static boolean axisTestY(float a, float b, float v0x, float v0z, float v2x, float v2z, float hx, float hz) {
    float p0 = -a * v0x + b * v0z;
    float p2 = -a * v2x + b * v2z;
    float min = Math.min(p0, p2);
    float max = Math.max(p0, p2);
    float rad = Math.abs(a) * hx + Math.abs(b) * hz;
    return !(min > rad || max < -rad);
  }

  private static boolean axisTestZ(float a, float b, float v1x, float v1y, float v2x, float v2y, float hx, float hy) {
    float p1 = a * v1x - b * v1y;
    float p2 = a * v2x - b * v2y;
    float min = Math.min(p1, p2);
    float max = Math.max(p1, p2);
    float rad = Math.abs(a) * hx + Math.abs(b) * hy;
    return !(min > rad || max < -rad);
  }

  private static long computeFingerprint(String levelId, int tiles, int sectors, int nodes, int blocked) {
    long h = 0xcbf29ce484222325L;
    for (int i = 0; i < levelId.length(); i++) {
      h ^= levelId.charAt(i);
      h *= 0x100000001b3L;
    }
    h ^= tiles; h *= 0x100000001b3L;
    h ^= sectors; h *= 0x100000001b3L;
    h ^= nodes; h *= 0x100000001b3L;
    h ^= blocked; h *= 0x100000001b3L;
    return h;
  }

  // -----------------------------------------------------------------------
  // Compact internal structures
  // -----------------------------------------------------------------------

  private static final class RawSpan {
    byte nodeType;
    float height;
    final boolean pureTerrain;
    final float[] conTargetZ;
    int chunkBoundaryMask;
    int tempId;

    RawSpan(byte nodeType, float height, boolean pureTerrain) {
      this.nodeType = nodeType;
      this.height = height;
      this.pureTerrain = pureTerrain;
      this.conTargetZ = pureTerrain ? null : new float[] { Float.NaN, Float.NaN, Float.NaN, Float.NaN };
    }
  }

  private static final class PendingSector {
    final int tileX;
    final int tileY;
    final int layer;
    final int kind;
    final RawSpan[] grid;
    final int walkableCount;
    final int size;
    final int[] sparseLocalCell;
    final int[] localToSparseIndex;
    int firstNodeId;

    PendingSector(int tileX, int tileY, int layer, int kind, RawSpan[] grid, int walkableCount) {
      this.tileX = tileX;
      this.tileY = tileY;
      this.layer = layer;
      this.kind = kind;
      this.grid = grid;
      this.walkableCount = walkableCount;
      if (kind == BanvCodec.KIND_SPARSE) {
        this.size = walkableCount;
        this.sparseLocalCell = new int[walkableCount];
        this.localToSparseIndex = new int[BanvCodec.CELLS_PER_SECTOR];
        Arrays.fill(this.localToSparseIndex, -1);
        // Sort strictly by (rx, ry) -> lx ascending then ly ascending!
        int idx = 0;
        for (int lx = 0; lx < BanvCodec.CELLS_PER_SIDE; lx++) {
          for (int ly = 0; ly < BanvCodec.CELLS_PER_SIDE; ly++) {
            int local = ly * BanvCodec.CELLS_PER_SIDE + lx;
            if (grid[local] != null) {
              sparseLocalCell[idx] = local;
              localToSparseIndex[local] = idx;
              idx++;
            }
          }
        }
      } else {
        this.size = BanvCodec.CELLS_PER_SECTOR;
        this.sparseLocalCell = null;
        this.localToSparseIndex = null;
      }
    }

    int nodeIdOfLocal(int local) {
      if (grid[local] == null) {
        return -1;
      }
      if (kind == BanvCodec.KIND_SPARSE) {
        int sIdx = localToSparseIndex[local];
        return sIdx < 0 ? -1 : firstNodeId + sIdx;
      }
      return firstNodeId + local;
    }
  }

  private record DespawnableObstacle(
      byte type, short id,
      float minX, float minY, float minZ,
      float maxX, float maxY, float maxZ,
      float[] worldTriVerts
  ) {
  }

  private static final class FloatList {
    private float[] data;
    private int count;
    FloatList(int cap) { data = new float[cap]; }
    void add(float v) {
      if (count == data.length) data = Arrays.copyOf(data, Math.max(count * 2, 16));
      data[count++] = v;
    }
    float get(int idx) { return data[idx]; }
    int size() { return count; }
    float[] toArray() { return Arrays.copyOf(data, count); }
  }

  private static final class IntList {
    private int[] data;
    private int count;
    IntList(int cap) { data = new int[cap]; }
    void add(int v) {
      if (count == data.length) data = Arrays.copyOf(data, Math.max(count * 2, 16));
      data[count++] = v;
    }
    int get(int idx) { return data[idx]; }
    int size() { return count; }
    int[] toArray() { return Arrays.copyOf(data, count); }
  }

  private static final class ByteList {
    private byte[] data;
    private int count;
    ByteList(int cap) { data = new byte[cap]; }
    void add(byte v) {
      if (count == data.length) data = Arrays.copyOf(data, Math.max(count * 2, 16));
      data[count++] = v;
    }
    byte[] toArray() { return Arrays.copyOf(data, count); }
  }

  private static final class IntSet {
    private int[] keys;
    private int mask;
    private int size;
    private int resizeThreshold;

    IntSet(int initialCapacity) {
      int cap = Integer.highestOneBit(Math.max(16, initialCapacity - 1)) << 1;
      keys = new int[cap];
      Arrays.fill(keys, -1);
      mask = cap - 1;
      resizeThreshold = (int) (cap * 0.65f);
    }

    void add(int v) {
      if (v < 0) return;
      if (size >= resizeThreshold) rehash();
      int idx = mix(v) & mask;
      while (true) {
        int cur = keys[idx];
        if (cur == v) return;
        if (cur == -1) {
          keys[idx] = v;
          size++;
          return;
        }
        idx = (idx + 1) & mask;
      }
    }

    private void rehash() {
      int[] old = keys;
      int newCap = old.length << 1;
      keys = new int[newCap];
      Arrays.fill(keys, -1);
      mask = newCap - 1;
      resizeThreshold = (int) (newCap * 0.65f);
      for (int k : old) {
        if (k != -1) {
          int idx = mix(k) & mask;
          while (keys[idx] != -1) idx = (idx + 1) & mask;
          keys[idx] = k;
        }
      }
    }

    int[] toSortedArray() {
      int[] out = new int[size];
      int p = 0;
      for (int k : keys) {
        if (k != -1) out[p++] = k;
      }
      Arrays.sort(out);
      return out;
    }

    private static int mix(int x) {
      x ^= (x >>> 16);
      x *= 0x7feb352d;
      x ^= (x >>> 15);
      x *= 0x846ca68b;
      x ^= (x >>> 16);
      return x;
    }
  }
}
