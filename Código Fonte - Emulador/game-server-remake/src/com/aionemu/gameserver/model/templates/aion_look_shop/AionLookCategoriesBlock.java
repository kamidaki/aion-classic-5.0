package com.aionemu.gameserver.model.templates.aion_look_shop;

import java.util.Collections;
import java.util.List;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "AionLookCategoriesBlock")
public class AionLookCategoriesBlock {

	@XmlElement(name = "category")
	private List<AionLookCategoryTemplate> categories;

	public List<AionLookCategoryTemplate> getCategories() {
		return categories != null ? categories : Collections.emptyList();
	}
}
