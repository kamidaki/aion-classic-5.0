package com.aionemu.gameserver.model.templates.battle_pass;

import javax.xml.bind.annotation.XmlEnum;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlType(name = "BattlePassDistinctKey")
@XmlEnum
public enum BattlePassDistinctKey {
	NONE,
	VICTIM_ID,
	REGION_NAME,
	MAP_ID,
	NPC_ID,
	ITEM_ID,
	CHEST_TIER,
	STORM_PHASE
}
