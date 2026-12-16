package com.aionemu.gameserver.model.gameobjects.player.battlePass;

import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassSeasonTemplate;

/**
 * @author Lost Academy Group
 */
public class BattlePassSeason {

	private final int id;
	private final int seasonCycle;
	private int level;
	private long exp;
	private final int maxLevel;
	private final BattlePassSeasonTemplate template;
	private Map<Integer, BattlePassReward> rewards = new ConcurrentHashMap<>();

	public BattlePassSeason(int id, int level, long exp) {
		this(id, 0, level, exp, 0);
	}

	public BattlePassSeason(int id, int level, long exp, int maxLevel) {
		this(id, 0, level, exp, maxLevel);
	}

	public BattlePassSeason(int id, int seasonCycle, int level, long exp, int maxLevel) {
		this.id = id;
		this.seasonCycle = seasonCycle;
		this.level = level;
		this.exp = exp;
		this.template = DataManager.BATTLE_PASS_DATA != null ? DataManager.BATTLE_PASS_DATA.getSeasonByClientId(this.id) : null;
		this.maxLevel = maxLevel > 0 ? maxLevel : (this.template != null ? this.template.getMaxLevel() : 40);
	}

	public int getId() { return id; }
	public int getSeasonCycle() { return seasonCycle; }
	public int getLevel() { return level; }
	public long getExp() { return exp; }
	public int getMaxLevel() { return maxLevel; }
	public void setLevel(int level) { this.level = level; }
	public void setExp(long exp) { this.exp = exp; }
	public void addExp(long exp) { this.exp += exp; }
	public BattlePassSeasonTemplate getTemplate() { return template; }
	public Map<Integer, BattlePassReward> getRewards() { return rewards; }
	public void setRewards(Map<Integer, BattlePassReward> rewards) { this.rewards = rewards; }
}
