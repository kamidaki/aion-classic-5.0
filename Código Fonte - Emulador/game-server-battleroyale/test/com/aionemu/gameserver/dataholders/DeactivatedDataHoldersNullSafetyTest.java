package com.aionemu.gameserver.dataholders;

import static org.junit.jupiter.api.Assertions.*;

import org.junit.jupiter.api.Test;

/**
 * Verifies that every deactivated or optional StaticData holder instantiated via its default constructor
 * is null-safe for all read operations without having gone through JAXB unmarshalling.
 */
class DeactivatedDataHoldersNullSafetyTest {

	@Test
	void defaultConstructedDeactivatedHoldersAreNullSafe() {
		StaticDoorData staticDoorData = new StaticDoorData();
		assertEquals(0, staticDoorData.size());
		assertTrue(staticDoorData.getStaticDoors(800040000).isEmpty());
		assertNull(staticDoorData.getStaticDoor(800040000, 1));
		staticDoorData.afterUnmarshal(null, null);

		HotspotData hotspotData = new HotspotData();
		assertEquals(0, hotspotData.size());
		assertTrue(hotspotData.getHotspotTemplates().isEmpty());
		assertNull(hotspotData.getHotspotTemplateById(1));

		ChestData chestData = new ChestData();
		assertEquals(0, chestData.size());
		assertNull(chestData.getChestTemplate(1));
		chestData.afterUnmarshal(null, null);

		VortexData vortexData = new VortexData();
		assertEquals(0, vortexData.size());
		assertNull(vortexData.getVortexLocation(800040000));
		assertTrue(vortexData.getVortexLocations().isEmpty());
		vortexData.afterUnmarshal(null, null);

		RiftData riftData = new RiftData();
		assertEquals(0, riftData.size());
		assertTrue(riftData.getRiftLocations().isEmpty());
		riftData.afterUnmarshal(null, null);

		FlyRingData flyRingData = new FlyRingData();
		assertEquals(0, flyRingData.size());
		assertTrue(flyRingData.getFlyRingTemplates().isEmpty());

		RoadData roadData = new RoadData();
		assertEquals(0, roadData.size());
		assertTrue(roadData.getRoadTemplates().isEmpty());

		FlyPathData flyPathData = new FlyPathData();
		assertEquals(0, flyPathData.size());
		assertNull(flyPathData.getPathTemplate(1));
		flyPathData.afterUnmarshal(null, null);

		WindstreamData windstreamData = new WindstreamData();
		assertEquals(0, windstreamData.size());
		assertNull(windstreamData.getStreamTemplate(800040000));
		windstreamData.afterUnmarshal(null, null);

		PortalLocData portalLocData = new PortalLocData();
		assertEquals(0, portalLocData.size());
		assertNull(portalLocData.getPortalLoc(1));
		portalLocData.afterUnmarshal(null, null);

		Portal2Data portal2Data = new Portal2Data();
		assertEquals(0, portal2Data.size());
		assertFalse(portal2Data.isPortalNpc(1));
		assertNull(portal2Data.getPortalScroll("none"));
		portal2Data.afterUnmarshal(null, null);

		CuringObjectsData curingObjectsData = new CuringObjectsData();
		assertEquals(0, curingObjectsData.size());
		assertTrue(curingObjectsData.getCuringObject().isEmpty());
		curingObjectsData.afterUnmarshal(null, null);

		WalkerData walkerData = new WalkerData();
		assertEquals(0, walkerData.size());
		assertNull(walkerData.getWalkerTemplate("none"));
		assertTrue(walkerData.getTemplates().isEmpty());
		walkerData.afterUnmarshal(null, null);

		ZoneData zoneData = new ZoneData();
		assertEquals(0, zoneData.size());
		assertTrue(zoneData.getZones().isEmpty());
		zoneData.afterUnmarshal(null, null);

		SpawnsData spawnsData = new SpawnsData();
		assertEquals(0, spawnsData.size());
		assertTrue(spawnsData.getSpawnsByWorldId(800040000).isEmpty());
		spawnsData.afterUnmarshal(null, null);

		NpcSkillData npcSkillData = new NpcSkillData();
		assertEquals(0, npcSkillData.size());
		assertNull(npcSkillData.getNpcSkillList(1));
		npcSkillData.afterUnmarshal(null, null);
	}
}
