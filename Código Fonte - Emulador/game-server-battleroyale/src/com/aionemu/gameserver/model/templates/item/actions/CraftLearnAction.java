package com.aionemu.gameserver.model.templates.item.actions;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.gameobjects.player.Player;

/**
 * Inert JAXB action binding retained for item_templates.xml compatibility.
 * Crafting/recipe learning is removed in Battle Royale GameServer.
 *
 * @author Lost Academy Team & Durak
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "CraftLearnAction")
public class CraftLearnAction extends AbstractItemAction {

	@XmlAttribute
	protected int recipeid;

	@Override
	public void act(Player player, Item parentItem, Item targetItem, Object... params) {
	}

	@Override
	public boolean canAct(Player player, Item parentItem, Item targetItem, Object... params) {
		return false;
	}

	public int getRecipeId() {
		return recipeid;
	}
}
