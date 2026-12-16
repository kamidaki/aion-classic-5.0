package com.aionemu.gameserver.dataholders.loadingutils.adapters;

import javax.xml.bind.annotation.XmlElement;

/**
 * @author Lost Academy Group
 */
public class NpcEquipmentList {

	@XmlElement(name = "item")
	public int[] items;

}
