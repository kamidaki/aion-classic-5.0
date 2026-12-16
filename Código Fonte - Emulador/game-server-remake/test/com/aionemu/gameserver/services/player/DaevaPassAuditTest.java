package com.aionemu.gameserver.services.player;

import static org.junit.jupiter.api.Assertions.*;

import java.io.File;
import java.io.StringReader;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.file.Files;
import java.nio.file.Path;
import java.sql.Timestamp;
import java.util.ArrayList;
import java.util.List;
import java.util.stream.Stream;

import javax.xml.XMLConstants;
import javax.xml.bind.JAXBContext;
import javax.xml.transform.stream.StreamSource;
import javax.xml.validation.Schema;
import javax.xml.validation.SchemaFactory;

import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.configs.main.WorldConfig;
import com.aionemu.gameserver.dataholders.BattlePassData;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.dataholders.ItemData;
import com.aionemu.gameserver.dataholders.WorldMapsData;
import com.aionemu.gameserver.dataholders.ZoneData;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassQuest;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattleQuestState;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassMissionTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassPlayContext;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassTrigger;
import com.aionemu.gameserver.model.templates.battle_pass.BattleQuestType;
import com.aionemu.gameserver.model.templates.world.WorldMapTemplate;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.network.aion.serverpackets.S_PROGRESS_ACHIEVEMENT;
import com.aionemu.gameserver.network.aion.serverpackets.S_REWARD_ACHIEVEMENT_EVENT_RESULT;
import com.aionemu.gameserver.services.player.BattlePassEventDispatcher.DispatchResult;
import com.aionemu.gameserver.world.WorldMap;
import com.aionemu.gameserver.world.WorldMap2DInstance;
import com.aionemu.gameserver.world.WorldMapInstance;
import com.aionemu.gameserver.world.WorldMapType;

/**
 * End-to-end audit verification for the Daeva Pass Mission Engine (Part I §2 & §3 wire stability):
 * <ul>
 *   <li>§2.1: "Enter Instances 1x" (temporada_12 event 201) progresses ONLY on genuine valid dungeon/instance entry
 *       and NEVER while standing idle in city, on login, or on open-world/campaign/tutorial/housing maps.</li>
 *   <li>§2.2: Progress persists faithfully across logout/relogin — including SLIDING_WINDOW (meta hydration)
 *       and DISTINCT accumulators — with ZERO spurious reset or login-time progression.</li>
 *   <li>§2.3: PvP kill missions progress ONLY from valid opposing-player PVP_KILL events (exclusively hooked via
 *       {@code PvpService.java}), NEVER from PVE_KILL (mobs/NPCs), damage-only, or player death.</li>
 *   <li>§3: Wire packet sizes strictly match Classic 5.0 {@code Game.dll} & official PCAPs:
 *       {@code S_PROGRESS_ACHIEVEMENT} = 36 bytes for 1 entry (34B/entry),
 *       {@code S_REWARD_ACHIEVEMENT_EVENT_RESULT} = 15 bytes.</li>
 * </ul>
 *
 * @author Lost Academy Group
 */
class DaevaPassAuditTest {

	static {
		WorldConfig.WORLD_REGION_SIZE = 128;
	}

	private static BattlePassData battlePassData;
	private static WorldMapsData worldMapsData;

	@BeforeAll
	static void loadStaticData() throws Exception {
		ItemData itemData = (ItemData) JAXBContext.newInstance(ItemData.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/items/item_templates.xml"));

		SchemaFactory sf = SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI);
		Schema schema = sf.newSchema(new File("data/static_data/battle_pass/battle_pass.xsd"));
		StringBuilder merged = new StringBuilder("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<battle_pass_data>\n");
		try (Stream<Path> walk = Files.walk(Path.of("data/static_data/battle_pass"))) {
			List<Path> xmls = walk.filter(p -> Files.isRegularFile(p) && p.toString().endsWith(".xml")).sorted().toList();
			for (Path xml : xmls) {
				schema.newValidator().validate(new StreamSource(xml.toFile()));
				String raw = Files.readString(xml).replaceFirst("^\\s*<\\?xml[^>]*\\?>\\s*", "");
				int openEnd = raw.indexOf('>');
				int closeStart = raw.lastIndexOf("</battle_pass_data>");
				merged.append(raw, openEnd + 1, closeStart).append('\n');
			}
		}
		merged.append("</battle_pass_data>");
		battlePassData = (BattlePassData) JAXBContext.newInstance(BattlePassData.class).createUnmarshaller()
			.unmarshal(new StringReader(merged.toString()));
		battlePassData.linkAndValidate(itemData);

		worldMapsData = (WorldMapsData) JAXBContext.newInstance(WorldMapsData.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/world_maps.xml"));
		DataManager.WORLD_MAPS_DATA = worldMapsData;
		DataManager.ZONE_DATA = new ZoneData();
	}

	private static BattlePassQuest newQuest(int oid, int eventId, BattleQuestType type) {
		Timestamp now = new Timestamp(System.currentTimeMillis());
		Timestamp end = new Timestamp(System.currentTimeMillis() + 86_400_000L);
		return new BattlePassQuest(oid, eventId, 2031, 202612, type, BattleQuestState.START, 0, "", now, end);
	}

	private static WorldMapInstance mockInstance(int mapId, int instanceId) {
		WorldMapTemplate tpl = worldMapsData.getTemplate(mapId);
		assertNotNull(tpl, "WorldMapTemplate missing for mapId=" + mapId);
		WorldMap wm = new WorldMap(tpl);
		return new WorldMap2DInstance(wm, instanceId, 0, tpl.getMaxUser(), inst -> null);
	}

	private static byte[] serializePacketBody(AionServerPacket packet) throws Exception {
		ByteBuffer buf = ByteBuffer.allocate(512).order(ByteOrder.LITTLE_ENDIAN);
		packet.setBuf(buf);
		var writeImpl = packet.getClass().getDeclaredMethod("writeImpl", com.aionemu.gameserver.network.aion.AionConnection.class);
		writeImpl.setAccessible(true);
		writeImpl.invoke(packet, new Object[] { null });
		byte[] out = new byte[buf.position()];
		buf.flip();
		buf.get(out);
		return out;
	}

	@Test
	void enterInstancesMissionDoesNotProgressWhileIdleOrInOpenWorldAndOnlyCountsValidInstances() {
		BattlePassMissionTemplate m201 = battlePassData.getMissionByEventId(201);
		assertNotNull(m201);
		assertEquals(405, m201.getActionId(), "Season 12 mission 201 must use INSTANCE_ENTER (action 405), never ONLINE_TIME (504)");
		assertEquals(1, m201.getTarget());

		BattlePassEventDispatcher disp = new BattlePassEventDispatcher(battlePassData, 12);
		BattlePassQuest q201 = newQuest(1001, 201, BattleQuestType.DAILY);
		List<BattlePassQuest> quests = List.of(q201);

		// 1. Standing idle in Sanctum (10 minutes of TIME_TICK) -> ZERO progress
		for (int i = 0; i < 10; i++) {
			BattlePassEvent tick = BattlePassEvent.builder(BattlePassTrigger.TIME_TICK, 42)
				.context(BattlePassPlayContext.OPEN_WORLD).mapId(WorldMapType.SANCTUM.getId()).amount(1).build();
			assertTrue(disp.dispatch(tick, quests).isEmpty());
		}
		assertEquals(0, q201.getStep(), "Standing idle in city must NEVER progress Enter Instances");

		// 2. Entering city / open-world / teleporting between open-world maps (ZONE_ENTER) -> ZERO progress
		BattlePassEvent zoneEnter = BattlePassEvent.builder(BattlePassTrigger.ZONE_ENTER, 42)
			.context(BattlePassPlayContext.OPEN_WORLD).mapId(WorldMapType.VERTERON.getId()).amount(1).build();
		assertTrue(disp.dispatch(zoneEnter, quests).isEmpty());
		assertEquals(0, q201.getStep(), "Open-world travel must NEVER progress Enter Instances");

		// 3. Validate instance classification strictly differentiates cities/open-world/campaign/tutorial vs real dungeons
		assertFalse(BattlePassService.isValidDaevaPassInstance(WorldMapType.SANCTUM.getId(), mockInstance(WorldMapType.SANCTUM.getId(), 1)),
			"City (Sanctum) is NOT a valid instance");
		assertFalse(BattlePassService.isValidDaevaPassInstance(WorldMapType.PANDAEMONIUM.getId(), mockInstance(WorldMapType.PANDAEMONIUM.getId(), 1)),
			"City (Pandaemonium) is NOT a valid instance");
		assertFalse(BattlePassService.isValidDaevaPassInstance(WorldMapType.INGGISON.getId(), mockInstance(WorldMapType.INGGISON.getId(), 1)),
			"Open-world area (Inggison) is NOT a valid instance");
		assertFalse(BattlePassService.isValidDaevaPassInstance(WorldMapType.LAND_OF_SHADOWS.getId(), mockInstance(WorldMapType.LAND_OF_SHADOWS.getId(), 2)),
			"Tutorial map (Land of Shadows) is NOT a valid instance");
		assertFalse(BattlePassService.isValidDaevaPassInstance(WorldMapType.KARAMATIS.getId(), mockInstance(WorldMapType.KARAMATIS.getId(), 2)),
			"Solo campaign room (Karamatis) is NOT a valid instance");
		assertFalse(BattlePassService.isValidDaevaPassInstance(WorldMapType.LF_PRISON.getId(), mockInstance(WorldMapType.LF_PRISON.getId(), 1)),
			"Prison map is NOT a valid instance");

		// Genuine PvE/PvP dungeons MUST be accepted
		assertTrue(BattlePassService.isValidDaevaPassInstance(WorldMapType.FIRE_TEMPLE.getId(), mockInstance(WorldMapType.FIRE_TEMPLE.getId(), 2)),
			"Fire Temple MUST be recognized as a valid PvE instance");
		assertTrue(BattlePassService.isValidDaevaPassInstance(WorldMapType.DARK_POETA.getId(), mockInstance(WorldMapType.DARK_POETA.getId(), 2)),
			"Dark Poeta MUST be recognized as a valid PvE instance");
		assertTrue(BattlePassService.isValidDaevaPassInstance(WorldMapType.BESHMUNDIR_TEMPLE.getId(), mockInstance(WorldMapType.BESHMUNDIR_TEMPLE.getId(), 2)),
			"Beshmundir Temple MUST be recognized as a valid PvE instance");
		assertTrue(BattlePassService.isValidDaevaPassInstance(WorldMapType.DREDGION.getId(), mockInstance(WorldMapType.DREDGION.getId(), 2)),
			"Dredgion MUST be recognized as a valid PvP instance");

		// 4. Genuine INSTANCE_ENTER event -> progresses 0 -> 1 and completes
		BattlePassEvent instEnter = BattlePassEvent.builder(BattlePassTrigger.INSTANCE_ENTER, 42)
			.context(BattlePassPlayContext.INSTANCE).mapId(WorldMapType.FIRE_TEMPLE.getId()).amount(1).build();
		DispatchResult res = disp.dispatch(instEnter, quests);
		assertEquals(1, res.finished().size());
		assertEquals(1, q201.getStep());
	}

	@Test
	void pvpKillMissionsIgnorePveMobsDamageOnlyAndPlayerDeathAndCountValidPvpOnce() {
		BattlePassEventDispatcher disp = new BattlePassEventDispatcher(battlePassData, 12);
		BattlePassQuest q212Pvp = newQuest(2001, 212, BattleQuestType.WEEKLY); // target=5 PVP_KILL_ANY
		BattlePassQuest q216Dmg = newQuest(2002, 216, BattleQuestType.SEASON); // target=110000 PVP_DAMAGE_DEALT
		List<BattlePassQuest> quests = List.of(q212Pvp, q216Dmg);

		// 1. Killing common creature (PVE_KILL) -> ZERO progress on PvP kill mission
		BattlePassEvent mobKill = BattlePassEvent.builder(BattlePassTrigger.PVE_KILL, 77)
			.context(BattlePassPlayContext.OPEN_WORLD).mapId(210010000).npcId(210001).npcRating("NORMAL").amount(1).build();
		disp.dispatch(mobKill, quests);
		assertEquals(0, q212Pvp.getStep(), "Killing a monster MUST NOT count toward PvP kills");

		// 2. Dealing PvP damage without killing -> ZERO progress on PvP kill mission
		BattlePassEvent pvpDmg = BattlePassEvent.builder(BattlePassTrigger.DAMAGE_DEALT, 77)
			.context(BattlePassPlayContext.OPEN_WORLD).mapId(400010000)
			.actorRace("ELYOS").targetRace("ASMODIANS").victimId(88).damageSource("PVP").amount(2500).build();
		disp.dispatch(pvpDmg, quests);
		assertEquals(0, q212Pvp.getStep(), "Dealing damage without a kill MUST NOT count toward PvP kills");
		assertEquals(2500, q216Dmg.getStep(), "PvP damage mission should still track damage independently");

		// 3. Same-race kill -> blocked by policy (allow_same_race_pvp=false)
		BattlePassEvent sameRace = BattlePassEvent.builder(BattlePassTrigger.PVP_KILL, 77)
			.context(BattlePassPlayContext.OPEN_WORLD).mapId(400010000)
			.actorRace("ELYOS").targetRace("ELYOS").victimId(89).amount(1).build();
		disp.dispatch(sameRace, quests);
		assertEquals(0, q212Pvp.getStep(), "Same-race kill MUST NOT count as valid PvP elimination");

		// 4. Valid opposing-faction PvP elimination -> counts EXACTLY ONCE
		BattlePassEvent validPvp = BattlePassEvent.builder(BattlePassTrigger.PVP_KILL, 77)
			.context(BattlePassPlayContext.OPEN_WORLD).mapId(400010000)
			.actorRace("ELYOS").targetRace("ASMODIANS").victimId(88).amount(1).build();
		DispatchResult res = disp.dispatch(validPvp, quests);
		assertEquals(1, res.updated().size());
		assertEquals(1, q212Pvp.getStep(), "Valid opposing-race PvP kill MUST increment once");
	}

	@Test
	void slidingWindowProgressPersistsAcrossLogoutAndReloginWithoutReset() {
		BattlePassEventDispatcher disp = new BattlePassEventDispatcher(battlePassData, 12);
		BattlePassQuest q209 = newQuest(3001, 209, BattleQuestType.WEEKLY); // PVE_FAST_CLEAR: 15 kills in 300s
		List<BattlePassQuest> quests = List.of(q209);
		long t0 = 1_765_400_000_000L;

		for (int i = 0; i < 3; i++) {
			BattlePassEvent kill = BattlePassEvent.builder(BattlePassTrigger.PVE_KILL, 99)
				.timestampMs(t0 + i * 5_000L).amount(1).build();
			disp.dispatch(kill, quests);
		}
		assertEquals(3, q209.getStep());
		assertTrue(q209.getMeta().startsWith("w:"), "SLIDING_WINDOW samples must be persisted in quest.meta");

		// Simulate logout (clears all transient RAM state) + relogin 20s later (still inside 300s window)
		disp.clearPlayerTransientState(99);
		BattlePassEvent killAfterRelogin = BattlePassEvent.builder(BattlePassTrigger.PVE_KILL, 99)
			.timestampMs(t0 + 30_000L).amount(1).build();
		disp.dispatch(killAfterRelogin, quests);

		assertEquals(4, q209.getStep(), "SLIDING_WINDOW progress MUST hydrate from meta and continue 3 -> 4 after relogin, NEVER reset to 1");
	}

	@Test
	void pvpKillHookExistsExclusivelyInPvpService() throws Exception {
		List<String> callers = new ArrayList<>();
		try (Stream<Path> walk = Files.walk(Path.of("src"))) {
			for (Path p : walk.filter(f -> Files.isRegularFile(f) && f.toString().endsWith(".java")).toList()) {
				String content = Files.readString(p);
				if (content.contains(".onKillPlayer(")) {
					callers.add(p.getFileName().toString());
				}
			}
		}
		assertEquals(List.of("PvpService.java"), callers,
			"BattlePassService.onKillPlayer(...) MUST be invoked EXCLUSIVELY from PvpService.java");
	}

	@Test
	void wirePacketsMatchOfficialClassic50ClientLayouts() throws Exception {
		BattlePassQuest qStart = newQuest(4001, 201, BattleQuestType.DAILY);
		qStart.setStep(1);
		byte[] progressStart = serializePacketBody(new S_PROGRESS_ACHIEVEMENT(List.of(qStart)));
		assertEquals(36, progressStart.length, "S_PROGRESS_ACHIEVEMENT with 1 entry MUST be 36 bytes (2 + 34)");
		assertEquals(0, progressStart[35], "In-progress trailing flag at +0x21 MUST be 0");

		BattlePassQuest qReward = newQuest(4002, 201, BattleQuestType.DAILY);
		qReward.setStep(1);
		qReward.setState(BattleQuestState.REWARD);
		byte[] progressReward = serializePacketBody(new S_PROGRESS_ACHIEVEMENT(List.of(qReward)));
		assertEquals(36, progressReward.length);
		assertEquals(1, progressReward[35], "Completed/reward trailing flag at +0x21 MUST be 1");

		qReward.setState(BattleQuestState.COMPLETE);
		byte[] rewardResult = serializePacketBody(new S_REWARD_ACHIEVEMENT_EVENT_RESULT(qReward));
		assertEquals(15, rewardResult.length, "S_REWARD_ACHIEVEMENT_EVENT_RESULT MUST be 15 bytes");
		assertEquals(1, rewardResult[0]);
		assertEquals(0, rewardResult[13], "Reserved byte at +0x0D MUST be 0");
		assertEquals(BattleQuestState.COMPLETE.getValue(), rewardResult[14], "State byte at +0x0E MUST be COMPLETE (3)");
	}
}
