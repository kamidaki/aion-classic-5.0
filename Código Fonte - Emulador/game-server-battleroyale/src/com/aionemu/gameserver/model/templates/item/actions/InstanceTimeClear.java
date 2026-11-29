package com.aionemu.gameserver.model.templates.item.actions;

import java.util.List;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.gameobjects.player.Player;

/**
 * Inert JAXB action binding retained for item_templates.xml compatibility.
 * Conventional instance cooltimes are removed in Battle Royale GameServer.
 *
 * @author Lost Academy Team & Durak
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "InstanceTimeClear")
public class InstanceTimeClear extends AbstractItemAction {

	@XmlAttribute(name = "sync_ids")
	private List<Integer> syncIds;
	@XmlAttribute(name = "recovery_instance_count")
	private int recoveryInstanceCount = 1;

	@Override
	public boolean canAct(Player player, Item parentItem, Item targetItem, Object... params) {
		return false;
	}

	@Override
	public void act(final Player player, final Item parentItem, Item targetItem, Object... params) {
	}
}
