package com.aionemu.gameserver.services.player;

import java.sql.Timestamp;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Calendar;
import java.util.Collection;
import java.util.Collections;
import java.util.Deque;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ScheduledFuture;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.configs.main.DaevaPassConfig;
import com.aionemu.gameserver.dao.DaevaPassDAO;
import com.aionemu.gameserver.dao.DaevaPassDAO.MissionDef;
import com.aionemu.gameserver.dao.DaevaPassDAO.RewardDef;
import com.aionemu.gameserver.dao.DaevaPassDAO.SeasonDef;
import com.aionemu.gameserver.dao.DaevaPassDAO.SeasonState;
import com.aionemu.gameserver.dao.PlayerBattlePassDAO;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassQuest;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassReward;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassSeason;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattleQuestState;
import com.aionemu.gameserver.model.items.ItemId;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassAction;
import com.aionemu.gameserver.model.templates.battle_pass.BattleQuestType;
import com.aionemu.gameserver.model.templates.npc.NpcTemplateType;
import com.aionemu.gameserver.network.aion.serverpackets.SM_DAEVAPASS_SYNC;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.network.aion.serverpackets.S_BATTLEPASS_LIST;
import com.aionemu.gameserver.network.aion.serverpackets.S_BATTLEPASS_UPDATED;
import com.aionemu.gameserver.network.aion.serverpackets.S_CLEAR_ACHIEVEMENT_EVENT;
import com.aionemu.gameserver.network.aion.serverpackets.S_CREATE_ACHIEVEMENT_EVENT;
import com.aionemu.gameserver.network.aion.serverpackets.S_PROGRESS_ACHIEVEMENT;
import com.aionemu.gameserver.network.aion.serverpackets.S_REWARD_ACHIEVEMENT_EVENT_RESULT;
import com.aionemu.gameserver.services.DuelService;
import com.aionemu.gameserver.services.item.ItemPacketService.ItemUpdateType;
import com.aionemu.gameserver.services.item.ItemService;
import com.aionemu.gameserver.services.player.DaevaPassGenerator.GeneratedSeason;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.ThreadPoolManager;
import com.aionemu.gameserver.utils.idfactory.IDFactory;
import com.aionemu.gameserver.world.World;

/**
 * Unified Daeva Pass Service (Standard Pass ONLY, automatic 30-day rolling seasons):
 * <ul>
 *   <li>Only ONE pass exists: Standard Pass ({@code season_id = 2027}). Return/Novice passes are permanently removed.</li>
 *   <li>Unlock Premium is permanently unlocked for ALL players at Level 1 with zero purchase/VIP requirements.</li>
 *   <li>Automatically manages 30-day season cycles, regenerating mutually exclusive Kinah-only / Quna-only reward tiers,
 *       randomized Daily/Weekly missions, and exclusively PvP Season missions.</li>
 *   <li>Strict verified event hooks and anti-exploit guards: Aion Look purchases, player trades, warehouse/mail transfers,
 *       duels, same-account kills, and repeated victim farming NEVER progress unrelated or PvP missions.</li>
 * </ul>
 */
public class BattlePassService {

	private static final Logger log = LoggerFactory.getLogger(BattlePassService.class);

	/** Anchor timestamp (2024-01-01 00:00:00 UTC) for consistent 30-day cycles across restarts. */
	private static final long SEASON_ANCHOR_SEC = 1704067200L;
	private static final long MAP_ENTER_COOLDOWN_MS = 30_000L;

	public enum AcquisitionSource {
		MONSTER_DROP,
		NPC_MERCHANT,
		CRAFT,
		GATHER,
		QUEST,
		BR_LOOT
	}

	private final List<SeasonDef> seasons = new ArrayList<>();
	private final Map<Integer, SeasonDef> seasonsById = new LinkedHashMap<>();
	private final List<MissionDef> missions = new ArrayList<>();
	private final Map<Integer, MissionDef> missionsByEventId = new LinkedHashMap<>();
	private final Map<Integer, List<MissionDef>> missionsBySeason = new ConcurrentHashMap<>();
	private final List<RewardDef> rewards = new ArrayList<>();
	private final Map<Integer, RewardDef> rewardsById = new LinkedHashMap<>();
	private final Map<Integer, List<RewardDef>> rewardsBySeason = new ConcurrentHashMap<>();

	// Live transient anti-exploit and progress trackers (cleaned up on logout & season rollover)
	private final Map<Integer, Integer> playerKillStreaks = new ConcurrentHashMap<>();
	private final Map<String, Deque<Long>> slidingKillWindows = new ConcurrentHashMap<>();
	private final Map<String, Set<Integer>> uniquePvpVictims = new ConcurrentHashMap<>();
	private final Map<String, Long> pvpAntiFeedCooldowns = new ConcurrentHashMap<>();
	private final Map<String, Long> mapEnterCooldowns = new ConcurrentHashMap<>();

	private volatile long activeCycleIndex = -1L;
	private volatile long passStartSec;
	private volatile long missionEndSec;
	private volatile long rewardTimeSec;
	private volatile long passEndSec;
	private volatile Timestamp resetStart;
	private volatile Timestamp dailyResetEnd;
	private volatile Timestamp weeklyResetEnd;
	private volatile ScheduledFuture<?> onlineTickerTask;

	public void init() {
		DaevaPassDAO.ensureTables();
		checkAndRolloverSeasonIfNeeded(false);
		refreshDailyAndWeeklyResetWindows();
		startOnlineTicker();
		log.info("BattlePassService initialized: cycle={}, {} season (Standard Pass), {} missions, {} reward tiers (100% unlocked).",
			activeCycleIndex, seasons.size(), missions.size(), rewards.size());
	}

	public synchronized void reloadFromDatabase() {
		seasons.clear();
		seasonsById.clear();
		missions.clear();
		missionsByEventId.clear();
		missionsBySeason.clear();
		rewards.clear();
		rewardsById.clear();
		rewardsBySeason.clear();

		for (SeasonDef s : DaevaPassDAO.loadSeasons()) {
			if (s.seasonId() != DaevaPassGenerator.STANDARD_SEASON_ID) {
				continue;
			}
			seasons.add(s);
			seasonsById.put(s.seasonId(), s);
		}
		for (MissionDef m : DaevaPassDAO.loadMissions()) {
			if (!seasonsById.containsKey(m.seasonId())) {
				continue;
			}
			missions.add(m);
			missionsByEventId.put(m.eventId(), m);
			missionsBySeason.computeIfAbsent(m.seasonId(), k -> new ArrayList<>()).add(m);
		}
		for (RewardDef r : DaevaPassDAO.loadRewards()) {
			if (!seasonsById.containsKey(r.seasonId())) {
				continue;
			}
			rewards.add(r);
			rewardsById.put(r.rewardId(), r);
			rewardsBySeason.computeIfAbsent(r.seasonId(), k -> new ArrayList<>()).add(r);
		}
	}

	public synchronized boolean checkAndRolloverSeasonIfNeeded(boolean notifyOnlinePlayers) {
		long nowSec = System.currentTimeMillis() / 1000L;
		long durationDays = Math.max(1L, DaevaPassConfig.SEASON_DURATION_DAYS);
		long cycleSec = durationDays * 86400L;
		long elapsed = Math.max(0L, nowSec - SEASON_ANCHOR_SEC);
		long currentCycle = elapsed / cycleSec;
		long cycleStart = SEASON_ANCHOR_SEC + currentCycle * cycleSec;
		long cycleEnd = cycleStart + cycleSec;

		SeasonState persisted = DaevaPassDAO.loadSeasonState();
		reloadFromDatabase();

		boolean validData = DaevaPassGenerator.isValidSeasonConfig(
			seasons,
			rewards,
			missions,
			DaevaPassConfig.REWARD_KINAH_MIN,
			DaevaPassConfig.REWARD_KINAH_MAX,
			DaevaPassConfig.REWARD_QUNA_MIN,
			DaevaPassConfig.REWARD_QUNA_MAX
		);

		boolean needsRollover = (persisted == null)
			|| (persisted.cycleIndex() != currentCycle)
			|| (nowSec >= persisted.endSec())
			|| !validData;

		if (needsRollover) {
			GeneratedSeason generated = DaevaPassGenerator.generate(
				currentCycle, cycleStart, cycleEnd, DaevaPassConfig.isBattleRoyaleMode()
			);
			boolean saved = DaevaPassDAO.saveGeneratedSeason(
				generated.state(),
				generated.season(),
				generated.rewards(),
				generated.missions(),
				true
			);
			if (saved) {
				reloadFromDatabase();
				clearAllTransientTrackers();
				applySeasonTimestamps(generated.state().cycleIndex(), generated.state().startSec(), generated.state().endSec());
				log.info("Daeva Pass auto-generated new 30-day Standard Pass season: cycle={}, seed={}, rewards={}, missions={} (mode={}).",
					currentCycle, generated.state().seed(), rewards.size(), missions.size(), DaevaPassConfig.MODE);
				if (notifyOnlinePlayers) {
					refreshDailyAndWeeklyResetWindows();
					for (Player p : World.getInstance().getAllPlayers()) {
						if (p != null && p.isOnline() && p.isSpawned()) {
							onEnterWorld(p);
						}
					}
				}
				return true;
			}
			// Fallback to in-memory generated season if DB temporarily rejected write
			applyInMemorySeason(generated);
			return true;
		}

		applySeasonTimestamps(persisted.cycleIndex(), persisted.startSec(), persisted.endSec());
		return false;
	}

	private void applyInMemorySeason(GeneratedSeason generated) {
		seasons.clear();
		seasonsById.clear();
		missions.clear();
		missionsByEventId.clear();
		missionsBySeason.clear();
		rewards.clear();
		rewardsById.clear();
		rewardsBySeason.clear();

		seasons.add(generated.season());
		seasonsById.put(generated.season().seasonId(), generated.season());
		for (MissionDef m : generated.missions()) {
			missions.add(m);
			missionsByEventId.put(m.eventId(), m);
			missionsBySeason.computeIfAbsent(m.seasonId(), k -> new ArrayList<>()).add(m);
		}
		for (RewardDef r : generated.rewards()) {
			rewards.add(r);
			rewardsById.put(r.rewardId(), r);
			rewardsBySeason.computeIfAbsent(r.seasonId(), k -> new ArrayList<>()).add(r);
		}
		applySeasonTimestamps(generated.state().cycleIndex(), generated.state().startSec(), generated.state().endSec());
	}

	private void applySeasonTimestamps(long cycleIndex, long startSec, long endSec) {
		this.activeCycleIndex = cycleIndex;
		this.passStartSec = startSec;
		this.missionEndSec = endSec - 3600L;
		this.rewardTimeSec = endSec - 600L;
		this.passEndSec = endSec;
	}

	private void clearAllTransientTrackers() {
		playerKillStreaks.clear();
		slidingKillWindows.clear();
		uniquePvpVictims.clear();
		pvpAntiFeedCooldowns.clear();
		mapEnterCooldowns.clear();
	}

	private void startOnlineTicker() {
		if (onlineTickerTask != null) {
			onlineTickerTask.cancel(false);
		}
		onlineTickerTask = ThreadPoolManager.getInstance().scheduleAtFixedRate(() -> {
			try {
				long nowSec = System.currentTimeMillis() / 1000L;
				if (passEndSec > 0L && nowSec >= passEndSec) {
					checkAndRolloverSeasonIfNeeded(true);
				}
				if (dailyResetEnd != null && System.currentTimeMillis() >= dailyResetEnd.getTime()) {
					onRestart();
				}
				for (Player p : World.getInstance().getAllPlayers()) {
					if (p != null && p.isOnline() && p.isSpawned()) {
						onOnlineMinute(p);
					}
				}
			} catch (Exception e) {
				log.warn("BattlePassService online ticker error: {}", e.getMessage());
			}
		}, 60_000L, 60_000L);
	}

	private void refreshDailyAndWeeklyResetWindows() {
		long nowMs = System.currentTimeMillis();
		this.resetStart = new Timestamp(nowMs);

		// Daily reset at 09:00 next occurrence
		Calendar calDaily = Calendar.getInstance();
		calDaily.setTimeInMillis(nowMs);
		calDaily.add(Calendar.DAY_OF_MONTH, 1);
		calDaily.set(Calendar.HOUR_OF_DAY, 9);
		calDaily.set(Calendar.MINUTE, 0);
		calDaily.set(Calendar.SECOND, 0);
		calDaily.set(Calendar.MILLISECOND, 0);
		this.dailyResetEnd = new Timestamp(calDaily.getTimeInMillis());

		// Weekly reset at next Wednesday 09:00
		Calendar calWeekly = Calendar.getInstance();
		calWeekly.setTimeInMillis(nowMs);
		int dow = calWeekly.get(Calendar.DAY_OF_WEEK);
		int daysUntilWed = (Calendar.WEDNESDAY - dow + 7) % 7;
		if (daysUntilWed == 0) {
			daysUntilWed = 7;
		}
		calWeekly.add(Calendar.DAY_OF_MONTH, daysUntilWed);
		calWeekly.set(Calendar.HOUR_OF_DAY, 9);
		calWeekly.set(Calendar.MINUTE, 0);
		calWeekly.set(Calendar.SECOND, 0);
		calWeekly.set(Calendar.MILLISECOND, 0);
		this.weeklyResetEnd = new Timestamp(calWeekly.getTimeInMillis());
	}

	public void onEnterWorld(Player player) {
		if (player == null || player.getPlayerBattlePass() == null || seasons.isEmpty()) {
			return;
		}
		long nowMs = System.currentTimeMillis();
		Map<Integer, BattlePassSeason> playerSeasons = PlayerBattlePassDAO.loadPlayerBattlePass(player, seasonsById, rewardsById);
		Map<Integer, BattlePassQuest> playerQuests = PlayerBattlePassDAO.loadPlayerBattleQuest(player, missionsByEventId);

		// Prune expired DAILY / WEEKLY quests for this player
		List<Integer> expiredQuestOids = new ArrayList<>();
		for (BattlePassQuest q : new ArrayList<>(playerQuests.values())) {
			if (q.getType() != BattleQuestType.SEASON && q.getEndateDate() != null && q.getEndateDate().getTime() < nowMs) {
				playerQuests.remove(q.getObjectId());
				expiredQuestOids.add(q.getObjectId());
			}
		}
		if (!expiredQuestOids.isEmpty()) {
			PlayerBattlePassDAO.deletePlayerQuestsBatch(player, expiredQuestOids);
		}

		player.getPlayerBattlePass().setBattlePassSeason(playerSeasons);
		player.getPlayerBattlePass().setBattlePassQuest(playerQuests);

		List<BattlePassSeason> newSeasons = new ArrayList<>();
		Map<Integer, Collection<BattlePassReward>> newRewardsBySeason = new HashMap<>();
		List<BattlePassQuest> newQuests = new ArrayList<>();

		Timestamp seasonEndTs = new Timestamp(this.passEndSec * 1000L);

		for (SeasonDef sdef : seasons) {
			BattlePassSeason bps = playerSeasons.get(sdef.seasonId());
			if (bps == null) {
				bps = new BattlePassSeason(sdef.seasonId(), 1, 0L, sdef.maxLevel());
				playerSeasons.put(sdef.seasonId(), bps);
				newSeasons.add(bps);
			}
			List<RewardDef> sRewards = rewardsBySeason.getOrDefault(sdef.seasonId(), Collections.emptyList());
			List<BattlePassReward> missingRewards = new ArrayList<>();
			for (RewardDef rdef : sRewards) {
				if (!bps.getRewards().containsKey(rdef.passLevel())) {
					BattlePassReward bpr = new BattlePassReward(rdef.rewardId(), rdef.passLevel(), false, false);
					bps.getRewards().put(rdef.passLevel(), bpr);
					missingRewards.add(bpr);
				}
			}
			if (!missingRewards.isEmpty()) {
				newRewardsBySeason.put(sdef.seasonId(), missingRewards);
			}

			List<MissionDef> sMissions = missionsBySeason.getOrDefault(sdef.seasonId(), Collections.emptyList());
			for (MissionDef mdef : sMissions) {
				if (!player.getPlayerBattlePass().haveQuest(mdef.eventId())) {
					Timestamp endTs = switch (mdef.category()) {
						case DAILY -> this.dailyResetEnd;
						case WEEKLY -> this.weeklyResetEnd;
						case SEASON -> seasonEndTs;
					};
					BattlePassQuest q = new BattlePassQuest(
						IDFactory.getInstance().nextId(),
						mdef.eventId(),
						mdef.seasonId(),
						mdef.category(),
						BattleQuestState.START,
						0,
						this.resetStart,
						endTs
					);
					playerQuests.put(q.getObjectId(), q);
					newQuests.add(q);
				}
			}
		}

		if (!newSeasons.isEmpty()) {
			PlayerBattlePassDAO.storeSeasonsBatch(player, newSeasons);
		}
		if (!newRewardsBySeason.isEmpty()) {
			PlayerBattlePassDAO.storeRewardsBatch(player, newRewardsBySeason);
		}
		if (!newQuests.isEmpty()) {
			PlayerBattlePassDAO.storeQuestsBatch(player, newQuests);
		}

		// Sync client table definitions & localized titles/descriptions BEFORE sending progress packets
		sendClientSync(player);
		PacketSendUtility.sendPacket(player, new S_CLEAR_ACHIEVEMENT_EVENT());
		sendAchievementsChunked(player);
		PacketSendUtility.sendPacket(player, new S_BATTLEPASS_LIST(player));
	}

	private static final int MAX_SYNC_SEASONS_PER_PACKET = 100;
	private static final int MAX_SYNC_REWARDS_PER_PACKET = 100;
	private static final int MAX_SYNC_MISSION_BYTES = 5200;
	private static final int MAX_ACHIEVEMENTS_PER_PACKET = 80;

	private void sendAchievementsChunked(Player player) {
		if (player == null || player.getPlayerBattlePass() == null || player.getPlayerBattlePass().getBattlePassQuest() == null) {
			return;
		}
		List<BattlePassQuest> allQuests = new ArrayList<>(player.getPlayerBattlePass().getBattlePassQuest().values());
		if (allQuests.isEmpty()) {
			PacketSendUtility.sendPacket(player, new S_CREATE_ACHIEVEMENT_EVENT(Collections.emptyList()));
			return;
		}
		for (int i = 0; i < allQuests.size(); i += MAX_ACHIEVEMENTS_PER_PACKET) {
			int to = Math.min(allQuests.size(), i + MAX_ACHIEVEMENTS_PER_PACKET);
			PacketSendUtility.sendPacket(player, new S_CREATE_ACHIEVEMENT_EVENT(allQuests.subList(i, to)));
		}
	}

	public void sendClientSync(Player player) {
		if (player == null) {
			return;
		}
		List<SeasonDef> seasonSnap;
		List<RewardDef> rewardSnap;
		List<MissionDef> missionSnap;
		synchronized (this) {
			if (seasons.isEmpty()) {
				return;
			}
			seasonSnap = new ArrayList<>(seasons);
			rewardSnap = new ArrayList<>(rewards);
			missionSnap = new ArrayList<>(missions);
		}
		String lang = player.getClientLanguage();

		for (int i = 0; i < seasonSnap.size(); i += MAX_SYNC_SEASONS_PER_PACKET) {
			int to = Math.min(seasonSnap.size(), i + MAX_SYNC_SEASONS_PER_PACKET);
			PacketSendUtility.sendPacket(player, new SM_DAEVAPASS_SYNC(
				seasonSnap.subList(i, to), Collections.emptyList(), Collections.emptyList(),
				passStartSec, missionEndSec, rewardTimeSec, passEndSec,
				lang
			));
		}

		for (int i = 0; i < rewardSnap.size(); i += MAX_SYNC_REWARDS_PER_PACKET) {
			int to = Math.min(rewardSnap.size(), i + MAX_SYNC_REWARDS_PER_PACKET);
			PacketSendUtility.sendPacket(player, new SM_DAEVAPASS_SYNC(
				Collections.emptyList(), rewardSnap.subList(i, to), Collections.emptyList(),
				passStartSec, missionEndSec, rewardTimeSec, passEndSec,
				lang
			));
		}

		List<MissionDef> missionChunk = new ArrayList<>();
		int chunkBytes = 16;
		for (MissionDef m : missionSnap) {
			String t = m.titleFor(lang);
			String d = m.descFor(lang);
			int entryBytes = 17 + ((t != null ? t.length() : 0) + 1) * 2 + ((d != null ? d.length() : 0) + 1) * 2;
			if (!missionChunk.isEmpty() && chunkBytes + entryBytes > MAX_SYNC_MISSION_BYTES) {
				PacketSendUtility.sendPacket(player, new SM_DAEVAPASS_SYNC(
					Collections.emptyList(), Collections.emptyList(), new ArrayList<>(missionChunk),
					passStartSec, missionEndSec, rewardTimeSec, passEndSec,
					lang
				));
				missionChunk.clear();
				chunkBytes = 16;
			}
			missionChunk.add(m);
			chunkBytes += entryBytes;
		}
		if (!missionChunk.isEmpty()) {
			PacketSendUtility.sendPacket(player, new SM_DAEVAPASS_SYNC(
				Collections.emptyList(), Collections.emptyList(), missionChunk,
				passStartSec, missionEndSec, rewardTimeSec, passEndSec,
				lang
			));
		}
	}

	public void onLeaveWorld(Player player) {
		if (player == null) {
			return;
		}
		int pid = player.getObjectId();
		playerKillStreaks.remove(pid);
		String prefix = pid + ":";
		slidingKillWindows.keySet().removeIf(k -> k.startsWith(prefix));
		uniquePvpVictims.keySet().removeIf(k -> k.startsWith(prefix));
		mapEnterCooldowns.keySet().removeIf(k -> k.startsWith(prefix));
	}

	// ==================== VERIFIED GAMEPLAY & PvP EVENT HOOKS ====================

	public void onOnlineMinute(Player player) {
		if (player == null || !player.isOnline() || !player.isSpawned()) {
			return;
		}
		progressCumulative(player, "ONLINE_MINUTES", 1, 0, 0);
	}

	public void onKillNpc(Player player, Npc npc) {
		if (player == null || npc == null || npc.getObjectTemplate() == null) {
			return;
		}
		NpcTemplateType tt = npc.getObjectTemplate().getNpcTemplateType();
		if (tt == NpcTemplateType.SUMMON_PET || tt == NpcTemplateType.HOUSING || tt == NpcTemplateType.FLAG) {
			return;
		}
		if (!player.isEnemy(npc) && tt != NpcTemplateType.MONSTER && tt != NpcTemplateType.RAID_MONSTER) {
			return;
		}
		int mapId = player.getWorldId();
		progressCumulative(player, "KILL_MOBS", 1, mapId, 0);
		progressCumulative(player, "KILL_MOBS_MAP", 1, mapId, 0);
		progressSlidingWindow(player, "FAST_KILL_MOBS", mapId);
	}

	public void onEnterMap(Player player, int mapId) {
		if (player == null || mapId <= 0 || !player.isOnline()) {
			return;
		}
		long nowMs = System.currentTimeMillis();
		String key = player.getObjectId() + ":" + mapId;
		Long last = mapEnterCooldowns.get(key);
		if (last != null && (nowMs - last) < MAP_ENTER_COOLDOWN_MS) {
			return;
		}
		mapEnterCooldowns.put(key, nowMs);
		progressCumulative(player, "ENTER_MAP", 1, mapId, 0);
	}

	public void onNpcMerchantBuy(Player player, int itemId, long count) {
		if (player == null || itemId <= 0 || count <= 0L) {
			return;
		}
		int units = (int) Math.min(1000L, count);
		progressCumulative(player, "NPC_BUY", units, player.getWorldId(), 0);
		onAcquireItem(player, itemId, units, AcquisitionSource.NPC_MERCHANT);
	}

	/**
	 * Strictly gated item-acquisition tracker.
	 * MUST ONLY be called from verified gameplay sources (monster drops, NPC merchants, crafting,
	 * gathering, quest rewards, BR corpse loot) — NEVER from Aion Look Shop, trades, broker, warehouse, or mail.
	 */
	public void onAcquireItem(Player player, int itemId, long count, AcquisitionSource source) {
		if (player == null || itemId <= 0 || count <= 0L || source == null) {
			return;
		}
		int units = (int) Math.min(1000L, count);
		progressCumulative(player, "ACQUIRE_ITEM", units, player.getWorldId(), itemId);
	}

	public void onCraftItem(Player player, int productItemId, long count) {
		if (player == null || productItemId <= 0 || count <= 0L) {
			return;
		}
		progressCumulative(player, "CRAFT_ITEMS", 1, player.getWorldId(), 0);
		onAcquireItem(player, productItemId, count, AcquisitionSource.CRAFT);
	}

	public void onGatherNode(Player player) {
		if (player == null) {
			return;
		}
		progressCumulative(player, "GATHER_NODES", 1, player.getWorldId(), 0);
	}

	public void onBrMatchPlayed(Player player) {
		if (player == null) {
			return;
		}
		progressCumulative(player, "BR_PLAY_MATCH", 1, player.getWorldId(), 0);
	}

	public void onBrTopFinish(Player player, int placement) {
		if (player == null || placement < 1 || placement > 5) {
			return;
		}
		progressCumulative(player, "BR_TOP_FINISH", 1, player.getWorldId(), 0);
	}

	public void onKillPlayer(Player killer, Player victim) {
		if (killer == null || victim == null || killer.getObjectId() == victim.getObjectId()) {
			return;
		}
		if (DuelService.getInstance().isDueling(killer) || DuelService.getInstance().isDueling(victim)) {
			return;
		}
		if (killer.getAccount() != null && victim.getAccount() != null
			&& killer.getAccount().getId() == victim.getAccount().getId()) {
			return; // Anti-exploit: same-account kill feeding blocked
		}
		if (killer.getCurrentTeam() != null && killer.getCurrentTeam() == victim.getCurrentTeam()) {
			return; // Anti-exploit: same-team kill blocked
		}
		if (!DaevaPassConfig.isBattleRoyaleMode() && killer.getRace() == victim.getRace()) {
			return; // Standard servers: PvP requires opposing faction
		}

		long nowMs = System.currentTimeMillis();
		long cooldownMs = Math.max(0L, DaevaPassConfig.PVP_ANTIFEED_COOLDOWN_SEC) * 1000L;
		String feedKey = killer.getObjectId() + ":" + victim.getObjectId();
		if (cooldownMs > 0L) {
			Long lastKill = pvpAntiFeedCooldowns.get(feedKey);
			if (lastKill != null && (nowMs - lastKill) < cooldownMs) {
				return; // Anti-feed cooldown active for this killer->victim pair
			}
			pvpAntiFeedCooldowns.put(feedKey, nowMs);
		}

		int mapId = killer.getWorldId();
		int streak = playerKillStreaks.merge(killer.getObjectId(), 1, Integer::sum);

		progressCumulative(killer, "PVP_TOTAL_KILLS", 1, mapId, 0);
		progressCumulative(killer, "PVP_KILLS_MAP", 1, mapId, 0);
		progressStreak(killer, streak, mapId);
		progressSlidingWindow(killer, "PVP_TIMED_HUNT", mapId);
		progressSlidingWindow(killer, "PVP_FAST_KILL_WINDOW", mapId);
		progressUniqueVictim(killer, victim.getObjectId(), mapId);
	}

	public void onPlayerDeath(Player victim) {
		if (victim == null) {
			return;
		}
		playerKillStreaks.remove(victim.getObjectId());
	}

	// Legacy compatibility shims (explicitly no-ops; shop/currency spending NEVER progresses missions)
	public void onUpdateBattlePassMission(Player player, int value, int count, BattlePassAction type) {
	}

	public void onEnchant(Player player, int enchantLevel) {
	}

	public void onWinAp(Player player, int ap) {
	}

	private void progressCumulative(Player player, String missionType, int delta, int currentMapId, int acquiredItemId) {
		if (player == null || player.getPlayerBattlePass() == null || delta <= 0) {
			return;
		}
		List<BattlePassQuest> updated = new ArrayList<>();
		List<BattlePassQuest> finished = new ArrayList<>();

		for (BattlePassQuest quest : player.getPlayerBattlePass().getBattlePassQuest().values()) {
			if (quest.getState() != BattleQuestState.START) {
				continue;
			}
			MissionDef def = missionsByEventId.get(quest.getId());
			if (def == null || !missionType.equals(def.missionType())) {
				continue;
			}
			if (def.mapId() > 0 && def.mapId() != currentMapId) {
				continue;
			}
			if (def.targetItemId() > 0 && def.targetItemId() != acquiredItemId) {
				continue;
			}
			long next = (long) quest.getStep() + delta;
			int clamped = (int) Math.min(def.targetCount(), next);
			if (clamped == quest.getStep()) {
				continue;
			}
			quest.setStep(clamped);
			if (clamped >= def.targetCount()) {
				finished.add(quest);
			} else {
				updated.add(quest);
			}
		}

		flushProgress(player, updated, finished);
	}

	private void progressStreak(Player player, int currentStreak, int currentMapId) {
		if (player == null || player.getPlayerBattlePass() == null || currentStreak <= 0) {
			return;
		}
		List<BattlePassQuest> updated = new ArrayList<>();
		List<BattlePassQuest> finished = new ArrayList<>();

		for (BattlePassQuest quest : player.getPlayerBattlePass().getBattlePassQuest().values()) {
			if (quest.getState() != BattleQuestState.START) {
				continue;
			}
			MissionDef def = missionsByEventId.get(quest.getId());
			if (def == null || !"PVP_KILL_STREAK".equals(def.missionType())) {
				continue;
			}
			if (def.mapId() > 0 && def.mapId() != currentMapId) {
				continue;
			}
			int clamped = Math.min(def.targetCount(), currentStreak);
			if (clamped > quest.getStep()) {
				quest.setStep(clamped);
				if (clamped >= def.targetCount()) {
					finished.add(quest);
				} else {
					updated.add(quest);
				}
			}
		}

		flushProgress(player, updated, finished);
	}

	private void progressSlidingWindow(Player player, String missionType, int currentMapId) {
		if (player == null || player.getPlayerBattlePass() == null) {
			return;
		}
		long nowMs = System.currentTimeMillis();
		int pid = player.getObjectId();
		List<BattlePassQuest> updated = new ArrayList<>();
		List<BattlePassQuest> finished = new ArrayList<>();

		for (BattlePassQuest quest : player.getPlayerBattlePass().getBattlePassQuest().values()) {
			if (quest.getState() != BattleQuestState.START) {
				continue;
			}
			MissionDef def = missionsByEventId.get(quest.getId());
			if (def == null || !missionType.equals(def.missionType())) {
				continue;
			}
			if (def.mapId() > 0 && def.mapId() != currentMapId) {
				continue;
			}
			String key = pid + ":" + def.eventId();
			Deque<Long> deque = slidingKillWindows.computeIfAbsent(key, k -> new ArrayDeque<>());
			int countInWindow;
			long cutoff = def.windowSeconds() > 0 ? (nowMs - def.windowSeconds() * 1000L) : 0L;
			synchronized (deque) {
				deque.addLast(nowMs);
				if (cutoff > 0L) {
					while (!deque.isEmpty() && deque.peekFirst() < cutoff) {
						deque.pollFirst();
					}
				}
				countInWindow = deque.size();
			}
			int clamped = Math.min(def.targetCount(), countInWindow);
			if (clamped != quest.getStep()) {
				quest.setStep(clamped);
				if (clamped >= def.targetCount()) {
					finished.add(quest);
					slidingKillWindows.remove(key);
				} else {
					updated.add(quest);
				}
			}
		}

		flushProgress(player, updated, finished);
	}

	private void progressUniqueVictim(Player player, int victimObjectId, int currentMapId) {
		if (player == null || player.getPlayerBattlePass() == null || victimObjectId <= 0) {
			return;
		}
		int pid = player.getObjectId();
		List<BattlePassQuest> updated = new ArrayList<>();
		List<BattlePassQuest> finished = new ArrayList<>();

		for (BattlePassQuest quest : player.getPlayerBattlePass().getBattlePassQuest().values()) {
			if (quest.getState() != BattleQuestState.START) {
				continue;
			}
			MissionDef def = missionsByEventId.get(quest.getId());
			if (def == null || !"PVP_UNIQUE_VICTIMS".equals(def.missionType())) {
				continue;
			}
			if (def.mapId() > 0 && def.mapId() != currentMapId) {
				continue;
			}
			String key = pid + ":" + def.eventId();
			Set<Integer> victims = uniquePvpVictims.computeIfAbsent(key, k -> ConcurrentHashMap.newKeySet());
			if (!victims.add(victimObjectId)) {
				continue; // Already eliminated this rival
			}
			int clamped = Math.min(def.targetCount(), Math.max(quest.getStep() + 1, victims.size()));
			if (clamped != quest.getStep()) {
				quest.setStep(clamped);
				if (clamped >= def.targetCount()) {
					finished.add(quest);
					uniquePvpVictims.remove(key);
				} else {
					updated.add(quest);
				}
			}
		}

		flushProgress(player, updated, finished);
	}

	private void flushProgress(Player player, List<BattlePassQuest> updated, List<BattlePassQuest> finished) {
		if (!updated.isEmpty()) {
			PlayerBattlePassDAO.updateQuestsBatch(player, updated);
			PacketSendUtility.sendPacket(player, new S_PROGRESS_ACHIEVEMENT(updated));
		}
		if (!finished.isEmpty()) {
			onFinishQuest(player, finished);
		}
	}

	public void onFinishQuest(Player player, List<BattlePassQuest> quests) {
		for (BattlePassQuest quest : quests) {
			quest.setState(BattleQuestState.REWARD);
		}
		PacketSendUtility.sendPacket(player, new S_PROGRESS_ACHIEVEMENT(quests));
		onUpdatePass(player, quests);
	}

	public void onUpdatePass(Player player, List<BattlePassQuest> quests) {
		for (BattlePassQuest quest : quests) {
			MissionDef mdef = missionsByEventId.get(quest.getId());
			BattlePassSeason season = player.getPlayerBattlePass().getBattlePassSeason().get(quest.getSeasonId());
			if (season != null && mdef != null) {
				int maxLv = season.getMaxLevel();
				long exp = season.getExp() + mdef.completeExp();
				if (season.getLevel() >= maxLv) {
					season.setLevel(maxLv);
					season.setExp(100L);
					PlayerBattlePassDAO.updateSeason(player, season);
					PacketSendUtility.sendPacket(player, new S_BATTLEPASS_UPDATED(season));
				} else if (exp >= 100L) {
					int levelsGained = 0;
					while (exp >= 100L && (season.getLevel() + levelsGained) < maxLv) {
						exp -= 100L;
						levelsGained++;
					}
					season.setLevel(Math.min(maxLv, season.getLevel() + levelsGained));
					season.setExp(season.getLevel() >= maxLv ? 100L : exp);
					PlayerBattlePassDAO.updateSeason(player, season);
					if (levelsGained > 0) {
						PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_DEVAPASS_LEVEL_UP(season.getLevel()));
					}
					PacketSendUtility.sendPacket(player, new S_BATTLEPASS_UPDATED(season));
				} else {
					season.setExp(exp);
					PlayerBattlePassDAO.updateSeason(player, season);
					PacketSendUtility.sendPacket(player, new S_BATTLEPASS_UPDATED(season));
				}
			}
			quest.setState(BattleQuestState.COMPLETE);
			PacketSendUtility.sendPacket(player, new S_REWARD_ACHIEVEMENT_EVENT_RESULT(quest));
		}
		PlayerBattlePassDAO.updateQuestsBatch(player, quests);
	}

	public void onGetReward(Player player, int passId) {
		onGetReward(player, passId, true, 0);
	}

	/**
	 * Claims Standard Pass rewards for a player under a strict per-player synchronization lock
	 * to prevent double-claim race conditions. ALWAYS grants both Basic and Unlocked tracks
	 * (Unlock Premium is permanently active for every player).
	 */
	public void onGetReward(Player player, int passId, boolean getAll, int targetLevel) {
		if (player == null || player.getPlayerBattlePass() == null || passId != DaevaPassGenerator.STANDARD_SEASON_ID) {
			return;
		}
		synchronized (player.getPlayerBattlePass()) {
			BattlePassSeason season = player.getPlayerBattlePass().getBattlePassSeason().get(passId);
			if (season == null) {
				return;
			}

			List<BattlePassReward> dirtyRewards = new ArrayList<>();
			long totalKinah = 0L;
			long totalQuna = 0L;

			for (Map.Entry<Integer, BattlePassReward> entry : season.getRewards().entrySet()) {
				int lv = entry.getKey();
				BattlePassReward bpr = entry.getValue();
				if (lv > season.getLevel()) {
					continue;
				}
				if (!getAll && targetLevel > 0 && lv != targetLevel) {
					continue;
				}
				RewardDef def = rewardsById.get(bpr.getId());
				if (def == null) {
					continue;
				}

				boolean changed = false;
				if (!bpr.isRewarded()) {
					if (!canDeliverItem(player, def.basicItem1()) || !canDeliverItem(player, def.basicItem2())) {
						PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_DEVAPASS_REWARD_INVENTORY_FULL);
						break;
					}
					bpr.setRewarded(true);
					changed = true;
					long[] c1 = deliverRewardItem(player, def.basicItem1(), def.basicCount1());
					long[] c2 = deliverRewardItem(player, def.basicItem2(), def.basicCount2());
					totalKinah += c1[0] + c2[0];
					totalQuna += c1[1] + c2[1];
				}
				if (!bpr.isUnlockReward()) {
					if (!canDeliverItem(player, def.unlockItem1()) || !canDeliverItem(player, def.unlockItem2())) {
						PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_DEVAPASS_REWARD_INVENTORY_FULL);
						break;
					}
					bpr.setUnlockReward(true);
					changed = true;
					long[] c1 = deliverRewardItem(player, def.unlockItem1(), def.unlockCount1());
					long[] c2 = deliverRewardItem(player, def.unlockItem2(), def.unlockCount2());
					totalKinah += c1[0] + c2[0];
					totalQuna += c1[1] + c2[1];
				}
				if (changed) {
					dirtyRewards.add(bpr);
				}
			}

			if (totalKinah > 0L) {
				player.getInventory().increaseKinah(totalKinah, ItemUpdateType.INC_KINAH_MERGE);
			}
			if (totalQuna > 0L) {
				QunaService.add(player, totalQuna);
			}
			if (!dirtyRewards.isEmpty()) {
				PlayerBattlePassDAO.updateRewardsBatch(player, dirtyRewards);
				PacketSendUtility.sendPacket(player, new S_BATTLEPASS_UPDATED(season));
			}
		}
	}

	private static boolean isCurrency(int itemId) {
		return itemId <= 0 || itemId == ItemId.KINAH || QunaService.isQunaItem(itemId);
	}

	private static boolean canDeliverItem(Player player, int itemId) {
		if (isCurrency(itemId)) {
			return true;
		}
		return !player.getInventory().isFull() && !player.getInventory().isFullSpecialCube();
	}

	private static long[] deliverRewardItem(Player player, int itemId, int count) {
		if (itemId <= 0 || count <= 0) {
			return new long[] { 0L, 0L };
		}
		if (itemId == ItemId.KINAH) {
			return new long[] { count, 0L };
		}
		if (QunaService.isQunaItem(itemId)) {
			return new long[] { 0L, count };
		}
		ItemService.addItem(player, itemId, count);
		return new long[] { 0L, 0L };
	}

	public void onRestart() {
		checkAndRolloverSeasonIfNeeded(false);
		refreshDailyAndWeeklyResetWindows();
		Calendar cal = Calendar.getInstance();
		boolean isWednesday = cal.get(Calendar.DAY_OF_WEEK) == Calendar.WEDNESDAY;
		if (isWednesday) {
			PlayerBattlePassDAO.deleteQuest(BattleQuestType.WEEKLY);
		}
		PlayerBattlePassDAO.deleteQuest(BattleQuestType.DAILY);
		for (Player p : World.getInstance().getAllPlayers()) {
			if (p != null && p.isOnline() && p.isSpawned()) {
				onEnterWorld(p);
			}
		}
	}

	public static BattlePassService getInstance() {
		return SingletonHolder.instance;
	}

	private static class SingletonHolder {
		protected static final BattlePassService instance = new BattlePassService();
	}
}
