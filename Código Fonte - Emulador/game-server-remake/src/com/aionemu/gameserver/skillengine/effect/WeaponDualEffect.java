package com.aionemu.gameserver.skillengine.effect;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.skill.PlayerSkillEntry;
import com.aionemu.gameserver.skillengine.model.Effect;

/**
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "WeaponDualEffect")
public class WeaponDualEffect extends BufEffect {

	@Override
	public void startEffect(Effect effect) {
		if (effect.getEffected() instanceof Player p) {
			p.getGameStats().setSkillEfficiency(skillEfficiency / 100f);
			p.getGameStats().setMaxDamageChance(maxDamageChance + effect.getSkillLevel() * maxDamageDelta);
			p.getGameStats().setMinDamageRatio((value + effect.getSkillLevel() * delta) / 100f);
			p.getGameStats().updateStatsVisually();
		}
	}

	@Override
	public void endEffect(Effect effect) {
		if (effect.getEffected() instanceof Player p) {
			p.getGameStats().setSkillEfficiency(0);
			p.getGameStats().setMaxDamageChance(0);
			p.getGameStats().setMinDamageRatio(0);
			p.getGameStats().updateStatsVisually();
		}
		super.endEffect(effect);
	}

	public static final int[] DUAL_WIELD_SKILL_IDS = { 19, 360, 127, 128, 924 };

	public static boolean isDualWieldSkill(int skillId) {
		for (int id : DUAL_WIELD_SKILL_IDS) {
			if (id == skillId) {
				return true;
			}
		}
		if (DataManager.SKILL_DATA != null) {
			com.aionemu.gameserver.skillengine.model.SkillTemplate st = DataManager.SKILL_DATA.getSkillTemplate(skillId);
			if (st != null) {
				if (st.getEffects() != null && st.getEffects().hasAnyEffectType(EffectType.WEAPONDUAL)) {
					return true;
				}
				String stack = st.getStack();
				if (stack != null && stack.toUpperCase(java.util.Locale.ROOT).startsWith("P_EQUIP_DUAL_")) {
					return true;
				}
			}
		}
		return false;
	}

	public static boolean hasDualWieldEffect(Player player) {
		return hasDualWieldEffectExcluding(player, java.util.Collections.emptySet());
	}

	public static boolean hasDualWieldEffectExcluding(Player player, java.util.Set<Integer> excludedSkillIds) {
		if (player == null) {
			return false;
		}
		if (player.getSkillList() != null) {
			for (PlayerSkillEntry skillEntry : player.getSkillList().getAllSkills()) {
				int sid = skillEntry.getSkillId();
				if (excludedSkillIds != null && excludedSkillIds.contains(sid)) {
					continue;
				}
				if (isDualWieldSkill(sid)) {
					return true;
				}
			}
		}
		return (excludedSkillIds == null || excludedSkillIds.isEmpty())
			&& player.getGameStats() != null && player.getGameStats().getSkillEfficiency() != 0;
	}
}
