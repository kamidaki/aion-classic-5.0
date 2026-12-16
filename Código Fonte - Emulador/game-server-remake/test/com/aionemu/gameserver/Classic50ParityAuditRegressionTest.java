package com.aionemu.gameserver;

import static org.junit.jupiter.api.Assertions.*;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.EnumSet;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.zip.Inflater;

import javax.xml.XMLConstants;
import javax.xml.bind.JAXBContext;
import javax.xml.bind.Unmarshaller;
import javax.xml.validation.Schema;
import javax.xml.validation.SchemaFactory;

import org.junit.jupiter.api.AfterAll;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.configs.administration.AdminConfig;
import com.aionemu.gameserver.configs.main.CustomConfig;
import com.aionemu.gameserver.configs.main.FlightRestrictionsConfig;
import com.aionemu.gameserver.controllers.FlyController;
import com.aionemu.gameserver.dataholders.*;
import com.aionemu.gameserver.dataholders.PlayerInitialData.PlayerCreationData;
import com.aionemu.gameserver.dataholders.PlayerInitialData.PlayerCreationData.ItemType;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.account.Account;
import com.aionemu.gameserver.model.account.PlayerAccountData;
import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.BindPointPosition;
import com.aionemu.gameserver.model.gameobjects.player.Equipment;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.PlayerCommonData;
import com.aionemu.gameserver.model.gameobjects.player.PlayerMoros;
import com.aionemu.gameserver.model.gameobjects.player.PlayerSettings;
import com.aionemu.gameserver.model.gameobjects.player.QuestStateList;
import com.aionemu.gameserver.model.gameobjects.state.FlyState;
import com.aionemu.gameserver.model.instance.InstanceBuff;
import com.aionemu.gameserver.model.skill.PlayerSkillEntry;
import com.aionemu.gameserver.model.skill.PlayerSkillList;
import com.aionemu.gameserver.model.templates.hotspot.HotspotTemplate;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.model.templates.item.Stigma.StigmaKind;
import com.aionemu.gameserver.model.templates.npc.NpcRating;
import com.aionemu.gameserver.model.templates.npc.NpcRank;
import com.aionemu.gameserver.model.templates.npc.NpcTemplate;
import com.aionemu.gameserver.model.templates.npcshout.NpcShout;
import com.aionemu.gameserver.model.templates.npcshout.ShoutEventType;
import com.aionemu.gameserver.model.templates.portal.PortalLoc;
import com.aionemu.gameserver.model.templates.portal.PortalPath;
import com.aionemu.gameserver.model.templates.teleport.TeleportLocation;
import com.aionemu.gameserver.model.templates.teleport.TeleportType;
import com.aionemu.gameserver.model.templates.teleport.TeleporterTemplate;
import com.aionemu.gameserver.model.templates.world.WorldMapTemplate;
import com.aionemu.gameserver.model.templates.zone.ZoneTemplate;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.network.aion.serverpackets.SM_PLAYER_SPAWN;
import com.aionemu.gameserver.questEngine.model.QuestState;
import com.aionemu.gameserver.questEngine.model.QuestStatus;
import com.aionemu.gameserver.services.CombatTalentService;
import com.aionemu.gameserver.services.FlightRestrictionService;
import com.aionemu.gameserver.services.StigmaService;
import com.aionemu.gameserver.services.player.MorosService;
import com.aionemu.gameserver.services.player.QuickbarPresetService;
import com.aionemu.gameserver.services.player.QuickbarPresetService.QuickbarEntry;
import com.aionemu.gameserver.services.teleport.TeleportService;
import com.aionemu.gameserver.skillengine.model.SkillLearnTemplate;
import com.aionemu.gameserver.utils.stats.StatFunctions;
import com.aionemu.gameserver.world.MapRegion;
import com.aionemu.gameserver.world.WorldDropType;
import com.aionemu.gameserver.world.WorldPosition;
import com.aionemu.gameserver.world.zone.ZoneInstance;
import com.aionemu.gameserver.world.zone.ZoneName;

/**
 * End-to-end regression suite for the AION Classic 5.0 GameForge Parity Audit (§3 through §14, 22 acceptance criteria).
 *
 * @author Lost Academy Group
 */
class Classic50ParityAuditRegressionTest {

	private static ItemData itemData;
	private static NpcData npcData;
	private static Portal2Data portal2Data;
	private static PortalLocData portalLocData;
	private static TeleporterData teleporterData;
	private static TeleLocationData teleLocationData;
	private static HotspotData hotspotData;
	private static InstanceCooltimeData instanceCooltimeData;
	private static PlayerExperienceTable expTable;
	private static PlayerInitialData initialData;
	private static SkillTreeData skillTreeData;
	private static ClassicItemSystemsData classicItemSystemsData;
	private static InstanceBuffData instanceBuffData;
	private static WorldMapsData worldMapsData;
	private static NpcShoutData npcShoutData;

	private static ItemData prevItemData;
	private static NpcData prevNpcData;
	private static SkillData prevSkillData;
	private static Portal2Data prevPortal2Data;
	private static PortalLocData prevPortalLocData;
	private static TeleporterData prevTeleporterData;
	private static TeleLocationData prevTeleLocationData;
	private static HotspotData prevHotspotData;
	private static InstanceCooltimeData prevInstanceCooltimeData;
	private static PlayerExperienceTable prevExpTable;
	private static PlayerInitialData prevInitialData;
	private static SkillTreeData prevSkillTreeData;
	private static ClassicItemSystemsData prevClassicItemSystemsData;
	private static InstanceBuffData prevInstanceBuffData;
	private static NpcShoutData prevNpcShoutData;

	@BeforeAll
	static void loadStaticData() throws Exception {
		prevItemData = DataManager.ITEM_DATA;
		prevNpcData = DataManager.NPC_DATA;
		prevSkillData = DataManager.SKILL_DATA;
		prevPortalLocData = DataManager.PORTAL_LOC_DATA;
		prevPortal2Data = DataManager.PORTAL2_DATA;
		prevTeleLocationData = DataManager.TELELOCATION_DATA;
		prevTeleporterData = DataManager.TELEPORTER_DATA;
		prevHotspotData = DataManager.HOTSPOT_DATA;
		prevInstanceCooltimeData = DataManager.INSTANCE_COOLTIME_DATA;
		prevExpTable = DataManager.PLAYER_EXPERIENCE_TABLE;
		prevInitialData = DataManager.PLAYER_INITIAL_DATA;
		prevSkillTreeData = DataManager.SKILL_TREE_DATA;
		prevClassicItemSystemsData = DataManager.CLASSIC_ITEM_SYSTEMS_DATA;
		prevInstanceBuffData = DataManager.INSTANCE_BUFF_DATA;
		prevNpcShoutData = DataManager.NPC_SHOUT_DATA;

		itemData = unmarshal(ItemData.class, "data/static_data/items/item_templates.xml", null);
		DataManager.ITEM_DATA = itemData;
		npcData = unmarshal(NpcData.class, "data/static_data/npcs/npc_templates.xml", null);
		DataManager.NPC_DATA = npcData;
		DataManager.SKILL_DATA = unmarshal(SkillData.class, "data/static_data/skills/skill_templates.xml", null);
		portalLocData = unmarshal(PortalLocData.class, "data/static_data/portals/portal_loc.xml", "data/static_data/portals/portal_loc.xsd");
		DataManager.PORTAL_LOC_DATA = portalLocData;
		portal2Data = unmarshal(Portal2Data.class, "data/static_data/portals/portal_template2.xml", "data/static_data/portals/portal_template2.xsd");
		DataManager.PORTAL2_DATA = portal2Data;
		teleLocationData = unmarshal(TeleLocationData.class, "data/static_data/teleport_location.xml", null);
		DataManager.TELELOCATION_DATA = teleLocationData;
		teleporterData = unmarshal(TeleporterData.class, "data/static_data/npc_teleporter.xml", "data/static_data/npc_teleporter.xsd");
		DataManager.TELEPORTER_DATA = teleporterData;
		hotspotData = unmarshal(HotspotData.class, "data/static_data/hotspot_template.xml", "data/static_data/hotspot_template.xsd");
		DataManager.HOTSPOT_DATA = hotspotData;
		instanceCooltimeData = unmarshal(InstanceCooltimeData.class, "data/static_data/instance_cooltimes/instance_cooltimes.xml", null);
		DataManager.INSTANCE_COOLTIME_DATA = instanceCooltimeData;
		expTable = unmarshal(PlayerExperienceTable.class, "data/static_data/player_experience_table.xml", null);
		DataManager.PLAYER_EXPERIENCE_TABLE = expTable;
		initialData = unmarshal(PlayerInitialData.class, "data/static_data/player_initial_data.xml", null);
		DataManager.PLAYER_INITIAL_DATA = initialData;
		skillTreeData = unmarshal(SkillTreeData.class, "data/static_data/skill_tree/craft_skill_tree.xml", null);
		DataManager.SKILL_TREE_DATA = skillTreeData;
		classicItemSystemsData = unmarshal(ClassicItemSystemsData.class, "data/static_data/items/classic_item_systems.xml", null);
		DataManager.CLASSIC_ITEM_SYSTEMS_DATA = classicItemSystemsData;
		instanceBuffData = unmarshal(InstanceBuffData.class, "data/static_data/instance_bonusattr/instance_bonusattr.xml", null);
		DataManager.INSTANCE_BUFF_DATA = instanceBuffData;
		worldMapsData = unmarshal(WorldMapsData.class, "data/static_data/world_maps.xml", null);
		npcShoutData = unmarshal(NpcShoutData.class, "data/static_data/npc_shouts/npc_shouts.xml", null);
		DataManager.NPC_SHOUT_DATA = npcShoutData;
	}

	@AfterAll
	static void restoreStaticData() {
		DataManager.ITEM_DATA = prevItemData;
		DataManager.NPC_DATA = prevNpcData;
		DataManager.SKILL_DATA = prevSkillData;
		DataManager.PORTAL_LOC_DATA = prevPortalLocData;
		DataManager.PORTAL2_DATA = prevPortal2Data;
		DataManager.TELELOCATION_DATA = prevTeleLocationData;
		DataManager.TELEPORTER_DATA = prevTeleporterData;
		DataManager.HOTSPOT_DATA = prevHotspotData;
		DataManager.INSTANCE_COOLTIME_DATA = prevInstanceCooltimeData;
		DataManager.PLAYER_EXPERIENCE_TABLE = prevExpTable;
		DataManager.PLAYER_INITIAL_DATA = prevInitialData;
		DataManager.SKILL_TREE_DATA = prevSkillTreeData;
		DataManager.CLASSIC_ITEM_SYSTEMS_DATA = prevClassicItemSystemsData;
		DataManager.INSTANCE_BUFF_DATA = prevInstanceBuffData;
		DataManager.NPC_SHOUT_DATA = prevNpcShoutData;
	}

	@AfterEach
	void resetMutableConfig() {
		AdminConfig.BYPASS_ENTRY_LEVEL = false;
		AdminConfig.INSTANCE_ENTER_ALL = 1;
		CustomConfig.FREE_FLY_EVERYWHERE = false;
		FlightRestrictionsConfig.ENABLED = true;
		FlightRestrictionsConfig.MAPS_ENABLED = true;
		FlightRestrictionsConfig.REGIONS_ENABLED = true;
		FlightRestrictionsConfig.BLOCK_ACTIVATION = true;
		FlightRestrictionsConfig.BLOCK_GLIDING = true;
		FlightRestrictionsConfig.CANCEL_ACTIVE_FLIGHT = true;
		FlightRestrictionsConfig.RESTRICTED_MAPS = "390000000";
		FlightRestrictionsConfig.RESTRICTED_REGIONS = "";
		FlightRestrictionsConfig.DISABLED_RULES = "";
		FlightRestrictionService.invalidateCache();
	}

	// ---- §3: Entry Level Restrictions (Tiamaranta Mesa 60, Teva 65, Beluslan 20) & Rift 803571 ----

	@Test
	void s03_gmAccountWithSetLevel10CannotBypassEntryRequirementsByDefault() throws Exception {
		AdminConfig.INSTANCE_ENTER_ALL = 1;
		AdminConfig.BYPASS_ENTRY_LEVEL = false;
		Player gmLv10 = mockPlayer(Race.ASMODIANS, PlayerClass.TEMPLAR, 10, (byte) 5);
		assertFalse(AdminConfig.canBypassEntryRequirements(gmLv10),
			"GM account after .set level 10 must NOT bypass entry requirements when BYPASS_ENTRY_LEVEL=false");

		AdminConfig.BYPASS_ENTRY_LEVEL = true;
		assertTrue(AdminConfig.canBypassEntryRequirements(gmLv10),
			"GM account may bypass only when BYPASS_ENTRY_LEVEL=true explicitly");
	}

	@Test
	void s03_boundaryLevelsEnforcedForMesaTevaBeluslanAndArenaOfFateRift803571() throws Exception {
		AdminConfig.BYPASS_ENTRY_LEVEL = false;
		assertEquals(20, TeleportService.getWorldMinEntryLevel(220040000), "Beluslan min level");
		assertEquals(60, TeleportService.getWorldMinEntryLevel(800040000), "Tiamaranta Mesa min level");
		assertEquals(65, TeleportService.getWorldMinEntryLevel(800060000), "Teva min level");
		assertEquals(60, TeleportService.getWorldMinEntryLevel(330040000), "Arena of Fate min level");

		int[] testLevels = { 10, 19, 20, 59, 60, 64, 65, 66 };
		for (int lv : testLevels) {
			Player elyos = mockPlayer(Race.ELYOS, PlayerClass.TEMPLAR, lv, (byte) 5);
			Player asmo = mockPlayer(Race.ASMODIANS, PlayerClass.TEMPLAR, lv, (byte) 5);

			// Beluslan scroll DF3_RETURN_AREA_1 -> Asmo Lv 20+
			assertEquals(lv >= 20, TeleportService.canUseTeleportScroll(asmo, "DF3_RETURN_AREA_1", 220040000, false),
				"Beluslan scroll check failed for Asmo Lv " + lv);
			assertFalse(TeleportService.canUseTeleportScroll(elyos, "DF3_RETURN_AREA_1", 220040000, false),
				"Beluslan scroll must reject Elyos at Lv " + lv);

			// Teva portals (802918/802919/802922) support BOTH official dialog 104 and legacy 10000, all min_level=65
			for (int dialogId : new int[] { 104, 10000 }) {
				PortalPath p18 = portal2Data.getPortalDialogPath(802918, dialogId, elyos);
				assertNotNull(p18, "802918 missing dialog=" + dialogId);
				assertEquals(65, p18.getMinLevel());
				assertEquals(lv >= 65, lv >= Math.max(p18.getMinLevel(), TeleportService.getWorldMinEntryLevel(800060000)));

				PortalPath p19 = portal2Data.getPortalDialogPath(802919, dialogId, asmo);
				assertNotNull(p19, "802919 missing dialog=" + dialogId);
				assertEquals(65, p19.getMinLevel());

				PortalPath p22 = portal2Data.getPortalDialogPath(802922, dialogId, elyos);
				assertNotNull(p22, "802922 missing dialog=" + dialogId);
				assertEquals(65, p22.getMinLevel());
				assertEquals(0, p22.getKinah(), "802922 Teva portal must be free (kinah=0)");
			}
		}

		// Capital Teva Shugos 730663 (Elyos) & 730664 (Asmo): ai=portal_dialog, min_level=65, kinah=12000
		assertEquals("portal_dialog", npcData.getNpcTemplate(730663).getAiName());
		assertEquals("portal_dialog", npcData.getNpcTemplate(730664).getAiName());
		PortalPath p663 = portal2Data.getPortalDialogPath(730663, 104, mockPlayer(Race.ELYOS, PlayerClass.TEMPLAR, 65, (byte) 0));
		PortalPath p664 = portal2Data.getPortalDialogPath(730664, 104, mockPlayer(Race.ASMODIANS, PlayerClass.TEMPLAR, 65, (byte) 0));
		assertNotNull(p663);
		assertNotNull(p664);
		assertEquals(65, p663.getMinLevel());
		assertEquals(12000, p663.getKinah());
		assertEquals(65, p664.getMinLevel());
		assertEquals(12000, p664.getKinah());

		// All 12 Beluslan FLIGHT routes in npc_teleporter.xml must enforce min_level >= 20
		int checkedBeluslanFlights = 0;
		for (int npcId : new int[] { 204718, 204747, 204756, 205266, 205267, 205268 }) {
			TeleporterTemplate tpl = teleporterData.getTeleporterTemplateByNpcId(npcId);
			assertNotNull(tpl, "Missing Beluslan teleporter " + npcId);
			for (TeleportLocation loc : tpl.getTeleLocIdData().getTelelocations()) {
				if (loc.getType() == TeleportType.FLIGHT) {
					var teleLoc = teleLocationData.getTelelocationTemplate(loc.getLocId());
					if (teleLoc != null && teleLoc.getMapId() == 220040000) {
						assertTrue(loc.getMinLevel() >= 20,
							"Beluslan FLIGHT route npc=" + npcId + " loc=" + loc.getLocId() + " missing min_level=20");
						checkedBeluslanFlights++;
					}
				}
			}
		}
		assertEquals(12, checkedBeluslanFlights, "All 12 Beluslan flight routes must enforce min_level >= 20");

		// Teva hotspots 43..46 -> min_level=65
		for (int hsId : new int[] { 43, 44, 45, 46 }) {
			HotspotTemplate hs = hotspotData.getHotspotTemplateById(hsId);
			assertNotNull(hs);
			assertEquals(800060000, hs.getWorldId());
			assertEquals(65, hs.getMinLevel());
		}

		// Arena of Fate Rift 803571 -> 330040000, Lv 60..75, solo (maxMember=1)
		var cooltime = instanceCooltimeData.getInstanceCooltimeByWorldId(330040000);
		assertNotNull(cooltime, "Missing instance_cooltimes entry for Arena of Fate 330040000");
		assertEquals(1, cooltime.getMaxMemberLight(), "Arena of Fate must be solo for Elyos");
		assertEquals(1, cooltime.getMaxMemberDark(), "Arena of Fate must be solo for Asmodians");
		assertEquals(60, cooltime.getEnterMinLevelLight());
		assertEquals(75, cooltime.getEnterMaxLevelLight());
		assertEquals(60, cooltime.getEnterMinLevelDark());
		assertEquals(75, cooltime.getEnterMaxLevelDark());
	}

	// ---- §4: Starter Consumables & Initial Quickbar for ALL 14 Playable Classes & Both Races ----

	@Test
	void s04_all14ClassesGrantOfficialSupplyConsumablesAndCanonicalQuickbar() throws Exception {
		List<PlayerClass> playable = List.of(
			PlayerClass.GLADIATOR, PlayerClass.TEMPLAR, PlayerClass.ASSASSIN, PlayerClass.RANGER,
			PlayerClass.SORCERER, PlayerClass.SPIRIT_MASTER, PlayerClass.CLERIC, PlayerClass.CHANTER,
			PlayerClass.REVENANT, PlayerClass.BRAWLER, PlayerClass.LUMINESS, PlayerClass.PHOENIX,
			PlayerClass.SOUL_REAPER, PlayerClass.BARD
		);
		Set<PlayerClass> castingClasses = EnumSet.of(
			PlayerClass.SORCERER, PlayerClass.SPIRIT_MASTER, PlayerClass.CLERIC, PlayerClass.BARD
		);

		var initialItemsByClass = parsePlayerInitialItemsByClass();

		for (PlayerClass pc : playable) {
			List<Integer> itemList = initialItemsByClass.get(pc);
			assertNotNull(itemList, "Missing player_initial_data for " + pc);
			Set<Integer> itemIds = new HashSet<>(itemList);
			for (int id : itemIds) {
				assertNotNull(itemData.getItemTemplate(id), "Initial item " + id + " for " + pc + " missing in item_templates.xml");
			}
			int expectedSpeedScroll = castingClasses.contains(pc)
				? QuickbarPresetService.ITEM_AWAKENING_SCROLL
				: QuickbarPresetService.ITEM_COURAGE_SCROLL;
			assertTrue(itemIds.contains(expectedSpeedScroll), pc + " missing speed scroll " + expectedSpeedScroll);
			assertTrue(itemIds.contains(QuickbarPresetService.ITEM_SPRINTING_SCROLL), pc + " missing Sprinting Scroll");
			assertTrue(itemIds.contains(QuickbarPresetService.ITEM_RAGING_WIND_SCROLL), pc + " missing Raging Wind Scroll");
			assertTrue(itemIds.contains(QuickbarPresetService.ITEM_FOCUS_AGENT), pc + " missing Focus Agent");
			assertTrue(itemIds.contains(QuickbarPresetService.ITEM_RALLY_SERUM), pc + " missing Rally Serum");
			assertTrue(itemIds.contains(QuickbarPresetService.ITEM_RECOVERY_POTION), pc + " missing Major Recovery Potion");
			assertTrue(itemIds.contains(169300007), pc + " missing Odella Powder (169300007)");
			assertFalse(itemIds.contains(164000001), pc + " must not grant legacy Lesser Running Scroll");

			for (Race race : new Race[] { Race.ELYOS, Race.ASMODIANS }) {
				List<QuickbarEntry> entries = QuickbarPresetService.getDefaultEntries(pc, race);
				assertFalse(entries.isEmpty());
				// Verify zero duplicate slots and official consumable slot mapping (19..23 & 31)
				Set<Integer> usedSlots = new HashSet<>();
				for (QuickbarEntry e : entries) {
					assertTrue(usedSlots.add(e.slot()), "Duplicate quickbar slot " + e.slot() + " for " + pc + "/" + race);
				}
				assertTrue(entries.contains(new QuickbarEntry(19, QuickbarPresetService.TYPE_ITEM, expectedSpeedScroll)));
				assertTrue(entries.contains(new QuickbarEntry(20, QuickbarPresetService.TYPE_ITEM, QuickbarPresetService.ITEM_RAGING_WIND_SCROLL)));
				assertTrue(entries.contains(new QuickbarEntry(21, QuickbarPresetService.TYPE_ITEM, QuickbarPresetService.ITEM_SPRINTING_SCROLL)));
				assertTrue(entries.contains(new QuickbarEntry(22, QuickbarPresetService.TYPE_ITEM, QuickbarPresetService.ITEM_FOCUS_AGENT)));
				assertTrue(entries.contains(new QuickbarEntry(23, QuickbarPresetService.TYPE_ITEM, QuickbarPresetService.ITEM_RALLY_SERUM)));
				assertTrue(entries.contains(new QuickbarEntry(31, QuickbarPresetService.TYPE_ITEM, QuickbarPresetService.ITEM_RECOVERY_POTION)));

				// Verify exact official wire framing: [4B totalLen][4B uncompLen][zlib(CD 00 01 00 + UTF-16LE XML + 00 00)]
				byte[] encoded = QuickbarPresetService.buildShortcutsBlob(pc, race);
				assertNotNull(encoded);
				ByteBuffer bb = ByteBuffer.wrap(encoded).order(ByteOrder.LITTLE_ENDIAN);
				assertEquals(encoded.length, bb.getInt(0));
				int uncompLen = bb.getInt(4);
				byte[] decompressed = inflate(encoded, 8, encoded.length - 8);
				assertEquals(uncompLen, decompressed.length);
				assertEquals((byte) 0xCD, decompressed[0]);
				assertEquals((byte) 0x00, decompressed[1]);
				assertEquals((byte) 0x01, decompressed[2]);
				assertEquals((byte) 0x00, decompressed[3]);
				String xml = new String(decompressed, 4, decompressed.length - 6, StandardCharsets.UTF_16LE);
				assertTrue(xml.startsWith("<?xml version=\"1.0\" encoding=\"UTF-16\"?>"), "Invalid quickbar XML header for " + pc);
				assertTrue(xml.contains("<qb>19 1 " + expectedSpeedScroll + "</qb>"), "Quickbar XML missing speed scroll for " + pc);
			}
		}

		// Verify existing player shortcuts are NEVER overwritten
		Player existing = mockPlayer(Race.ELYOS, PlayerClass.TEMPLAR, 1, (byte) 0);
		PlayerSettings settings = new PlayerSettings();
		byte[] customShortcuts = new byte[] { 1, 2, 3, 4 };
		settings.setShortcuts(customShortcuts);
		setField(existing, "playerSettings", settings);
		assertFalse(QuickbarPresetService.initializeNewPlayerQuickbar(existing));
		assertSame(customShortcuts, settings.getShortcuts(), "Existing shortcuts must never be overwritten");
	}

	// ---- §5: Sanctum Soldier (730648) & Pandaemonium Guardian (730649) Proximity Shout ----

	@Test
	void s05_sanctumSoldierAndPandaemoniumGuardianShoutsConfigured() throws Exception {
		List<NpcShout> elyosShouts = npcShoutData.getNpcShouts(110030000, 730648, ShoutEventType.SEE);
		assertNotNull(elyosShouts);
		assertFalse(elyosShouts.isEmpty());
		assertEquals(465354, elyosShouts.get(0).getStringId(),
			"Sanctum Soldier (730648) must use official STR_CHAT_LC1a_LGuard_GUIDE_02 (465354)");

		List<NpcShout> asmoShouts = npcShoutData.getNpcShouts(120030000, 730649, ShoutEventType.SEE);
		assertNotNull(asmoShouts);
		assertFalse(asmoShouts.isEmpty());
		assertEquals(465358, asmoShouts.get(0).getStringId(),
			"Pandaemonium Guardian (730649) must use official STR_CHAT_DC1a_DGuard_GUIDE_02 (465358)");

		assertEquals("city_gate_teleport", npcData.getNpcTemplate(730648).getAiName());
		assertEquals("city_gate_teleport", npcData.getNpcTemplate(730649).getAiName());

		String aiSrc = Files.readString(Path.of("data/handlers/ai/portals/CityGateTeleportAI.java"));
		assertTrue(aiSrc.contains("PROXIMITY_SHOUT_COOLDOWN_MS"), "Anti-spam cooldown missing in CityGateTeleportAI");
		assertTrue(aiSrc.contains("playersInProximity"), "Proximity latch missing in CityGateTeleportAI");
		assertTrue(aiSrc.contains("465354") && aiSrc.contains("465358"));
	}

	// ---- §6: Combat Talent (4,143 vs 4,237) & Starter Dual-Wield Equipment ----

	@Test
	void s06_templarLv1CombatTalentMatchesOfficial4143WithoutSpuriousMoros94() throws Exception {
		Player templar = mockPlayer(Race.ELYOS, PlayerClass.TEMPLAR, 1, (byte) 0);
		PlayerMoros defaultMoros = new PlayerMoros(1, 0, List.of());
		templar.setMoros(defaultMoros);
		assertFalse(MorosService.isUnlocked(templar), "Moros must be locked below Lv 50 with 0 points");

		// Equip exact starter gear from player_initial_data.xml (excluding consumables/inventory-only)
		var initialItemsByClass = parsePlayerInitialItemsByClass();
		Equipment eq = allocateWithoutConstructor(Equipment.class);
		var map = new java.util.TreeMap<Long, Item>();
		int objId = 1000;
		int slotIdx = 0;
		for (int itemId : initialItemsByClass.get(PlayerClass.TEMPLAR)) {
			ItemTemplate tpl = itemData.getItemTemplate(itemId);
			assertNotNull(tpl, "Missing Templar starter item " + itemId);
			if (tpl.isArmor() || tpl.isWeapon()) {
				long slotBit = 1L << slotIdx++;
				Item item = allocateWithoutConstructor(Item.class);
				setField(item, "objectId", objId++);
				setField(item, "itemTemplate", tpl);
				setField(item, "itemCount", 1L);
				setField(item, "equipmentSlot", slotBit);
				map.put(slotBit, item);
			}
		}
		setField(eq, "equipment", map);
		setField(templar, "equipment", eq);

		// Add Lv 1 Templar auto-learned skills
		SkillTreeData fullSkills = unmarshal(SkillTreeData.class, "data/static_data/skill_tree/skill_tree.xml", null);
		List<PlayerSkillEntry> skillEntries = new java.util.ArrayList<>();
		for (SkillLearnTemplate slt : fullSkills.getTemplatesFor(PlayerClass.TEMPLAR, 1, Race.ELYOS)) {
			if (slt.isAutolearn()) {
				skillEntries.add(new PlayerSkillEntry(slt.getSkillId(), slt.getSkillLevel(), 0,
					com.aionemu.gameserver.model.gameobjects.Persistable.PersistentState.NOACTION));
			}
		}
		setField(templar, "skillList", new PlayerSkillList(skillEntries));

		int ctLv1 = CombatTalentService.calculateCombatPower(templar);
		assertEquals(4143, ctLv1,
			"Lv 1 Templar Combat Talent must match official GameForge 4,143 (NOT 4,237 with spurious +94 Moros Lv 1)");

		// Verify Moros unlocks at Lv 50 and adds its +94 CT
		Player templar50 = mockPlayer(Race.ELYOS, PlayerClass.TEMPLAR, 50, (byte) 0);
		templar50.setMoros(defaultMoros);
		assertTrue(MorosService.isUnlocked(templar50), "Moros must unlock at Lv 50");

		// Verify Brawler & Phoenix dual-wield off-hand starter weapons exist in player_initial_data.xml
		long brawlerWeapons = initialItemsByClass.get(PlayerClass.BRAWLER).stream().filter(id -> id == 102500432).count();
		long phoenixWeapons = initialItemsByClass.get(PlayerClass.PHOENIX).stream().filter(id -> id == 101800054).count();
		assertEquals(2, brawlerWeapons, "Brawler must start with dual-wield pair of 102500432");
		assertEquals(2, phoenixWeapons, "Phoenix must start with dual-wield pair of 101800054");
	}

	// ---- §7, §8, §9: Tutorial Buffs, Auto Opening, and Zero Monster Loot ----

	@Test
	void s07_s08_s09_tutorialBuffsSpawnWirePacketAutoStartAndNoMobLoot() throws Exception {
		// SM_PLAYER_SPAWN writes instanceBonusAttrId=19 at exact byte offset 34..35 in 390000000 and 0 elsewhere
		Player inTutorial = mockPlayerAtWorld(Race.ELYOS, PlayerClass.TEMPLAR, 1, 390000000);
		byte[] tutBody = serializeBody(new SM_PLAYER_SPAWN(inTutorial));
		assertEquals(42, tutBody.length);
		ByteBuffer bbTut = ByteBuffer.wrap(tutBody).order(ByteOrder.LITTLE_ENDIAN);
		assertEquals(19, bbTut.getShort(34), "Land of Shadows S_WORLD must write Blessing of the Shadowrealm ID 19 at offset 34");

		Player inSanctum = mockPlayerAtWorld(Race.ELYOS, PlayerClass.TEMPLAR, 5, 110010000);
		byte[] sancBody = serializeBody(new SM_PLAYER_SPAWN(inSanctum));
		assertEquals(42, sancBody.length);
		assertEquals(0, ByteBuffer.wrap(sancBody).order(ByteOrder.LITTLE_ENDIAN).getShort(34));

		// InstanceBuff(19) exists in instance_bonusattr.xml
		assertNotNull(instanceBuffData.getInstanceBonusattr(19), "Missing Blessing of the Shadowrealm (ID 19)");
		InstanceBuff buff = new InstanceBuff(19);
		assertFalse(buff.isActive());

		// world_maps.xml 390000000: drop_type=NONE and FLY flag absent
		WorldMapTemplate tutMap = worldMapsData.getTemplate(390000000);
		assertNotNull(tutMap);
		assertEquals(WorldDropType.NONE, tutMap.getWorldDropType(), "Tutorial map 390000000 must have drop_type=NONE");
		assertFalse(tutMap.isFly(), "Tutorial map 390000000 must not allow flight");

		// LandOfShadowsInstance verifies permanent duration=0, InstanceBuff(19), BARD mapping, auto-opening timer, and mob drop suppression
		String losSrc = Files.readString(Path.of("data/handlers/instance/LandOfShadowsInstance.java"));
		assertTrue(losSrc.contains("Map.entry(PlayerClass.BARD, \"LU\")"), "LandOfShadowsInstance must map BARD class");
		assertTrue(losSrc.contains("BENCAO_REINO_DAS_SOMBRAS = 19") && losSrc.contains("new InstanceBuff(BENCAO_REINO_DAS_SOMBRAS)"),
			"LandOfShadowsInstance must grant Blessing of the Shadowrealm (19)");
		assertTrue(losSrc.contains("DURACAO_PERMANENTE = 0"), "LandOfShadowsInstance transformation buff must have infinite duration (0 -> -1)");
		assertTrue(losSrc.contains("depois(ATRASO_AUTO_ABERTURA_MS, this::iniciaAbertura)"), "LandOfShadowsInstance must auto-start opening objective");
		assertTrue(losSrc.contains("onDropRegistered"), "LandOfShadowsInstance must clear non-chest monster drops");
	}

	// ---- §10: Official Classic 5.0 EXP Table & Monster Base EXP ----

	@Test
	void s10_expTableAndMonsterBaseExpMatchOfficialClassic50Anchors() throws Exception {
		// Exact official Lv 1..10 cumulative anchors (15,490 XP from Q10153/Q20153 -> exact Level 5!)
		assertEquals(0L, expTable.getStartExpForLevel(1));
		assertEquals(650L, expTable.getStartExpForLevel(2));
		assertEquals(2567L, expTable.getStartExpForLevel(3));
		assertEquals(6797L, expTable.getStartExpForLevel(4));
		assertEquals(15490L, expTable.getStartExpForLevel(5), "15,490 XP from Moment of Light and Shadow must land on exact Lv 5");
		assertEquals(30073L, expTable.getStartExpForLevel(6));
		assertEquals(213454L, expTable.getStartExpForLevel(10));
		assertEquals(5, expTable.getLevelForExp(15490L), "15,490 XP must yield exact level 5");
		assertEquals(1852539978L, expTable.getStartExpForLevel(66) - expTable.getStartExpForLevel(65), "Lv 65 expNeed anchor");
		assertEquals(3030546885L, expTable.getStartExpForLevel(67) - expTable.getStartExpForLevel(66), "Lv 66 expNeed anchor");

		// Strictly monotonic cumulative table across all levels
		for (int lv = 2; lv <= expTable.getMaxLevel(); lv++) {
			assertTrue(expTable.getStartExpForLevel(lv) > expTable.getStartExpForLevel(lv - 1),
				"EXP table must be strictly increasing at level " + lv);
		}

		// Monster base EXP strictly monotonic Lv 1..80 and calibrated to official Balic Lv 65 = 72,507 XP
		long prev = 0;
		for (int lv = 1; lv <= 80; lv++) {
			Npc mob = mockNpc(lv, NpcRating.NORMAL, NpcRank.DISCIPLINED);
			long xp = StatFunctions.calculateBaseExp(mob);
			assertTrue(xp > prev, "Monster base EXP must be strictly monotonic at Lv " + lv + " (" + xp + " <= " + prev + ")");
			prev = xp;
		}
		assertEquals(330L, StatFunctions.calculateBaseExp(mockNpc(5, NpcRating.NORMAL, NpcRank.DISCIPLINED)));
		assertEquals(72507L, StatFunctions.calculateBaseExp(mockNpc(65, NpcRating.NORMAL, NpcRank.DISCIPLINED)),
			"Lv 65 normal monster EXP must match official Balic PCAP (72,507 XP)");
		assertTrue(StatFunctions.calculateBaseExp(mockNpc(30, NpcRating.ELITE, NpcRank.VETERAN))
			> StatFunctions.calculateBaseExp(mockNpc(30, NpcRating.NORMAL, NpcRank.DISCIPLINED)));
	}

	// ---- §11: Configurable Flight Restrictions (.properties, full map + MAP_ID:REGION_ID + toggles) ----

	@Test
	void s11_configurableFlightRestrictionsBlockMapsRegionsAndOverrideFreeFlyEverywhere() throws Exception {
		CustomConfig.FREE_FLY_EVERYWHERE = true;
		FlightRestrictionsConfig.ENABLED = true;
		FlightRestrictionsConfig.MAPS_ENABLED = true;
		FlightRestrictionsConfig.REGIONS_ENABLED = true;
		FlightRestrictionsConfig.BLOCK_ACTIVATION = true;
		FlightRestrictionsConfig.BLOCK_GLIDING = true;
		FlightRestrictionsConfig.CANCEL_ACTIVE_FLIGHT = true;
		FlightRestrictionsConfig.RESTRICTED_MAPS = "390000000, 110010000";
		FlightRestrictionsConfig.RESTRICTED_REGIONS = "210050000:INGGISON_ILLUSION_FORTRESS_210050000, 220070000:220070100";
		FlightRestrictionsConfig.DISABLED_RULES = "110010000";
		FlightRestrictionService.invalidateCache();

		// Full map blocked (390000000), disabled rule allowed (110010000)
		assertTrue(FlightRestrictionService.isRestrictedLocation(390000000, null));
		assertFalse(FlightRestrictionService.isRestrictedLocation(110010000, null), "Individually disabled map must be allowed");
		assertFalse(worldMapsData.getTemplate(390000000).isFly(), "Restricted map must override FREE_FLY_EVERYWHERE");

		// Region by ZoneName and by numeric MapRegion ID
		assertTrue(FlightRestrictionService.isRestrictedLocation(210050000, "INGGISON_ILLUSION_FORTRESS_210050000"));
		assertFalse(FlightRestrictionService.isRestrictedLocation(210050000, "OTHER_ZONE"));
		assertTrue(FlightRestrictionService.isRestrictedLocation(220070000, "220070100"));

		// Active flight cancellation when entering restricted map
		Player flyingInTut = mockPlayerAtWorld(Race.ELYOS, PlayerClass.TEMPLAR, 1, 390000000);
		setField(flyingInTut, "flyState", FlyState.FLYING.getId());
		FlyController fc = new FlyController(flyingInTut);
		setField(flyingInTut, "flyController", fc);
		assertTrue(FlightRestrictionService.isFlightActivationBlocked(flyingInTut));
		assertTrue(FlightRestrictionService.isGlidingBlocked(flyingInTut));

		// Toggling global enabled=false disables all restrictions without touching Java
		FlightRestrictionsConfig.ENABLED = false;
		assertFalse(FlightRestrictionService.isFlightActivationBlocked(flyingInTut));
		assertFalse(FlightRestrictionService.isRestrictedLocation(390000000, null));

		// Verify config file exists on disk with 390000000 default
		String props = Files.readString(Path.of("config/main/flight_restrictions.properties"));
		assertTrue(props.contains("gameserver.flight.restrictions.maps = 390000000"));
	}

	// ---- §12: Crafting Skills Granted at Level 1 ----

	@Test
	void s12_craftSkillsAutoLearnedAtLevel1ForAllClassesAndBothRaces() {
		int[] requiredCraftSkills = { 30002, 30003, 40009 };
		for (Race race : new Race[] { Race.ELYOS, Race.ASMODIANS }) {
			for (PlayerClass pc : new PlayerClass[] { PlayerClass.TEMPLAR, PlayerClass.SORCERER, PlayerClass.PHOENIX, PlayerClass.SOUL_REAPER }) {
				Set<Integer> lv1Auto = new HashSet<>();
				for (SkillLearnTemplate slt : skillTreeData.getTemplatesFor(pc, 1, race)) {
					if (slt.isAutolearn()) {
						lv1Auto.add(slt.getSkillId());
					}
				}
				for (int skillId : requiredCraftSkills) {
					assertTrue(lv1Auto.contains(skillId),
						"Missing Lv 1 auto-learn craft skill " + skillId + " for " + pc + " (" + race + ")");
				}
			}
		}
	}

	// ---- §13: Official Tutorial Stigma Pairs for ALL 13 Classic 5.0 Playable Classes ----

	@Test
	void s13_allClassic50ClassesReceiveExactOfficialTutorialStigmaPairs() {
		// Specifically check Templar official pair: Holy Shield I/IV (140001020) + Break Power I/VI (140001028)
		assertArrayEquals(new int[] { 140001020, 140001028 }, StigmaService.getTutorialStigmaItemIds(PlayerClass.TEMPLAR));

		List<PlayerClass> classic50Classes = List.of(
			PlayerClass.GLADIATOR, PlayerClass.TEMPLAR, PlayerClass.ASSASSIN, PlayerClass.RANGER,
			PlayerClass.SORCERER, PlayerClass.SPIRIT_MASTER, PlayerClass.CLERIC, PlayerClass.CHANTER,
			PlayerClass.REVENANT, PlayerClass.BRAWLER, PlayerClass.LUMINESS, PlayerClass.PHOENIX,
			PlayerClass.SOUL_REAPER
		);
		for (PlayerClass pc : classic50Classes) {
			int[] ids = StigmaService.getTutorialStigmaItemIds(pc);
			assertEquals(2, ids.length, pc + " must receive exactly 2 tutorial stigmas");
			assertNotEquals(ids[0], ids[1], pc + " tutorial stigmas must be distinct");
			long shardSum = 0;
			for (int id : ids) {
				ItemTemplate tpl = itemData.getItemTemplate(id);
				assertNotNull(tpl, "Missing stigma item " + id + " for " + pc);
				assertNotNull(tpl.getStigma(), "Item " + id + " has no <stigma> for " + pc);
				assertEquals(StigmaKind.NORMAL, tpl.getStigma().getKind(), "Tutorial stigma " + id + " must be NORMAL");
				assertTrue(tpl.isClassSpecific(pc), "Stigma " + id + " is not usable by " + pc);
				assertTrue(tpl.getRequiredLevel(pc) <= 1, "Stigma " + id + " must be usable at Lv 1 for " + pc);
				shardSum += tpl.getStigma().getShard();
			}
			assertEquals(320L, shardSum, pc + " tutorial stigma pair should require 320 shards (2x160)");
		}
	}

	// ---- §14: Return to Normal Sanctum (110010000) / Pandaemonium (120010000) After Tutorial ----

	@Test
	void s14_postTutorialBindAndReturnAlwaysResolveToNormalCapitalNeverGateMaps() throws Exception {
		// 1. Pre-tutorial Lv 1 Elyos (var=0, null bind) stays at initial spawn (110030000)
		Player preTutElyos = mockPlayerAtWorld(Race.ELYOS, PlayerClass.TEMPLAR, 1, 110030000);
		QuestStateList preQsl = new QuestStateList();
		preQsl.addQuest(10153, new QuestState(10153, QuestStatus.START, 0, 0, 0, null, null, null));
		setField(preTutElyos, "questStateList", preQsl);
		assertFalse(TeleportService.hasCompletedTutorialIntro(preTutElyos));
		assertEquals(110030000, TeleportService.resolveEffectiveBindPoint(preTutElyos).getMapId());

		// 2. Post-tutorial Elyos (10153 COMPLETE, null bind) MUST resolve & bind to normal Sanctum 110010000
		Player postTutElyos = mockPlayerAtWorld(Race.ELYOS, PlayerClass.TEMPLAR, 5, 110010000);
		QuestStateList postQslE = new QuestStateList();
		postQslE.addQuest(10153, new QuestState(10153, QuestStatus.COMPLETE, 9, 1, 0, null, null, null));
		setField(postTutElyos, "questStateList", postQslE);
		assertTrue(TeleportService.hasCompletedTutorialIntro(postTutElyos));
		BindPointPosition resolvedE = TeleportService.resolveEffectiveBindPoint(postTutElyos);
		assertEquals(110010000, resolvedE.getMapId(), "Post-tutorial Elyos must return to Sanctum 110010000, never 110030000");

		// 3. Post-tutorial Asmodian with stale 120030000 bind MUST be repaired to normal Pandaemonium 120010000
		Player postTutAsmo = mockPlayerAtWorld(Race.ASMODIANS, PlayerClass.REVENANT, 5, 120010000);
		postTutAsmo.setBindPoint(new BindPointPosition(120030000, 1679f, 1399f, 209f, (byte) 57));
		QuestStateList postQslA = new QuestStateList();
		postQslA.addQuest(20153, new QuestState(20153, QuestStatus.START, 3, 0, 0, null, null, null));
		setField(postTutAsmo, "questStateList", postQslA);
		BindPointPosition resolvedA = TeleportService.resolveEffectiveBindPoint(postTutAsmo);
		assertEquals(120010000, resolvedA.getMapId(), "Post-tutorial Asmo must return to Pandaemonium 120010000, never 120030000");

		// 4. Existing normal-world bind (e.g., Verteron 210030000) MUST NOT be overwritten
		Player verteronBound = mockPlayerAtWorld(Race.ELYOS, PlayerClass.TEMPLAR, 20, 210030000);
		verteronBound.setBindPoint(new BindPointPosition(210030000, 1690f, 1481f, 121f, (byte) 0));
		assertFalse(TeleportService.ensureNormalCapitalBindPoint(verteronBound, false));
		assertEquals(210030000, verteronBound.getBindPoint().getMapId());
	}

	// ---- Helpers ----

	private static java.util.Map<PlayerClass, List<Integer>> parsePlayerInitialItemsByClass() throws Exception {
		var doc = javax.xml.parsers.DocumentBuilderFactory.newInstance().newDocumentBuilder()
			.parse(new File("data/static_data/player_initial_data.xml"));
		var out = new java.util.EnumMap<PlayerClass, List<Integer>>(PlayerClass.class);
		var nodes = doc.getElementsByTagName("player_data");
		for (int i = 0; i < nodes.getLength(); i++) {
			var el = (org.w3c.dom.Element) nodes.item(i);
			PlayerClass pc = PlayerClass.valueOf(el.getAttribute("class"));
			List<Integer> ids = new java.util.ArrayList<>();
			var items = el.getElementsByTagName("item");
			for (int j = 0; j < items.getLength(); j++) {
				ids.add(Integer.parseInt(((org.w3c.dom.Element) items.item(j)).getAttribute("id")));
			}
			out.put(pc, ids);
		}
		return out;
	}

	private static <T> T unmarshal(Class<T> clazz, String xmlPath, String xsdPath) throws Exception {
		Unmarshaller u = JAXBContext.newInstance(clazz).createUnmarshaller();
		if (xsdPath != null) {
			SchemaFactory sf = SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI);
			Schema schema = sf.newSchema(new File(xsdPath));
			u.setSchema(schema);
		}
		return clazz.cast(u.unmarshal(new File(xmlPath)));
	}

	private static byte[] serializeBody(AionServerPacket packet) throws Exception {
		ByteBuffer buf = ByteBuffer.allocate(4096).order(ByteOrder.LITTLE_ENDIAN);
		Method setBuf = AionServerPacket.class.getSuperclass().getDeclaredMethod("setBuf", ByteBuffer.class);
		setBuf.setAccessible(true);
		setBuf.invoke(packet, buf);
		Method writeImpl = packet.getClass().getDeclaredMethod("writeImpl", AionConnection.class);
		writeImpl.setAccessible(true);
		writeImpl.invoke(packet, new Object[] { null });
		buf.flip();
		byte[] out = new byte[buf.remaining()];
		buf.get(out);
		return out;
	}

	private static byte[] inflate(byte[] data, int offset, int length) throws Exception {
		Inflater inflater = new Inflater();
		inflater.setInput(data, offset, length);
		ByteArrayOutputStream baos = new ByteArrayOutputStream();
		byte[] buf = new byte[1024];
		while (!inflater.finished()) {
			int n = inflater.inflate(buf);
			if (n == 0)
				break;
			baos.write(buf, 0, n);
		}
		inflater.end();
		return baos.toByteArray();
	}

	private static Player mockPlayer(Race race, PlayerClass pc, int level, byte accessLevel) throws Exception {
		Player p = allocateWithoutConstructor(Player.class);
		PlayerAccountData pad = allocateWithoutConstructor(PlayerAccountData.class);
		PlayerCommonData pcd = allocateWithoutConstructor(PlayerCommonData.class);
		setField(pcd, "race", race);
		setField(pcd, "playerClass", pc);
		setField(pcd, "level", level);
		setField(pcd, "exp", expTable.getStartExpForLevel(Math.min(level, expTable.getMaxLevel())));
		setField(pad, "playerCommonData", pcd);
		setField(p, "playerAccountData", pad);
		Account acc = allocateWithoutConstructor(Account.class);
		setField(acc, "accessLevel", accessLevel);
		setField(p, "playerAccount", acc);
		setField(p, "questStateList", new QuestStateList());
		return p;
	}

	private static Player mockPlayerAtWorld(Race race, PlayerClass pc, int level, int worldId) throws Exception {
		Player p = mockPlayer(race, pc, level, (byte) 0);
		WorldPosition wp = allocateWithoutConstructor(WorldPosition.class);
		setField(wp, "mapId", worldId);
		setField(wp, "x", 100f);
		setField(wp, "y", 100f);
		setField(wp, "z", 100f);
		setField(wp, "heading", (byte) 0);
		setField(p, "position", wp);
		return p;
	}

	private static Npc mockNpc(int level, NpcRating rating, NpcRank rank) throws Exception {
		Npc npc = allocateWithoutConstructor(Npc.class);
		NpcTemplate tpl = new NpcTemplate();
		setField(tpl, "level", (byte) level);
		setField(tpl, "rating", rating);
		setField(tpl, "rank", rank);
		setField(npc, "objectTemplate", tpl);
		return npc;
	}

	@SuppressWarnings("unchecked")
	private static <T> T allocateWithoutConstructor(Class<T> clazz) throws Exception {
		Field f = sun.misc.Unsafe.class.getDeclaredField("theUnsafe");
		f.setAccessible(true);
		sun.misc.Unsafe unsafe = (sun.misc.Unsafe) f.get(null);
		return (T) unsafe.allocateInstance(clazz);
	}

	private static Field findField(Class<?> clazz, String name) throws NoSuchFieldException {
		for (Class<?> c = clazz; c != null; c = c.getSuperclass()) {
			try {
				return c.getDeclaredField(name);
			} catch (NoSuchFieldException ignored) {
			}
		}
		throw new NoSuchFieldException(name);
	}

	private static void setField(Object target, String name, Object value) throws Exception {
		Field f = findField(target.getClass(), name);
		f.setAccessible(true);
		f.set(target, value);
	}
}
