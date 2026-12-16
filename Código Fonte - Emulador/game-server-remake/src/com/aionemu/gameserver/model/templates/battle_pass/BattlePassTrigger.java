package com.aionemu.gameserver.model.templates.battle_pass;

import javax.xml.bind.annotation.XmlEnum;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlType(name = "BattlePassTrigger")
@XmlEnum
public enum BattlePassTrigger {
	PVP_KILL,
	PVE_KILL,
	DAMAGE_DEALT,
	DAMAGE_TAKEN,
	ITEM_ACQUIRE,
	EQUIP_SKIN,
	NPC_BUY,
	CRAFT,
	GATHER,
	QUEST_COMPLETE,
	ZONE_ENTER,
	INSTANCE_ENTER,
	TIME_TICK,
	CHEST_OPEN,
	BR_PHASE_SURVIVE,
	BR_MATCH_END
}
