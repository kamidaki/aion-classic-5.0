package com.aionemu.gameserver.model.templates.battle_pass;

import javax.xml.bind.annotation.XmlEnum;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlType(name = "BattlePassAccumulatorMode")
@XmlEnum
public enum BattlePassAccumulatorMode {
	SUM,
	SLIDING_WINDOW,
	DISTINCT,
	COMPOSITE
}
