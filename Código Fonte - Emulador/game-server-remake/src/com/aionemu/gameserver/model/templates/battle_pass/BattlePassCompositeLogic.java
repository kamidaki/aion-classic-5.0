package com.aionemu.gameserver.model.templates.battle_pass;

import javax.xml.bind.annotation.XmlEnum;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlType(name = "BattlePassCompositeLogic")
@XmlEnum
public enum BattlePassCompositeLogic {
	ALL,
	ANY
}
