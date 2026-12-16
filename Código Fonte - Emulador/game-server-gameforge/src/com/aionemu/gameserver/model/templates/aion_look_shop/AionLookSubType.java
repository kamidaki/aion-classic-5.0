package com.aionemu.gameserver.model.templates.aion_look_shop;

import javax.xml.bind.annotation.XmlEnum;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlType(name = "AionLookSubType")
@XmlEnum
public enum AionLookSubType {
	SKIN,
	FASHION,
	WINGS,
	STIGMA,
	CANDY,
	PET,
	FOOD,
	SCROLL;

	public boolean isCosmetic() {
		return this == SKIN || this == FASHION || this == WINGS;
	}

	public static AionLookSubType fromString(String value) {
		if (value == null || value.isBlank()) {
			return SKIN;
		}
		try {
			return AionLookSubType.valueOf(value.trim().toUpperCase());
		} catch (IllegalArgumentException e) {
			return SKIN;
		}
	}
}
