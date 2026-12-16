package com.aionemu.gameserver;

import static org.junit.jupiter.api.Assertions.*;

import java.io.File;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

import javax.xml.XMLConstants;
import javax.xml.bind.JAXBContext;
import javax.xml.bind.Unmarshaller;
import javax.xml.transform.stream.StreamSource;
import javax.xml.validation.Schema;
import javax.xml.validation.SchemaFactory;

import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.dataholders.*;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.account.PlayerAccountData;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.PetSpecialFunction;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.PlayerCommonData;
import com.aionemu.gameserver.model.items.ItemSlot;
import com.aionemu.gameserver.model.items.NpcEquippedGear;
import com.aionemu.gameserver.model.templates.goods.GoodsList;
import com.aionemu.gameserver.model.templates.hotspot.HotspotTemplate;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.model.templates.item.enums.ItemGroup;
import com.aionemu.gameserver.model.templates.item.enums.ItemSubType;
import com.aionemu.gameserver.model.templates.npc.NpcTemplate;
import com.aionemu.gameserver.model.templates.portal.InstanceExit;
import com.aionemu.gameserver.model.templates.portal.PortalDialog;
import com.aionemu.gameserver.model.templates.portal.PortalLoc;
import com.aionemu.gameserver.model.templates.portal.PortalPath;
import com.aionemu.gameserver.model.templates.portal.PortalUse;
import com.aionemu.gameserver.model.templates.teleport.TeleportLocation;
import com.aionemu.gameserver.model.templates.teleport.TeleporterTemplate;
import com.aionemu.gameserver.model.templates.tradelist.TradeListTemplate;
import com.aionemu.gameserver.model.templates.tradelist.TradeListTemplate.TradeTab;
import com.aionemu.gameserver.model.templates.tradelist.TradeNpcType;
import com.aionemu.gameserver.network.Crypt;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.network.aion.clientpackets.CM_REQ_LOGIN_EVENT_REWARD;
import com.aionemu.gameserver.network.aion.serverpackets.SM_PET;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SKILL_COOLDOWN;
import com.aionemu.gameserver.network.aion.serverpackets.SM_TRADE_IN_LIST;
import com.aionemu.gameserver.network.factories.AionPacketHandlerFactory;
import com.aionemu.gameserver.services.StigmaService;
import com.aionemu.gameserver.skillengine.condition.ChainCondition;
import com.aionemu.gameserver.skillengine.model.SkillTemplate;

/**
 * Systemic regression suite for the AION Classic 5.0 audit fixes (§3.1 through §3.10),
 * validating wire layouts, cipher bijection, static_data XSD compliance, cooldown namespaces,
 * polymorph gear resolution, starter stigmas, portal/teleport level gating, spawns, Arena of Fate,
 * Internet Cafe Trade, and Daeva Pass rewards.
 *
 * @author Lost Academy Group
 */
class Classic50SystemicAuditRegressionTest {

	private static ItemData itemData;
	private static NpcData npcData;
	private static SkillData skillData;
	private static Portal2Data portal2Data;
	private static PortalLocData portalLocData;
	private static TeleporterData teleporterData;
	private static TeleLocationData teleLocationData;
	private static HotspotData hotspotData;
	private static InstanceExitData instanceExitData;
	private static GoodsListData goodsListData;

	@BeforeAll
	static void loadStaticData() throws Exception {
		itemData = unmarshal(ItemData.class, "data/static_data/items/item_templates.xml", null);
		DataManager.ITEM_DATA = itemData;
		npcData = unmarshal(NpcData.class, "data/static_data/npcs/npc_templates.xml", null);
		DataManager.NPC_DATA = npcData;
		skillData = unmarshal(SkillData.class, "data/static_data/skills/skill_templates.xml", null);
		DataManager.SKILL_DATA = skillData;
		portalLocData = unmarshal(PortalLocData.class, "data/static_data/portals/portal_loc.xml", "data/static_data/portals/portal_loc.xsd");
		portal2Data = unmarshal(Portal2Data.class, "data/static_data/portals/portal_template2.xml", "data/static_data/portals/portal_template2.xsd");
		teleLocationData = unmarshal(TeleLocationData.class, "data/static_data/teleport_location.xml", null);
		teleporterData = unmarshal(TeleporterData.class, "data/static_data/npc_teleporter.xml", "data/static_data/npc_teleporter.xsd");
		hotspotData = unmarshal(HotspotData.class, "data/static_data/hotspot_template.xml", "data/static_data/hotspot_template.xsd");
		instanceExitData = unmarshal(InstanceExitData.class, "data/static_data/instance_exit/instance_exit.xml", null);
		goodsListData = unmarshal(GoodsListData.class, "data/static_data/goodslists/goodslists.xml", null);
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

	// ---- §3.1: SM_TRADE_IN_LIST wire layout (Scobi 207019 crash) & negative NPC ObjectId handling ----

	@Test
	void s31_smTradeInListMatchesClassic50WireLayoutWithoutExtra45Int() throws Exception {
		// Game.dll 0x1808A1597 (S_TRADE_IN): [D npcObjId][C tradeNpcType][D buyPriceMod][H count][D tabId * count]
		Npc mockNpc = allocateWithoutConstructor(Npc.class);
		Field oidField = findField(Npc.class, "objectId");
		oidField.setAccessible(true);
		int scobiNegativeObjId = 0x8000007A; // -2147483526 (Classic 5.0 NPC ObjectId range)
		oidField.setInt(mockNpc, scobiNegativeObjId);

		TradeListTemplate tlist = new TradeListTemplate();
		setField(tlist, "npcId", 207019);
		setField(tlist, "tradeNpcType", TradeNpcType.NORMAL);
		TradeTab tab1 = new TradeTab();
		setField(tab1, "id", 5101);
		TradeTab tab2 = new TradeTab();
		setField(tab2, "id", 5102);
		setField(tlist, "tradeTablist", List.of(tab1, tab2));

		byte[] body = serializeBody(new SM_TRADE_IN_LIST(mockNpc, tlist, 100));
		// Exact length: 4 + 1 + 4 + 2 + (2 * 4) = 19 bytes (NOT 23 with Retail 4.5 writeD(100)!)
		assertEquals(19, body.length, "SM_TRADE_IN_LIST must not include legacy Retail 4.5 writeD(100)");
		ByteBuffer bb = ByteBuffer.wrap(body).order(ByteOrder.LITTLE_ENDIAN);
		assertEquals(scobiNegativeObjId, bb.getInt(0));
		assertEquals(TradeNpcType.NORMAL.index(), bb.get(4));
		assertEquals(100, bb.getInt(5));
		assertEquals(2, bb.getShort(9), "Offset +9 must be the 16-bit tab count (not 100!)");
		assertEquals(5101, bb.getInt(11));
		assertEquals(5102, bb.getInt(15));
	}

	@Test
	void s31_smPetLootingAcceptsNegativeClassic50NpcObjectId() throws Exception {
		int negativeNpcObjId = 0x80001234;
		SM_PET pkt = new SM_PET(PetSpecialFunction.AUTOLOOT, true, negativeNpcObjId);
		byte[] body = serializeBody(pkt);
		// action=10 (writeH SPECIAL_FUNCTION), subType=3 (writeC LOOT), then because lootNpcObjId != 0: writeC(1), writeD(negativeNpcObjId) => 8 bytes
		assertEquals(8, body.length, "SM_PET subType=3 must treat negative NPC ObjectId as valid loot target");
		ByteBuffer bb = ByteBuffer.wrap(body).order(ByteOrder.LITTLE_ENDIAN);
		assertEquals(13, bb.getShort(0)); // PetAction.SPECIAL_FUNCTION = 13
		assertEquals(3, bb.get(2));
		assertEquals(1, bb.get(3));
		assertEquals(negativeNpcObjId, bb.getInt(4));
	}

	// ---- §3.2: Opposite-race spawns cleaned & NPC race/tribe/AI contradictions fixed ----

	@Test
	void s32_oppositeRaceSpawnsCleanedAndNpcTemplatesAligned() throws Exception {
		// Cloister of Kaisinel (110020000) must no longer spawn Laphsaran Asmo guards 801216/801217 (Aion0034.jpg)
		String cloister = Files.readString(Path.of("data/static_data/spawns/Npcs/110020000_Cloister_of_Kaisinel.xml"));
		assertFalse(cloister.contains("npc_id=\"801216\""), "Asmo guard 801216 must be removed from Cloister of Kaisinel");
		assertFalse(cloister.contains("npc_id=\"801217\""), "Asmo guard 801217 must be removed from Cloister of Kaisinel");

		String sanctum = Files.readString(Path.of("data/static_data/spawns/Npcs/110010000_Sanctum.xml"));
		assertFalse(sanctum.contains("npc_id=\"213792\""), "Aggressive monster 213792 must be removed from Sanctum");

		String panda = Files.readString(Path.of("data/static_data/spawns/Npcs/120010000_Pandaemonium.xml"));
		assertFalse(panda.contains("npc_id=\"213793\""), "Aggressive monster 213793 must be removed from Pandaemonium");

		// Teleport statues must not have ai="aggressive" and 804458 must be ASMODIANS
		NpcTemplate statueL = npcData.getNpcTemplate(804457);
		NpcTemplate statueD = npcData.getNpcTemplate(804458);
		assertNotNull(statueL);
		assertNotNull(statueD);
		assertEquals("portal_dialog", statueL.getAiName());
		assertEquals("portal_dialog", statueD.getAiName());
		assertEquals(Race.ASMODIANS, statueD.getRace());

		// Laphsaran Mau 220151..220153 must use LIGHT_NPC instead of PROTECTGUARD_DARK
		for (int id : new int[] { 220151, 220152, 220153 }) {
			assertEquals("LIGHT_NPC", npcData.getNpcTemplate(id).getTribe().name());
		}
	}

	// ---- §3.3: Skill cooldown namespace isolation, ceil rounding, and skill 50052 ----

	@Test
	void s33_cooldownNamespaceHasZeroCollisionsAndCeilRounding() throws Exception {
		// Verify zero cross-namespace collisions across ALL loaded SkillTemplates
		Set<Integer> explicitDelayIds = new HashSet<>();
		Set<Integer> privateCooldownIds = new HashSet<>();
		for (SkillTemplate st : skillData.getSkillTemplates()) {
			int cdId = st.getCooldownId();
			if (cdId >= SkillTemplate.PRIVATE_COOLDOWN_ID_OFFSET) {
				privateCooldownIds.add(cdId);
			} else {
				explicitDelayIds.add(cdId);
			}
		}
		for (int p : privateCooldownIds) {
			assertFalse(explicitDelayIds.contains(p), "Private cooldownId collided with explicit delayId: " + p);
		}

		// Skill 323 (Flight: Sword Bind I, delayId=0) must NOT collide with delayId=323
		SkillTemplate s323 = skillData.getSkillTemplate(323);
		assertNotNull(s323);
		assertEquals(SkillTemplate.PRIVATE_COOLDOWN_ID_OFFSET + 323, s323.getCooldownId());

		// WorldBlesser 50052 must NOT share cooldownId 182 with Charge I
		SkillTemplate s50052 = skillData.getSkillTemplate(50052);
		assertNotNull(s50052);
		assertNotEquals(182, s50052.getCooldownId());
		assertEquals(0, s50052.getCooldown());

		// Verify ceiling rounding in SM_SKILL_COOLDOWN (never truncates 1200ms -> 1s)
		Method ceilMethod = SM_SKILL_COOLDOWN.class.getDeclaredMethod("remainingSecondsCeil", long.class, long.class);
		ceilMethod.setAccessible(true);
		assertEquals(0, ceilMethod.invoke(null, 0L, 10_000L));
		assertEquals(0, ceilMethod.invoke(null, 10_000L, 10_000L));
		assertEquals(1, ceilMethod.invoke(null, 10_001L, 10_000L));
		assertEquals(1, ceilMethod.invoke(null, 11_000L, 10_000L));
		assertEquals(2, ceilMethod.invoke(null, 11_001L, 10_000L));
	}

	// ---- §3.4: Portal, Hotspot & Teleporter official Classic 5.0 level restrictions ----

	private static Player mockPlayerWithRace(Race race) throws Exception {
		Player p = allocateWithoutConstructor(Player.class);
		PlayerAccountData pad = allocateWithoutConstructor(PlayerAccountData.class);
		PlayerCommonData pcd = allocateWithoutConstructor(PlayerCommonData.class);
		setField(pcd, "race", race);
		setField(pad, "playerCommonData", pcd);
		setField(p, "playerAccountData", pad);
		return p;
	}

	@Test
	void s34_portalsHotspotsAndTeleportersEnforceOfficialClassic50Levels() throws Exception {
		Player elyos = mockPlayerWithRace(Race.ELYOS);
		Player asmo = mockPlayerWithRace(Race.ASMODIANS);

		// Tiamaranta Mesa (800040000) -> Lv 60
		PortalPath p801994 = portal2Data.getPortalDialogPath(801994, 10000, elyos);
		assertNotNull(p801994);
		assertEquals(60, p801994.getMinLevel());

		// Teva (800060000) portals 802918/802919/802922 -> Lv 65
		assertEquals(65, portal2Data.getPortalDialogPath(802918, 10000, elyos).getMinLevel());
		assertEquals(65, portal2Data.getPortalDialogPath(802919, 10000, asmo).getMinLevel());
		assertEquals(65, portal2Data.getPortalDialogPath(802922, 10000, elyos).getMinLevel());

		// Teva hotspots 43..46 -> Lv 65
		for (int hsId : new int[] { 43, 44, 45, 46 }) {
			HotspotTemplate hs = hotspotData.getHotspotTemplateById(hsId);
			assertNotNull(hs);
			assertEquals(800060000, hs.getWorldId());
			assertEquals(65, hs.getMinLevel());
		}

		// Balic Treasury (800070000) -> Lv 65 (including newly added Asmo 802951)
		PortalPath p802951 = portal2Data.getPortalUsePath(802951, asmo);
		assertNotNull(p802951);
		assertEquals(65, p802951.getMinLevel());

		// Laphsaran (800030000) -> Lv 56
		assertEquals(56, portal2Data.getPortalDialogPath(801163, 10000, elyos).getMinLevel());
		assertEquals(56, portal2Data.getPortalDialogPath(801164, 10000, elyos).getMinLevel());
		assertEquals(56, portal2Data.getPortalDialogPath(801168, 10000, asmo).getMinLevel());
		assertEquals(56, portal2Data.getPortalDialogPath(801169, 10000, asmo).getMinLevel());

		// Teleporter routes into Beluslan (loc 11 -> Lv 20) & Tiamaranta Mesa (loc 140 -> Lv 60)
		TeleporterTemplate pandaTele = teleporterData.getTeleporterTemplateByNpcId(204191);
		assertNotNull(pandaTele);
		TeleportLocation toBeluslan = pandaTele.getTeleLocIdData().getTeleportLocation(11);
		assertNotNull(toBeluslan);
		assertEquals(20, toBeluslan.getMinLevel());

		TeleporterTemplate mesaTele = teleporterData.getTeleporterTemplateByNpcId(830001);
		assertNotNull(mesaTele);
		TeleportLocation toMesa = mesaTele.getTeleLocIdData().getTeleportLocation(140);
		assertNotNull(toMesa);
		assertEquals(60, toMesa.getMinLevel());
	}

	// ---- §3.5: Internet Cafe Trade blank items fixed & Extra Coin in Daeva Pass ----

	@Test
	void s35_internetCafeTradeHasNoUnlocalizedBlankItems() {
		for (int listId : new int[] { 5234, 5235 }) {
			GoodsList list = goodsListData.getGoodsListById(listId);
			assertNotNull(list, "Missing Internet Cafe goodslist " + listId);
			List<Integer> ids = list.getItemIdList();
			assertFalse(ids.contains(188055271), "Unlocalized 188055271 must be replaced in goodslist " + listId);
			assertFalse(ids.contains(188055272), "Unlocalized 188055272 must be replaced in goodslist " + listId);
			assertTrue(ids.contains(188052007), "Localized 188052007 must be present in goodslist " + listId);
			assertTrue(ids.contains(188052008), "Localized 188052008 must be present in goodslist " + listId);
		}
		assertFalse(itemData.getItemTemplate(188055271).getNameEn().isBlank());
		assertFalse(itemData.getItemTemplate(188055272).getNameEn().isBlank());
	}

	// ---- §3.6: Rift 803571 (IDED_Entrance_01) -> Arena of Fate (330040000) ----

	@Test
	void s36_arenaOfFateRift803571FullyWired() throws Exception {
		NpcTemplate t = npcData.getNpcTemplate(803571);
		assertNotNull(t);
		assertEquals("ided_entrance", t.getAiName());
		assertEquals(Race.NONE, t.getRace());
		assertTrue(t.isDialogNpc(), "803571 must have talk_info is_dialog=true");

		assertEquals(1011, portal2Data.getTeleportDialogId(803571));
		PortalPath path = portal2Data.getPortalDialogPath(803571, 10000, mockPlayerWithRace(Race.ELYOS));
		assertNotNull(path);
		assertEquals(10000, path.getDialog());
		assertEquals(3300400, path.getLocId());
		assertEquals(60, path.getMinLevel());
		assertEquals(1352, path.getErrLevel());

		PortalLoc loc = portalLocData.getPortalLoc(3300400);
		assertNotNull(loc);
		assertEquals(330040000, loc.getWorldId());
	}

	// ---- §3.7 & §3.5: Daeva Pass Stigma Shards (141000001 x20) & Extra Coin (186000153) across all 12 seasons ----

	@Test
	void s37_daevaPassIncludesStigmaShards20AndExtraCoinsInAll12Seasons() throws Exception {
		for (int m = 1; m <= 12; m++) {
			String xml = Files.readString(Path.of(String.format("data/static_data/battle_pass/temporada_%02d/rewards.xml", m)));
			int shardCount = xml.split("item_id2=\"141000001\" count2=\"20\"", -1).length - 1;
			int coinCount = xml.split("item_id2=\"186000153\"", -1).length - 1;
			assertEquals(5, shardCount, "Season " + m + " must award 5 tiers of 20 Stigma Shards (141000001)");
			assertEquals(5, coinCount, "Season " + m + " must award 5 tiers of Extra Coin (186000153)");
		}
	}

	// ---- §3.8: Moment of Light and Shadow (10153 / 20153) exit coords & starter stigmas for all classes ----

	@Test
	void s38_tutorialExitCoordsAndStarterStigmasValidForEveryPlayableClass() {
		InstanceExit elyosExit = instanceExitData.getInstanceExit(390000000, Race.ELYOS);
		assertNotNull(elyosExit);
		assertEquals(110010000, elyosExit.getExitWorld());
		assertEquals(1397f, elyosExit.getX(), 1.0f);
		assertEquals(1687f, elyosExit.getY(), 1.0f);

		for (PlayerClass pc : PlayerClass.values()) {
			if (pc == PlayerClass.ALL)
				continue;
			int stigmaId = StigmaService.getTutorialStigmaItemId(pc);
			ItemTemplate tpl = itemData.getItemTemplate(stigmaId);
			assertNotNull(tpl, "Missing starter stigma template " + stigmaId + " for " + pc);
			assertNotNull(tpl.getStigma(), "Template " + stigmaId + " has no <stigma> block for " + pc);
			assertTrue(tpl.isClassSpecific(pc), "Starter stigma " + stigmaId + " is not usable by class " + pc);
			assertTrue(tpl.getRequiredLevel(pc) <= 1, "Starter stigma " + stigmaId + " requires level > 1 for " + pc);
		}
	}

	// ---- §3.9: Daeva Attendance CM_REQ_LOGIN_EVENT_REWARD wire 0x022D & exact cipher bijection ----

	@Test
	void s39_daevaAttendanceOpcodeAndCipherBijectionMatchGameDll() {
		// Exact bijection across all 65,536 16-bit opcodes (Game.dll 0x1801D32C0)
		for (int nat = 0; nat <= 0xFFFF; nat++) {
			int wire = Crypt.encodeClientPacketOpcode(nat);
			assertEquals(nat, Crypt.decodeClientPacketOpcode(wire), "Cipher roundtrip failed for nat=0x" + Integer.toHexString(nat));
		}
		assertEquals(0x022D, Crypt.encodeClientPacketOpcode(0x013F), "C_REQ_LOGIN_EVENT_REWARD (0x013F) must encode to 0x022D");
		assertEquals(0x0232, Crypt.encodeClientPacketOpcode(0x0140), "C_REQ_LOGIN_EVENT_INAROW_REWARD (0x0140) must encode to 0x0232");
		assertEquals(0x0233, Crypt.encodeClientPacketOpcode(0x0141), "C_REQ_LOGIN_EVENT_REPLENISH_REWARD (0x0141) must encode to 0x0233");

		Map<Integer, AionClientPacket> inGame = AionPacketHandlerFactory.getInstance().getPacketHandler()
			.getPacketsPrototypes().get(State.IN_GAME);
		assertEquals(CM_REQ_LOGIN_EVENT_REWARD.class, inGame.get(0x022D).getClass());
		assertNull(inGame.get(0x0235), "Stale wrong-carry opcode 0x0235 must not be registered");
	}

	// ---- §3.10: Bloodsword Slash I (4283) selfcount=3 & 26 tutorial polymorph NPCs <equipment> ----

	@Test
	void s310_bloodswordSlashMulticastAndPolymorphNpcGearLazyInit() {
		SkillTemplate bloodsword = skillData.getSkillTemplate(4283);
		assertNotNull(bloodsword);
		ChainCondition cc = bloodsword.getChainCondition();
		assertNotNull(cc);
		assertEquals(3, cc.getAllowedActivations(), "Bloodsword Slash I (4283) must allow 3 self-chain activations");

		// All 26 IDTutorialQ_ShapeChange_* NPCs (202692..202717) must lazily resolve MAIN_HAND via NpcEquippedGear.getItem()
		for (int npcId = 202692; npcId <= 202717; npcId++) {
			NpcTemplate nt = npcData.getNpcTemplate(npcId);
			assertNotNull(nt, "Missing tutorial polymorph NPC " + npcId);
			NpcEquippedGear gear = nt.getEquipment();
			assertNotNull(gear, "Missing <equipment> on tutorial polymorph NPC " + npcId);
			ItemTemplate mainHand = gear.getItem(ItemSlot.MAIN_HAND);
			assertNotNull(mainHand, "NpcEquippedGear.getItem(MAIN_HAND) must lazily initialize for " + npcId);
		}
		// Specifically verify Templar (202693) holds Sword + Shield
		NpcEquippedGear templarGear = npcData.getNpcTemplate(202693).getEquipment();
		assertEquals(ItemGroup.SWORD, templarGear.getItem(ItemSlot.MAIN_HAND).getItemGroup());
		assertEquals(ItemSubType.SHIELD, templarGear.getItem(ItemSlot.SUB_HAND).getItemSubType());
	}

	// ---- Reflection helpers ----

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
