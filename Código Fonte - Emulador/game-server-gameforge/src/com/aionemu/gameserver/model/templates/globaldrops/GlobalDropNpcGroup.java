package com.aionemu.gameserver.model.templates.globaldrops;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.model.templates.npc.GroupDropType;

/**
 * @author Lost Academy Group
 */

@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "GlobalDropNpcGroup")
public class GlobalDropNpcGroup {

	@XmlAttribute(name = "group", required = true)
	protected GroupDropType group;

	public GroupDropType getGroup() {
		return group;
	}
}
