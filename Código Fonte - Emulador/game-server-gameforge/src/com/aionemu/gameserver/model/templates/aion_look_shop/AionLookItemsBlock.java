package com.aionemu.gameserver.model.templates.aion_look_shop;

import java.util.Collections;
import java.util.List;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "AionLookItemsBlock")
public class AionLookItemsBlock {

	@XmlAttribute(name = "category", required = true)
	private int category;

	@XmlAttribute(name = "sub_type", required = true)
	private AionLookSubType subType;

	@XmlElement(name = "goods")
	private List<AionLookGoodsTemplate> goods;

	public int getCategory() { return category; }
	public AionLookSubType getSubType() { return subType != null ? subType : AionLookSubType.SKIN; }

	public List<AionLookGoodsTemplate> getGoods() {
		return goods != null ? goods : Collections.emptyList();
	}
}
