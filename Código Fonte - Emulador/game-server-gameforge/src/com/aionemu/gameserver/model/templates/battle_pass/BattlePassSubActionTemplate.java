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
@XmlType(name = "BattlePassSubActionTemplate")
public class BattlePassSubActionTemplate {

	@XmlAttribute(name = "action_id", required = true)
	private int actionId;

	@XmlAttribute(name = "target")
	private int target = 1;

	@XmlAttribute(name = "window_sec")
	private Integer windowSec;

	@XmlElement(name = "bind")
	private BattlePassFilterTemplate bind;

	public int getActionId() { return actionId; }
	public int getTarget() { return Math.max(1, target); }
	public Integer getWindowSec() { return windowSec; }
	public BattlePassFilterTemplate getBind() { return bind; }
}
