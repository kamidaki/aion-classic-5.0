package com.aionemu.gameserver.model.templates.aion_look_shop;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "AionLookGoodsTemplate")
public class AionLookGoodsTemplate {

	@XmlAttribute(name = "id", required = true)
	private int id;

	@XmlAttribute(name = "item_id", required = true)
	private int itemId;

	@XmlAttribute(name = "item_count")
	private int itemCount = 1;

	@XmlAttribute(name = "price", required = true)
	private int price;

	@XmlAttribute(name = "label")
	private int label = 0;

	@XmlAttribute(name = "race")
	private String race = "ALL";

	@XmlAttribute(name = "gender")
	private String gender = "ALL";

	@XmlAttribute(name = "player_class")
	private String playerClass = "ALL";

	@XmlAttribute(name = "display_name")
	private String displayName = "";

	@XmlAttribute(name = "visible")
	private boolean visible = true;

	public int getId() { return id; }
	public int getItemId() { return itemId; }
	public int getItemCount() { return Math.max(1, itemCount); }
	public int getPrice() { return Math.max(0, price); }
	public int getLabel() { return label; }
	public String getRace() { return race != null ? race : "ALL"; }
	public String getGender() { return gender != null ? gender : "ALL"; }
	public String getPlayerClass() { return playerClass != null ? playerClass : "ALL"; }
	public String getDisplayName() { return displayName != null ? displayName : ""; }
	public boolean isVisible() { return visible; }
}
