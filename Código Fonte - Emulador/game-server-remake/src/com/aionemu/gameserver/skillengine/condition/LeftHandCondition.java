package com.aionemu.gameserver.skillengine.condition;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.items.ItemSlot;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.model.templates.item.LeftHandSlot;
import com.aionemu.gameserver.model.templates.item.enums.ItemSubType;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.skillengine.model.Skill;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * @author Lost Academy Team & Durak
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "LeftHandCondition")
public class LeftHandCondition extends Condition {

	@XmlAttribute(name = "type")
	private LeftHandSlot type;

	@Override
	public boolean validate(Skill env) {
		if (env.getEffector() instanceof Player player) {
			ItemTemplate offHand = WeaponCondition.resolveEffectiveEquipment(player, ItemSlot.SUB_HAND);
			switch (type) {
				case DUAL:
					ItemTemplate mainHand = WeaponCondition.resolveEffectiveEquipment(player, ItemSlot.MAIN_HAND);
					if ((offHand != null && offHand.isWeapon()) || (mainHand != null && mainHand.isTwoHandWeapon()))
						return true;
					else {
						PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_SKILL_NEED_DUAL_WEAPON());
						return false;
					}
				case SHIELD:
					if (offHand != null && offHand.getItemSubType() == ItemSubType.SHIELD)
						return true;
					else {
						PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_SKILL_NEED_SHIELD());
						return false;
					}
			}
		}
		return false;
	}
}
