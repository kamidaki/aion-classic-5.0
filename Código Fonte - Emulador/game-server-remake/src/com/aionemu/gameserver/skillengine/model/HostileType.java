package com.aionemu.gameserver.skillengine.model;

import javax.xml.bind.annotation.XmlEnum;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlType(name = "HostileType")
@XmlEnum
public enum HostileType {
    NONE,
    DIRECT,
    INDIRECT
}
