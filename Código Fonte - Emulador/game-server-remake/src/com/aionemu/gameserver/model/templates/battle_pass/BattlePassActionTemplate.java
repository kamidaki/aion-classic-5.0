package com.aionemu.gameserver.model.templates.battle_pass;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "BattlePassActionTemplate")
public class BattlePassActionTemplate {

	@XmlAttribute(name = "id", required = true)
	private int id;

	@XmlAttribute(name = "code", required = true)
	private String code;

	@XmlAttribute(name = "trigger")
	private BattlePassTrigger trigger;

	@XmlAttribute(name = "mode")
	private BattlePassAccumulatorMode mode = BattlePassAccumulatorMode.SUM;

	@XmlAttribute(name = "distinct_by")
	private BattlePassDistinctKey distinctBy = BattlePassDistinctKey.NONE;

	@XmlAttribute(name = "reset_on")
	private BattlePassResetTrigger resetOn = BattlePassResetTrigger.NONE;

	@XmlAttribute(name = "logic")
	private BattlePassCompositeLogic logic = BattlePassCompositeLogic.ALL;

	@XmlAttribute(name = "window_sec")
	private int windowSec = 0;

	@XmlAttribute(name = "description")
	private String description;

	@XmlElement(name = "filter")
	private BattlePassFilterTemplate filter;

	public int getId() { return id; }
	public String getCode() { return code; }
	public BattlePassTrigger getTrigger() { return trigger; }
	public BattlePassAccumulatorMode getMode() { return mode != null ? mode : BattlePassAccumulatorMode.SUM; }
	public BattlePassDistinctKey getDistinctBy() { return distinctBy != null ? distinctBy : BattlePassDistinctKey.NONE; }
	public BattlePassResetTrigger getResetOn() { return resetOn != null ? resetOn : BattlePassResetTrigger.NONE; }
	public BattlePassCompositeLogic getLogic() { return logic != null ? logic : BattlePassCompositeLogic.ALL; }
	public int getWindowSec() { return Math.max(0, windowSec); }
	public String getDescription() { return description; }
	public BattlePassFilterTemplate getFilter() { return filter; }
}
