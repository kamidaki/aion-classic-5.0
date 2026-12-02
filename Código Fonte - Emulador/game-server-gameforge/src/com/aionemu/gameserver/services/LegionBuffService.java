package com.aionemu.gameserver.services;

import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.team.legion.Legion;
import com.aionemu.gameserver.model.team.legion.LegionMember;
import com.aionemu.gameserver.model.team.legion.LegionRank;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LEGION_BUFF_OPENED;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LEGION_TERRITORY_INFO;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LEGION_TREE_ACTIVE_INFO;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LEGION_TREE_OPENED;
import com.aionemu.gameserver.network.aion.serverpackets.SM_USER_LEGION_BUFF_INFO;
import com.aionemu.gameserver.skillengine.SkillEngine;
import com.aionemu.gameserver.skillengine.model.SkillTemplate;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * Classic 5.0 Legion Buff Tree service (S 0x015E..0x0162, C 0x019C/0x019D/0x019F).
 */
public class LegionBuffService {

	private static final long DEFAULT_BUFF_DURATION_SEC = 3600L;

	public record BuffNode(int treeId, int buffId, int state, int param) {
	}

	public record UserLegionBuff(int treeId, int buffId, int level, int param4, long expireTime, int param5, int param6, boolean active) {
	}

	public record BuyRequest(int treeId, int buffId, int level, int param) {
	}

	private static final class LegionTreeState {
		volatile int activeTreeId;
		final Map<Long, BuffNode> openedNodes = new ConcurrentHashMap<>();
	}

	private final Map<Integer, LegionTreeState> legionStates = new ConcurrentHashMap<>();
	private final Map<Integer, Map<Long, UserLegionBuff>> userBuffs = new ConcurrentHashMap<>();

	private LegionBuffService() {
	}

	public static LegionBuffService getInstance() {
		return SingletonHolder.INSTANCE;
	}

	private static long key(int treeId, int buffId) {
		return (((long) treeId) << 32) | (buffId & 0xFFFFFFFFL);
	}

	public void sendBuffTreeState(Player player) {
		if (player == null)
			return;
		Legion legion = player.getLegion();
		if (legion == null) {
			PacketSendUtility.sendPacket(player, new SM_LEGION_TERRITORY_INFO(0, Collections.emptyList()));
			PacketSendUtility.sendPacket(player, new SM_USER_LEGION_BUFF_INFO(Collections.emptyList()));
			return;
		}
		LegionTreeState state = legionStates.computeIfAbsent(legion.getLegionId(), id -> new LegionTreeState());
		PacketSendUtility.sendPacket(player, new SM_LEGION_TERRITORY_INFO(state.activeTreeId, new ArrayList<>(state.openedNodes.values())));
		PacketSendUtility.sendPacket(player, new SM_USER_LEGION_BUFF_INFO(getUserBuffs(player.getObjectId())));
	}

	public boolean openBuff(Player player, int treeId, int buffId) {
		if (player == null || !player.isLegionMember() || treeId <= 0)
			return false;
		LegionMember member = player.getLegionMember();
		if (member == null || (!member.isBrigadeGeneral() && member.getRank() != LegionRank.DEPUTY)) {
			PacketSendUtility.sendPacket(player, new SM_LEGION_BUFF_OPENED(treeId, buffId, 0, 0, false));
			return false;
		}
		Legion legion = player.getLegion();
		LegionTreeState state = legionStates.computeIfAbsent(legion.getLegionId(), id -> new LegionTreeState());
		boolean isTreeUnlock = (buffId == 0);
		BuffNode node = new BuffNode(treeId, buffId, 1, 0);
		state.openedNodes.put(key(treeId, buffId), node);
		if (state.activeTreeId == 0) {
			state.activeTreeId = treeId;
		}
		if (isTreeUnlock) {
			SM_LEGION_TREE_OPENED pkt = new SM_LEGION_TREE_OPENED(treeId, buffId, node.state(), node.param(), true);
			broadcastToLegion(legion, pkt);
		} else {
			SM_LEGION_BUFF_OPENED pkt = new SM_LEGION_BUFF_OPENED(treeId, buffId, node.state(), node.param(), true);
			broadcastToLegion(legion, pkt);
		}
		return true;
	}

	public boolean setActiveTree(Player player, int treeId) {
		if (player == null || !player.isLegionMember() || treeId < 0)
			return false;
		LegionMember member = player.getLegionMember();
		if (member == null || (!member.isBrigadeGeneral() && member.getRank() != LegionRank.DEPUTY))
			return false;
		Legion legion = player.getLegion();
		LegionTreeState state = legionStates.computeIfAbsent(legion.getLegionId(), id -> new LegionTreeState());
		state.activeTreeId = treeId;
		broadcastToLegion(legion, new SM_LEGION_TREE_ACTIVE_INFO(legion.getLegionId(), treeId));
		return true;
	}

	public List<UserLegionBuff> buyBuffs(Player player, List<BuyRequest> requests) {
		if (player == null || !player.isLegionMember() || requests == null || requests.isEmpty())
			return Collections.emptyList();
		long nowSec = System.currentTimeMillis() / 1000L;
		Map<Long, UserLegionBuff> playerMap = userBuffs.computeIfAbsent(player.getObjectId(), id -> new ConcurrentHashMap<>());
		for (BuyRequest req : requests) {
			if (req.buffId() <= 0)
				continue;
			int lvl = Math.max(1, req.level());
			UserLegionBuff entry = new UserLegionBuff(
				req.treeId(),
				req.buffId(),
				lvl,
				req.param(),
				nowSec + DEFAULT_BUFF_DURATION_SEC,
				0,
				0,
				true
			);
			playerMap.put(key(req.treeId(), req.buffId()), entry);
			SkillTemplate skill = DataManager.SKILL_DATA != null ? DataManager.SKILL_DATA.getSkillTemplate(req.buffId()) : null;
			if (skill != null && player.getEffectController() != null) {
				SkillEngine.getInstance().applyEffectDirectly(skill, Math.min(lvl, skill.getLvl()), player, player);
			}
		}
		List<UserLegionBuff> snapshot = new ArrayList<>(playerMap.values());
		PacketSendUtility.sendPacket(player, new SM_USER_LEGION_BUFF_INFO(snapshot));
		return snapshot;
	}

	public int getActiveTreeId(int legionId) {
		LegionTreeState state = legionStates.get(legionId);
		return state != null ? state.activeTreeId : 0;
	}

	public Collection<BuffNode> getOpenedNodes(int legionId) {
		LegionTreeState state = legionStates.get(legionId);
		return state != null ? Collections.unmodifiableCollection(state.openedNodes.values()) : Collections.emptyList();
	}

	public List<UserLegionBuff> getUserBuffs(int playerObjId) {
		Map<Long, UserLegionBuff> map = userBuffs.get(playerObjId);
		return map == null ? Collections.emptyList() : new ArrayList<>(map.values());
	}

	private static void broadcastToLegion(Legion legion, com.aionemu.gameserver.network.aion.AionServerPacket packet) {
		for (Player member : legion.getOnlinePlayers()) {
			PacketSendUtility.sendPacket(member, packet);
		}
	}

	private static class SingletonHolder {
		private static final LegionBuffService INSTANCE = new LegionBuffService();
	}
}
