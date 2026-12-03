package com.aionemu.gameserver.skillengine.model;

import javax.xml.bind.annotation.XmlEnum;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Team & Durak
 */
@XmlType(name = "HitType")
@XmlEnum
public enum HitType {
	EVERYHIT,
	NMLATK,
	MAHIT,
	PHHIT,
	FEAR,
	SKILL,
	BACKATK,
	DODGEHIT,
	PARRYHIT,
	BLOCKHIT,
	RESISTHIT,
	BLOCK_OR_RESIST,
	PARRY_OR_RESIST,
	CRITICAL
}
