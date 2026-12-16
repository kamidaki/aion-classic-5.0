package com.aionemu.gameserver.model.templates.battle_pass;

import javax.xml.bind.annotation.XmlEnum;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlType(name = "BattlePassResetTrigger")
@XmlEnum
public enum BattlePassResetTrigger {
	NONE,
	TRUE_DEATH,
	MATCH_END,
	MATCH_LOSS,
	ZONE_LEAVE
}
