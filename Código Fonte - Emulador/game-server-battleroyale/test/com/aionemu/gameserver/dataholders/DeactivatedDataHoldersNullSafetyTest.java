package com.aionemu.gameserver.dataholders;

import static org.junit.jupiter.api.Assertions.*;

import java.util.HashSet;

import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.model.Race;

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

		HouseData houseData = new HouseData();
		assertEquals(0, houseData.size());
		assertTrue(houseData.getLands().isEmpty());
		assertTrue(houseData.getAddresses(800040000).isEmpty());
		assertNull(houseData.getAddress(2001));
		assertNull(houseData.getStudioAddress(Race.ELYOS));
		houseData.afterUnmarshal(null, null);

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

		HousingObjectData housingObjectData = new HousingObjectData();
		assertEquals(0, housingObjectData.size());
		assertNull(housingObjectData.getTemplateById(1));
		housingObjectData.afterUnmarshal(null, null);

		PortalLocData portalLocData = new PortalLocData();
		assertEquals(0, portalLocData.size());
		assertNull(portalLocData.getPortalLoc(1));
		portalLocData.afterUnmarshal(null, null);

		Portal2Data portal2Data = new Portal2Data();
		assertEquals(0, portal2Data.size());
		assertFalse(portal2Data.isPortalNpc(1));
		assertNull(portal2Data.getPortalScroll("none"));
		portal2Data.afterUnmarshal(null, null);

		HouseBuildingData houseBuildingData = new HouseBuildingData();
		assertEquals(0, houseBuildingData.size());
		assertNull(houseBuildingData.getBuilding(1));
		houseBuildingData.afterUnmarshal(null, null);

		HousePartsData housePartsData = new HousePartsData();
		assertEquals(0, housePartsData.size());
		assertNull(housePartsData.getPartById(1));
		housePartsData.afterUnmarshal(null, null);

		HouseNpcsData houseNpcsData = new HouseNpcsData();
		assertEquals(0, houseNpcsData.size());
		assertNull(houseNpcsData.getSpawnsByAddress(1));
		houseNpcsData.afterUnmarshal(null, null);

		CuringObjectsData curingObjectsData = new CuringObjectsData();
		assertEquals(0, curingObjectsData.size());
		assertTrue(curingObjectsData.getCuringObject().isEmpty());
		curingObjectsData.afterUnmarshal(null, null);

		TownSpawnsData townSpawnsData = new TownSpawnsData();
		assertEquals(0, townSpawnsData.getSpawnsCount());
		assertTrue(townSpawnsData.getSpawns(1, 1).isEmpty());
		assertEquals(0, townSpawnsData.getWorldIdForTown(1));
		townSpawnsData.addAllNpcIdsToSet(new HashSet<>());
		townSpawnsData.afterUnmarshal(null, null);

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
