package com.aionemu.geobuilder;

import com.aionemu.geobuilder.entries.DoorEntry;
import com.aionemu.geobuilder.entries.EntityEntry;
import com.aionemu.geobuilder.entries.EntryType;
import com.aionemu.geobuilder.meshData.CollisionIntention;
import com.aionemu.geobuilder.meshData.MeshData;
import com.aionemu.geobuilder.meshData.MeshFace;
import com.aionemu.geobuilder.nav.BanvCodec;
import com.aionemu.geobuilder.nav.BanvNavBuilder;
import com.aionemu.geobuilder.utils.Vector3;
import org.junit.jupiter.api.Test;

import java.nio.ShortBuffer;
import java.util.*;

import static org.junit.jupiter.api.Assertions.*;

class BanvNavBuilderTest {

  private static Terrain flatTerrain(int gridSize, float heightMeters) {
    Terrain t = new Terrain(gridSize, gridSize, 2);
    short encoded = (short) (Math.round(heightMeters * 65536f / 2048f) & 0xFFFC);
    short[] data = new short[gridSize * gridSize];
    Arrays.fill(data, encoded);
    t.heightmap = ShortBuffer.wrap(data);
    return t;
  }

  private static MeshData horizontalQuad(float minX, float minY, float maxX, float maxY, float z, int intention, int materialId) {
    MeshData m = new MeshData();
    m.materialId = materialId;
    m.collisionIntention = intention;
    m.vertices = new ArrayList<>(List.of(
        new Vector3(minX, minY, z),
        new Vector3(maxX, minY, z),
        new Vector3(maxX, maxY, z),
        new Vector3(minX, maxY, z)
    ));
    m.faces = new ArrayList<>(List.of(
        new MeshFace(0, 1, 2),
        new MeshFace(0, 2, 3)
    ));
    return m;
  }

  private static MeshData verticalWallX(float x, float minY, float maxY, float minZ, float maxZ, int intention, int materialId) {
    MeshData m = new MeshData();
    m.materialId = materialId;
    m.collisionIntention = intention;
    m.vertices = new ArrayList<>(List.of(
        new Vector3(x, minY, minZ),
        new Vector3(x, maxY, minZ),
        new Vector3(x, maxY, maxZ),
        new Vector3(x, minY, maxZ)
    ));
    m.faces = new ArrayList<>(List.of(
        new MeshFace(0, 1, 2),
        new MeshFace(0, 2, 3)
    ));
    return m;
  }

  @Test
  void pureTerrainProducesValidBanvV2WithUniformOpenSectors() throws Exception {
    LevelData level = new LevelData("900099999", "Test_Flat", null, List.of());
    level.worldSize = 64; // 4 x 4 sectors
    level.useTerrain = true;
    level.terrain = flatTerrain(32, 100.0f);

    BanvCodec.BanvContainer container = BanvNavBuilder.build(level, Map.of(), name -> false);
    assertNotNull(container);
    assertEquals(4, container.tiles());
    assertTrue(container.nodeCount() > 0);

    byte[] encoded = BanvCodec.encodeToBytes(container);
    BanvCodec.ValidationSummary summary = BanvCodec.validate(encoded);
    assertEquals(4, summary.tiles());
    assertEquals(container.nodeCount(), summary.nodes());
    assertTrue(summary.uniformSectors() > 0, "Flat interior terrain sectors should compress to UNIFORM");
    assertEquals(0, summary.blockedEntries());
  }

  @Test
  void bridgeOverTerrainAndDynamicDoorProduceMultiLayerAndBlockedMasks() throws Exception {
    LevelData level = new LevelData("900099998", "Test_Bridge_Door", null, List.of());
    level.worldSize = 64; // 4 x 4 sectors (64 m x 64 m)
    level.useTerrain = true;
    level.terrain = flatTerrain(32, 10.0f);

    // Static elevated bridge at z = 16.0 m across (20..40, 20..28) — even after MeshData.sort() scrambles winding!
    MeshData bridgeMesh = horizontalQuad(0, 0, 20, 8, 0, CollisionIntention.PHYSICAL.getId(), 0);
    bridgeMesh.compact();
    bridgeMesh.sort();

    // Dynamic closed door at x = 30 spanning y = 20..28, z = 10..14 (blocks terrain path)
    MeshData doorMesh = verticalWallX(0, 0, 8, 0, 4, CollisionIntention.DOOR.getId() | CollisionIntention.PHYSICAL.getId(), 0);
    // Shield (materialId = 11) must NOT appear in blockedEntries
    MeshData shieldMesh = verticalWallX(0, 0, 8, 0, 4, CollisionIntention.PHYSICAL.getId(), 11);

    Map<String, List<MeshData>> meshes = new HashMap<>();
    meshes.put("bridge.cgf", List.of(bridgeMesh));
    meshes.put("door.cga", List.of(doorMesh));
    meshes.put("shield.cgf", List.of(shieldMesh));

    EntityEntry bridgeEntity = new EntityEntry();
    bridgeEntity.mesh = "bridge.cgf";
    bridgeEntity.type = EntryType.NONE;
    bridgeEntity.pos = new Vector3(20, 20, 16);
    bridgeEntity.angle = new Vector3(0, 0, 0);
    bridgeEntity.scale = new Vector3(1, 1, 1);

    DoorEntry doorEntity = new DoorEntry();
    doorEntity.mesh = "door.cga";
    doorEntity.entityId = 42;
    doorEntity.type = EntryType.DOOR;
    doorEntity.pos = new Vector3(30, 20, 10);
    doorEntity.angle = new Vector3(0, 0, 0);
    doorEntity.scale = new Vector3(1, 1, 1);

    EntityEntry shieldEntity = new EntityEntry();
    shieldEntity.mesh = "shield.cgf";
    shieldEntity.entityId = 77;
    shieldEntity.type = EntryType.PLACEABLE;
    shieldEntity.pos = new Vector3(35, 20, 10);
    shieldEntity.angle = new Vector3(0, 0, 0);
    shieldEntity.scale = new Vector3(1, 1, 1);

    level.entityEntries = List.of(bridgeEntity, doorEntity, shieldEntity);

    BanvCodec.BanvContainer container = BanvNavBuilder.build(level, meshes, name -> false);
    assertNotNull(container);
    byte[] encoded = BanvCodec.encodeToBytes(container);
    BanvCodec.ValidationSummary summary = BanvCodec.validate(encoded);

    assertEquals(4, summary.tiles());
    assertTrue(container.sectors().stream().anyMatch(s -> s.layer() >= 1), "Bridge over terrain must generate layer >= 1");
    assertEquals(1, summary.blockedEntries(), "Only non-shield door 6:42 should be in blockedEntries");
    assertEquals(EntryType.DOOR.getId(), container.blockedEntries().get(0).type());
    assertEquals((short) 42, container.blockedEntries().get(0).id());
    assertTrue(summary.blockedNodes() >= 16, "8m door across 0.5m cells should block at least 16 nodes, got " + summary.blockedNodes());
  }

  @Test
  void meshDataSortVerticesAndMergePreserveFacesWithDuplicatesAndZeroNormalization() {
    Vector3 negZero = new Vector3(-0.0f, 1.0f, -0.0f);
    assertEquals(Float.floatToIntBits(0.0f), Float.floatToIntBits(negZero.x));
    assertEquals(Float.floatToIntBits(0.0f), Float.floatToIntBits(negZero.z));

    MeshData a = new MeshData();
    a.vertices = new ArrayList<>(List.of(
        new Vector3(2, 0, 0),
        new Vector3(1, 0, 0),
        new Vector3(1, 0, 0), // duplicate vertex (e.g. when -dc is used)
        new Vector3(0, 1, 0)
    ));
    a.faces = new ArrayList<>(List.of(new MeshFace(0, 2, 3)));
    a.sort();
    // Sorted vertices must not throw or corrupt indices
    assertEquals(4, a.vertices.size());
    assertEquals(1, a.faces.size());
    MeshFace f = a.faces.get(0);
    assertTrue(f.v0 < f.v1 && f.v1 < f.v2);

    MeshData b = horizontalQuad(0, 0, 5, 5, 2, CollisionIntention.PHYSICAL.getId(), 0);
    MeshData c = horizontalQuad(5, 0, 10, 5, 2, CollisionIntention.PHYSICAL.getId(), 0);
    MeshData merged = MeshData.merge(b, c);
    assertEquals(6, merged.vertices.size(), "Shared edge vertices must be deduplicated on merge");
    assertEquals(4, merged.faces.size());
  }

  @Test
  void seedBfsPrunesUnreachableRoofLayerAndFallsBackWhenNoSeedMatches() throws Exception {
    LevelData level = new LevelData("900099997", "Test_Seed_Prune", null, List.of());
    level.worldSize = 64; // 4 x 4 sectors
    level.useTerrain = true;
    level.terrain = flatTerrain(32, 10.0f);

    // Disconnected elevated roof at z = 25.0 m (unreachable from terrain at z = 10.0 m)
    MeshData roofMesh = horizontalQuad(0, 0, 20, 20, 0, CollisionIntention.PHYSICAL.getId(), 0);
    Map<String, List<MeshData>> meshes = Map.of("roof.cgf", List.of(roofMesh));

    EntityEntry roofEntity = new EntityEntry();
    roofEntity.mesh = "roof.cgf";
    roofEntity.type = EntryType.NONE;
    roofEntity.pos = new Vector3(20, 20, 25);
    roofEntity.angle = new Vector3(0, 0, 0);
    roofEntity.scale = new Vector3(1, 1, 1);
    level.entityEntries = List.of(roofEntity);

    // Without seeds: both terrain (layer 0) and roof (layer >= 1) exist
    BanvCodec.BanvContainer unpruned = BanvNavBuilder.build(level, meshes, name -> false);
    assertNotNull(unpruned);
    assertTrue(unpruned.sectors().stream().anyMatch(s -> s.layer() >= 1));

    // With seed on terrain (30, 30, 10): unreachable roof layer is pruned completely!
    BanvCodec.BanvContainer pruned = BanvNavBuilder.build(level, meshes, name -> false, List.of(new float[] { 30f, 30f, 10f }));
    assertNotNull(pruned);
    assertTrue(pruned.sectors().stream().noneMatch(s -> s.layer() >= 1), "Unreachable roof layer must be pruned by seed BFS");
    BanvCodec.ValidationSummary summary = BanvCodec.validate(BanvCodec.encodeToBytes(pruned));
    assertTrue(summary.nodes() > 0);
    assertTrue(summary.uniformSectors() > 0, "Terrain sectors must stay compact UNIFORM/DENSE");

    // With non-matching seed far away: must fall back cleanly and NEVER return empty
    BanvCodec.BanvContainer fallback = BanvNavBuilder.build(level, meshes, name -> false, List.of(new float[] { 30f, 30f, 500f }));
    assertNotNull(fallback);
    assertTrue(fallback.nodeCount() > 0);
  }
}
