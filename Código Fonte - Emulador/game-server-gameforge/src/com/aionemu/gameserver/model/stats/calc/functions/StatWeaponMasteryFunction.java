package com.aionemu.gameserver.model.stats.calc.functions;

import org.apache.commons.lang3.ArrayUtils;

import com.aionemu.commons.utils.Rnd;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.stats.calc.Stat2;
import com.aionemu.gameserver.model.stats.container.StatEnum;
import com.aionemu.gameserver.model.templates.item.enums.ItemGroup;
import com.aionemu.gameserver.utils.stats.CalculationType;

/**
 * @author Lost Academy Team & Durak
 */
public class StatWeaponMasteryFunction extends StatRateFunction {

	private final ItemGroup itemGroup;

	public StatWeaponMasteryFunction(ItemGroup itemGroup, StatEnum name, int value, boolean bonus) {
		super(name, value, bonus);
		this.itemGroup = itemGroup;
	}

	@Override
	public void apply(Stat2 stat, CalculationType... calculationTypes) {
		Player player = (Player) stat.getOwner();
		ItemGroup mainWeapon = player.getEquipment().getMainHandWeaponType();
		ItemGroup offHandWeapon = player.getEquipment().getOffHandWeaponType();
		switch (this.stat) {
			case MAIN_HAND_POWER:
				if (matchesWeapon(mainWeapon)) {
					applyTo(stat, calculationTypes);
				}
				break;
			case OFF_HAND_POWER:
				if (matchesWeapon(offHandWeapon))
					applyTo(stat, calculationTypes);
				break;
			default:
				if (matchesWeapon(mainWeapon))
					applyTo(stat, calculationTypes);
		}
	}

	private boolean matchesWeapon(ItemGroup equipped) {
		if (equipped == null)
			return false;
		if (equipped == itemGroup)
			return true;
		return (equipped == ItemGroup.GUN && itemGroup == ItemGroup.GUN_1H)
			|| (equipped == ItemGroup.GUN_1H && itemGroup == ItemGroup.GUN);
	}


	private void applyTo(Stat2 stat, CalculationType... calculationTypes) {
		if (isBonus()) {
			int bonusRate = getValue();
			if (ArrayUtils.contains(calculationTypes, CalculationType.SKILL) && ArrayUtils.contains(calculationTypes, CalculationType.DUAL_WIELD)) {
				bonusRate = Rnd.get(0, getValue());
			}
			stat.setFixedBonusRate(bonusRate / 100f);
		} else {
			// TODO: Check if calculations differ if its not a bonus type.
			stat.setBase(stat.getExactBaseWithoutBaseRate() * stat.calculatePercent(getValue()));
		}
	}
}
