package com.aionemu.gameserver.model.gameobjects.player.battlePass;

import java.sql.Timestamp;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassActionTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassMissionTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattleQuestType;

/**
 * @author Lost Academy Group
 */
public class BattlePassQuest {

	private final int objectId;
	private final int id;
	private final int seasonCycle;
	private final BattleQuestType type;
	private BattleQuestState state;
	private int step;
	private String meta;
	private Timestamp startDate;
	private Timestamp endateDate;
	private final BattlePassMissionTemplate template;
	private final BattlePassActionTemplate actionTemplate;
	private final int seasonId;

	public BattlePassQuest(int objectId, int id, BattleQuestType type, BattleQuestState state, int step, Timestamp startDate, Timestamp endateDate) {
		this(objectId, id, 0, 0, type, state, step, "", startDate, endateDate);
	}

	public BattlePassQuest(int objectId, int id, int seasonId, BattleQuestType type, BattleQuestState state, int step, Timestamp startDate, Timestamp endateDate) {
		this(objectId, id, seasonId, 0, type, state, step, "", startDate, endateDate);
	}

	public BattlePassQuest(int objectId, int id, int seasonId, int seasonCycle, BattleQuestType type, BattleQuestState state,
			int step, String meta, Timestamp startDate, Timestamp endateDate) {
		this.objectId = objectId;
		this.id = id;
		this.seasonCycle = seasonCycle;
		this.type = type;
		this.state = state;
		this.step = step;
		this.meta = meta != null ? meta : "";
		this.startDate = startDate;
		this.endateDate = endateDate;
		this.template = DataManager.BATTLE_PASS_DATA != null ? DataManager.BATTLE_PASS_DATA.getMissionByEventId(this.id) : null;
		this.actionTemplate = (this.template != null && DataManager.BATTLE_PASS_DATA != null)
			? DataManager.BATTLE_PASS_DATA.getActionById(this.template.getActionId())
			: null;
		this.seasonId = seasonId > 0 ? seasonId : (this.template != null ? this.template.getClientSeasonId() : 0);
	}

	public int getObjectId() { return objectId; }
	public int getId() { return id; }
	public int getSeasonCycle() { return seasonCycle; }
	public BattleQuestType getType() { return type; }
	public BattleQuestState getState() { return state; }
	public void setState(BattleQuestState state) { this.state = state; }
	public int getStep() { return step; }
	public void setStep(int step) { this.step = step; }
	public String getMeta() { return meta != null ? meta : ""; }
	public void setMeta(String meta) { this.meta = meta != null ? meta : ""; }
	public Timestamp getStartDate() { return startDate; }
	public void setStartDate(Timestamp startDate) { this.startDate = startDate; }
	public Timestamp getEndateDate() { return endateDate; }
	public void setEndDate(Timestamp endDate) { this.endateDate = endDate; }
	public BattlePassActionTemplate getActionTemplate() { return actionTemplate; }
	public BattlePassMissionTemplate getTemplate() { return template; }
	public int getSeasonId() { return seasonId; }
}
