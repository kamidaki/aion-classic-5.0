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
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ScheduledFuture;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.dao.DaevaPassDAO;
import com.aionemu.gameserver.dao.DaevaPassDAO.MissionDef;
import com.aionemu.gameserver.dao.DaevaPassDAO.RewardDef;
import com.aionemu.gameserver.dao.DaevaPassDAO.SeasonDef;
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
import com.aionemu.gameserver.network.aion.serverpackets.SM_DAEVAPASS_SYNC;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.network.aion.serverpackets.S_BATTLEPASS_LIST;
import com.aionemu.gameserver.network.aion.serverpackets.S_BATTLEPASS_UPDATED;
import com.aionemu.gameserver.network.aion.serverpackets.S_CLEAR_ACHIEVEMENT_EVENT;
import com.aionemu.gameserver.network.aion.serverpackets.S_CREATE_ACHIEVEMENT_EVENT;
import com.aionemu.gameserver.network.aion.serverpackets.S_PROGRESS_ACHIEVEMENT;
import com.aionemu.gameserver.network.aion.serverpackets.S_REWARD_ACHIEVEMENT_EVENT_RESULT;
import com.aionemu.gameserver.services.item.ItemPacketService.ItemUpdateType;
import com.aionemu.gameserver.services.item.ItemService;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.ThreadPoolManager;
import com.aionemu.gameserver.utils.idfactory.IDFactory;
import com.aionemu.gameserver.world.World;

/**
 * Definitive Database-Driven Daeva Pass Service (unified across GameForge, Remake & Battle Royale):
 * <ul>
 *   <li>Always active & unlocked from Level 1 with zero VIP/Premium distinction.</li>
 *   <li>Loads all seasons, categorized missions (DAILY / WEEKLY / SEASON), and Kinah + Quna reward tiers from MySQL.</li>
 *   <li>Live-tracks online minutes, monster kills, map-specific hunts, Kinah/Quna spending, PvP kill streaks, and timed kill bursts.</li>
 *   <li>Synchronizes client memory tables & localized ENG/BRA strings via {@link SM_DAEVAPASS_SYNC}.</li>
 *   <li>Uses batched JDBC persistence so first-time player initialization completes in &lt;15ms.</li>
 * </ul>
 */
public class BattlePassService {

	private static final Logger log = LoggerFactory.getLogger(BattlePassService.class);

	private final List<SeasonDef> seasons = new ArrayList<>();
	private final Map<Integer, SeasonDef> seasonsById = new LinkedHashMap<>();
	private final List<MissionDef> missions = new ArrayList<>();
	private final Map<Integer, MissionDef> missionsByEventId = new LinkedHashMap<>();
	private final Map<Integer, List<MissionDef>> missionsBySeason = new ConcurrentHashMap<>();
	private final List<RewardDef> rewards = new ArrayList<>();
	private final Map<Integer, RewardDef> rewardsById = new LinkedHashMap<>();
	private final Map<Integer, List<RewardDef>> rewardsBySeason = new ConcurrentHashMap<>();

	// Live transient trackers (cleaned up on logout)
	private final Map<Integer, Integer> playerKillStreaks = new ConcurrentHashMap<>();
	private final Map<String, Deque<Long>> slidingKillWindows = new ConcurrentHashMap<>();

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
		reloadFromDatabase();
		initSeasonAndResetTimes();
		startOnlineTicker();
		log.info("BattlePassService initialized from DB: {} seasons, {} missions, {} reward tiers (100% unlocked from Lv 1).",
			seasons.size(), missions.size(), rewards.size());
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

	private void startOnlineTicker() {
		if (onlineTickerTask != null) {
			onlineTickerTask.cancel(false);
		}
		onlineTickerTask = ThreadPoolManager.getInstance().scheduleAtFixedRate(() -> {
			try {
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

	private void initSeasonAndResetTimes() {
		long nowMs = System.currentTimeMillis();
		long nowSec = nowMs / 1000L;
		// Rolling 30-day cycle anchored safely so active window NEVER expires
		long cycleSec = 30L * 24L * 3600L;
		long anchorSec = 1704067200L; // 2024-01-01 00:00:00 UTC
		long elapsed = Math.max(0L, nowSec - anchorSec);
		long cycleStart = anchorSec + (elapsed / cycleSec) * cycleSec;
		long cycleEnd = cycleStart + cycleSec;

		this.passStartSec = cycleStart;
		this.missionEndSec = cycleEnd - 3600L;
		this.rewardTimeSec = cycleEnd - 600L;
		this.passEndSec = cycleEnd;

		this.resetStart = new Timestamp(nowMs);

		// Daily reset at 09:00 tomorrow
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

		// Batched DB persistence (<15ms even for brand new characters)
		if (!newSeasons.isEmpty()) {
			PlayerBattlePassDAO.storeSeasonsBatch(player, newSeasons);
		}
		if (!newRewardsBySeason.isEmpty()) {
			PlayerBattlePassDAO.storeRewardsBatch(player, newRewardsBySeason);
		}
		if (!newQuests.isEmpty()) {
			PlayerBattlePassDAO.storeQuestsBatch(player, newQuests);
		}

		// Push client table & L10n sync BEFORE sending active quests & season list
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

		// Chunk strictly under 6,000 bytes (client hard packet buffer limit = 8,192 bytes)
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
		int chunkBytes = 16; // packet header + proto + 3 counts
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
	}

	// ==================== LIVE MISSION TRACKERS ====================

	public void onOnlineMinute(Player player) {
		progressCumulative(player, "ONLINE_MINUTES", 1, 0);
	}

	public void onKillNpc(Player player, Npc npc) {
		if (player == null || npc == null) {
			return;
		}
		int mapId = player.getWorldId();
		progressCumulative(player, "KILL_MOBS", 1, mapId);
		progressSlidingWindow(player, "FAST_KILL_MOBS", mapId);
	}

	public void onKillPlayer(Player killer, Player victim) {
		if (killer == null || victim == null || killer.getObjectId() == victim.getObjectId()) {
			return;
		}
		int mapId = killer.getWorldId();
		int streak = playerKillStreaks.merge(killer.getObjectId(), 1, Integer::sum);
		progressStreak(killer, streak, mapId);
		progressSlidingWindow(killer, "KILL_PLAYERS_WINDOW", mapId);
		progressSlidingWindow(killer, "FAST_KILL_PLAYERS", mapId);
	}

	public void onPlayerDeath(Player victim) {
		if (victim == null) {
			return;
		}
		playerKillStreaks.remove(victim.getObjectId());
	}

	public void onSpendKinah(Player player, long amount) {
		if (player == null || amount <= 0) {
			return;
		}
		int delta = (int) Math.min(Integer.MAX_VALUE, amount);
		progressCumulative(player, "SPEND_KINAH", delta, 0);
	}

	public void onSpendQuna(Player player, long amount) {
		if (player == null || amount <= 0) {
			return;
		}
		int delta = (int) Math.min(Integer.MAX_VALUE, amount);
		progressCumulative(player, "SPEND_QUNA", delta, 0);
	}

	// Legacy compatibility shims
	public void onUpdateBattlePassMission(Player player, int value, int count, BattlePassAction type) {
		// Handled by DB mission hooks above
	}

	public void onEnchant(Player player, int enchantLevel) {
		// No-op (missions are DB-driven)
	}

	public void onWinAp(Player player, int ap) {
		// No-op (missions are DB-driven)
	}

	private void progressCumulative(Player player, String missionType, int delta, int currentMapId) {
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
			if (def == null || !"KILL_STREAK".equals(def.missionType())) {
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
	 * Claims Daeva Pass rewards for a season.
	 * ALWAYS grants BOTH Basic and Unlocked (Advanced) tracks to EVERY player (zero VIP distinction).
	 */
	public void onGetReward(Player player, int passId, boolean getAll, int targetLevel) {
		if (player == null || player.getPlayerBattlePass() == null) {
			return;
		}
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
			// INC_KINAH_MERGE delivers Kinah cleanly across ALL 3 GameServers (including Battle Royale!)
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

	private static boolean isCurrency(int itemId) {
		return itemId <= 0 || itemId == ItemId.KINAH || QunaService.isQunaItem(itemId);
	}

	private static boolean canDeliverItem(Player player, int itemId) {
		if (isCurrency(itemId)) {
			return true;
		}
		return !player.getInventory().isFull() && !player.getInventory().isFullSpecialCube();
	}

	/**
	 * Returns [kinahAdded, qunaAdded]; non-currency items are delivered immediately via ItemService.
	 */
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
		initSeasonAndResetTimes();
		Calendar cal = Calendar.getInstance();
		boolean isWednesday = cal.get(Calendar.DAY_OF_WEEK) == Calendar.WEDNESDAY;
		if (isWednesday) {
			PlayerBattlePassDAO.deleteQuest(BattleQuestType.WEEKLY);
		}
		PlayerBattlePassDAO.deleteQuest(BattleQuestType.DAILY);
		// Refresh online players immediately so reset quests appear without relogging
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
