package com.aionemu.gameserver.services.shop;

import java.util.Collections;
import java.util.HashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

import com.aionemu.gameserver.dataholders.BattlePassData;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassRewardTemplate;

/**
 * Dynamic, zero-hardcode exclusivity index bridging {@link BattlePassData} and {@link AionLookShopService}.
 * <p>
 * Every reward marked {@code exclusive="true"} (or {@code is_skin="true"} / {@code is_wings="true"})
 * in {@code temporada_M/rewards.xml} is automatically blocked from Aion Look Shop rotation and purchase
 * for {@code exclusivityMonths} (default 3) starting on month {@code M}:
 * <ul>
 *   <li>Month 01 (Jan) reward: blocked Jan (1), Feb (2), Mar (3); unlocked Apr (4)</li>
 *   <li>Month 11 (Nov) reward: blocked Nov (11), Dec (12), Jan (1); unlocked Feb (2)</li>
 *   <li>Month 12 (Dec) reward: blocked Dec (12), Jan (1), Feb (2); unlocked Mar (3)</li>
 * </ul>
 * Adding or moving a skin/wings item in XML automatically updates shop exclusivity with zero code edits.
 *
 * @author Lost Academy Group
 */
public final class CosmeticExclusivityIndex {

	public static final CosmeticExclusivityIndex EMPTY = new CosmeticExclusivityIndex(Collections.emptyMap(), 3);

	private final Map<Integer, int[]> itemToSeasonMonths;
	private final int defaultExclusivityMonths;

	private CosmeticExclusivityIndex(Map<Integer, int[]> itemToSeasonMonths, int defaultExclusivityMonths) {
		this.itemToSeasonMonths = itemToSeasonMonths;
		this.defaultExclusivityMonths = Math.max(0, defaultExclusivityMonths);
	}

	public static CosmeticExclusivityIndex build(BattlePassData battlePassData, int exclusivityMonths) {
		if (battlePassData == null || exclusivityMonths <= 0) {
			return new CosmeticExclusivityIndex(Collections.emptyMap(), Math.max(0, exclusivityMonths));
		}
		Map<Integer, Set<Integer>> temp = new HashMap<>();
		for (int month = 1; month <= 12; month++) {
			List<BattlePassRewardTemplate> rewards = battlePassData.getRewardsByMonth(month);
			for (BattlePassRewardTemplate r : rewards) {
				if (r.isExclusive() || r.isSkin() || r.isWings()) {
					if (r.getItemId() > 0) {
						temp.computeIfAbsent(r.getItemId(), k -> new LinkedHashSet<>()).add(month);
					}
					if (r.getItemId2() > 0 && r.isExclusive()) {
						temp.computeIfAbsent(r.getItemId2(), k -> new LinkedHashSet<>()).add(month);
					}
				}
			}
		}
		Map<Integer, int[]> frozen = new HashMap<>(temp.size() * 2);
		for (Map.Entry<Integer, Set<Integer>> e : temp.entrySet()) {
			int[] months = new int[e.getValue().size()];
			int idx = 0;
			for (int m : e.getValue()) {
				months[idx++] = m;
			}
			frozen.put(e.getKey(), months);
		}
		return new CosmeticExclusivityIndex(Collections.unmodifiableMap(frozen), exclusivityMonths);
	}

	/**
	 * Returns {@code true} if {@code itemId} is within its active Daeva Pass exclusivity window
	 * during {@code currentMonth} ({@code 1..12} in {@code America/Sao_Paulo}).
	 */
	public boolean isLocked(int itemId, int currentMonth) {
		return isLocked(itemId, currentMonth, defaultExclusivityMonths);
	}

	public boolean isLocked(int itemId, int currentMonth, int exclusivityMonths) {
		if (exclusivityMonths <= 0 || currentMonth < 1 || currentMonth > 12) {
			return false;
		}
		int[] rewardMonths = itemToSeasonMonths.get(itemId);
		if (rewardMonths == null) {
			return false;
		}
		for (int rewardMonth : rewardMonths) {
			int elapsedMonths = (currentMonth - rewardMonth + 12) % 12;
			if (elapsedMonths < exclusivityMonths) {
				return true;
			}
		}
		return false;
	}

	/**
	 * Returns the unlock month ({@code 1..12}) if currently locked, or {@code 0} if unlocked.
	 */
	public int getUnlockMonth(int itemId, int currentMonth) {
		return getUnlockMonth(itemId, currentMonth, defaultExclusivityMonths);
	}

	public int getUnlockMonth(int itemId, int currentMonth, int exclusivityMonths) {
		if (exclusivityMonths <= 0 || currentMonth < 1 || currentMonth > 12) {
			return 0;
		}
		int[] rewardMonths = itemToSeasonMonths.get(itemId);
		if (rewardMonths == null) {
			return 0;
		}
		for (int rewardMonth : rewardMonths) {
			int elapsedMonths = (currentMonth - rewardMonth + 12) % 12;
			if (elapsedMonths < exclusivityMonths) {
				return ((rewardMonth - 1 + exclusivityMonths) % 12) + 1;
			}
		}
		return 0;
	}

	public int getTrackedItemCount() {
		return itemToSeasonMonths.size();
	}

	public int getDefaultExclusivityMonths() {
		return defaultExclusivityMonths;
	}
}
