package com.aionemu.gameserver.skillengine.model;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.dataholders.SkillBoosterData;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.stats.calc.Stat2;
import com.aionemu.gameserver.skillengine.effect.DashEffect;
import com.aionemu.gameserver.skillengine.effect.EffectTemplate;
import com.aionemu.gameserver.skillengine.effect.ProcAtkInstantEffect;
import com.aionemu.gameserver.skillengine.effect.ProcHealInstantEffect;
import com.aionemu.gameserver.skillengine.effect.SkillAttackInstantEffect;
import com.aionemu.gameserver.skillengine.effect.SpellAtkDrainInstantEffect;
import com.aionemu.gameserver.skillengine.effect.SpellAttackInstantEffect;
import com.aionemu.gameserver.skillengine.model.SkillBoosterTemplate.BaseStat;
import com.aionemu.gameserver.skillengine.model.SkillBoosterTemplate.EffectType;
import com.aionemu.gameserver.utils.stats.CalculationType;

/**
 * Evaluates Classic 5.0 SkillBooster rules (Soul Reaper PhyAttack <-> MagicalSkillBoost hybrid scaling).
 *
 * @author Lost Academy Group
 */
public final class SkillBoosterService {

	private SkillBoosterService() {
	}

	public static int getBonus(Creature effector, int skillId, EffectType effectType) {
		if (effector == null || effector.getGameStats() == null)
			return 0;
		SkillBoosterData data = DataManager.SKILL_BOOSTER_DATA;
		if (data == null)
			return 0;
		SkillBoosterTemplate[] boosters = data.getBoostersArrayForSkill(skillId);
		if (boosters == null || boosters.length == 0)
			return 0;
		int total = 0;
		for (SkillBoosterTemplate booster : boosters) {
			if (booster.getApplicationEffect() != effectType)
				continue;
			int statValue = getBaseStatValue(effector, booster.getBaseStat());
			total += booster.computeBonus(statValue);
		}
		return total;
	}

	public static int getDamageBonus(Creature effector, int skillId, EffectTemplate template) {
		EffectType type = mapDamageEffectType(template);
		return type == null ? 0 : getBonus(effector, skillId, type);
	}

	public static int getHealBonus(Creature effector, int skillId, EffectTemplate template) {
		if (template instanceof ProcHealInstantEffect)
			return getBonus(effector, skillId, EffectType.PROC_HEAL_INSTANT);
		return 0;
	}

	public static int getCooldownReductionDeciseconds(Creature effector, int skillId) {
		int ms = getBonus(effector, skillId, EffectType.DELAY_TIME);
		return ms / 100;
	}

	public static int getDurationBonusMs(Creature effector, int skillId, int position) {
		return switch (position) {
			case 1 -> getBonus(effector, skillId, EffectType.EFFECT1_REMAIN);
			case 2 -> getBonus(effector, skillId, EffectType.EFFECT2_REMAIN);
			default -> 0;
		};
	}

	public static int getCondProbBonusPermille(Creature effector, int skillId, int position) {
		return switch (position) {
			case 1 -> getBonus(effector, skillId, EffectType.EFFECT1_COND_PROB);
			case 3 -> getBonus(effector, skillId, EffectType.EFFECT3_COND_PROB);
			case 4 -> getBonus(effector, skillId, EffectType.EFFECT4_COND_PROB);
			default -> 0;
		};
	}

	private static EffectType mapDamageEffectType(EffectTemplate template) {
		if (template instanceof DashEffect)
			return EffectType.DASH_ATK;
		if (template instanceof SkillAttackInstantEffect)
			return EffectType.SKILL_ATK_INSTANT;
		if (template instanceof SpellAtkDrainInstantEffect)
			return EffectType.SPELL_ATK_DRAIN_INSTANT;
		if (template instanceof SpellAttackInstantEffect)
			return EffectType.SPELL_ATK_INSTANT;
		if (template instanceof ProcAtkInstantEffect)
			return EffectType.PROC_ATK_INSTANT;
		return null;
	}

	private static int getBaseStatValue(Creature effector, BaseStat baseStat) {
		if (baseStat == null || effector.getGameStats() == null)
			return 0;
		return switch (baseStat) {
			case PHY_ATTACK -> {
				// Use CalculationType.DISPLAY for deterministic display PAtk (avoid min..max weapon roll desync between cooldown and packets)
				Stat2 stat = effector.getGameStats().getMainHandPAttack(CalculationType.DISPLAY);
				yield stat != null ? stat.getCurrent() : 0;
			}
			case MAGICAL_SKILL_BOOST -> {
				Stat2 stat = effector.getGameStats().getMBoost();
				yield stat != null ? stat.getCurrent() : 0;
			}
		};
	}
}
