package com.aionemu.gameserver.services.player;

import java.sql.Timestamp;
import java.time.Clock;
import java.time.ZoneId;
import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ScheduledFuture;
import java.util.function.Function;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.dao.PlayerBattlePassDAO;
import com.aionemu.gameserver.dataholders.BattlePassData;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassQuest;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassReward;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassSeason;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattleQuestState;
import com.aionemu.gameserver.model.items.ItemId;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassMissionTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassPlayContext;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassPolicyTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassResetTrigger;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassRewardTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassSeasonTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassTrigger;
import com.aionemu.gameserver.model.templates.battle_pass.BattleQuestType;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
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
import com.aionemu.gameserver.services.player.BattlePassEventDispatcher.DispatchResult;
import com.aionemu.gameserver.services.player.BattlePassSeasonCalendar.SeasonWindow;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.ThreadPoolManager;
import com.aionemu.gameserver.utils.idfactory.IDFactory;
import com.aionemu.gameserver.world.World;
import com.aionemu.gameserver.world.WorldMapInstance;
import com.aionemu.gameserver.world.WorldMapType;
import com.aionemu.gameserver.world.zone.ZoneInstance;

/**
 * Unified Static-Data Daeva Pass Service (100% {@code /data/static_data/battle_pass/} driven).
 * <ul>
 *   <li>Single Source of Truth: seasons, missions, actions, rewards, and policies load strictly from XML.</li>
 *   <li>Automatic 12-month calendar anchored in {@code America/Sao_Paulo} (Jan=01..Dec=12), transitioning
 *       live at month/year boundaries without manual server restarts.</li>
 *   <li>Strictly STANDARD-only pass available from Level 1: ZERO Premium/Deluxe tracks, ZERO level/pass purchases.</li>
 *   <li>Player state in DB is strictly isolated by {@code season_cycle = year * 100 + month} so seasons never mix.</li>
 * </ul>
 *
 * @author Lost Academy Group
 */
public class BattlePassService {

	private static final Logger log = LoggerFactory.getLogger(BattlePassService.class);

	private static final long MAP_ENTER_COOLDOWN_MS = 30_000L;
	private static final int MAX_SYNC_SEASONS_PER_PACKET = 100;
	private static final int MAX_SYNC_REWARDS_PER_PACKET = 100;
	private static final int MAX_SYNC_MISSION_BYTES = 5200;
	private static final int MAX_ACHIEVEMENTS_PER_PACKET = 80;

	/**
	 * Instance-flagged maps that are NOT genuine PvE/PvP dungeons (tutorials, prisons,
	 * solo campaign/story quest rooms, test maps, and non-dungeon event/arena dummies).
	 * These MUST NEVER trigger {@link BattlePassTrigger#INSTANCE_ENTER}.
	 */
	private static final Set<Integer> EXCLUDED_NON_DUNGEON_INSTANCE_MAP_IDS = Set.of(
		WorldMapType.NO_ZONE_NAME.getId(),
		WorldMapType.ID_TEST_DUNGEON.getId(),
		WorldMapType.Test_MRT_IDZone.getId(),
		WorldMapType.LAND_OF_SHADOWS.getId(),
		WorldMapType.LF_PRISON.getId(),
		WorldMapType.DF_PRISON.getId(),
		WorldMapType.KARAMATIS.getId(),
		WorldMapType.KARAMATIS_B.getId(),
		WorldMapType.AERDINA.getId(),
		WorldMapType.GERANAIA.getId(),
		WorldMapType.FRAGMENT_OF_DARKNESS.getId(),
		WorldMapType.IDLF1B_STIGMA.getId(),
		WorldMapType.SANCTUM_UNDERGROUND_ARENA.getId(),
		WorldMapType.TRINIEL_UNDERGROUND_ARENA.getId(),
		WorldMapType.IDAB_PRO_L3.getId(),
		WorldMapType.ATAXIAR.getId(),
		WorldMapType.ATAXIAR_B.getId(),
		WorldMapType.BREGIRUN.getId(),
		WorldMapType.NIDALBER.getId(),
		WorldMapType.ARKANIS_TEMPLE.getId(),
		WorldMapType.SPACE_OF_OBLIVION.getId(),
		WorldMapType.SPACE_OF_DESTINY.getId(),
		WorldMapType.IDAB_PRO_D3.getId(),
		WorldMapType.UDAS_TEMPLE_Q.getId(),
		WorldMapType.LOWER_UDAS_TEMPLE_Q.getId(),
		WorldMapType.QUEST_LINKGATE_FOUNDRY.getId(),
		WorldMapType.CUBIC_QUEST_ZONE.getId(),
		WorldMapType.CUBIC_MISSION_ZONE.getId(),
		WorldMapType.EVENT_DAMAGE_01.getId()
	);

	public enum AcquisitionSource {
		MONSTER_DROP,
		NPC_MERCHANT,
		CRAFT,
		GATHER,
		QUEST,
		BR_LOOT,
		CHEST
	}

	private volatile Clock clock = Clock.system(BattlePassSeasonCalendar.DEFAULT_ZONE);
	private volatile Function<Player, BattlePassPlayContext> contextResolver = BattlePassService::defaultResolveContext;
	private volatile Function<Player, String> regionResolver = BattlePassService::defaultResolveRegion;
	private volatile Function<Player, Boolean> safeZoneResolver = p -> null;

	private volatile SeasonWindow activeWindow;
	private volatile BattlePassSeasonTemplate activeSeason;
	private volatile List<BattlePassMissionTemplate> activeMissions = Collections.emptyList();
	private volatile Map<Integer, BattlePassMissionTemplate> activeMissionsByEventId = Collections.emptyMap();
	private volatile List<BattlePassRewardTemplate> activeRewards = Collections.emptyList();
	private volatile Map<Integer, BattlePassRewardTemplate> activeRewardsById = Collections.emptyMap();
	private volatile BattlePassEventDispatcher dispatcher;

	private final Map<String, Long> pvpAntiFeedCooldowns = new ConcurrentHashMap<>();
	private final Map<String, Long> mapEnterCooldowns = new ConcurrentHashMap<>();
	/** Tracks the last (worldId, instanceId) seen per online player so initial login/relogin never triggers travel or instance entry. */
	private final Map<Integer, Long> sessionWorldInstanceKeys = new ConcurrentHashMap<>();
	/** Deduplicates INSTANCE_ENTER progression per (playerId, worldId, instanceId). */
	private final Set<String> enteredInstanceKeys = ConcurrentHashMap.newKeySet();

	private volatile Timestamp resetStart;
	private volatile Timestamp dailyResetEnd;
	private volatile Timestamp weeklyResetEnd;
	private volatile ScheduledFuture<?> tickerTask;

	public void configureRuntimeHooks(
		Function<Player, BattlePassPlayContext> contextResolver,
		Function<Player, String> regionResolver,
		Function<Player, Boolean> safeZoneResolver
	) {
		if (contextResolver != null) {
			this.contextResolver = contextResolver;
		}
		if (regionResolver != null) {
			this.regionResolver = regionResolver;
		}
		if (safeZoneResolver != null) {
			this.safeZoneResolver = safeZoneResolver;
		}
	}

	public void setClock(Clock clock) {
		this.clock = clock != null ? clock : Clock.system(BattlePassSeasonCalendar.DEFAULT_ZONE);
	}

	public void init() {
		PlayerBattlePassDAO.ensurePlayerTables();
		BattlePassData data = DataManager.BATTLE_PASS_DATA;
		if (data == null || data.size() == 0) {
			log.error("BattlePassService: DataManager.BATTLE_PASS_DATA is empty — check /data/static_data/battle_pass/");
			return;
		}
		ZoneId tz = data.getPolicy().getZoneId();
		this.clock = Clock.system(tz);
		checkAndRolloverSeasonIfNeeded(false);
		refreshDailyAndWeeklyResetWindows();
		startTicker();
		log.info("BattlePassService initialized [profile={}, cycle={}, month={}, clientSeasonId={}, missions={}, rewards={}, tz={}].",
			data.getPolicy().getProfile(),
			activeWindow != null ? activeWindow.seasonCycle() : 0,
			activeSeason != null ? activeSeason.getMonth() : 0,
			activeSeason != null ? activeSeason.getClientSeasonId() : 0,
			activeMissions.size(),
			activeRewards.size(),
			tz);
	}

	public synchronized void stop() {
		if (tickerTask != null) {
			tickerTask.cancel(false);
			tickerTask = null;
		}
	}

	public synchronized boolean checkAndRolloverSeasonIfNeeded(boolean notifyOnlinePlayers) {
		BattlePassData data = DataManager.BATTLE_PASS_DATA;
		if (data == null || data.size() == 0) {
			return false;
		}
		ZoneId tz = data.getPolicy().getZoneId();
		SeasonWindow nextWindow = BattlePassSeasonCalendar.activeWindow(clock, tz);
		if (activeWindow != null && activeWindow.seasonCycle() == nextWindow.seasonCycle() && activeSeason != null) {
			return false;
		}

		BattlePassSeasonTemplate season = data.getSeasonByMonth(nextWindow.month());
		if (season == null) {
			log.error("BattlePassService: missing season definition for month {}", nextWindow.month());
			return false;
		}

		List<BattlePassMissionTemplate> missions = data.getMissionsByMonth(nextWindow.month());
		Map<Integer, BattlePassMissionTemplate> mById = new LinkedHashMap<>(missions.size() * 2);
		for (BattlePassMissionTemplate m : missions) {
			mById.put(m.getEventId(), m);
		}

		List<BattlePassRewardTemplate> rewards = data.getRewardsByMonth(nextWindow.month());
		Map<Integer, BattlePassRewardTemplate> rById = new LinkedHashMap<>(rewards.size() * 2);
		for (BattlePassRewardTemplate r : rewards) {
			rById.put(r.getRewardId(), r);
		}

		this.activeWindow = nextWindow;
		this.activeSeason = season;
		this.activeMissions = missions;
		this.activeMissionsByEventId = Collections.unmodifiableMap(mById);
		this.activeRewards = rewards;
		this.activeRewardsById = Collections.unmodifiableMap(rById);
		this.dispatcher = new BattlePassEventDispatcher(data, nextWindow.month());

		pvpAntiFeedCooldowns.clear();
		mapEnterCooldowns.clear();
		enteredInstanceKeys.clear();

		log.info("Daeva Pass activated monthly season temporada_{} (cycle={}, clientSeasonId={}, name='{}', missions={}, rewards={}).",
			String.format("%02d", season.getMonth()),
			nextWindow.seasonCycle(),
			season.getClientSeasonId(),
			season.getNameEn(),
			missions.size(),
			rewards.size());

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

	private void startTicker() {
		if (tickerTask != null) {
			tickerTask.cancel(false);
		}
		tickerTask = ThreadPoolManager.getInstance().scheduleAtFixedRate(() -> {
			try {
				long nowMs = clock.millis();
				long nowSec = nowMs / 1000L;
				SeasonWindow win = this.activeWindow;
				if (win != null && nowSec >= win.endEpochSec()) {
					checkAndRolloverSeasonIfNeeded(true);
				}
				if (dailyResetEnd != null && nowMs >= dailyResetEnd.getTime()) {
					onDailyOrWeeklyReset();
				}
				for (Player p : World.getInstance().getAllPlayers()) {
					if (p != null && p.isOnline() && p.isSpawned()) {
						onTimeTickMinute(p);
					}
				}
			} catch (Exception e) {
				log.warn("BattlePassService ticker error: {}", e.getMessage());
			}
		}, 60_000L, 60_000L);
	}

	private void refreshDailyAndWeeklyResetWindows() {
		ZoneId tz = getZoneId();
		long nowMs = clock.millis();
		this.resetStart = new Timestamp(nowMs);
		this.dailyResetEnd = new Timestamp(BattlePassSeasonCalendar.nextDailyResetMillis(clock, tz));
		this.weeklyResetEnd = new Timestamp(BattlePassSeasonCalendar.nextWeeklyResetMillis(clock, tz));
	}

	public synchronized void onDailyOrWeeklyReset() {
		checkAndRolloverSeasonIfNeeded(false);
		SeasonWindow win = this.activeWindow;
		if (win == null) {
			return;
		}
		ZoneId tz = getZoneId();
		boolean isWednesday = BattlePassSeasonCalendar.isWednesdayInZone(clock, tz);
		refreshDailyAndWeeklyResetWindows();
		if (isWednesday) {
			PlayerBattlePassDAO.deleteQuestForCycle(BattleQuestType.WEEKLY, win.seasonCycle());
		}
		PlayerBattlePassDAO.deleteQuestForCycle(BattleQuestType.DAILY, win.seasonCycle());
		for (Player p : World.getInstance().getAllPlayers()) {
			if (p != null && p.isOnline() && p.isSpawned()) {
				onEnterWorld(p);
			}
		}
	}

	public void onEnterWorld(Player player) {
		BattlePassSeasonTemplate seasonDef = this.activeSeason;
		SeasonWindow win = this.activeWindow;
		if (player == null || player.getPlayerBattlePass() == null || seasonDef == null || win == null) {
			return;
		}

		// Record the player's initial login (worldId, instanceId) BEFORE CM_LEVEL_READY so login/relogin
		// is NEVER misinterpreted as map exploration or dungeon/instance entry.
		long initialKey = makeWorldInstanceKey(player);
		if (initialKey != 0L) {
			sessionWorldInstanceKeys.put(player.getObjectId(), initialKey);
		}

		final int cycle = win.seasonCycle();
		final long nowMs = clock.millis();
		synchronized (player.getPlayerBattlePass()) {
			Map<Integer, BattlePassSeason> playerSeasons = PlayerBattlePassDAO.loadPlayerBattlePass(player, cycle, seasonDef, activeRewardsById);
			Map<Integer, BattlePassQuest> playerQuests = PlayerBattlePassDAO.loadPlayerBattleQuest(player, cycle, activeMissionsByEventId);

			// Prune ONLY genuinely expired DAILY / WEEKLY quests for this cycle (never reset active persisted progress)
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

			int sid = seasonDef.getClientSeasonId();
			BattlePassSeason bps = playerSeasons.get(sid);
			if (bps == null) {
				bps = new BattlePassSeason(sid, cycle, 1, 0L, seasonDef.getMaxLevel());
				playerSeasons.put(sid, bps);
				newSeasons.add(bps);
			}

			List<BattlePassReward> missingRewards = new ArrayList<>();
			for (BattlePassRewardTemplate rdef : activeRewards) {
				if (!bps.getRewards().containsKey(rdef.getLevel())) {
					BattlePassReward bpr = new BattlePassReward(rdef.getRewardId(), rdef.getLevel(), false, false);
					bps.getRewards().put(rdef.getLevel(), bpr);
					missingRewards.add(bpr);
				}
			}
			if (!missingRewards.isEmpty()) {
				newRewardsBySeason.put(sid, missingRewards);
			}

			Timestamp seasonEndTs = new Timestamp(win.endEpochSec() * 1000L);
			for (BattlePassMissionTemplate mdef : activeMissions) {
				if (!player.getPlayerBattlePass().haveQuest(mdef.getEventId())) {
					Timestamp endTs = switch (mdef.getCategory()) {
						case DAILY -> this.dailyResetEnd;
						case WEEKLY -> this.weeklyResetEnd;
						case SEASON -> seasonEndTs;
					};
					BattlePassQuest q = new BattlePassQuest(
						IDFactory.getInstance().nextId(),
						mdef.getEventId(),
						sid,
						cycle,
						mdef.getCategory(),
						BattleQuestState.START,
						0,
						"",
						this.resetStart,
						endTs
					);
					playerQuests.put(q.getObjectId(), q);
					newQuests.add(q);
				}
			}

			if (!newSeasons.isEmpty()) {
				PlayerBattlePassDAO.storeSeasonsBatch(player, cycle, newSeasons);
			}
			if (!newRewardsBySeason.isEmpty()) {
				PlayerBattlePassDAO.storeRewardsBatch(player, cycle, newRewardsBySeason);
			}
			if (!newQuests.isEmpty()) {
				PlayerBattlePassDAO.storeQuestsBatch(player, cycle, newQuests);
			}

			sendClientSync(player);
			PacketSendUtility.sendPacket(player, new S_CLEAR_ACHIEVEMENT_EVENT());
			sendAchievementsChunked(player);
			PacketSendUtility.sendPacket(player, new S_BATTLEPASS_LIST(player));
		}
	}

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
		BattlePassSeasonTemplate seasonSnap = this.activeSeason;
		SeasonWindow win = this.activeWindow;
		if (player == null || seasonSnap == null || win == null) {
			return;
		}
		List<BattlePassSeasonTemplate> seasonsList = List.of(seasonSnap);
		List<BattlePassRewardTemplate> rewardSnap = this.activeRewards;
		List<BattlePassMissionTemplate> missionSnap = this.activeMissions;
		String lang = player.getClientLanguage();

		for (int i = 0; i < seasonsList.size(); i += MAX_SYNC_SEASONS_PER_PACKET) {
			int to = Math.min(seasonsList.size(), i + MAX_SYNC_SEASONS_PER_PACKET);
			PacketSendUtility.sendPacket(player, new SM_DAEVAPASS_SYNC(
				seasonsList.subList(i, to), Collections.emptyList(), Collections.emptyList(),
				win.startEpochSec(), win.missionEndEpochSec(), win.rewardEndEpochSec(), win.endEpochSec(),
				lang
			));
		}

		for (int i = 0; i < rewardSnap.size(); i += MAX_SYNC_REWARDS_PER_PACKET) {
			int to = Math.min(rewardSnap.size(), i + MAX_SYNC_REWARDS_PER_PACKET);
			PacketSendUtility.sendPacket(player, new SM_DAEVAPASS_SYNC(
				Collections.emptyList(), rewardSnap.subList(i, to), Collections.emptyList(),
				win.startEpochSec(), win.missionEndEpochSec(), win.rewardEndEpochSec(), win.endEpochSec(),
				lang
			));
		}

		List<BattlePassMissionTemplate> missionChunk = new ArrayList<>();
		int chunkBytes = 16;
		for (BattlePassMissionTemplate m : missionSnap) {
			String t = m.titleFor(lang);
			String d = m.descFor(lang);
			int entryBytes = 17 + ((t != null ? t.length() : 0) + 1) * 2 + ((d != null ? d.length() : 0) + 1) * 2;
			if (!missionChunk.isEmpty() && chunkBytes + entryBytes > MAX_SYNC_MISSION_BYTES) {
				PacketSendUtility.sendPacket(player, new SM_DAEVAPASS_SYNC(
					Collections.emptyList(), Collections.emptyList(), new ArrayList<>(missionChunk),
					win.startEpochSec(), win.missionEndEpochSec(), win.rewardEndEpochSec(), win.endEpochSec(),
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
				win.startEpochSec(), win.missionEndEpochSec(), win.rewardEndEpochSec(), win.endEpochSec(),
				lang
			));
		}
	}

	public void onLeaveWorld(Player player) {
		if (player == null) {
			return;
		}
		int pid = player.getObjectId();
		BattlePassEventDispatcher disp = this.dispatcher;
		if (disp != null) {
			disp.clearPlayerTransientState(pid);
		}
		sessionWorldInstanceKeys.remove(pid);
		String prefix = pid + ":";
		mapEnterCooldowns.keySet().removeIf(k -> k.startsWith(prefix));
		enteredInstanceKeys.removeIf(k -> k.startsWith(prefix));
	}

	// ==================== VERIFIED GAMEPLAY & BATTLE ROYALE EVENT HOOKS ====================

	public void onTimeTickMinute(Player player) {
		if (player == null || !player.isOnline() || !player.isSpawned() || player.isDead()) {
			return;
		}
		BattlePassEvent event = baseBuilder(BattlePassTrigger.TIME_TICK, player)
			.amount(1)
			.inSafeZone(safeZoneResolver.apply(player))
			.build();
		dispatchForPlayer(player, event);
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
		String rating = npc.getObjectTemplate().getRating() != null ? npc.getObjectTemplate().getRating().name() : "NORMAL";
		BattlePassEvent event = baseBuilder(BattlePassTrigger.PVE_KILL, player)
			.amount(1)
			.npcId(npc.getNpcId())
			.npcRating(rating)
			.build();
		dispatchForPlayer(player, event);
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
			return;
		}
		if (killer.getCurrentTeam() != null && killer.getCurrentTeam() == victim.getCurrentTeam()) {
			return;
		}
		BattlePassPolicyTemplate policy = getPolicy();
		if (!policy.isAllowSameRacePvp() && killer.getRace() == victim.getRace()) {
			return;
		}

		long nowMs = clock.millis();
		long cooldownMs = policy.getPvpAntiFeedCooldownSec() * 1000L;
		String feedKey = killer.getObjectId() + ":" + victim.getObjectId();
		if (cooldownMs > 0L) {
			Long lastKill = pvpAntiFeedCooldowns.get(feedKey);
			if (lastKill != null && (nowMs - lastKill) < cooldownMs) {
				return;
			}
			pvpAntiFeedCooldowns.put(feedKey, nowMs);
		}

		BattlePassEvent event = baseBuilder(BattlePassTrigger.PVP_KILL, killer)
			.amount(1)
			.actorRace(killer.getRace() != null ? killer.getRace().name() : "")
			.targetRace(victim.getRace() != null ? victim.getRace().name() : "")
			.victimId(victim.getObjectId())
			.build();
		dispatchForPlayer(killer, event);
	}

	public void onPvpDamageDealt(Player attacker, Player victim, int damage) {
		if (attacker == null || victim == null || damage <= 0 || attacker.getObjectId() == victim.getObjectId()) {
			return;
		}
		if (DuelService.getInstance().isDueling(attacker) || DuelService.getInstance().isDueling(victim)) {
			return;
		}
		if (attacker.getCurrentTeam() != null && attacker.getCurrentTeam() == victim.getCurrentTeam()) {
			return;
		}
		if (!getPolicy().isAllowSameRacePvp() && attacker.getRace() == victim.getRace()) {
			return;
		}
		BattlePassEvent event = baseBuilder(BattlePassTrigger.DAMAGE_DEALT, attacker)
			.amount(damage)
			.actorRace(attacker.getRace() != null ? attacker.getRace().name() : "")
			.targetRace(victim.getRace() != null ? victim.getRace().name() : "")
			.victimId(victim.getObjectId())
			.damageSource("PVP")
			.build();
		dispatchForPlayer(attacker, event);
	}

	public void onStormDamageTaken(Player player, int damage, int stormPhase) {
		if (player == null || damage <= 0) {
			return;
		}
		BattlePassEvent event = baseBuilder(BattlePassTrigger.DAMAGE_TAKEN, player)
			.amount(damage)
			.damageSource("STORM")
			.stormPhase(stormPhase)
			.inSafeZone(false)
			.build();
		dispatchForPlayer(player, event);
	}

	/**
	 * Called from {@code CM_LEVEL_READY} after a client finishes loading a map.
	 * Strictly distinguishes initial login / relogin (ignored — zero phantom progression)
	 * from genuine post-login transitions into another map or valid dungeon/instance.
	 */
	public void onLevelReady(Player player) {
		if (player == null || !player.isOnline() || player.getPosition() == null) {
			return;
		}
		long currentKey = makeWorldInstanceKey(player);
		if (currentKey == 0L) {
			return;
		}
		Long prevKey = sessionWorldInstanceKeys.put(player.getObjectId(), currentKey);
		if (prevKey == null || prevKey.longValue() == currentKey) {
			// Initial login, relogin into same map/instance, or same-map respawn: NEVER count as travel or instance entry!
			return;
		}
		int worldId = player.getWorldId();
		onEnterMap(player, worldId);
		WorldMapInstance instance = player.getPosition().getWorldMapInstance();
		if (isValidDaevaPassInstance(worldId, instance)) {
			onEnterInstance(player, instance);
		}
	}

	/**
	 * Returns {@code true} ONLY when {@code instance} represents a genuine playable PvE/PvP dungeon or instance.
	 * Strictly excludes cities, open-world zones, personal housing/studios, tutorials, prisons, test maps,
	 * and solo campaign/story quest rooms.
	 */
	public static boolean isValidDaevaPassInstance(int worldId, WorldMapInstance instance) {
		if (worldId <= 0 || instance == null || instance.getParent() == null) {
			return false;
		}
		if (!instance.getParent().isInstanceType()) {
			return false;
		}
		if (instance.isPersonal() || WorldMapType.isPersonal(worldId)) {
			return false;
		}
		if (worldId >= 900000000 || EXCLUDED_NON_DUNGEON_INSTANCE_MAP_IDS.contains(worldId)) {
			return false;
		}
		return true;
	}

	public void onEnterInstance(Player player, WorldMapInstance instance) {
		if (player == null || !player.isOnline() || instance == null) {
			return;
		}
		int worldId = instance.getMapId();
		if (!isValidDaevaPassInstance(worldId, instance)) {
			return;
		}
		String dedupKey = player.getObjectId() + ":inst:" + worldId + ":" + instance.getInstanceId();
		if (!enteredInstanceKeys.add(dedupKey)) {
			return;
		}
		BattlePassEvent event = baseBuilder(BattlePassTrigger.INSTANCE_ENTER, player)
			.context(BattlePassPlayContext.INSTANCE)
			.amount(1)
			.mapId(worldId)
			.build();
		dispatchForPlayer(player, event);
	}

	private static long makeWorldInstanceKey(Player player) {
		if (player == null || player.getPosition() == null) {
			return 0L;
		}
		int worldId = player.getWorldId();
		if (worldId <= 0) {
			return 0L;
		}
		int instanceId = player.getInstanceId();
		return (((long) worldId) << 32) | (instanceId & 0xFFFFFFFFL);
	}

	public void onEnterMap(Player player, int mapId) {
		if (player == null || mapId <= 0 || !player.isOnline()) {
			return;
		}
		long nowMs = clock.millis();
		String key = player.getObjectId() + ":map:" + mapId;
		Long last = mapEnterCooldowns.get(key);
		if (last != null && (nowMs - last) < MAP_ENTER_COOLDOWN_MS) {
			return;
		}
		mapEnterCooldowns.put(key, nowMs);
		BattlePassEvent event = baseBuilder(BattlePassTrigger.ZONE_ENTER, player)
			.amount(1)
			.mapId(mapId)
			.build();
		dispatchForPlayer(player, event);
	}

	public void onEnterZone(Player player, String zoneName) {
		if (player == null || zoneName == null || zoneName.isBlank() || !player.isOnline()) {
			return;
		}
		BattlePassEvent event = baseBuilder(BattlePassTrigger.ZONE_ENTER, player)
			.amount(1)
			.zoneName(zoneName)
			.build();
		dispatchForPlayer(player, event);
	}

	public void onLeaveZone(Player player, String zoneName) {
		if (player == null || zoneName == null || zoneName.isBlank()) {
			return;
		}
		applyResetForPlayer(player, BattlePassResetTrigger.ZONE_LEAVE, zoneName, player.getWorldId());
	}

	public void onNpcMerchantBuy(Player player, int itemId, long count) {
		if (player == null || itemId <= 0 || count <= 0L) {
			return;
		}
		int units = (int) Math.min(1000L, count);
		BattlePassEvent buyEvent = baseBuilder(BattlePassTrigger.NPC_BUY, player)
			.amount(units)
			.itemId(itemId)
			.itemQuality(resolveItemQuality(itemId))
			.source(AcquisitionSource.NPC_MERCHANT.name())
			.build();
		dispatchForPlayer(player, buyEvent);
		onAcquireItem(player, itemId, units, AcquisitionSource.NPC_MERCHANT);
	}

	public void onAcquireItem(Player player, int itemId, long count, AcquisitionSource source) {
		if (player == null || itemId <= 0 || count <= 0L || source == null) {
			return;
		}
		int units = (int) Math.min(1000L, count);
		BattlePassEvent event = baseBuilder(BattlePassTrigger.ITEM_ACQUIRE, player)
			.amount(units)
			.itemId(itemId)
			.itemQuality(resolveItemQuality(itemId))
			.source(source.name())
			.build();
		dispatchForPlayer(player, event);
	}

	public void onEquipSkin(Player player, int itemId) {
		if (player == null || itemId <= 0 || !player.isOnline()) {
			return;
		}
		Set<Integer> skins = new HashSet<>(collectEquippedSkins(player));
		skins.add(itemId);
		BattlePassEvent event = baseBuilder(BattlePassTrigger.EQUIP_SKIN, player)
			.amount(1)
			.itemId(itemId)
			.itemQuality(resolveItemQuality(itemId))
			.equippedSkins(skins)
			.build();
		dispatchForPlayer(player, event);
	}

	public void onCraftItem(Player player, int productItemId, long count) {
		if (player == null || productItemId <= 0 || count <= 0L) {
			return;
		}
		BattlePassEvent craftEvent = baseBuilder(BattlePassTrigger.CRAFT, player)
			.amount(1)
			.itemId(productItemId)
			.itemQuality(resolveItemQuality(productItemId))
			.source(AcquisitionSource.CRAFT.name())
			.build();
		dispatchForPlayer(player, craftEvent);
		onAcquireItem(player, productItemId, count, AcquisitionSource.CRAFT);
	}

	public void onGatherNode(Player player) {
		if (player == null) {
			return;
		}
		BattlePassEvent event = baseBuilder(BattlePassTrigger.GATHER, player)
			.amount(1)
			.source(AcquisitionSource.GATHER.name())
			.build();
		dispatchForPlayer(player, event);
	}

	public void onQuestComplete(Player player, int questId) {
		if (player == null || questId <= 0) {
			return;
		}
		BattlePassEvent event = baseBuilder(BattlePassTrigger.QUEST_COMPLETE, player)
			.amount(1)
			.npcId(questId)
			.source(AcquisitionSource.QUEST.name())
			.build();
		dispatchForPlayer(player, event);
	}

	public void onChestOpened(Player player, String chestTier, int npcId) {
		if (player == null) {
			return;
		}
		BattlePassEvent event = baseBuilder(BattlePassTrigger.CHEST_OPEN, player)
			.amount(1)
			.npcId(npcId)
			.chestTier(chestTier)
			.source(AcquisitionSource.CHEST.name())
			.build();
		dispatchForPlayer(player, event);
	}

	public void onBrStormPhaseSurvived(Player player, int stormPhase) {
		if (player == null || stormPhase <= 0) {
			return;
		}
		BattlePassEvent event = baseBuilder(BattlePassTrigger.BR_PHASE_SURVIVE, player)
			.amount(1)
			.stormPhase(stormPhase)
			.build();
		dispatchForPlayer(player, event);
	}

	/**
	 * Dispatches authoritative Battle Royale match completion telemetry.
	 * Evaluates {@code BR_MATCH_END} FIRST (completing single-match and win/top-N missions),
	 * THEN resets incomplete single-match quests ({@code MATCH_END}) and loss-reset streaks ({@code MATCH_LOSS}).
	 */
	public void onBrMatchEnded(
		Player player,
		int placement,
		boolean noTrueDeath,
		int matchKills,
		int matchChests,
		int matchRegions
	) {
		if (player == null || placement <= 0) {
			return;
		}
		BattlePassEvent event = baseBuilder(BattlePassTrigger.BR_MATCH_END, player)
			.context(BattlePassPlayContext.BR_MATCH)
			.amount(1)
			.placement(placement)
			.noTrueDeath(noTrueDeath)
			.matchKills(matchKills)
			.matchChests(matchChests)
			.matchRegions(matchRegions)
			.build();
		dispatchForPlayer(player, event);

		// Reset incomplete single-match quests after match evaluation
		applyResetForPlayer(player, BattlePassResetTrigger.MATCH_END, "", player.getWorldId());
		if (placement > 1) {
			applyResetForPlayer(player, BattlePassResetTrigger.MATCH_LOSS, "", player.getWorldId());
		}
	}

	/**
	 * Called ONLY on permanent/true death (in BR group modes, knockdown followed by teammate revive
	 * MUST NOT call this method!). Resets incomplete {@code reset_on="TRUE_DEATH"} streak quests.
	 */
	public void onPlayerPermanentDeath(Player victim) {
		if (victim == null) {
			return;
		}
		applyResetForPlayer(victim, BattlePassResetTrigger.TRUE_DEATH, "", victim.getWorldId());
	}

	/**
	 * Alias for standard MMORPG death hook (every MMORPG death is a permanent death for streak resets).
	 */
	public void onPlayerDeath(Player victim) {
		if (!getPolicy().isBattleRoyale()) {
			onPlayerPermanentDeath(victim);
		}
	}

	// ==================== DISPATCH & PROGRESSION ====================

	private BattlePassEvent.Builder baseBuilder(BattlePassTrigger trigger, Player player) {
		return BattlePassEvent.builder(trigger, player.getObjectId())
			.context(contextResolver.apply(player))
			.timestampMs(clock.millis())
			.mapId(player.getWorldId())
			.zoneName(regionResolver.apply(player))
			.actorRace(player.getRace() != null ? player.getRace().name() : "")
			.equippedSkins(collectEquippedSkins(player));
	}

	private void dispatchForPlayer(Player player, BattlePassEvent event) {
		BattlePassEventDispatcher disp = this.dispatcher;
		if (player == null || player.getPlayerBattlePass() == null || disp == null) {
			return;
		}
		DispatchResult result;
		synchronized (player.getPlayerBattlePass()) {
			result = disp.dispatch(event, player.getPlayerBattlePass().getBattlePassQuest().values());
		}
		if (!result.isEmpty()) {
			flushProgress(player, result.updated(), result.finished());
		}
	}

	private void applyResetForPlayer(Player player, BattlePassResetTrigger resetTrigger, String zoneName, int mapId) {
		BattlePassEventDispatcher disp = this.dispatcher;
		if (player == null || player.getPlayerBattlePass() == null || disp == null) {
			return;
		}
		List<BattlePassQuest> resetQuests;
		synchronized (player.getPlayerBattlePass()) {
			resetQuests = disp.applyReset(player.getObjectId(), resetTrigger, zoneName, mapId,
				player.getPlayerBattlePass().getBattlePassQuest().values());
		}
		if (!resetQuests.isEmpty()) {
			PlayerBattlePassDAO.updateQuestsBatch(player, resetQuests);
			PacketSendUtility.sendPacket(player, new S_PROGRESS_ACHIEVEMENT(resetQuests));
		}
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
		SeasonWindow win = this.activeWindow;
		int cycle = win != null ? win.seasonCycle() : 0;
		for (BattlePassQuest quest : quests) {
			BattlePassMissionTemplate mdef = activeMissionsByEventId.get(quest.getId());
			BattlePassSeason season = player.getPlayerBattlePass().getBattlePassSeason().get(quest.getSeasonId());
			if (season != null && mdef != null) {
				int maxLv = season.getMaxLevel();
				long exp = season.getExp() + mdef.getExp();
				if (season.getLevel() >= maxLv) {
					season.setLevel(maxLv);
					season.setExp(100L);
					PlayerBattlePassDAO.updateSeason(player, cycle, season);
					PacketSendUtility.sendPacket(player, new S_BATTLEPASS_UPDATED(season));
				} else if (exp >= 100L) {
					int levelsGained = 0;
					while (exp >= 100L && (season.getLevel() + levelsGained) < maxLv) {
						exp -= 100L;
						levelsGained++;
					}
					season.setLevel(Math.min(maxLv, season.getLevel() + levelsGained));
					season.setExp(season.getLevel() >= maxLv ? 100L : exp);
					PlayerBattlePassDAO.updateSeason(player, cycle, season);
					if (levelsGained > 0) {
						PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_DEVAPASS_LEVEL_UP(season.getLevel()));
					}
					PacketSendUtility.sendPacket(player, new S_BATTLEPASS_UPDATED(season));
				} else {
					season.setExp(exp);
					PlayerBattlePassDAO.updateSeason(player, cycle, season);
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
	 * Claims STANDARD-only Daeva Pass rewards unlocked strictly through mission progression.
	 * Premium/Unlock tracks do not exist and are never delivered.
	 */
	public void onGetReward(Player player, int passId, boolean getAll, int targetLevel) {
		BattlePassSeasonTemplate activeDef = this.activeSeason;
		SeasonWindow win = this.activeWindow;
		if (player == null || player.getPlayerBattlePass() == null || activeDef == null || win == null) {
			return;
		}
		if (passId != activeDef.getClientSeasonId()) {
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
				if (bpr.isRewarded()) {
					continue;
				}
				BattlePassRewardTemplate def = activeRewardsById.get(bpr.getId());
				if (def == null) {
					continue;
				}
				if (!canDeliverItem(player, def.getItemId()) || !canDeliverItem(player, def.getItemId2())) {
					PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_DEVAPASS_REWARD_INVENTORY_FULL);
					break;
				}
				bpr.setRewarded(true);
				bpr.setUnlockReward(false);
				long[] c1 = deliverRewardItem(player, def.getItemId(), def.getCount());
				long[] c2 = deliverRewardItem(player, def.getItemId2(), def.getCount2());
				totalKinah += c1[0] + c2[0];
				totalQuna += c1[1] + c2[1];
				dirtyRewards.add(bpr);
			}

			if (totalKinah > 0L) {
				player.getInventory().increaseKinah(totalKinah, ItemUpdateType.INC_KINAH_MERGE);
			}
			if (totalQuna > 0L) {
				QunaService.add(player, totalQuna);
			}
			if (!dirtyRewards.isEmpty()) {
				PlayerBattlePassDAO.updateRewardsBatch(player, win.seasonCycle(), dirtyRewards);
				PacketSendUtility.sendPacket(player, new S_BATTLEPASS_UPDATED(season));
			}
		}
	}

	// ==================== HELPERS ====================

	public SeasonWindow getActiveWindow() { return activeWindow; }
	public BattlePassSeasonTemplate getActiveSeason() { return activeSeason; }
	public List<BattlePassMissionTemplate> getActiveMissions() { return activeMissions; }
	public List<BattlePassRewardTemplate> getActiveRewards() { return activeRewards; }
	public int getActiveMonth() { return activeWindow != null ? activeWindow.month() : BattlePassSeasonCalendar.currentMonth(clock, getZoneId()); }

	private BattlePassPolicyTemplate getPolicy() {
		return DataManager.BATTLE_PASS_DATA != null ? DataManager.BATTLE_PASS_DATA.getPolicy() : new BattlePassPolicyTemplate();
	}

	private ZoneId getZoneId() {
		return getPolicy().getZoneId();
	}

	private static BattlePassPlayContext defaultResolveContext(Player player) {
		if (player == null || player.getPosition() == null || player.getPosition().getWorldMapInstance() == null) {
			return BattlePassPlayContext.OPEN_WORLD;
		}
		return player.getPosition().getWorldMapInstance().getParent().isInstanceType()
			? BattlePassPlayContext.INSTANCE
			: BattlePassPlayContext.OPEN_WORLD;
	}

	private static String defaultResolveRegion(Player player) {
		if (player == null) {
			return "";
		}
		List<ZoneInstance> zones = player.findZones();
		if (zones != null && !zones.isEmpty()) {
			ZoneInstance first = zones.get(0);
			if (first != null && first.getAreaTemplate() != null && first.getAreaTemplate().getZoneName() != null) {
				return first.getAreaTemplate().getZoneName().name();
			}
		}
		return "";
	}

	private static Set<Integer> collectEquippedSkins(Player player) {
		if (player == null || player.getEquipment() == null) {
			return Collections.emptySet();
		}
		List<Item> equipped = player.getEquipment().getEquippedItems();
		if (equipped == null || equipped.isEmpty()) {
			return Collections.emptySet();
		}
		Set<Integer> ids = new HashSet<>(equipped.size() * 2);
		for (Item item : equipped) {
			if (item == null) {
				continue;
			}
			ids.add(item.getItemId());
			ItemTemplate skinTpl = item.getItemSkinTemplate();
			if (skinTpl != null) {
				ids.add(skinTpl.getTemplateId());
			}
		}
		return ids;
	}

	private static String resolveItemQuality(int itemId) {
		if (DataManager.ITEM_DATA == null || itemId <= 0) {
			return "";
		}
		ItemTemplate tpl = DataManager.ITEM_DATA.getItemTemplate(itemId);
		return (tpl != null && tpl.getItemQuality() != null) ? tpl.getItemQuality().name() : "";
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

	public static BattlePassService getInstance() {
		return SingletonHolder.instance;
	}

	private static class SingletonHolder {
		protected static final BattlePassService instance = new BattlePassService();
	}
}
