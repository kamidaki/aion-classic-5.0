package com.aionemu.gameserver.skillengine.change;

import javax.xml.bind.annotation.XmlEnum;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlType(name = "Func")
@XmlEnum
public enum Func {
	ADD,
	PERCENT,
	REPLACE
}
