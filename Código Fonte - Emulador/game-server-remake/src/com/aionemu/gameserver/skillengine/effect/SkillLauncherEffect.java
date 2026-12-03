package com.aionemu.gameserver.skillengine.effect;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.commons.utils.Rnd;
import com.aionemu.gameserver.skillengine.SkillEngine;
import com.aionemu.gameserver.skillengine.model.Effect;

/**
 * @author Lost Academy Team & Durak
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "SkillLauncherEffect")
public class SkillLauncherEffect extends EffectTemplate {

	@XmlAttribute(name = "skill_id")
	protected int skillId;
	@XmlAttribute
	protected int prob = 100;
	@XmlAttribute(name = "prob_permille")
	protected int probPermille = -1;

	public int getProbPermille() {
		return probPermille;
	}

	@Override
	public void applyEffect(Effect effect) {
		SkillEngine.getInstance().applyEffect(skillId, effect.getEffector(), effect.getEffected());
	}

	@Override
	public void calculate(Effect effect) {
		int boosterPermille = com.aionemu.gameserver.skillengine.model.SkillBoosterService.getCondProbBonusPermille(
			effect.getEffector(), effect.getSkillId(), position);
		if (probPermille >= 0) {
			float chance = (probPermille + boosterPermille) / 10f;
			if (chance <= 0f || (chance < 100f && Rnd.chance() >= chance))
				return;
		} else {
			float chance = prob + (boosterPermille / 10f);
			if (chance <= 0f || (chance < 100f && Rnd.chance() >= chance))
				return;
		}
		super.calculate(effect, null, null);
	}
}
