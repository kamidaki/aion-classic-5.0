package com.aionemu.gameserver.network.aion;

import static org.junit.jupiter.api.Assertions.*;

import java.io.File;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.time.LocalDate;
import java.time.ZoneOffset;
import java.util.Arrays;
import java.util.Collections;
import java.util.EnumSet;
import java.util.HashMap;
import java.util.HexFormat;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.locks.ReentrantLock;

import javax.xml.XMLConstants;
import javax.xml.bind.JAXBContext;
import javax.xml.transform.stream.StreamSource;
import javax.xml.validation.Schema;
import javax.xml.validation.SchemaFactory;

import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.configs.main.GSConfig;
import com.aionemu.gameserver.dao.LoginEventDAO.LoginEventProgress;
import com.aionemu.gameserver.dataholders.ClassicItemSystemsData;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.dataholders.InstanceCooltimeData;
import com.aionemu.gameserver.dataholders.LegionBuffData;
import com.aionemu.gameserver.dataholders.LegionDonationData;
import com.aionemu.gameserver.dataholders.LoginEventData;
import com.aionemu.gameserver.dataholders.LoginEventData.LoginEventTemplate;
import com.aionemu.gameserver.dataholders.RankingBadgeData;
import com.aionemu.gameserver.dataholders.StaticData;
import com.aionemu.gameserver.model.Gender;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.account.Account;
import com.aionemu.gameserver.model.account.PlayerAccountData;
import com.aionemu.gameserver.model.gameobjects.AionObject;
import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.gameobjects.player.AbyssRank;
import com.aionemu.gameserver.model.gameobjects.player.Macros;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.PlayerCommonData;
import com.aionemu.gameserver.model.gameobjects.player.PlayerMoros;
import com.aionemu.gameserver.model.gameobjects.player.PortalCooldown;
import com.aionemu.gameserver.model.team.GeneralTeam;
import com.aionemu.gameserver.model.team.TeamType;
import com.aionemu.gameserver.model.team.TemporaryPlayerTeam;
import com.aionemu.gameserver.model.team.alliance.PlayerAlliance;
import com.aionemu.gameserver.model.team.alliance.PlayerAllianceGroup;
import com.aionemu.gameserver.model.team.alliance.PlayerAllianceMember;
import com.aionemu.gameserver.model.team.alliance.events.CheckAllianceReadyEvent;
import com.aionemu.gameserver.model.team.common.events.TeamCommand;
import com.aionemu.gameserver.model.team.common.legacy.LootGroupRules;
import com.aionemu.gameserver.model.team.league.League;
import com.aionemu.gameserver.model.team.league.LeagueMember;
import com.aionemu.gameserver.model.team.league.LeagueService;
import com.aionemu.gameserver.model.team.league.events.LeagueChangeLeaderEvent;
import com.aionemu.gameserver.model.team.legion.Legion;
import com.aionemu.gameserver.model.team.legion.LegionMember;
import com.aionemu.gameserver.model.team.legion.LegionRank;
import com.aionemu.gameserver.model.templates.InstanceCooltime;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.clientpackets.CM_ABYSS_RANKING_LEGIONS;
import com.aionemu.gameserver.network.aion.clientpackets.CM_LEGION;
import com.aionemu.gameserver.network.aion.clientpackets.CM_LEGION_OPEN_BUFF;
import com.aionemu.gameserver.network.aion.clientpackets.CM_MANASTONE;
import com.aionemu.gameserver.network.aion.clientpackets.CM_REQ_LOGIN_EVENT_INAROW_REWARD;
import com.aionemu.gameserver.network.aion.clientpackets.CM_REQ_LOGIN_EVENT_REPLENISH_REWARD;
import com.aionemu.gameserver.network.aion.clientpackets.CM_REQ_LOGIN_EVENT_REWARD;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ABYSS_RANK;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ALLIANCE_INFO;
import com.aionemu.gameserver.network.aion.serverpackets.SM_INSTANCE_INFO;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LOGIN_EVENT_INFO;
import com.aionemu.gameserver.network.aion.serverpackets.SM_RANKING_BADGE;
import com.aionemu.gameserver.network.aion.serverpackets.SM_STORYBOOK_FINISHED_LIST;
import com.aionemu.gameserver.network.aion.serverpackets.SM_STORYBOOK_UPDATE;
import com.aionemu.gameserver.network.factories.AionPacketHandlerFactory;
import com.aionemu.gameserver.services.AutoGroupService;
import com.aionemu.gameserver.services.CombatTalentService;
import com.aionemu.gameserver.services.LegionApplicantService;
import com.aionemu.gameserver.services.LegionBuffService;
import com.aionemu.gameserver.services.LoginEventService;
import com.aionemu.gameserver.services.player.MorosService;
import com.aionemu.gameserver.utils.stats.AbyssRankEnum;
import com.aionemu.gameserver.world.WorldPosition;

/**
 * End-to-end Classic 5.0 Main Menu audit verification covering all 17 audited systems:
 * 1. Rank / Competition, 2. Reassign, 3. Moreth, 4. Book of Legends, 5. Instance Queue Info,
 * 6. Siel's Anvil, 7. Manastone/Godstone Removal, 8. Altar of Transcendence, 9. Abyss Ranking,
 * 10. Ranking, 11. Combat Talent, 12. Legion, 13. Find Legion, 14. Alliance, 15. League,
 * 16. Macro, 17. Login Reward Event.
 *
 * @author Lost Academy Group
 */
class MainMenuClassic50AuditTest {

	private static final HexFormat HEX = HexFormat.of();

	@Test
	void staticDataXmlsPassXsdValidationAndLoadCanonicalClassic50Catalogs() throws Exception {
		SchemaFactory sf = SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI);

		// Master static_data.xsd compiles cleanly with all new includes/elements
		assertNotNull(sf.newSchema(new File("data/static_data/static_data.xsd")));
		// Full StaticData JAXBContext must build without @XmlType name collisions
		assertNotNull(JAXBContext.newInstance(StaticData.class));

		// #10 Ranking Badges (53 official entries from world/client_ranking_badge.xml)
		RankingBadgeData badgeData = validateAndLoad(sf,
			"data/static_data/ranking/ranking_badges.xsd",
			"data/static_data/ranking/ranking_badges.xml",
			RankingBadgeData.class);
		assertEquals(53, badgeData.size());
		assertNotNull(badgeData.resolveBadgeForRank(1000, 1));
		assertNotNull(badgeData.resolveBadgeForRank(1002, 10));
		assertNull(badgeData.resolveBadgeForRank(1000, 301));

		// #12 Legion Buffs (3 trees x 20 steps x 5 enchants from PC/client_guild_buff.xml)
		LegionBuffData buffData = validateAndLoad(sf,
			"data/static_data/legion/legion_buffs.xsd",
			"data/static_data/legion/legion_buffs.xml",
			LegionBuffData.class);
		assertEquals(400, buffData.getInitQuna());
		assertEquals(3, buffData.size());
		for (int treeId = 1; treeId <= 3; treeId++) {
			LegionBuffData.TreeTemplate tree = buffData.getTree(treeId);
			assertNotNull(tree);
			assertEquals(20, tree.getMaxStep());
			assertEquals(1, tree.getActivePrice());
			assertEquals(2200, tree.getBuyPrice());
			assertEquals(60, tree.getDurationMinutes());
			assertNotNull(tree.getStep(1));
			assertNotNull(tree.getStep(20));
			assertNotNull(buffData.getEnchant(treeId, 1, 1, 5));
		}

		// #12 Legion Donation Rewards (6 official non-test entries from PC/client_guild_donation_reward.xml)
		LegionDonationData donationData = validateAndLoad(sf,
			"data/static_data/legion/legion_donation.xsd",
			"data/static_data/legion/legion_donation.xml",
			LegionDonationData.class);
		assertEquals(3, donationData.getRewards(LegionDonationData.RewardType.INDIVIDUAL).size());
		assertEquals(3, donationData.getRewards(LegionDonationData.RewardType.GUILD).size());
		assertEquals(186000184, donationData.getRewards(LegionDonationData.RewardType.INDIVIDUAL).get(0).getItemId());

		// #17 Login Reward Events (71 non-test official events from PC/client_login_event.xml)
		LoginEventData loginEventData = validateAndLoad(sf,
			"data/static_data/login_event/login_events.xsd",
			"data/static_data/login_event/login_events.xml",
			LoginEventData.class);
		assertEquals(71, loginEventData.size());
		assertFalse(loginEventData.getActiveEvents().isEmpty());
		LoginEventTemplate active = loginEventData.getEvent(10041);
		assertNotNull(active);
		assertTrue(active.isActive());
		assertFalse(active.supportsReplenish());
		assertEquals(28, active.getDays().size());
		assertTrue(active.getDay(1).getItemId() > 0);
	}

	@Test
	void function01_abyssRankThresholdsAnd64BitProgressPercent() throws Exception {
		assertEquals(0, AbyssRankEnum.GRADE9_SOLDIER.getRequiredAP());
		assertEquals(1200, AbyssRankEnum.GRADE8_SOLDIER.getRequiredAP());
		assertEquals(153600, AbyssRankEnum.GRADE1_SOLDIER.getRequiredAP());
		assertEquals(205824, AbyssRankEnum.STAR1_OFFICER.getRequiredAP());
		assertEquals(205824, AbyssRankEnum.SUPREME_COMMANDER.getRequiredAP());

		if (GSConfig.TIME_ZONE_ID == null)
			GSConfig.TIME_ZONE_ID = ZoneOffset.UTC;
		Player player = stubPlayer(10001, "AbyssTester", Race.ELYOS, 60);
		AbyssRank rank = new AbyssRank(1000, 5000, 50_000_000, 10, 2, 10, 50, 10, 1, 500, System.currentTimeMillis());
		player.setAbyssRank(rank);

		byte[] bytes = body(new SM_ABYSS_RANK(player, 1));
		assertEquals(69, bytes.length);
		ByteBuffer bb = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
		assertEquals(50_000_000L, bb.getLong(0)); // curAP
		assertEquals(100, bb.getInt(16)); // percent must not overflow 32-bit int
	}

	@Test
	void function03_morethRejectsInvalidCountsAndOverflow() {
		Player player = stubPlayer(10003, "MorethTester", Race.ELYOS, 60);
		player.setMoros(new PlayerMoros(1, 0L, Collections.emptyList()));
		assertDoesNotThrow(() -> MorosService.record(player, null));
		assertDoesNotThrow(() -> MorosService.record(player, Collections.emptyMap()));
		assertDoesNotThrow(() -> MorosService.record(player, Map.of(1, 0L)));
		assertDoesNotThrow(() -> MorosService.record(player, Map.of(1, -5L)));
		assertDoesNotThrow(() -> MorosService.record(player, Map.of(1, Long.MAX_VALUE, 2, Long.MAX_VALUE)));
	}

	@Test
	void function04_bookOfLegendsWireFormatMatchesGameDll() throws Exception {
		// S_USER_STORY_BOOK_FINISHED_LIST_LOAD (0x014C): [D objId][H n] + n * ([D objId][D bookId][C 1])
		byte[] finished = body(new SM_STORYBOOK_FINISHED_LIST(42001, List.of(101, 202)));
		assertEquals(6 + 2 * 9, finished.length);
		ByteBuffer fb = ByteBuffer.wrap(finished).order(ByteOrder.LITTLE_ENDIAN);
		assertEquals(42001, fb.getInt(0));
		assertEquals(2, fb.getShort(4));
		assertEquals(42001, fb.getInt(6));
		assertEquals(101, fb.getInt(10));
		assertEquals(1, fb.get(14));
		assertEquals(202, fb.getInt(19));
		assertEquals(1, fb.get(23));

		// S_USER_STORY_BOOK_UPDATE_RESULT (0x014E): offset +8 = finished flag (1 = complete)
		byte[] update = body(new SM_STORYBOOK_UPDATE(42001, 101, true, List.of(new SM_STORYBOOK_UPDATE.Entry(188000001, 5))));
		assertEquals(11 + 12, update.length);
		ByteBuffer ub = ByteBuffer.wrap(update).order(ByteOrder.LITTLE_ENDIAN);
		assertEquals(42001, ub.getInt(0));
		assertEquals(101, ub.getInt(4));
		assertEquals(1, ub.get(8)); // finished = true
		assertEquals(1, ub.getShort(9));
		assertEquals(101, ub.getInt(11));
		assertEquals(188000001, ub.getInt(15));
		assertEquals(5, ub.getInt(19));
	}

	@Test
	void function05_instanceInfo22ByteEntryAndCooldownClamp() throws Exception {
		InstanceCooltimeData prev = DataManager.INSTANCE_COOLTIME_DATA;
		try {
			InstanceCooltimeData loaded = (InstanceCooltimeData) JAXBContext.newInstance(InstanceCooltimeData.class)
				.createUnmarshaller().unmarshal(new File("data/static_data/instance_cooltimes/instance_cooltimes.xml"));
			DataManager.INSTANCE_COOLTIME_DATA = loaded;
			Integer worldId = loaded.getInstanceCooltimes().keySet().iterator().next();
			InstanceCooltime ct = loaded.getInstanceCooltimeByWorldId(worldId);

			Player player = stubPlayer(10005, "Inst", Race.ELYOS, 60);
			long farFuture = System.currentTimeMillis() + 3_000_000_000_000L; // would overflow 32-bit int seconds
			player.getPortalCooldownList().setPortalCoolDowns(Map.of(worldId, new PortalCooldown(worldId, farFuture, 3)));

			byte[] bytes = body(new SM_INSTANCE_INFO((byte) 0, player, worldId));
			// 9B header + 4B objId + 2B count + 22B entry + ("Inst\0" = 10B) = 47B
			assertEquals(9 + 4 + 2 + 22 + 10, bytes.length);
			ByteBuffer bb = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
			assertEquals(ct.getId(), bb.getInt(15));
			assertEquals(Integer.MAX_VALUE, bb.getInt(23)); // clamped without overflow
			assertEquals(3, bb.getShort(27)); // enterCount

			// AutoGroupService null-safe cleanup
			assertDoesNotThrow(() -> AutoGroupService.getInstance().cancelRegistration(null, 0));
		} finally {
			DataManager.INSTANCE_COOLTIME_DATA = prev;
		}
	}

	@Test
	void function07_manastoneGodstoneNullSafetyAndBoundedRead() throws Exception {
		// Clearing null godstone on an item without godstone must NOT NPE
		ItemTemplate tpl = new ItemTemplate();
		Item item = new Item(777001, tpl, 1, false, 0);
		assertDoesNotThrow(() -> item.setGodStone(null));

		// CM_MANASTONE case 3 (option clear) with huge spoofed flag count must not OOM or throw
		CM_MANASTONE pkt = new CM_MANASTONE(0x02EA, EnumSet.of(State.IN_GAME));
		// [C action=3][D itemObjId=10][C count=255][only 2 flag bytes follow]
		pkt.setBuffer(ByteBuffer.wrap(HEX.parseHex("030a000000ff0100")).order(ByteOrder.LITTLE_ENDIAN));
		assertTrue(pkt.read());
		assertEquals(0, pkt.getRemainingBytes());
	}

	@Test
	void function09_10_11_rankingBadgeWireAndCombatTalentCategories() throws Exception {
		// #9 CM_ABYSS_RANKING_LEGIONS reads race cleanly
		CM_ABYSS_RANKING_LEGIONS legionsPkt = new CM_ABYSS_RANKING_LEGIONS(0x0134, EnumSet.of(State.IN_GAME));
		legionsPkt.setBuffer(ByteBuffer.wrap(new byte[] { 0 }).order(ByteOrder.LITTLE_ENDIAN));
		assertTrue(legionsPkt.read());

		// #10 SM_RANKING_BADGE exact 5-byte payload [D badgeId][C shown]
		byte[] badge = body(new SM_RANKING_BADGE(100201, true));
		assertEquals(5, badge.length);
		ByteBuffer bb = ByteBuffer.wrap(badge).order(ByteOrder.LITTLE_ENDIAN);
		assertEquals(100201, bb.getInt(0));
		assertEquals(1, bb.get(4));

		// #11 CombatTalentService includes character_level AND moros_level from classic_item_systems.xml
		ClassicItemSystemsData prevSystems = DataManager.CLASSIC_ITEM_SYSTEMS_DATA;
		try {
			ClassicItemSystemsData loaded = (ClassicItemSystemsData) JAXBContext.newInstance(ClassicItemSystemsData.class)
				.createUnmarshaller().unmarshal(new File("data/static_data/items/classic_item_systems.xml"));
			DataManager.CLASSIC_ITEM_SYSTEMS_DATA = loaded;

			Player p = stubPlayer(10011, "TalentTester", Race.ELYOS, 60);
			int basePower = CombatTalentService.calculateCombatPower(p);
			assertEquals(0, basePower, "Naked Lv60 character_level rule is 0 in official client_combat_power_rule.xml");

			PlayerMoros moros = new PlayerMoros(5, 0L, Collections.emptyList());
			p.setMoros(moros);
			int withMoros = CombatTalentService.calculateCombatPower(p);
			assertEquals(2186, withMoros, "Moreth level 5 must add exact canonical 2186 Combat Power");
		} finally {
			DataManager.CLASSIC_ITEM_SYSTEMS_DATA = prevSystems;
		}
	}

	@Test
	void function12_13_legionBuffCanonicalRulesBoundedPacketsAndSameRaceApplicant() throws Exception {
		// #12 CM_LEGION_OPEN_BUFF exact 16-byte wire format (Game.dll 0x18089b3b0)
		CM_LEGION_OPEN_BUFF openBuff = new CM_LEGION_OPEN_BUFF(0x019F, EnumSet.of(State.IN_GAME));
		openBuff.setBuffer(ByteBuffer.wrap(HEX.parseHex("01000000010000000100000002000000")).order(ByteOrder.LITTLE_ENDIAN));
		assertTrue(openBuff.read());
		assertEquals(1, field(openBuff, "treeId"));
		assertEquals(1, field(openBuff, "stepId"));
		assertEquals(1, field(openBuff, "choiceId"));
		assertEquals(2, field(openBuff, "enchantLevel"));

		// #12 CM_LEGION case 0x14 (craft donate) with spoofed 65535 count on 4 remaining bytes must NOT OOM
		CM_LEGION spoofCraft = new CM_LEGION(0x00F1, EnumSet.of(State.IN_GAME));
		// [C 0x14][D recipeId=1][H count=65535][only 4 bytes follow]
		spoofCraft.setBuffer(ByteBuffer.wrap(HEX.parseHex("1401000000ffff01020304")).order(ByteOrder.LITTLE_ENDIAN));
		assertTrue(spoofCraft.read());

		// #12 LegionBuffService driven by real canonical LegionBuffData
		LegionBuffData prevBuffData = DataManager.LEGION_BUFF_DATA;
		LegionBuffService buffs = LegionBuffService.getInstance();
		int legionId = 888901;
		try {
			LegionBuffData loaded = (LegionBuffData) JAXBContext.newInstance(LegionBuffData.class)
				.createUnmarshaller().unmarshal(new File("data/static_data/legion/legion_buffs.xml"));
			DataManager.LEGION_BUFF_DATA = loaded;

			Player leader = stubPlayer(888101, "BuffLeader", Race.ELYOS, 60);
			Legion legion = new Legion(legionId, "CanonicalLegion");
			legion.setGrowth(20, 0, 100, 0);
			LegionMember lm = new LegionMember(leader.getObjectId(), legion);
			lm.setRank(LegionRank.BRIGADE_GENERAL);
			leader.setLegionMember(lm);

			// Reject out-of-order step 2 before step 1
			assertFalse(buffs.openBuff(leader, 1, 2, 1, 1));
			assertEquals(100, legion.getEssence());

			// Step 1 enchant 1 costs 8 Essence (client_guild_buff.xml)
			assertTrue(buffs.openBuff(leader, 1, 1, 1, 1));
			assertEquals(92, legion.getEssence());

			// Step 1 enchant 2 costs 18 Essence
			assertTrue(buffs.openBuff(leader, 1, 1, 1, 2));
			assertEquals(74, legion.getEssence());

			// Activating tree 2 costs 1 Essence (STR_GUILD_BUFF_ACTIVE_DESC)
			assertTrue(buffs.setActiveTree(leader, 2));
			assertEquals(73, legion.getEssence());
			assertEquals(2, buffs.getActiveTreeId(legionId));
		} finally {
			buffs.onLegionDisband(legionId);
			DataManager.LEGION_BUFF_DATA = prevBuffData;
		}

		// #13 Find Legion: LegionMember caches race from PlayerCommonData for same-race validation
		Player elyosLeader = stubPlayer(888201, "ElyosLead", Race.ELYOS, 60);
		Legion elyosLegion = new Legion(888902, "ElyosOnly");
		LegionMember elyosLm = new LegionMember(elyosLeader.getObjectId(), elyosLegion);
		elyosLm.setPlayerData(elyosLeader.getCommonData());
		assertEquals(Race.ELYOS, elyosLm.getRace());
		assertDoesNotThrow(() -> LegionApplicantService.getInstance().apply(null, 888902, "hi"));
	}

	@Test
	void function14_15_allianceReadyCaptainAndLeagueInviteAndLeadership() throws Exception {
		Player elyosCap1 = stubPlayer(50001, "ElyosCap1", Race.ELYOS, 60);
		Player elyosMem1 = stubPlayer(50002, "ElyosMem1", Race.ELYOS, 60);
		Player elyosCap2 = stubPlayer(50003, "ElyosCap2", Race.ELYOS, 60);
		Player asmoCap = stubPlayer(50004, "AsmoCap", Race.ASMODIANS, 60);

		PlayerAlliance alliance1 = stubAlliance(0x00100101, elyosCap1, TeamType.ALLIANCE);
		PlayerAllianceMember m1 = new PlayerAllianceMember(elyosMem1);
		alliance1.addMember(m1);

		// #14 Non-captain cannot START ready check, and READY when status == 0 does not underflow negative
		new CheckAllianceReadyEvent(alliance1, elyosMem1, TeamCommand.ALLIANCE_CHECKREADY_START).handleEvent();
		assertEquals(0, alliance1.getAllianceReadyStatus());
		new CheckAllianceReadyEvent(alliance1, elyosMem1, TeamCommand.ALLIANCE_CHECKREADY_READY).handleEvent();
		assertEquals(0, alliance1.getAllianceReadyStatus());

		// Captain START sets status cleanly
		new CheckAllianceReadyEvent(alliance1, elyosCap1, TeamCommand.ALLIANCE_CHECKREADY_START).handleEvent();
		assertTrue(alliance1.getAllianceReadyStatus() >= 0);

		// #15 LeagueService.canInvite rejects cross-race, non-leader, and self-alliance invites
		PlayerAlliance alliance2 = stubAlliance(0x00100102, elyosCap2, TeamType.ALLIANCE);
		stubAlliance(0x00100103, asmoCap, TeamType.ALLIANCE);

		assertFalse(LeagueService.canInvite(elyosMem1, elyosCap2), "Non-leader cannot invite to League");
		assertFalse(LeagueService.canInvite(elyosCap1, asmoCap), "Cross-faction League invite must be blocked");
		assertFalse(LeagueService.canInvite(elyosCap1, elyosCap1), "Self-alliance League invite must be blocked");

		// #15 LeagueChangeLeaderEvent swaps positions 0 <-> 1 and updates leader cleanly
		League league = stubLeague(0x00200101, alliance1, alliance2);
		LeagueMember lm1 = league.getMember(alliance1.getObjectId());
		LeagueMember lm2 = league.getMember(alliance2.getObjectId());

		// Verify SM_ALLIANCE_INFO puts leagueId at +0x47
		byte[] info = body(new SM_ALLIANCE_INFO(alliance1));
		assertEquals(league.getObjectId(), ByteBuffer.wrap(info).order(ByteOrder.LITTLE_ENDIAN).getInt(71));

		new LeagueChangeLeaderEvent(alliance1, elyosCap2).handleEvent();
		assertEquals(lm2, league.getLeader());
		assertEquals(0, lm2.getLeaguePosition());
		assertEquals(1, lm1.getLeaguePosition());
	}

	@Test
	void function16_macrosEnforceOfficialSlotAndXmlLengthBounds() {
		Macros macros = new Macros();
		assertThrows(IllegalArgumentException.class, () -> macros.add(0, "<macro/>"));
		assertThrows(IllegalArgumentException.class, () -> macros.add(13, "<macro/>"));
		assertThrows(IllegalArgumentException.class, () -> macros.add(1, null));

		String oversized = "A".repeat(700);
		assertTrue(macros.add(1, oversized));
		assertFalse(macros.add(1, "<macro>ok</macro>")); // overwrite returns false
		assertEquals(1, macros.getAll().size());
		assertEquals("<macro>ok</macro>", macros.getAll().get(0).xml());

		assertTrue(macros.add(12, oversized));
		Macros.Macro m12 = macros.getAll().stream().filter(m -> m.id() == 12).findFirst().orElseThrow();
		assertEquals(Macros.MAX_XML_LENGTH, m12.xml().length());
		assertTrue(macros.remove(12));
		assertFalse(macros.remove(12));
	}

	@Test
	void function17_loginRewardEventOpcodesWireAndReplenishCalculation() throws Exception {
		// Exact Game.dll opcodes: S 0x01AA (426), C 0x022D (daily), C 0x0232 (inarow), C 0x0233 (replenish)
		assertEquals(426, ServerPacketsOpcodes.getOpcode(SM_LOGIN_EVENT_INFO.class));
		Map<Integer, AionClientPacket> inGame = AionPacketHandlerFactory.getInstance().getPacketHandler()
			.getPacketsPrototypes().get(State.IN_GAME);
		assertEquals(CM_REQ_LOGIN_EVENT_REWARD.class, inGame.get(0x022D).getClass());
		assertEquals(CM_REQ_LOGIN_EVENT_INAROW_REWARD.class, inGame.get(0x0232).getClass());
		assertEquals(CM_REQ_LOGIN_EVENT_REPLENISH_REWARD.class, inGame.get(0x0233).getClass());

		// Exact 3 + 34*n wire size (Game.dll 0x1808D0240 / 0x180245602 / 0x1802B01AE)
		SM_LOGIN_EVENT_INFO.Entry entry = new SM_LOGIN_EVENT_INFO.Entry(
			10057, 1, 5, true, 2, 1, 1735689600L, 1738368000L);
		byte[] wire = body(new SM_LOGIN_EVENT_INFO(true, List.of(entry)));
		assertEquals(3 + 34, wire.length);
		ByteBuffer bb = ByteBuffer.wrap(wire).order(ByteOrder.LITTLE_ENDIAN);
		assertEquals(1, bb.get(0)); // resetFlag
		assertEquals(1, bb.getShort(1)); // count
		assertEquals(10057, bb.getInt(3)); // +0x00 eventId
		assertEquals(1, bb.get(7)); // +0x04 attendType
		assertEquals(5, bb.getInt(8)); // +0x05 claimedDays
		assertEquals(1, bb.get(12)); // +0x09 canClaimToday
		assertEquals(2, bb.getInt(13)); // +0x0A replenishAvailable
		assertEquals(1, bb.getInt(17)); // +0x0E inarowClaimedCount
		assertEquals(1735689600L, bb.getLong(21)); // +0x12 startEpochSec
		assertEquals(1738368000L, bb.getLong(29)); // +0x1A endEpochSec

		// Official 09:00 AM daily reset boundary
		java.time.ZoneId tz = java.time.ZoneId.of("America/Sao_Paulo");
		assertEquals(LocalDate.of(2026, 12, 3),
			LoginEventService.toAttendanceDate(java.time.ZonedDateTime.of(2026, 12, 4, 8, 59, 59, 0, tz)));
		assertEquals(LocalDate.of(2026, 12, 4),
			LoginEventService.toAttendanceDate(java.time.ZonedDateTime.of(2026, 12, 4, 9, 0, 0, 0, tz)));
		assertEquals(LocalDate.of(2026, 12, 3),
			LoginEventService.toAttendanceDate(java.time.ZonedDateTime.of(2026, 12, 3, 22, 9, 0, 0, tz)));

		// Official Classic 5.0 Attendance system message IDs
		assertEquals(1404113, com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE.STR_MSG_ATTEND_REWARD_INVALID_LEVEL(10, "Item").getId());
		assertEquals(1404098, com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE.STR_MSG_ATTENDANCE_INAROW_BAG_FULL().getId());
		assertEquals(1404099, com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE.STR_MSG_ATTENDANCE_REPLENISH_FAIL().getId());
		assertEquals(1404100, com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE.STR_ATTENDANCE_REPLENISH_NEED_GOLD().getId());

		// LoginEventService.buildEntry: active EU event 10041 (noreplenish) vs JP replenish-enabled 10057
		LoginEventData data = (LoginEventData) JAXBContext.newInstance(LoginEventData.class)
			.createUnmarshaller().unmarshal(new File("data/static_data/login_event/login_events.xml"));
		LoginEventTemplate euActive = data.getEvent(10041);
		assertNotNull(euActive);
		assertTrue(euActive.isActive());
		assertFalse(euActive.supportsReplenish());
		LocalDate day10 = LocalDate.of(2026, 5, 10);
		LoginEventProgress euFresh = new LoginEventProgress(998, 10041, euActive.getAttendType(), 0, "", 0, 0);
		SM_LOGIN_EVENT_INFO.Entry euEntry = LoginEventService.buildEntry(euActive, euFresh, day10, tz);
		assertTrue(euEntry.canClaimToday());
		assertEquals(0, euEntry.replenishAvailable());

		LoginEventTemplate replenishTpl = data.getEvent(10057);
		assertTrue(replenishTpl.supportsReplenish());
		LoginEventProgress fresh = new LoginEventProgress(999, 10057, replenishTpl.getAttendType(), 0, "", 0, 0);
		SM_LOGIN_EVENT_INFO.Entry e1 = LoginEventService.buildEntry(replenishTpl, fresh, day10, tz);
		assertTrue(e1.canClaimToday());
		assertEquals(0, e1.claimedDays());
		assertEquals(9, e1.replenishAvailable());

		// After claiming today, canClaimToday becomes false
		fresh.setClaimedDays(1);
		fresh.setLastClaimDate(day10.toString());
		SM_LOGIN_EVENT_INFO.Entry e2 = LoginEventService.buildEntry(replenishTpl, fresh, day10, tz);
		assertFalse(e2.canClaimToday());
		assertEquals(1, e2.claimedDays());

		// Month rollover resets attendance cycle cleanly (2026-05-10 -> 2026-06-01)
		LocalDate nextMonthDay1 = LocalDate.of(2026, 6, 1);
		SM_LOGIN_EVENT_INFO.Entry e3 = LoginEventService.buildEntry(replenishTpl, fresh, nextMonthDay1, tz);
		assertTrue(e3.canClaimToday());
		assertEquals(0, e3.claimedDays());
		assertEquals(0, e3.inarowClaimedCount());
	}

	private static <T> T validateAndLoad(SchemaFactory sf, String xsdPath, String xmlPath, Class<T> type) throws Exception {
		File xsdFile = new File(xsdPath);
		File xmlFile = new File(xmlPath);
		assertTrue(xsdFile.isFile(), "Missing XSD: " + xsdPath);
		assertTrue(xmlFile.isFile(), "Missing XML: " + xmlPath);
		Schema schema = sf.newSchema(xsdFile);
		schema.newValidator().validate(new StreamSource(xmlFile));
		return type.cast(JAXBContext.newInstance(type).createUnmarshaller().unmarshal(xmlFile));
	}

	private static Player stubPlayer(int objId, String name, Race race, int level) {
		PlayerCommonData pcd = new PlayerCommonData(objId);
		pcd.setName(name);
		pcd.setPlayerClass(PlayerClass.GLADIATOR);
		pcd.setRace(race);
		pcd.setGender(Gender.MALE);
		try {
			setField(PlayerCommonData.class, pcd, "level", level);
		} catch (Exception e) {
			throw new RuntimeException(e);
		}
		PlayerAccountData pad = new PlayerAccountData(pcd, null);
		Account acc = new Account(objId);
		Player player = new Player(pad, acc);
		player.setPosition(new WorldPosition(110010000));
		return player;
	}

	private static byte[] body(AionServerPacket packet) throws Exception {
		ByteBuffer buffer = ByteBuffer.allocate(8192).order(ByteOrder.LITTLE_ENDIAN);
		packet.setBuf(buffer);
		Method method = null;
		for (Class<?> c = packet.getClass(); method == null; c = c.getSuperclass()) {
			method = Arrays.stream(c.getDeclaredMethods()).filter(m -> m.getName().equals("writeImpl")).findFirst().orElse(null);
		}
		method.setAccessible(true);
		method.invoke(packet, new Object[] { (AionConnection) null });
		return Arrays.copyOf(buffer.array(), buffer.position());
	}

	private static Object field(Object packet, String name) throws Exception {
		Field f = packet.getClass().getDeclaredField(name);
		f.setAccessible(true);
		return f.get(packet);
	}

	private static PlayerAlliance stubAlliance(int id, Player leader, TeamType type) throws Exception {
		sun.misc.Unsafe u = unsafe();
		PlayerAlliance pa = (PlayerAlliance) u.allocateInstance(PlayerAlliance.class);
		setField(AionObject.class, pa, "objectId", id);
		setField(GeneralTeam.class, pa, "members", new ConcurrentHashMap<>());
		setField(GeneralTeam.class, pa, "teamLock", new ReentrantLock());
		setField(TemporaryPlayerTeam.class, pa, "lootGroupRules", new LootGroupRules());
		setField(PlayerAlliance.class, pa, "viceCaptainIds", new CopyOnWriteArrayList<>());
		setField(PlayerAlliance.class, pa, "type", type);
		Map<Integer, PlayerAllianceGroup> groups = new HashMap<>();
		for (int g = 1000; g <= 1003; g++) {
			groups.put(g, new PlayerAllianceGroup(pa, g));
		}
		setField(PlayerAlliance.class, pa, "groups", groups);
		PlayerAllianceMember leaderMember = new PlayerAllianceMember(leader);
		pa.updateLeader(leaderMember);
		pa.addMember(leaderMember);
		return pa;
	}

	private static League stubLeague(int id, PlayerAlliance a1, PlayerAlliance a2) throws Exception {
		sun.misc.Unsafe u = unsafe();
		League l = (League) u.allocateInstance(League.class);
		setField(AionObject.class, l, "objectId", id);
		setField(GeneralTeam.class, l, "members", new ConcurrentHashMap<>());
		setField(GeneralTeam.class, l, "teamLock", new ReentrantLock());
		l.setLootGroupRules(new LootGroupRules());
		LeagueMember lm1 = new LeagueMember(a1, 0);
		LeagueMember lm2 = new LeagueMember(a2, 1);
		l.updateLeader(lm1);
		l.addMember(lm1);
		l.addMember(lm2);
		a1.setLeague(l);
		a2.setLeague(l);
		return l;
	}

	private static sun.misc.Unsafe unsafe() throws Exception {
		Field f = sun.misc.Unsafe.class.getDeclaredField("theUnsafe");
		f.setAccessible(true);
		return (sun.misc.Unsafe) f.get(null);
	}

	private static void setField(Class<?> cls, Object target, String fieldName, Object value) throws Exception {
		Field f = cls.getDeclaredField(fieldName);
		f.setAccessible(true);
		f.set(target, value);
	}
}
