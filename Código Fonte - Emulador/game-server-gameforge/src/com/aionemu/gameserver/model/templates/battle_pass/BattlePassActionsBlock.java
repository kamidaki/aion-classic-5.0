package com.aionemu.gameserver.model.templates.battle_pass;

import java.util.Collections;
import java.util.List;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "BattlePassActionsBlock")
public class BattlePassActionsBlock {

	@XmlElement(name = "action")
	private List<BattlePassActionTemplate> actions;

	public List<BattlePassActionTemplate> getActions() {
		return actions != null ? actions : Collections.emptyList();
	}
}
