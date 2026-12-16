package com.aionemu.gameserver.model.templates.battle_pass;

import javax.xml.bind.annotation.XmlEnum;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlType(name = "BattlePassPlayContext")
@XmlEnum
public enum BattlePassPlayContext {
	ANY,
	OPEN_WORLD,
	INSTANCE,
	BR_LOBBY,
	BR_MATCH
}
