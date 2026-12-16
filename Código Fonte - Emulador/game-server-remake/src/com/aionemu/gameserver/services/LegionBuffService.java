package com.aionemu.gameserver.services;

import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.Future;

import com.aionemu.gameserver.dao.LegionBuffDAO;
import com.aionemu.gameserver.dao.LegionMissionDAO;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.dataholders.LegionBuffData;
import com.aionemu.gameserver.dataholders.LegionBuffData.ChoiceTemplate;
import com.aionemu.gameserver.dataholders.LegionBuffData.EnchantTemplate;
import com.aionemu.gameserver.dataholders.LegionBuffData.StepTemplate;
import com.aionemu.gameserver.dataholders.LegionBuffData.TreeTemplate;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.stats.calc.StatOwner;
import com.aionemu.gameserver.model.stats.calc.functions.StatAddFunction;
import com.aionemu.gameserver.model.stats.calc.functions.StatFunction;
import com.aionemu.gameserver.model.stats.calc.functions.StatRateFunction;
import com.aionemu.gameserver.model.team.legion.Legion;
import com.aionemu.gameserver.model.team.legion.LegionMember;
import com.aionemu.gameserver.model.team.legion.LegionRank;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LEGION_BUFF_OPENED;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LEGION_ESSENCE;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LEGION_TERRITORY_INFO;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LEGION_TREE_ACTIVE_INFO;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LEGION_TREE_OPENED;
import com.aionemu.gameserver.network.aion.serverpackets.SM_USER_LEGION_BUFF_INFO;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.ThreadPoolManager;

/**
 * Classic 5.0 Legion Buff Tree service (S 0x015E..0x0162, C 0x019C/0x019D/0x019F).
 * Driven by canonical {@link LegionBuffData} (PC/client_guild_buff.xml & guild/client_guild_buff_config.xml),
 * persisted in MySQL/SQLite HA via {@link LegionBuffDAO}, and applying real {@link StatOwner} modifiers.
 *
 * @author Lost Academy Group
 */
public class LegionBuffService {

	private static final long DEFAULT_BUFF_DURATION_SEC = 3600L;
	private static final int MAX_ENCHANT_LEVEL = 5;

	/** Wire tuple for S 0x015E/0x015F/0x0160: (treeId, stepId, choiceId, enchantLevel). */
	public record BuffNode(int treeId, int buffId, int state, int param) {
	}

	/** Wire tuple for S 0x0161 (31B): (treeId, stepId, choiceId, enchantLevel, expireSec, attrStatId, attrValue, isPercent). */
	public record UserLegionBuff(int treeId, int buffId, int level, int param4, long expireTime, int param5, int param6, boolean active) {
	}

	/** Wire tuple for C 0x019C: (treeId, stepId, choiceId, enchantLevel). */
	public record BuyRequest(int treeId, int buffId, int level, int param) {
	}

	private static final class LegionTreeState {
		volatile int activeTreeId;
		volatile boolean loadedFromDb;
		final Map<Long, BuffNode> openedNodes = new ConcurrentHashMap<>();
	}

	private static final class PlayerBuffStatOwner implements StatOwner {
		private final int playerObjId;

		PlayerBuffStatOwner(int playerObjId) {
			this.playerObjId = playerObjId;
		}

		@Override
		public int hashCode() {
			return Integer.hashCode(playerObjId);
		}

		@Override
		public boolean equals(Object obj) {
			return obj instanceof PlayerBuffStatOwner other && other.playerObjId == playerObjId;
		}
	}

	private final Map<Integer, LegionTreeState> legionStates = new ConcurrentHashMap<>();
	private final Map<Integer, Map<Long, UserLegionBuff>> userBuffs = new ConcurrentHashMap<>();
	private final Map<Integer, PlayerBuffStatOwner> statOwners = new ConcurrentHashMap<>();
	private final Map<Integer, Future<?>> expirationTasks = new ConcurrentHashMap<>();

	private LegionBuffService() {
	}

	public static LegionBuffService getInstance() {
		return SingletonHolder.INSTANCE;
	}

	private static long key(int treeId, int stepId) {
		return (((long) treeId) << 32) | (stepId & 0xFFFFFFFFL);
	}

	private LegionTreeState getOrLoadLegionState(int legionId) {
		LegionTreeState state = legionStates.computeIfAbsent(legionId, id -> new LegionTreeState());
		if (!state.loadedFromDb) {
			synchronized (state) {
				if (!state.loadedFromDb) {
					state.loadedFromDb = true;
					try {
						LegionBuffDAO.LoadedLegionTree loaded = LegionBuffDAO.loadLegionTree(legionId);
						if (loaded.activeTreeId() > 0 && state.activeTreeId == 0) {
							state.activeTreeId = loaded.activeTreeId();
						}
						for (BuffNode node : loaded.nodes()) {
							state.openedNodes.putIfAbsent(key(node.treeId(), node.buffId()), node);
						}
					} catch (Exception ignored) {
						// Unit tests without active DB pool
					}
				}
			}
		}
		return state;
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
		LegionTreeState state = getOrLoadLegionState(legion.getLegionId());
		long nowSec = System.currentTimeMillis() / 1000L;
		Map<Long, UserLegionBuff> playerMap = userBuffs.computeIfAbsent(player.getObjectId(), id -> new ConcurrentHashMap<>());
		if (playerMap.isEmpty()) {
			try {
				for (UserLegionBuff loaded : LegionBuffDAO.loadPlayerBuffs(player.getObjectId(), nowSec)) {
					UserLegionBuff enriched = enrichStatMetadata(loaded);
					playerMap.put(key(enriched.treeId(), enriched.buffId()), enriched);
				}
			} catch (Exception ignored) {
				// Unit tests without active DB pool
			}
		}
		pruneExpired(playerMap, nowSec);
		applyStatModifiers(player, playerMap.values());
		scheduleNextExpiration(player, playerMap.values(), nowSec);
		PacketSendUtility.sendPacket(player, new SM_LEGION_TERRITORY_INFO(state.activeTreeId, new ArrayList<>(state.openedNodes.values())));
		PacketSendUtility.sendPacket(player, new SM_USER_LEGION_BUFF_INFO(new ArrayList<>(playerMap.values())));
	}

	public boolean openBuff(Player player, int treeId, int stepId) {
		return openBuff(player, treeId, stepId, 1, 1);
	}

	public boolean openBuff(Player player, int treeId, int stepId, int choiceId, int enchantLevel) {
		if (player == null || !player.isLegionMember() || treeId <= 0 || stepId < 0)
			return false;
		LegionMember member = player.getLegionMember();
		if (member == null || (!member.isBrigadeGeneral() && member.getRank() != LegionRank.DEPUTY)) {
			PacketSendUtility.sendPacket(player, new SM_LEGION_BUFF_OPENED(treeId, stepId, 0, 0, false));
			return false;
		}
		Legion legion = player.getLegion();
		if (legion == null)
			return false;

		LegionBuffData data = DataManager.LEGION_BUFF_DATA;
		TreeTemplate tree = data != null ? data.getTree(treeId) : null;
		if (data != null && data.size() > 0) {
			if (tree == null || legion.getGrowthLevel() < tree.getLevelRestrict()) {
				PacketSendUtility.sendPacket(player, new SM_LEGION_BUFF_OPENED(treeId, stepId, 0, 0, false));
				return false;
			}
		}

		boolean isTreeUnlock = (stepId == 0);
		LegionTreeState state = getOrLoadLegionState(legion.getLegionId());
		synchronized (legion) {
			int essenceCost = 0;
			int resolvedChoice = choiceId <= 0 ? 1 : choiceId;
			int resolvedEnchant = enchantLevel <= 0 ? 1 : Math.min(enchantLevel, MAX_ENCHANT_LEVEL);

			if (isTreeUnlock) {
				if (tree != null) {
					essenceCost = tree.getActivePrice();
				}
				resolvedChoice = 1;
				resolvedEnchant = 0;
			} else {
				StepTemplate step = tree != null ? tree.getStep(stepId) : null;
				if (tree != null) {
					if (step == null || stepId > tree.getMaxStep()) {
						PacketSendUtility.sendPacket(player, new SM_LEGION_BUFF_OPENED(treeId, stepId, 0, 0, false));
						return false;
					}
					// Require sequential step unlock if step > 1
					if (stepId > 1 && !state.openedNodes.containsKey(key(treeId, stepId - 1))) {
						PacketSendUtility.sendPacket(player, new SM_LEGION_BUFF_OPENED(treeId, stepId, 0, 0, false));
						return false;
					}
					// STR_GUILD_BUFF_TAKING_02_DESC: final buff (max_step) is exclusive to one tree per legion
					if (stepId == tree.getMaxStep() && !state.openedNodes.containsKey(key(treeId, stepId))) {
						for (BuffNode other : state.openedNodes.values()) {
							TreeTemplate otherTree = data.getTree(other.treeId());
							if (other.treeId() != treeId && otherTree != null && other.buffId() == otherTree.getMaxStep()) {
								PacketSendUtility.sendPacket(player, new SM_LEGION_BUFF_OPENED(treeId, stepId, 0, 0, false));
								return false;
							}
						}
					}
					ChoiceTemplate choice = step.getChoice(resolvedChoice);
					if (choice == null) {
						PacketSendUtility.sendPacket(player, new SM_LEGION_BUFF_OPENED(treeId, stepId, 0, 0, false));
						return false;
					}
					BuffNode existing = state.openedNodes.get(key(treeId, stepId));
					int nextEnchant = existing == null ? 1 : existing.param() + 1;
					if (enchantLevel > 0 && enchantLevel != nextEnchant && existing != null) {
						resolvedEnchant = nextEnchant;
					} else if (existing == null) {
						resolvedEnchant = 1;
					}
					if (resolvedEnchant > MAX_ENCHANT_LEVEL || choice.getEnchant(resolvedEnchant) == null) {
						PacketSendUtility.sendPacket(player, new SM_LEGION_BUFF_OPENED(treeId, stepId, 0, 0, false));
						return false;
					}
					essenceCost = step.getOpenPrice(resolvedEnchant);
				}
			}

			if (essenceCost > 0) {
				if (legion.getEssence() < essenceCost) {
					PacketSendUtility.sendPacket(player, new SM_LEGION_BUFF_OPENED(treeId, stepId, 0, 0, false));
					return false;
				}
				legion.addEssence(-essenceCost, 0);
				try {
					LegionMissionDAO.storeGrowth(legion);
				} catch (Exception ignored) {
				}
				broadcastToLegion(legion, new SM_LEGION_ESSENCE(legion.getEssence(), legion.getEssencePiece()));
			}

			BuffNode node = new BuffNode(treeId, stepId, resolvedChoice, resolvedEnchant);
			state.openedNodes.put(key(treeId, stepId), node);
			if (state.activeTreeId == 0) {
				state.activeTreeId = treeId;
			}
			try {
				LegionBuffDAO.storeNode(legion.getLegionId(), node, state.activeTreeId == treeId);
			} catch (Exception ignored) {
			}

			if (isTreeUnlock) {
				broadcastToLegion(legion, new SM_LEGION_TREE_OPENED(treeId, 0, node.state(), node.param(), true));
			} else {
				broadcastToLegion(legion, new SM_LEGION_BUFF_OPENED(treeId, stepId, node.state(), node.param(), true));
			}
			return true;
		}
	}

	public boolean setActiveTree(Player player, int treeId) {
		if (player == null || !player.isLegionMember() || treeId < 0)
			return false;
		LegionMember member = player.getLegionMember();
		if (member == null || (!member.isBrigadeGeneral() && member.getRank() != LegionRank.DEPUTY))
			return false;
		Legion legion = player.getLegion();
		if (legion == null)
			return false;
		LegionBuffData data = DataManager.LEGION_BUFF_DATA;
		TreeTemplate tree = (treeId > 0 && data != null && data.size() > 0) ? data.getTree(treeId) : null;
		if (treeId > 0 && data != null && data.size() > 0) {
			if (tree == null || legion.getGrowthLevel() < tree.getLevelRestrict())
				return false;
		}
		LegionTreeState state = getOrLoadLegionState(legion.getLegionId());
		synchronized (legion) {
			if (tree != null && treeId != state.activeTreeId && tree.getActivePrice() > 0) {
				if (legion.getEssence() < tree.getActivePrice())
					return false;
				legion.addEssence(-tree.getActivePrice(), 0);
				try {
					LegionMissionDAO.storeGrowth(legion);
				} catch (Exception ignored) {
				}
				broadcastToLegion(legion, new SM_LEGION_ESSENCE(legion.getEssence(), legion.getEssencePiece()));
			}
			state.activeTreeId = treeId;
		}
		try {
			LegionBuffDAO.updateActiveTree(legion.getLegionId(), treeId);
		} catch (Exception ignored) {
		}
		broadcastToLegion(legion, new SM_LEGION_TREE_ACTIVE_INFO(legion.getLegionId(), treeId));
		return true;
	}

	public List<UserLegionBuff> buyBuffs(Player player, List<BuyRequest> requests) {
		if (player == null || !player.isLegionMember() || requests == null || requests.isEmpty())
			return Collections.emptyList();
		Legion legion = player.getLegion();
		if (legion == null)
			return Collections.emptyList();
		LegionTreeState state = getOrLoadLegionState(legion.getLegionId());
		if (state.openedNodes.isEmpty())
			return Collections.emptyList();

		LegionBuffData data = DataManager.LEGION_BUFF_DATA;
		long nowSec = System.currentTimeMillis() / 1000L;
		Map<Long, UserLegionBuff> playerMap = userBuffs.computeIfAbsent(player.getObjectId(), id -> new ConcurrentHashMap<>());
		pruneExpired(playerMap, nowSec);

		// First validate requests and group by tree so tree.buy_price (Mint Coins) is charged ONCE per tree purchase
		List<UserLegionBuff> pendingEntries = new ArrayList<>();
		Map<Integer, Integer> treeCosts = new java.util.LinkedHashMap<>();
		for (BuyRequest req : requests) {
			if (req == null || req.treeId() <= 0 || req.buffId() <= 0)
				continue;
			if (state.activeTreeId > 0 && req.treeId() != state.activeTreeId)
				continue;
			BuffNode opened = state.openedNodes.get(key(req.treeId(), req.buffId()));
			if (opened == null)
				continue;

			TreeTemplate tree = data != null ? data.getTree(req.treeId()) : null;
			int choiceId = opened.state() > 0 ? opened.state() : Math.max(1, req.level());
			int maxUnlockedEnchant = opened.param() > 0 ? opened.param() : 1;
			int enchantLevel = req.param() > 0 ? Math.min(req.param(), maxUnlockedEnchant) : maxUnlockedEnchant;
			enchantLevel = Math.max(1, Math.min(enchantLevel, MAX_ENCHANT_LEVEL));

			EnchantTemplate ench = data != null ? data.getEnchant(req.treeId(), req.buffId(), choiceId, enchantLevel) : null;
			if (tree != null && ench == null)
				continue;

			if (tree != null && tree.getBuyPrice() > 0) {
				treeCosts.putIfAbsent(tree.getId(), tree.getBuyPrice());
			}

			long durationSec = tree != null && tree.getDurationMinutes() > 0 ? tree.getDurationMinutes() * 60L : DEFAULT_BUFF_DURATION_SEC;
			int clientStatId = ench != null ? ench.getClientStatId() : 0;
			int statValue = ench != null ? ench.getValue() : 0;
			boolean isPercent = ench != null && ench.isPercent();

			pendingEntries.add(new UserLegionBuff(
				req.treeId(),
				req.buffId(),
				choiceId,
				enchantLevel,
				nowSec + durationSec,
				clientStatId,
				statValue,
				isPercent
			));
		}

		if (pendingEntries.isEmpty())
			return Collections.emptyList();

		// Charge Mint Coins (Legion Coins) once per purchased tree
		java.util.Set<Integer> paidTrees = new java.util.HashSet<>();
		for (Map.Entry<Integer, Integer> cost : treeCosts.entrySet()) {
			if (LegionDonationService.getInstance().trySpendCoins(player, cost.getValue())) {
				paidTrees.add(cost.getKey());
			}
		}

		int applied = 0;
		for (UserLegionBuff entry : pendingEntries) {
			if (treeCosts.containsKey(entry.treeId()) && !paidTrees.contains(entry.treeId()))
				continue;
			playerMap.put(key(entry.treeId(), entry.buffId()), entry);
			try {
				LegionBuffDAO.storePlayerBuff(player.getObjectId(), entry);
			} catch (Exception ignored) {
			}
			applied++;
		}

		List<UserLegionBuff> snapshot = new ArrayList<>(playerMap.values());
		if (applied > 0) {
			applyStatModifiers(player, snapshot);
			scheduleNextExpiration(player, snapshot, nowSec);
			PacketSendUtility.sendPacket(player, new SM_USER_LEGION_BUFF_INFO(snapshot));
		}
		return snapshot;
	}

	private UserLegionBuff enrichStatMetadata(UserLegionBuff buff) {
		if (DataManager.LEGION_BUFF_DATA == null)
			return buff;
		EnchantTemplate ench = DataManager.LEGION_BUFF_DATA.getEnchant(buff.treeId(), buff.buffId(), buff.level(), buff.param4());
		if (ench == null)
			return buff;
		return new UserLegionBuff(
			buff.treeId(),
			buff.buffId(),
			buff.level(),
			buff.param4(),
			buff.expireTime(),
			ench.getClientStatId(),
			ench.getValue(),
			ench.isPercent()
		);
	}

	private void applyStatModifiers(Player player, Collection<UserLegionBuff> buffs) {
		if (player == null || player.getGameStats() == null)
			return;
		PlayerBuffStatOwner owner = statOwners.computeIfAbsent(player.getObjectId(), PlayerBuffStatOwner::new);
		player.getGameStats().endEffect(owner);
		if (buffs == null || buffs.isEmpty() || DataManager.LEGION_BUFF_DATA == null)
			return;
		List<StatFunction> functions = new ArrayList<>();
		for (UserLegionBuff buff : buffs) {
			EnchantTemplate ench = DataManager.LEGION_BUFF_DATA.getEnchant(buff.treeId(), buff.buffId(), buff.level(), buff.param4());
			if (ench == null || ench.getStatEnum() == null || ench.getValue() == 0)
				continue;
			if (ench.isPercent()) {
				functions.add(new StatRateFunction(ench.getStatEnum(), ench.getValue(), true));
			} else {
				functions.add(new StatAddFunction(ench.getStatEnum(), ench.getValue(), true));
			}
		}
		if (!functions.isEmpty()) {
			player.getGameStats().addEffect(owner, functions);
		}
	}

	private void clearStatModifiers(Player player) {
		if (player == null)
			return;
		Future<?> task = expirationTasks.remove(player.getObjectId());
		if (task != null)
			task.cancel(false);
		PlayerBuffStatOwner owner = statOwners.remove(player.getObjectId());
		if (owner != null && player.getGameStats() != null) {
			player.getGameStats().endEffect(owner);
		}
	}

	private void scheduleNextExpiration(Player player, Collection<UserLegionBuff> buffs, long nowSec) {
		if (player == null || DataManager.WORLD_MAPS_DATA == null)
			return;
		Future<?> old = expirationTasks.remove(player.getObjectId());
		if (old != null)
			old.cancel(false);
		long earliest = Long.MAX_VALUE;
		for (UserLegionBuff buff : buffs) {
			if (buff.expireTime() > nowSec && buff.expireTime() < earliest) {
				earliest = buff.expireTime();
			}
		}
		if (earliest == Long.MAX_VALUE)
			return;
		long delayMs = Math.max(1000L, (earliest - nowSec) * 1000L);
		try {
			expirationTasks.put(player.getObjectId(), ThreadPoolManager.getInstance().schedule(() -> onExpirationTick(player), delayMs));
		} catch (Exception ignored) {
		}
	}

	private void onExpirationTick(Player player) {
		if (player == null || !player.isOnline())
			return;
		Map<Long, UserLegionBuff> map = userBuffs.get(player.getObjectId());
		if (map == null)
			return;
		long nowSec = System.currentTimeMillis() / 1000L;
		pruneExpired(map, nowSec);
		List<UserLegionBuff> remaining = new ArrayList<>(map.values());
		applyStatModifiers(player, remaining);
		scheduleNextExpiration(player, remaining, nowSec);
		PacketSendUtility.sendPacket(player, new SM_USER_LEGION_BUFF_INFO(remaining));
	}

	private static void pruneExpired(Map<Long, UserLegionBuff> map, long nowSec) {
		map.entrySet().removeIf(e -> e.getValue().expireTime() <= nowSec);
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
		if (map == null || map.isEmpty())
			return Collections.emptyList();
		pruneExpired(map, System.currentTimeMillis() / 1000L);
		return new ArrayList<>(map.values());
	}

	public void onPlayerLeaveLegion(Player player) {
		if (player == null)
			return;
		userBuffs.remove(player.getObjectId());
		clearStatModifiers(player);
		try {
			LegionBuffDAO.deletePlayerBuffs(player.getObjectId());
		} catch (Exception ignored) {
		}
		PacketSendUtility.sendPacket(player, new SM_LEGION_TERRITORY_INFO(0, Collections.emptyList()));
		PacketSendUtility.sendPacket(player, new SM_USER_LEGION_BUFF_INFO(Collections.emptyList()));
	}

	public void onPlayerLogout(int playerObjId) {
		userBuffs.remove(playerObjId);
		statOwners.remove(playerObjId);
		Future<?> task = expirationTasks.remove(playerObjId);
		if (task != null)
			task.cancel(false);
	}

	public void onLegionDisband(int legionId) {
		legionStates.remove(legionId);
		try {
			LegionBuffDAO.deleteLegion(legionId);
		} catch (Exception ignored) {
		}
	}

	private static void broadcastToLegion(Legion legion, AionServerPacket packet) {
		if (legion == null || DataManager.WORLD_MAPS_DATA == null)
			return;
		for (Player member : legion.getOnlinePlayers()) {
			PacketSendUtility.sendPacket(member, packet);
		}
	}

	private static class SingletonHolder {
		private static final LegionBuffService INSTANCE = new LegionBuffService();
	}
}
