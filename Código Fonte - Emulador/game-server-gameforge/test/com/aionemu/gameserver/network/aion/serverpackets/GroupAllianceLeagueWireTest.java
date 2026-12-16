package com.aionemu.gameserver.network.aion.serverpackets;

import static org.junit.jupiter.api.Assertions.*;

import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.Arrays;
import java.util.Collections;
import java.util.HashMap;
import java.util.HexFormat;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.locks.ReentrantLock;

import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.controllers.effect.PlayerEffectController;
import com.aionemu.gameserver.model.Gender;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.account.PlayerAccountData;
import com.aionemu.gameserver.model.gameobjects.AionObject;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.gameobjects.VisibleObject;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.PlayerCommonData;
import com.aionemu.gameserver.model.stats.container.PlayerLifeStats;
import com.aionemu.gameserver.model.team.GeneralTeam;
import com.aionemu.gameserver.model.team.TeamType;
import com.aionemu.gameserver.model.team.TemporaryPlayerTeam;
import com.aionemu.gameserver.model.team.alliance.PlayerAlliance;
import com.aionemu.gameserver.model.team.alliance.PlayerAllianceGroup;
import com.aionemu.gameserver.model.team.alliance.PlayerAllianceMember;
import com.aionemu.gameserver.model.team.common.events.TeamCommand;
import com.aionemu.gameserver.model.team.common.legacy.GroupEvent;
import com.aionemu.gameserver.model.team.common.legacy.LootGroupRules;
import com.aionemu.gameserver.model.team.common.legacy.LootRuleType;
import com.aionemu.gameserver.model.team.common.legacy.PlayerAllianceEvent;
import com.aionemu.gameserver.model.team.group.PlayerGroup;
import com.aionemu.gameserver.model.team.group.PlayerGroupMember;
import com.aionemu.gameserver.model.team.league.League;
import com.aionemu.gameserver.model.team.league.LeagueMember;
import com.aionemu.gameserver.model.team.league.events.LeagueLeftEvent;
import com.aionemu.gameserver.model.templates.item.ItemQuality;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.skillengine.model.Effect;
import com.aionemu.gameserver.world.WorldPosition;

/**
 * Automated wire-protocol and state-safety tests for Classic 5.0 Group, Alliance, and League systems.
 * Verified byte-for-byte against official Classic 5.0 capture 06_Sistemas_Novos_5.0_2026-10-19_22-54-40.
 *
 * @author Lost Academy Group
 */
class GroupAllianceLeagueWireTest {

	private static final HexFormat HEX = HexFormat.of();

	@Test
	void leaveGroupMemberMatchesOfficialClassic50Pcap() throws Exception {
		// Official capture #1660 / #1745 / #1884 / #2057 / #2223: exact 15 bytes
		byte[] bytes = body(new SM_LEAVE_GROUP_MEMBER());
		assertEquals(15, bytes.length);
		assertEquals("00000000003f000000000000000000", HEX.formatHex(bytes));
	}

	@Test
	void groupInfoMatchesOfficialClassic50PcapLengthAndBytes() throws Exception {
		// Official capture #1626: groupId=0x00100006, leaderId=0x2e0f5bd9, default ROUNDROBIN + 7 tiers, 59 bytes
		Player kodra = stubPlayer(0x2e0f5bd9, "Kodra", 63, PlayerClass.CLERIC, Gender.FEMALE, 14144, 4861, 60, true);
		PlayerGroup group = new PlayerGroup(new PlayerGroupMember(kodra), TeamType.GROUP, 0x00100006);

		byte[] bytes = body(new SM_GROUP_INFO(group));
		assertEquals(59, bytes.length);
		assertEquals(
			"06001000d95b0f2e01000000000000000000000002000000020000000200000002000000020000000200000002000000003f000000000000000000",
			HEX.formatHex(bytes));
	}

	@Test
	void groupMemberInfoJoinLeaveMovementAndOfflineMatchClassic50Wire() throws Exception {
		Player kodra = stubPlayer(0x2e0f5bd9, "Kodra", 63, PlayerClass.CLERIC, Gender.FEMALE, 14144, 4861, 60, true);
		PlayerGroup group = new PlayerGroup(new PlayerGroupMember(kodra), TeamType.GROUP, 0x00100006);

		// JOIN: 72B header + "Kodra\0" (12B) = 84B (official capture #1630)
		byte[] joinBytes = body(new SM_GROUP_MEMBER_INFO(group, kodra, GroupEvent.JOIN));
		assertEquals(84, joinBytes.length);

		// LEAVE: 72B header with groupId=0 (official capture #1655)
		byte[] leaveBytes = body(new SM_GROUP_MEMBER_INFO(group, kodra, GroupEvent.LEAVE));
		assertEquals(72, leaveBytes.length);
		assertEquals(0, ByteBuffer.wrap(leaveBytes).order(ByteOrder.LITTLE_ENDIAN).getInt(0));

		// MOVEMENT: 72B header
		byte[] moveBytes = body(new SM_GROUP_MEMBER_INFO(group, kodra, GroupEvent.MOVEMENT));
		assertEquals(72, moveBytes.length);

		// ENTER on offline player -> auto-converts to ENTER_OFFLINE: 72B + 14B ("Kimmie\0") = 86B (no trailing effects)
		Player offline = stubPlayer(0x2e4627f1, "Kimmie", 3, PlayerClass.SCOUT, Gender.FEMALE, 1450, 643, 60, false);
		byte[] offlineBytes = body(new SM_GROUP_MEMBER_INFO(group, offline, GroupEvent.ENTER));
		assertEquals(86, offlineBytes.length);
		assertEquals(GroupEvent.ENTER_OFFLINE.getId(), offlineBytes[59] & 0xFF);
	}

	@Test
	void allianceMemberInfoJoinMatchesOfficialClassic50PcapWithoutTrailingEffects() throws Exception {
		// Regression test: JOIN in SM_ALLIANCE_MEMBER_INFO previously fell through into ENTER,
		// appending +43..100+ extra bytes and corrupting the Classic 5.0 client alliance frame.
		Player kodra = stubPlayer(0x2e0f5bd9, "Kodra", 63, PlayerClass.CLERIC, Gender.FEMALE, 14144, 4861, 60, true);
		Player kimmie = stubPlayer(0x2e4627f1, "Kimmie", 3, PlayerClass.SCOUT, Gender.FEMALE, 1450, 643, 60, true);

		PlayerAllianceMember m1 = new PlayerAllianceMember(kodra);
		m1.setAllianceId(1000);
		PlayerAllianceMember m2 = new PlayerAllianceMember(kimmie);
		m2.setAllianceId(1000);

		// Official capture #1702: Kodra JOIN = exactly 84 bytes
		byte[] join1 = body(new SM_ALLIANCE_MEMBER_INFO(m1, PlayerAllianceEvent.JOIN));
		assertEquals(84, join1.length);
		assertEquals(1000, ByteBuffer.wrap(join1).order(ByteOrder.LITTLE_ENDIAN).getInt(0));
		assertEquals(PlayerAllianceEvent.JOIN.getId(), join1[59] & 0xFF);

		// Official capture #1709: Kimmie JOIN = exactly 86 bytes
		byte[] join2 = body(new SM_ALLIANCE_MEMBER_INFO(m2, PlayerAllianceEvent.JOIN));
		assertEquals(86, join2.length);

		// Official capture #1738: LEAVE = exactly 72 bytes with allianceId == 0
		byte[] leave = body(new SM_ALLIANCE_MEMBER_INFO(m2, PlayerAllianceEvent.LEAVE));
		assertEquals(72, leave.length);
		assertEquals(0, ByteBuffer.wrap(leave).order(ByteOrder.LITTLE_ENDIAN).getInt(0));

		// Official capture #2205: MOVEMENT = exactly 72 bytes
		byte[] move = body(new SM_ALLIANCE_MEMBER_INFO(m2, PlayerAllianceEvent.MOVEMENT));
		assertEquals(72, move.length);

		// ENTER_OFFLINE = 72B + 12B name = 84B (no trailing effects)
		Player offline = stubPlayer(0x2e0f5bd9, "Kodra", 63, PlayerClass.CLERIC, Gender.FEMALE, 14144, 4861, 60, false);
		PlayerAllianceMember mOff = new PlayerAllianceMember(offline);
		mOff.setAllianceId(1000);
		byte[] offEnter = body(new SM_ALLIANCE_MEMBER_INFO(mOff, PlayerAllianceEvent.ENTER));
		assertEquals(84, offEnter.length);
		assertEquals(PlayerAllianceEvent.ENTER_OFFLINE.getId(), offEnter[59] & 0xFF);
	}

	@Test
	void allianceInfoMatchesOfficialClassic50PcapAndIncludesDivinityTierInLeagueBlock() throws Exception {
		Player kodra = stubPlayer(0x2e0f5bd9, "Kodra", 63, PlayerClass.CLERIC, Gender.FEMALE, 14144, 4861, 60, true);
		Player kimmie = stubPlayer(0x2e4627f1, "Kimmie", 3, PlayerClass.SCOUT, Gender.FEMALE, 1450, 643, 60, true);

		PlayerAlliance alliance1 = stubAlliance(0x00100007, kodra, TeamType.ALLIANCE);
		// Official capture #1698: standalone alliance info = exact 113 bytes
		byte[] infoNoLeague = body(new SM_ALLIANCE_INFO(alliance1));
		assertEquals(113, infoNoLeague.length);
		assertEquals(
			"040007001000d95b0f2e0000000000000000000000000000000001000000000000000000000002000000020000000200000002000000020000000200000002000000003f0000000000000000000000e803000001000000e903000002000000ea03000003000000eb030000000000000000",
			HEX.formatHex(infoNoLeague));

		// Official capture #2008: vice-captain promote with "Kimmie" = exact 125 bytes
		byte[] infoPromote = body(new SM_ALLIANCE_INFO(alliance1, SM_ALLIANCE_INFO.VICECAPTAIN_PROMOTE, "Kimmie"));
		assertEquals(125, infoPromote.length);

		// League block (verified in Game.dll S_ALLIANCE_INFO 0x00F5):
		// - leagueId at offset +0x47 (71)
		// - League loot block = 40B (no extra 0x00 byte; 0x02 followed directly by alliance entries)
		// - Per-alliance entry = [D pos][D allianceObjId][D memberCount][S captainName] (NO trailing worldId)
		PlayerAlliance alliance2 = stubAlliance(0x00100008, kimmie, TeamType.ALLIANCE);
		League league = stubLeague(0x00200001, alliance1, alliance2);

		byte[] infoWithLeague = body(new SM_ALLIANCE_INFO(alliance1));
		// 113B base + 2B count + 40B league loot rules + (12B + 12B "Kodra\0") + (12B + 14B "Kimmie\0") = 205B
		assertEquals(113 + 2 + 40 + 24 + 26, infoWithLeague.length);
		assertEquals(0x00200001, ByteBuffer.wrap(infoWithLeague).order(ByteOrder.LITTLE_ENDIAN).getInt(71));

		// Verify LeagueLeftEvent checkCondition prevents double-removal IllegalStateException
		LeagueLeftEvent leaveEvt = new LeagueLeftEvent(league, alliance2);
		assertTrue(leaveEvt.checkCondition());
		league.removeMember(alliance2.getTeamId());
		assertFalse(leaveEvt.checkCondition());
	}

	@Test
	void teamCommandsLootDivinityAndLeaderReconnectAreSafe() throws Exception {
		// Unknown command code returns null cleanly instead of throwing NPE
		assertNull(TeamCommand.getCommandOrNull(255));
		assertEquals(TeamCommand.GROUP_REMOVE_MEMBER, TeamCommand.getCommandOrNull(6));
		assertEquals(TeamCommand.ALLIANCE_LEAVE, TeamCommand.getCommandOrNull(14));
		assertEquals(TeamCommand.LEAGUE_LEAVE, TeamCommand.getCommandOrNull(29));

		// LootGroupRules supports Classic 5.0 7th Divinity tier
		LootGroupRules rules = new LootGroupRules(LootRuleType.ROUNDROBIN, 0, 0, 0, 0, 0, 0, 0, 3);
		assertTrue(rules.getQualityRule(ItemQuality.DIVINITY));
		assertEquals(3, rules.getAutodistributionId());

		// GeneralTeam.updateLeader refreshes same-ID leader on reconnect without throwing IllegalArgumentException
		Player kodra = stubPlayer(0x2e0f5bd9, "Kodra", 63, PlayerClass.CLERIC, Gender.FEMALE, 14144, 4861, 60, true);
		PlayerGroup group = new PlayerGroup(new PlayerGroupMember(kodra), TeamType.GROUP, 1001);
		PlayerGroupMember reconnected = new PlayerGroupMember(kodra);
		assertThrows(IllegalArgumentException.class, () -> group.changeLeader(group.getLeader()));
		assertDoesNotThrow(() -> group.updateLeader(reconnected));
		assertSame(reconnected, group.getLeader());
	}

	// ---- Lightweight reflection test helpers (zero DB / zero DataManager / zero IDFactory) ----

	private static byte[] body(AionServerPacket packet) throws Exception {
		ByteBuffer buf = ByteBuffer.allocate(4096).order(ByteOrder.LITTLE_ENDIAN);
		packet.setBuf(buf);
		Method writeImpl = packet.getClass().getDeclaredMethod("writeImpl", AionConnection.class);
		writeImpl.setAccessible(true);
		writeImpl.invoke(packet, new Object[] { null });
		return Arrays.copyOf(buf.array(), buf.position());
	}

	private static Player stubPlayer(int objId, String name, int level, PlayerClass pClass, Gender gender, int hp, int mp, int fp, boolean online)
		throws Exception {
		sun.misc.Unsafe u = unsafe();
		StubPlayer p = (StubPlayer) u.allocateInstance(StubPlayer.class);
		p.onlineFlag = online;
		setField(AionObject.class, p, "objectId", objId);

		PlayerCommonData pcd = (PlayerCommonData) u.allocateInstance(PlayerCommonData.class);
		setField(PlayerCommonData.class, pcd, "playerObjId", objId);
		setField(PlayerCommonData.class, pcd, "name", name);
		setField(PlayerCommonData.class, pcd, "level", level);
		setField(PlayerCommonData.class, pcd, "playerClass", pClass);
		setField(PlayerCommonData.class, pcd, "gender", gender);

		PlayerAccountData pad = (PlayerAccountData) u.allocateInstance(PlayerAccountData.class);
		setField(PlayerAccountData.class, pad, "playerCommonData", pcd);
		setField(Player.class, p, "playerAccountData", pad);

		WorldPosition wp = new WorldPosition(110010000, 1500f, 1500f, 570f, (byte) 0);
		setField(VisibleObject.class, p, "position", wp);

		StubPlayerLifeStats stubPls = (StubPlayerLifeStats) u.allocateInstance(StubPlayerLifeStats.class);
		stubPls.hp = hp;
		stubPls.mp = mp;
		stubPls.fp = fp;
		setField(Creature.class, p, "lifeStats", stubPls);

		StubPlayerEffectController pec = (StubPlayerEffectController) u.allocateInstance(StubPlayerEffectController.class);
		setField(Creature.class, p, "effectController", pec);
		return p;
	}

	private static final class StubPlayer extends Player {

		boolean onlineFlag;

		StubPlayer() {
			super(null, null);
		}

		@Override
		public boolean isOnline() {
			return onlineFlag;
		}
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
		l.setLootGroupRules(new LootGroupRules(LootRuleType.FREEFORALL, 0, 0, 2, 2, 2, 2, 2, 2));
		LeagueMember lm1 = new LeagueMember(a1, 0);
		LeagueMember lm2 = new LeagueMember(a2, 1);
		l.updateLeader(lm1);
		l.addMember(lm1);
		l.addMember(lm2);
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

	private static final class StubPlayerLifeStats extends PlayerLifeStats {

		int hp;
		int mp;
		int fp;

		StubPlayerLifeStats(Player owner) {
			super(owner);
		}

		@Override
		public int getMaxHp() {
			return hp;
		}

		@Override
		public int getCurrentHp() {
			return hp;
		}

		@Override
		public int getMaxMp() {
			return mp;
		}

		@Override
		public int getCurrentMp() {
			return mp;
		}

		@Override
		public int getMaxFp() {
			return fp;
		}

		@Override
		public int getCurrentFp() {
			return fp;
		}
	}

	private static final class StubPlayerEffectController extends PlayerEffectController {

		StubPlayerEffectController(Player owner) {
			super(owner);
		}

		@Override
		public List<Effect> getAbnormalEffectsToShow() {
			return Collections.emptyList();
		}

		@Override
		public List<Effect> getAbnormalEffectsToTargetSlot(int slot) {
			return Collections.emptyList();
		}
	}
}
