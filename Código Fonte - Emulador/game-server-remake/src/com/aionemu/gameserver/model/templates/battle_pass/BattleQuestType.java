package com.aionemu.gameserver.model.templates.battle_pass;

import javax.xml.bind.annotation.XmlEnum;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlType(name = "BattleQuestType")
@XmlEnum
public enum BattleQuestType {
	DAILY(1),
	WEEKLY(2),
	SEASON(3);

	private final int value;

	BattleQuestType(int value) {
		this.value = value;
	}

	public int getValue() {
		return value;
	}

	public int getClientPeriod() {
		return value;
	}

	public static BattleQuestType getAchievementTypeByString(String fieldName) {
		if (fieldName == null) {
			return null;
		}
		for (BattleQuestType at : values()) {
			if (at.name().equalsIgnoreCase(fieldName.trim())) {
				return at;
			}
		}
		return null;
	}

	public static BattleQuestType getPlayerClassById(int classId) {
		for (BattleQuestType pc : values()) {
			if (pc.getValue() == classId) {
				return pc;
			}
		}
		throw new IllegalArgumentException("There is no BattleQuestType with id " + classId);
	}
}
