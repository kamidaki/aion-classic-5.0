package com.aionemu.gameserver.skillengine.condition;

import java.util.List;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.items.ItemSlot;
import com.aionemu.gameserver.model.items.NpcEquippedGear;
import com.aionemu.gameserver.model.stats.calc.Stat2;
import com.aionemu.gameserver.model.stats.calc.functions.IStatFunction;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.model.templates.item.enums.ItemGroup;
import com.aionemu.gameserver.model.templates.npc.NpcTemplate;
import com.aionemu.gameserver.skillengine.model.Skill;
import com.aionemu.gameserver.skillengine.model.Skill.SkillMethod;

/**
 * @author Lost Academy Team & Durak
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "WeaponCondition")
public class WeaponCondition extends Condition {

	@XmlAttribute(name = "weapon")
	private List<ItemGroup> itemGroups;

	@Override
	public boolean validate(Skill env) {
		if (env.getSkillMethod() != SkillMethod.CAST)
			return true;

		return isValidWeapon(env.getEffector(), true);
	}

	@Override
	public boolean validate(Stat2 stat, IStatFunction statFunction) {
		return isValidWeapon(stat.getOwner(), false);
	}

	/**
	 * Resolves the effective weapon/shield template for a slot, mirroring Classic 5.0 {@code Game.dll}
	 * ({@code 0x1802855A0 -> 0x180286650}): when a panel polymorph ({@code panelId > 0}) is active and
	 * the polymorph NPC defines {@code visible_equipments}, skill weapon checks use the polymorph NPC's
	 * equipment rather than the player's underlying inventory slot.
	 */
	public static ItemTemplate resolveEffectiveEquipment(Player player, ItemSlot slot) {
		if (player.getTransformModel().isActive() && player.getTransformModel().getPanelId() > 0 && DataManager.NPC_DATA != null) {
			NpcTemplate npcTemplate = DataManager.NPC_DATA.getNpcTemplate(player.getTransformModel().getModelId());
			NpcEquippedGear npcGear = npcTemplate != null ? npcTemplate.getEquipment() : null;
			if (npcGear != null) {
				return npcGear.getItem(slot);
			}
		}
		if (slot == ItemSlot.MAIN_HAND) {
			Item main = player.getEquipment().getMainHandWeapon();
			return main != null ? main.getItemTemplate() : null;
		}
		if (slot == ItemSlot.SUB_HAND) {
			Item sub = player.getEquipment().getOffHandWeapon();
			return sub != null ? sub.getItemTemplate() : null;
		}
		return null;
	}

	private boolean isValidWeapon(Creature creature, boolean honorPanelPolymorph) {
		if (creature instanceof Player player) {
			ItemGroup mainHand;
			if (honorPanelPolymorph) {
				ItemTemplate mainTpl = resolveEffectiveEquipment(player, ItemSlot.MAIN_HAND);
				mainHand = mainTpl != null ? mainTpl.getItemGroup() : null;
			} else {
				mainHand = player.getEquipment().getMainHandWeaponType();
			}
			if (mainHand == null)
				return false;
			if (itemGroups.contains(mainHand))
				return true;
			if (mainHand == ItemGroup.GUN && itemGroups.contains(ItemGroup.GUN_1H))
				return true;
			if (mainHand == ItemGroup.GUN_1H && itemGroups.contains(ItemGroup.GUN))
				return true;
			return false;
		}
		// for npcs we don't validate weapon, though in templates they are present
		return true;
	}

}
