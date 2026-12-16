package com.aionemu.gameserver.dataholders;

import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

import javax.xml.bind.Unmarshaller;
import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlRootElement;
import javax.xml.bind.annotation.XmlTransient;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.GameServerError;
import com.aionemu.gameserver.model.items.ItemId;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassAccumulatorMode;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassActionTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassActionsBlock;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassCategory;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassMissionTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassMissionsBlock;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassPolicyTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassRewardTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassRewardsBlock;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassSeasonTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassSubActionTemplate;
import com.aionemu.gameserver.services.player.QunaService;

/**
 * Single Source of Truth for the entire Daeva Pass system loaded strictly from
 * {@code /data/static_data/battle_pass/} (polymorphic uniform-root {@code <battle_pass_data>}).
 * <p>
 * Holds server policy, documented Action definitions, and all 12 independent monthly seasons
 * ({@code temporada_01..temporada_12}) with strict boot-time integrity validation.
 *
 * @author Lost Academy Group
 */
@XmlRootElement(name = "battle_pass_data")
@XmlAccessorType(XmlAccessType.FIELD)
public class BattlePassData {

	private static final Logger log = LoggerFactory.getLogger(BattlePassData.class);

	@XmlElement(name = "policy")
	private BattlePassPolicyTemplate policy;

	@XmlElement(name = "actions")
	private List<BattlePassActionsBlock> actionsBlocks;

	@XmlElement(name = "season")
	private List<BattlePassSeasonTemplate> seasonList;

	@XmlElement(name = "season_missions")
	private List<BattlePassMissionsBlock> missionBlocks;

	@XmlElement(name = "season_rewards")
	private List<BattlePassRewardsBlock> rewardBlocks;

	@XmlTransient
	private Map<Integer, BattlePassActionTemplate> actionsById = Collections.emptyMap();
	@XmlTransient
	private Map<Integer, BattlePassSeasonTemplate> seasonsByMonth = Collections.emptyMap();
	@XmlTransient
	private Map<Integer, BattlePassSeasonTemplate> seasonsByClientId = Collections.emptyMap();
	@XmlTransient
	private Map<Integer, List<BattlePassMissionTemplate>> missionsByMonth = Collections.emptyMap();
	@XmlTransient
	private Map<Integer, BattlePassMissionTemplate> missionsByEventId = Collections.emptyMap();
	@XmlTransient
	private Map<Integer, List<BattlePassRewardTemplate>> rewardsByMonth = Collections.emptyMap();
	@XmlTransient
	private Map<Integer, BattlePassRewardTemplate> rewardsById = Collections.emptyMap();

	void afterUnmarshal(Unmarshaller u, Object parent) {
		indexAll();
	}

	public void indexAll() {
		if (policy == null) {
			policy = new BattlePassPolicyTemplate();
		}

		Map<Integer, BattlePassActionTemplate> aById = new LinkedHashMap<>();
		if (actionsBlocks != null) {
			for (BattlePassActionsBlock block : actionsBlocks) {
				for (BattlePassActionTemplate act : block.getActions()) {
					if (aById.put(act.getId(), act) != null) {
						throw new GameServerError("BattlePassData: duplicate action id=" + act.getId());
					}
				}
			}
		}

		Map<Integer, BattlePassSeasonTemplate> sByMonth = new LinkedHashMap<>();
		Map<Integer, BattlePassSeasonTemplate> sByClientId = new LinkedHashMap<>();
		if (seasonList != null) {
			List<BattlePassSeasonTemplate> sorted = new ArrayList<>(seasonList);
			sorted.sort(Comparator.comparingInt(BattlePassSeasonTemplate::getMonth));
			for (BattlePassSeasonTemplate s : sorted) {
				if (s.getMonth() < 1 || s.getMonth() > 12) {
					throw new GameServerError("BattlePassData: invalid season month=" + s.getMonth());
				}
				if (sByMonth.put(s.getMonth(), s) != null) {
					throw new GameServerError("BattlePassData: duplicate season month=" + s.getMonth());
				}
				if (sByClientId.put(s.getClientSeasonId(), s) != null) {
					throw new GameServerError("BattlePassData: duplicate client_season_id=" + s.getClientSeasonId());
				}
			}
		}

		Map<Integer, List<BattlePassMissionTemplate>> mByMonth = new LinkedHashMap<>();
		Map<Integer, BattlePassMissionTemplate> mByEventId = new LinkedHashMap<>();
		if (missionBlocks != null) {
			for (BattlePassMissionsBlock block : missionBlocks) {
				int month = block.getMonth();
				BattlePassSeasonTemplate season = sByMonth.get(month);
				int clientSeasonId = season != null ? season.getClientSeasonId() : 0;
				List<BattlePassMissionTemplate> bucket = mByMonth.computeIfAbsent(month, k -> new ArrayList<>());
				for (BattlePassMissionTemplate m : block.getMissions()) {
					m.setSeasonMonth(month);
					m.setClientSeasonId(clientSeasonId);
					if (mByEventId.put(m.getEventId(), m) != null) {
						throw new GameServerError("BattlePassData: duplicate mission event_id=" + m.getEventId());
					}
					bucket.add(m);
				}
			}
		}

		Map<Integer, List<BattlePassRewardTemplate>> rByMonth = new LinkedHashMap<>();
		Map<Integer, BattlePassRewardTemplate> rById = new LinkedHashMap<>();
		if (rewardBlocks != null) {
			for (BattlePassRewardsBlock block : rewardBlocks) {
				int month = block.getMonth();
				BattlePassSeasonTemplate season = sByMonth.get(month);
				int clientSeasonId = season != null ? season.getClientSeasonId() : 0;
				List<BattlePassRewardTemplate> bucket = rByMonth.computeIfAbsent(month, k -> new ArrayList<>());
				for (BattlePassRewardTemplate r : block.getRewards()) {
					r.setSeasonMonth(month);
					r.setClientSeasonId(clientSeasonId);
					if (rById.put(r.getRewardId(), r) != null) {
						throw new GameServerError("BattlePassData: duplicate reward_id=" + r.getRewardId());
					}
					bucket.add(r);
				}
				bucket.sort(Comparator.comparingInt(BattlePassRewardTemplate::getLevel));
			}
		}

		this.actionsById = Collections.unmodifiableMap(aById);
		this.seasonsByMonth = Collections.unmodifiableMap(sByMonth);
		this.seasonsByClientId = Collections.unmodifiableMap(sByClientId);
		this.missionsByMonth = unmodifiableListMap(mByMonth);
		this.missionsByEventId = Collections.unmodifiableMap(mByEventId);
		this.rewardsByMonth = unmodifiableListMap(rByMonth);
		this.rewardsById = Collections.unmodifiableMap(rById);

		// Free temporary JAXB raw lists
		this.actionsBlocks = null;
		this.seasonList = null;
		this.missionBlocks = null;
		this.rewardBlocks = null;
	}

	private static <T> Map<Integer, List<T>> unmodifiableListMap(Map<Integer, List<T>> src) {
		Map<Integer, List<T>> out = new LinkedHashMap<>();
		for (Map.Entry<Integer, List<T>> e : src.entrySet()) {
			out.put(e.getKey(), Collections.unmodifiableList(e.getValue()));
		}
		return Collections.unmodifiableMap(out);
	}

	/**
	 * Phase-2 acyclic validation called by {@link DataManager} after {@code ITEM_DATA} is loaded.
	 * Fails fast with {@link GameServerError} if any season, action, mission, reward, skin uniqueness,
	 * wings tier rule, or forbidden trigger invariant is violated.
	 */
	public void linkAndValidate(ItemData itemData) {
		List<String> errors = new ArrayList<>();

		// 1. All 12 monthly seasons must exist and obey STANDARD-only Lv1..40 rules
		for (int month = 1; month <= 12; month++) {
			BattlePassSeasonTemplate s = seasonsByMonth.get(month);
			if (s == null) {
				errors.add("Missing temporada_" + String.format("%02d", month) + " season definition");
				continue;
			}
			if (s.getCategory() != BattlePassCategory.STANDARD) {
				errors.add("Season month " + month + " must use category=STANDARD");
			}
			if (s.getMinLevel() != 1) {
				errors.add("Season month " + month + " must start at min_level=1 (found " + s.getMinLevel() + ")");
			}
		}

		// 2. Validate actions against policy forbidden triggers
		for (BattlePassActionTemplate act : actionsById.values()) {
			if (act.getMode() != BattlePassAccumulatorMode.COMPOSITE && act.getTrigger() == null) {
				errors.add("Action " + act.getId() + " (" + act.getCode() + ") missing required trigger");
			}
			if (act.getTrigger() != null && policy.getForbiddenTriggers().contains(act.getTrigger())) {
				errors.add("Action " + act.getId() + " (" + act.getCode() + ") uses forbidden trigger " + act.getTrigger()
					+ " for profile " + policy.getProfile());
			}
		}

		// 3. Validate missions and track used action IDs (zero dead actions allowed)
		Set<Integer> usedActionIds = new HashSet<>();
		for (int month = 1; month <= 12; month++) {
			List<BattlePassMissionTemplate> monthMissions = missionsByMonth.getOrDefault(month, Collections.emptyList());
			if (monthMissions.isEmpty()) {
				errors.add("Season month " + month + " has 0 missions");
			}
			for (BattlePassMissionTemplate m : monthMissions) {
				BattlePassActionTemplate act = actionsById.get(m.getActionId());
				if (act == null) {
					errors.add("Mission event_id=" + m.getEventId() + " (month " + month + ") references unknown action_id=" + m.getActionId());
					continue;
				}
				usedActionIds.add(act.getId());
				if (act.getMode() == BattlePassAccumulatorMode.COMPOSITE) {
					if (m.getSubActions().isEmpty()) {
						errors.add("Composite mission event_id=" + m.getEventId() + " has no <sub_action> children");
					}
					for (BattlePassSubActionTemplate sub : m.getSubActions()) {
						BattlePassActionTemplate subAct = actionsById.get(sub.getActionId());
						if (subAct == null) {
							errors.add("Mission event_id=" + m.getEventId() + " sub_action references unknown action_id=" + sub.getActionId());
						} else if (subAct.getMode() == BattlePassAccumulatorMode.COMPOSITE) {
							errors.add("Mission event_id=" + m.getEventId() + " cannot nest COMPOSITE sub_action " + sub.getActionId());
						} else {
							usedActionIds.add(subAct.getId());
						}
					}
				}
			}
		}
		for (BattlePassActionTemplate act : actionsById.values()) {
			if (!usedActionIds.contains(act.getId())) {
				errors.add("Unused/dead Action in actions.xml: id=" + act.getId() + " (" + act.getCode() + ")");
			}
		}

		// 4. Validate rewards, item IDs, BR skin count & zero repetition across seasons, wings strictly at final tier
		Map<Integer, Integer> globalSkinOwnerMonth = new HashMap<>();
		Map<Integer, Integer> globalWingsOwnerMonth = new HashMap<>();
		for (int month = 1; month <= 12; month++) {
			BattlePassSeasonTemplate s = seasonsByMonth.get(month);
			int maxLv = s != null ? s.getMaxLevel() : 40;
			List<BattlePassRewardTemplate> monthRewards = rewardsByMonth.getOrDefault(month, Collections.emptyList());
			Set<Integer> seenLevels = new HashSet<>();
			Set<Integer> seasonSkins = new HashSet<>();
			boolean hasFinalWings = false;

			for (BattlePassRewardTemplate r : monthRewards) {
				if (r.getLevel() < 1 || r.getLevel() > maxLv) {
					errors.add("Reward " + r.getRewardId() + " (month " + month + ") has invalid level " + r.getLevel());
				}
				if (!seenLevels.add(r.getLevel())) {
					errors.add("Duplicate reward level " + r.getLevel() + " in season month " + month);
				}
				validateRewardItem(itemData, r.getItemId(), r.getCount(), month, r.getLevel(), errors);
				if (r.getItemId2() > 0) {
					validateRewardItem(itemData, r.getItemId2(), r.getCount2(), month, r.getLevel(), errors);
				}
				if (r.isSkin()) {
					seasonSkins.add(r.getItemId());
					if (policy.getMinUniqueSkinsPerSeason() > 0) {
						Integer prevMonth = globalSkinOwnerMonth.putIfAbsent(r.getItemId(), month);
						if (prevMonth != null && prevMonth != month) {
							errors.add("Repeated skin item_id=" + r.getItemId() + " across season month " + prevMonth + " and " + month);
						}
					}
				}
				if (r.isWings()) {
					if (policy.isWingsOnlyFinalTier() && r.getLevel() != maxLv) {
						errors.add("Wings reward item_id=" + r.getItemId() + " in month " + month
							+ " is at level " + r.getLevel() + " instead of final tier " + maxLv);
					}
					if (r.getLevel() == maxLv) {
						hasFinalWings = true;
					}
					if (policy.isWingsOnlyFinalTier()) {
						Integer prevMonth = globalWingsOwnerMonth.putIfAbsent(r.getItemId(), month);
						if (prevMonth != null && prevMonth != month) {
							errors.add("Repeated wings item_id=" + r.getItemId() + " across season month " + prevMonth + " and " + month);
						}
					}
				}
			}

			for (int lv = 1; lv <= maxLv; lv++) {
				if (!seenLevels.contains(lv)) {
					errors.add("Missing reward for level " + lv + " in season month " + month);
				}
			}
			if (policy.getMinUniqueSkinsPerSeason() > 0 && seasonSkins.size() < policy.getMinUniqueSkinsPerSeason()) {
				errors.add("Season month " + month + " has only " + seasonSkins.size()
					+ " unique skins (required >= " + policy.getMinUniqueSkinsPerSeason() + ")");
			}
			if (policy.isWingsOnlyFinalTier() && !hasFinalWings) {
				errors.add("Season month " + month + " final tier (level " + maxLv + ") MUST be a Wings skin (is_wings=\"true\")");
			}
		}

		if (!errors.isEmpty()) {
			String summary = String.join("; ", errors.subList(0, Math.min(errors.size(), 12)));
			throw new GameServerError("BattlePassData validation failed (" + errors.size() + " error(s)): " + summary);
		}

		log.info("Validated BattlePassData [profile={}, tz={}, seasons={}, actions={}, missions={}, rewards={}]",
			policy.getProfile(), policy.getZoneId(), seasonsByMonth.size(), actionsById.size(),
			missionsByEventId.size(), rewardsById.size());
	}

	private static void validateRewardItem(ItemData itemData, int itemId, int count, int month, int level, List<String> errors) {
		if (itemId <= 0 || count <= 0) {
			errors.add("Invalid item_id=" + itemId + " count=" + count + " in month " + month + " level " + level);
			return;
		}
		if (itemId == ItemId.KINAH || QunaService.isQunaItem(itemId)) {
			return;
		}
		if (itemData != null && itemData.getItemTemplate(itemId) == null) {
			errors.add("Unknown item_id=" + itemId + " in BattlePass month " + month + " level " + level);
		}
	}

	public BattlePassPolicyTemplate getPolicy() { return policy; }
	public Map<Integer, BattlePassActionTemplate> getActionsById() { return actionsById; }
	public BattlePassActionTemplate getActionById(int id) { return actionsById.get(id); }

	public Map<Integer, BattlePassSeasonTemplate> getSeasonsByMonth() { return seasonsByMonth; }
	public BattlePassSeasonTemplate getSeasonByMonth(int month) { return seasonsByMonth.get(month); }
	public BattlePassSeasonTemplate getSeasonByClientId(int clientSeasonId) { return seasonsByClientId.get(clientSeasonId); }
	public BattlePassSeasonTemplate getSeasonById(int clientSeasonId) { return seasonsByClientId.get(clientSeasonId); }

	public List<BattlePassMissionTemplate> getMissionsByMonth(int month) {
		return missionsByMonth.getOrDefault(month, Collections.emptyList());
	}
	public BattlePassMissionTemplate getMissionByEventId(int eventId) { return missionsByEventId.get(eventId); }
	public Map<Integer, BattlePassMissionTemplate> getMissionsByEventId() { return missionsByEventId; }

	public List<BattlePassRewardTemplate> getRewardsByMonth(int month) {
		return rewardsByMonth.getOrDefault(month, Collections.emptyList());
	}
	public BattlePassRewardTemplate getRewardById(int rewardId) { return rewardsById.get(rewardId); }
	public Map<Integer, BattlePassRewardTemplate> getRewardsById() { return rewardsById; }

	public int size() { return seasonsByMonth.size(); }
}
