package com.aionemu.gameserver.services.player;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.Deque;
import java.util.EnumMap;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;

import com.aionemu.gameserver.dataholders.BattlePassData;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassQuest;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattleQuestState;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassAccumulatorMode;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassActionTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassCompositeLogic;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassDistinctKey;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassFilterTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassMissionTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassPlayContext;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassPolicyTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassResetTrigger;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassSubActionTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassTrigger;

/**
 * Pure, data-driven orthogonal Action dispatcher for Daeva Pass missions.
 * <p>
 * Compiles the active month's missions into an O(1) inverted trigger index at season activation
 * and evaluates {@code SUM}, {@code SLIDING_WINDOW}, {@code DISTINCT}, and {@code COMPOSITE}
 * accumulators + reset triggers ({@code TRUE_DEATH}, {@code MATCH_END}, {@code MATCH_LOSS},
 * {@code ZONE_LEAVE}) with zero hardcoded mission logic.
 *
 * @author Lost Academy Group
 */
public final class BattlePassEventDispatcher {

	public record DispatchResult(List<BattlePassQuest> updated, List<BattlePassQuest> finished) {
		public static final DispatchResult EMPTY = new DispatchResult(Collections.emptyList(), Collections.emptyList());
		public boolean isEmpty() {
			return updated.isEmpty() && finished.isEmpty();
		}
	}

	private record TimedSample(long timestampMs, int amount) {}

	private static final class CompiledLeaf {
		final BattlePassMissionTemplate mission;
		final BattlePassActionTemplate action;
		final BattlePassFilterTemplate filter;
		final BattlePassAccumulatorMode mode;
		final BattlePassDistinctKey distinctBy;
		final BattlePassResetTrigger resetOn;
		final int target;
		final int windowSec;
		final int subIndex; // -1 for standalone mission, 0..N-1 for composite sub_action
		final BattlePassCompositeLogic compositeLogic;
		final int compositeSubCount;
		final int[] compositeSubTargets;

		CompiledLeaf(
			BattlePassMissionTemplate mission,
			BattlePassActionTemplate action,
			BattlePassFilterTemplate filter,
			BattlePassAccumulatorMode mode,
			BattlePassDistinctKey distinctBy,
			BattlePassResetTrigger resetOn,
			int target,
			int windowSec,
			int subIndex,
			BattlePassCompositeLogic compositeLogic,
			int compositeSubCount,
			int[] compositeSubTargets
		) {
			this.mission = mission;
			this.action = action;
			this.filter = filter;
			this.mode = mode;
			this.distinctBy = distinctBy;
			this.resetOn = resetOn;
			this.target = Math.max(1, target);
			this.windowSec = Math.max(0, windowSec);
			this.subIndex = subIndex;
			this.compositeLogic = compositeLogic;
			this.compositeSubCount = compositeSubCount;
			this.compositeSubTargets = compositeSubTargets;
		}
	}

	private final BattlePassPolicyTemplate policy;
	private final Map<BattlePassTrigger, List<CompiledLeaf>> byTrigger;
	private final Map<Integer, BattlePassResetTrigger> resetByEventId;
	private final Map<Integer, BattlePassFilterTemplate> zoneFilterByEventId;
	private final Map<String, Deque<TimedSample>> slidingWindows = new ConcurrentHashMap<>();

	public BattlePassEventDispatcher(BattlePassData data, int month) {
		this.policy = data.getPolicy();
		EnumMap<BattlePassTrigger, List<CompiledLeaf>> triggerMap = new EnumMap<>(BattlePassTrigger.class);
		Map<Integer, BattlePassResetTrigger> resetMap = new HashMap<>();
		Map<Integer, BattlePassFilterTemplate> zoneMap = new HashMap<>();

		for (BattlePassMissionTemplate m : data.getMissionsByMonth(month)) {
			BattlePassActionTemplate act = data.getActionById(m.getActionId());
			if (act == null) {
				continue;
			}
			BattlePassResetTrigger effectiveReset = m.getResetOn() != null ? m.getResetOn() : act.getResetOn();
			resetMap.put(m.getEventId(), effectiveReset);

			BattlePassFilterTemplate missionFilter = BattlePassFilterTemplate.merge(act.getFilter(), m.getBind());
			if (!missionFilter.getZoneNames().isEmpty() || !missionFilter.getMapIds().isEmpty()) {
				zoneMap.put(m.getEventId(), missionFilter);
			}

			if (act.getMode() == BattlePassAccumulatorMode.COMPOSITE) {
				List<BattlePassSubActionTemplate> subs = m.getSubActions();
				int[] subTargets = new int[subs.size()];
				for (int i = 0; i < subs.size(); i++) {
					subTargets[i] = subs.get(i).getTarget();
				}
				for (int i = 0; i < subs.size(); i++) {
					BattlePassSubActionTemplate sub = subs.get(i);
					BattlePassActionTemplate subAct = data.getActionById(sub.getActionId());
					if (subAct == null || subAct.getTrigger() == null) {
						continue;
					}
					BattlePassFilterTemplate subFilter = BattlePassFilterTemplate.merge(
						BattlePassFilterTemplate.merge(missionFilter, subAct.getFilter()),
						sub.getBind()
					);
					int win = sub.getWindowSec() != null ? sub.getWindowSec()
						: (m.getWindowSec() != null ? m.getWindowSec() : subAct.getWindowSec());
					CompiledLeaf leaf = new CompiledLeaf(
						m, subAct, subFilter, subAct.getMode(), subAct.getDistinctBy(), effectiveReset,
						sub.getTarget(), win, i, act.getLogic(), subs.size(), subTargets
					);
					triggerMap.computeIfAbsent(subAct.getTrigger(), k -> new ArrayList<>()).add(leaf);
				}
			} else if (act.getTrigger() != null) {
				int win = m.getWindowSec() != null ? m.getWindowSec() : act.getWindowSec();
				CompiledLeaf leaf = new CompiledLeaf(
					m, act, missionFilter, act.getMode(), act.getDistinctBy(), effectiveReset,
					m.getTarget(), win, -1, null, 0, null
				);
				triggerMap.computeIfAbsent(act.getTrigger(), k -> new ArrayList<>()).add(leaf);
			}
		}

		this.byTrigger = triggerMap;
		this.resetByEventId = Collections.unmodifiableMap(resetMap);
		this.zoneFilterByEventId = Collections.unmodifiableMap(zoneMap);
	}

	/**
	 * Dispatches a normalized event against a player's active quests for the current season.
	 */
	public DispatchResult dispatch(BattlePassEvent event, Collection<BattlePassQuest> playerQuests) {
		if (event == null || event.trigger() == null || playerQuests == null || playerQuests.isEmpty()) {
			return DispatchResult.EMPTY;
		}
		if (policy.getForbiddenTriggers().contains(event.trigger())) {
			return DispatchResult.EMPTY;
		}
		if (policy.getRequiredContext() != BattlePassPlayContext.ANY && event.context() != policy.getRequiredContext()) {
			return DispatchResult.EMPTY;
		}

		List<CompiledLeaf> leaves = byTrigger.get(event.trigger());
		if (leaves == null || leaves.isEmpty()) {
			return DispatchResult.EMPTY;
		}

		// Index player's START quests by event_id once per dispatch
		Map<Integer, BattlePassQuest> startByEventId = null;
		for (BattlePassQuest q : playerQuests) {
			if (q.getState() == BattleQuestState.START) {
				if (startByEventId == null) {
					startByEventId = new HashMap<>();
				}
				startByEventId.put(q.getId(), q);
			}
		}
		if (startByEventId == null) {
			return DispatchResult.EMPTY;
		}

		Map<Integer, BattlePassQuest> updatedMap = null;
		Map<Integer, BattlePassQuest> finishedMap = null;

		for (CompiledLeaf leaf : leaves) {
			BattlePassQuest quest = startByEventId.get(leaf.mission.getEventId());
			if (quest == null || quest.getState() != BattleQuestState.START) {
				continue;
			}
			if (finishedMap != null && finishedMap.containsKey(quest.getObjectId())) {
				continue;
			}
			if (!matchesFilter(leaf.filter, event, policy)) {
				continue;
			}

			boolean completed;
			boolean changed;

			if (leaf.subIndex < 0) {
				int prevStep = quest.getStep();
				int nextStep = evaluateSingleLeaf(leaf, event, quest);
				changed = (nextStep != prevStep);
				completed = nextStep >= leaf.target;
				if (changed) {
					quest.setStep(Math.min(leaf.target, nextStep));
				}
			} else {
				int[] outcome = evaluateCompositeLeaf(leaf, event, quest);
				changed = outcome[0] != 0;
				completed = outcome[1] != 0;
			}

			if (completed) {
				clearWindowFor(event.playerId(), leaf.mission.getEventId());
				if (updatedMap != null) {
					updatedMap.remove(quest.getObjectId());
				}
				if (finishedMap == null) {
					finishedMap = new LinkedHashMap<>();
				}
				finishedMap.put(quest.getObjectId(), quest);
			} else if (changed) {
				if (updatedMap == null) {
					updatedMap = new LinkedHashMap<>();
				}
				updatedMap.put(quest.getObjectId(), quest);
			}
		}

		List<BattlePassQuest> upd = updatedMap != null ? new ArrayList<>(updatedMap.values()) : Collections.emptyList();
		List<BattlePassQuest> fin = finishedMap != null ? new ArrayList<>(finishedMap.values()) : Collections.emptyList();
		return (upd.isEmpty() && fin.isEmpty()) ? DispatchResult.EMPTY : new DispatchResult(upd, fin);
	}

	/**
	 * Resets incomplete quests matching {@code trigger} (e.g. {@code TRUE_DEATH}, {@code MATCH_END},
	 * {@code MATCH_LOSS}, {@code ZONE_LEAVE}). Returns the list of quests whose progress changed.
	 */
	public List<BattlePassQuest> applyReset(int playerId, BattlePassResetTrigger trigger, String leftZoneName, int leftMapId, Collection<BattlePassQuest> playerQuests) {
		if (trigger == null || trigger == BattlePassResetTrigger.NONE || playerQuests == null || playerQuests.isEmpty()) {
			return Collections.emptyList();
		}
		String normZone = leftZoneName != null ? leftZoneName.trim().toUpperCase(Locale.ROOT) : "";
		List<BattlePassQuest> resetQuests = new ArrayList<>();

		for (BattlePassQuest q : playerQuests) {
			if (q.getState() != BattleQuestState.START) {
				continue;
			}
			BattlePassResetTrigger req = resetByEventId.get(q.getId());
			if (req != trigger) {
				continue;
			}
			if (trigger == BattlePassResetTrigger.ZONE_LEAVE) {
				BattlePassFilterTemplate zf = zoneFilterByEventId.get(q.getId());
				if (zf != null) {
					boolean zoneMatches = !zf.getZoneNames().isEmpty() && zf.getZoneNames().contains(normZone);
					boolean mapMatches = zf.getZoneNames().isEmpty() && !zf.getMapIds().isEmpty() && zf.getMapIds().contains(leftMapId);
					if (!zoneMatches && !mapMatches) {
						continue;
					}
				}
			}
			clearWindowFor(playerId, q.getId());
			if (q.getStep() > 0 || !q.getMeta().isEmpty()) {
				q.setStep(0);
				q.setMeta("");
				resetQuests.add(q);
			}
		}
		return resetQuests;
	}

	public void clearPlayerTransientState(int playerId) {
		String prefix = playerId + ":";
		slidingWindows.keySet().removeIf(k -> k.startsWith(prefix));
	}

	public void clearAllTransientState() {
		slidingWindows.clear();
	}

	private void clearWindowFor(int playerId, int eventId) {
		String prefix = playerId + ":" + eventId + ":";
		slidingWindows.keySet().removeIf(k -> k.startsWith(prefix));
	}

	private int evaluateSingleLeaf(CompiledLeaf leaf, BattlePassEvent event, BattlePassQuest quest) {
		return switch (leaf.mode) {
			case SUM -> (int) Math.min(leaf.target, (long) quest.getStep() + Math.max(1, event.amount()));
			case SLIDING_WINDOW -> {
				int count = recordWindow(event.playerId(), leaf.mission.getEventId(), -1,
					event.timestampMs(), Math.max(1, event.amount()), leaf.windowSec, quest.getMeta(),
					updatedMeta -> quest.setMeta(updatedMeta));
				yield Math.min(leaf.target, count);
			}
			case DISTINCT -> {
				String token = extractDistinctToken(leaf.distinctBy, event);
				if (token == null || token.isEmpty()) {
					yield quest.getStep();
				}
				Set<String> seen = parseDistinctMeta(quest.getMeta());
				if (!seen.add(token)) {
					yield quest.getStep();
				}
				quest.setMeta(encodeDistinctMeta(seen));
				yield Math.min(leaf.target, Math.max(quest.getStep() + 1, seen.size()));
			}
			case COMPOSITE -> quest.getStep();
		};
	}

	/**
	 * Updates one sub-action of a COMPOSITE mission stored in {@code quest.meta}.
	 * Format: {@code c:0=val|1=d:k1,k2|2=val}
	 * Returns {@code [changedFlag, completedFlag]}.
	 */
	private int[] evaluateCompositeLeaf(CompiledLeaf leaf, BattlePassEvent event, BattlePassQuest quest) {
		Map<Integer, String> subState = parseCompositeMeta(quest.getMeta());
		String prevRaw = subState.getOrDefault(leaf.subIndex, "");
		boolean subChanged = false;

		int subTarget = leaf.target;
		int newSubVal;

		if (leaf.mode == BattlePassAccumulatorMode.DISTINCT) {
			Set<String> seen = parseDistinctTokens(prevRaw);
			int prevCount = seen.size();
			if (prevCount >= subTarget) {
				return new int[] { 0, 0 };
			}
			String token = extractDistinctToken(leaf.distinctBy, event);
			if (token == null || token.isEmpty() || !seen.add(token)) {
				return new int[] { 0, 0 };
			}
			subState.put(leaf.subIndex, "d:" + String.join(",", seen));
			newSubVal = seen.size();
			subChanged = true;
		} else if (leaf.mode == BattlePassAccumulatorMode.SLIDING_WINDOW) {
			int cur = prevRaw.startsWith("w:") ? sumWindowMeta(prevRaw, event.timestampMs(), leaf.windowSec) : parseIntSafe(prevRaw);
			if (cur >= subTarget) {
				return new int[] { 0, 0 };
			}
			String[] nextEncoded = new String[] { prevRaw };
			newSubVal = Math.min(subTarget, recordWindow(event.playerId(), leaf.mission.getEventId(), leaf.subIndex,
				event.timestampMs(), Math.max(1, event.amount()), leaf.windowSec, prevRaw.replace(';', ','),
				m -> nextEncoded[0] = m.replace(',', ';')));
			if (newSubVal != cur || !nextEncoded[0].equals(prevRaw)) {
				subState.put(leaf.subIndex, nextEncoded[0]);
				subChanged = true;
			}
		} else {
			int cur = parseIntSafe(prevRaw);
			if (cur >= subTarget) {
				return new int[] { 0, 0 };
			}
			newSubVal = (int) Math.min(subTarget, (long) cur + Math.max(1, event.amount()));
			if (newSubVal != cur) {
				subState.put(leaf.subIndex, Integer.toString(newSubVal));
				subChanged = true;
			}
		}

		if (!subChanged) {
			return new int[] { 0, 0 };
		}

		quest.setMeta(encodeCompositeMeta(subState));

		int completedSubs = 0;
		for (int i = 0; i < leaf.compositeSubCount; i++) {
			String raw = subState.getOrDefault(i, "");
			int val;
			if (raw.startsWith("d:")) {
				val = parseDistinctTokens(raw).size();
			} else if (raw.startsWith("w:")) {
				val = sumWindowMeta(raw, event.timestampMs(), 0);
			} else {
				val = parseIntSafe(raw);
			}
			if (val >= leaf.compositeSubTargets[i]) {
				completedSubs++;
			}
		}

		boolean missionComplete = (leaf.compositeLogic == BattlePassCompositeLogic.ANY)
			? (completedSubs >= 1)
			: (completedSubs >= leaf.compositeSubCount);

		int displayTarget = leaf.mission.getTarget();
		int newStep = missionComplete ? displayTarget : Math.min(displayTarget, completedSubs);
		quest.setStep(newStep);
		return new int[] { 1, missionComplete ? 1 : 0 };
	}

	private int recordWindow(int playerId, int eventId, int subIndex, long nowMs, int amount, int windowSec,
		String persistedMeta, java.util.function.Consumer<String> metaSink) {
		String key = playerId + ":" + eventId + ":" + subIndex;
		Deque<TimedSample> deque = slidingWindows.computeIfAbsent(key, k -> new ArrayDeque<>());
		long cutoff = windowSec > 0 ? (nowMs - windowSec * 1000L) : 0L;
		synchronized (deque) {
			if (deque.isEmpty() && persistedMeta != null && persistedMeta.startsWith("w:")) {
				hydrateWindowMeta(deque, persistedMeta);
			}
			deque.addLast(new TimedSample(nowMs, amount));
			if (cutoff > 0L) {
				while (!deque.isEmpty() && deque.peekFirst().timestampMs() < cutoff) {
					deque.pollFirst();
				}
			}
			int sum = 0;
			for (TimedSample s : deque) {
				sum += s.amount();
			}
			if (metaSink != null) {
				metaSink.accept(encodeWindowMeta(deque));
			}
			return sum;
		}
	}

	private static void hydrateWindowMeta(Deque<TimedSample> deque, String meta) {
		String body = meta.substring(2);
		if (body.isEmpty()) {
			return;
		}
		for (String part : body.split("[,;]")) {
			int sep = part.indexOf(':');
			if (sep <= 0 || sep >= part.length() - 1) {
				continue;
			}
			try {
				long ts = Long.parseLong(part.substring(0, sep).trim());
				int amt = Integer.parseInt(part.substring(sep + 1).trim());
				if (ts > 0L && amt > 0) {
					deque.addLast(new TimedSample(ts, amt));
				}
			} catch (NumberFormatException ignored) {
			}
		}
	}

	private static String encodeWindowMeta(Deque<TimedSample> deque) {
		if (deque.isEmpty()) {
			return "";
		}
		List<TimedSample> items = new ArrayList<>(deque);
		StringBuilder sb = new StringBuilder("w:");
		int startIdx = 0;
		// Keep newest samples within the 500-char DB meta column budget
		while (startIdx < items.size()) {
			sb.setLength(2);
			boolean first = true;
			for (int i = startIdx; i < items.size(); i++) {
				TimedSample s = items.get(i);
				if (!first) {
					sb.append(',');
				}
				sb.append(s.timestampMs()).append(':').append(s.amount());
				first = false;
			}
			if (sb.length() <= 480) {
				return sb.toString();
			}
			startIdx++;
		}
		return "";
	}

	private static int sumWindowMeta(String raw, long nowMs, int windowSec) {
		if (raw == null || !raw.startsWith("w:")) {
			return 0;
		}
		long cutoff = (windowSec > 0 && nowMs > 0L) ? (nowMs - windowSec * 1000L) : 0L;
		int sum = 0;
		for (String part : raw.substring(2).split("[,;]")) {
			int sep = part.indexOf(':');
			if (sep <= 0 || sep >= part.length() - 1) {
				continue;
			}
			try {
				long ts = Long.parseLong(part.substring(0, sep).trim());
				int amt = Integer.parseInt(part.substring(sep + 1).trim());
				if (amt > 0 && (cutoff <= 0L || ts >= cutoff)) {
					sum += amt;
				}
			} catch (NumberFormatException ignored) {
			}
		}
		return sum;
	}

	private static boolean matchesFilter(BattlePassFilterTemplate f, BattlePassEvent e, BattlePassPolicyTemplate policy) {
		if (f == null) {
			return true;
		}
		if (f.getContext() != null && f.getContext() != BattlePassPlayContext.ANY && e.context() != f.getContext()) {
			return false;
		}
		if (!f.getMapIds().isEmpty() && !f.getMapIds().contains(e.mapId())) {
			return false;
		}
		if (!f.getZoneNames().isEmpty() && !f.getZoneNames().contains(e.zoneName())) {
			return false;
		}
		if (f.getTargetRace() != null && !"ANY".equals(f.getTargetRace())) {
			if ("OPPOSING".equals(f.getTargetRace())) {
				if (e.actorRace().isEmpty() || e.targetRace().isEmpty() || e.actorRace().equals(e.targetRace())) {
					return false;
				}
			} else if (!f.getTargetRace().equals(e.targetRace())) {
				return false;
			}
		} else if (e.trigger() == BattlePassTrigger.PVP_KILL && !policy.isAllowSameRacePvp()) {
			if (!e.actorRace().isEmpty() && e.actorRace().equals(e.targetRace())) {
				return false;
			}
		}
		if (!f.getNpcIds().isEmpty() && !f.getNpcIds().contains(e.npcId())) {
			return false;
		}
		if (!f.getNpcRatings().isEmpty() && !f.getNpcRatings().contains(e.npcRating())) {
			return false;
		}
		if (!f.getItemIds().isEmpty() && !f.getItemIds().contains(e.itemId())) {
			return false;
		}
		if (!f.getItemQualities().isEmpty() && !f.getItemQualities().contains(e.itemQuality())) {
			return false;
		}
		if (!f.getSources().isEmpty() && !f.getSources().contains(e.source())) {
			return false;
		}
		if (!f.getChestTiers().isEmpty() && !f.getChestTiers().contains(e.chestTier())) {
			return false;
		}
		if (!f.getDamageSources().isEmpty() && !f.getDamageSources().contains(e.damageSource())) {
			return false;
		}
		if (!f.getRequiredSkins().isEmpty()) {
			boolean wearingRequired = false;
			for (int reqSkin : f.getRequiredSkins()) {
				if (e.equippedSkins().contains(reqSkin)) {
					wearingRequired = true;
					break;
				}
			}
			if (!wearingRequired) {
				return false;
			}
		}
		if (f.getStormPhaseMin() != null && e.stormPhase() < f.getStormPhaseMin()) {
			return false;
		}
		if (f.getInSafeZone() != null && !f.getInSafeZone().equals(e.inSafeZone())) {
			return false;
		}
		if (f.getMaxPlacement() != null && (e.placement() <= 0 || e.placement() > f.getMaxPlacement())) {
			return false;
		}
		if (Boolean.TRUE.equals(f.getNoTrueDeath()) && !e.noTrueDeath()) {
			return false;
		}
		if (f.getMinKillsInMatch() != null && e.matchKills() < f.getMinKillsInMatch()) {
			return false;
		}
		if (f.getMinChestsInMatch() != null && e.matchChests() < f.getMinChestsInMatch()) {
			return false;
		}
		if (f.getMinRegionsInMatch() != null && e.matchRegions() < f.getMinRegionsInMatch()) {
			return false;
		}
		return true;
	}

	private static String extractDistinctToken(BattlePassDistinctKey key, BattlePassEvent e) {
		return switch (key) {
			case VICTIM_ID -> e.victimId() > 0 ? Integer.toString(e.victimId()) : "";
			case REGION_NAME -> e.zoneName();
			case MAP_ID -> e.mapId() > 0 ? Integer.toString(e.mapId()) : "";
			case NPC_ID -> e.npcId() > 0 ? Integer.toString(e.npcId()) : "";
			case ITEM_ID -> e.itemId() > 0 ? Integer.toString(e.itemId()) : "";
			case CHEST_TIER -> e.chestTier();
			case STORM_PHASE -> e.stormPhase() > 0 ? Integer.toString(e.stormPhase()) : "";
			case NONE -> "";
		};
	}

	private static Set<String> parseDistinctMeta(String meta) {
		if (meta == null || !meta.startsWith("d:")) {
			return new LinkedHashSet<>();
		}
		return parseDistinctTokens(meta);
	}

	private static Set<String> parseDistinctTokens(String raw) {
		Set<String> set = new LinkedHashSet<>();
		if (raw == null || raw.isEmpty()) {
			return set;
		}
		String body = raw.startsWith("d:") ? raw.substring(2) : raw;
		for (String tok : body.split(",")) {
			String t = tok.trim();
			if (!t.isEmpty()) {
				set.add(t);
			}
		}
		return set;
	}

	private static String encodeDistinctMeta(Set<String> tokens) {
		String encoded = "d:" + String.join(",", tokens);
		return encoded.length() <= 500 ? encoded : encoded.substring(0, 500);
	}

	private static Map<Integer, String> parseCompositeMeta(String meta) {
		Map<Integer, String> map = new LinkedHashMap<>();
		if (meta == null || !meta.startsWith("c:")) {
			return map;
		}
		for (String part : meta.substring(2).split("\\|")) {
			int eq = part.indexOf('=');
			if (eq > 0) {
				int idx = parseIntSafe(part.substring(0, eq));
				map.put(idx, part.substring(eq + 1));
			}
		}
		return map;
	}

	private static String encodeCompositeMeta(Map<Integer, String> map) {
		StringBuilder sb = new StringBuilder("c:");
		boolean first = true;
		for (Map.Entry<Integer, String> e : map.entrySet()) {
			if (!first) {
				sb.append('|');
			}
			sb.append(e.getKey()).append('=').append(e.getValue());
			first = false;
		}
		return sb.length() <= 500 ? sb.toString() : sb.substring(0, 500);
	}

	private static int parseIntSafe(String raw) {
		if (raw == null || raw.isEmpty()) {
			return 0;
		}
		try {
			return Integer.parseInt(raw.trim());
		} catch (NumberFormatException e) {
			return 0;
		}
	}
}
