package com.aionemu.gameserver.skillengine.effect;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.skillengine.SkillEngine;
import com.aionemu.gameserver.skillengine.model.Effect;

/**
 * @author Lost Academy Team & Durak
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "DelayedSkillEffect")
public class DelayedSkillEffect extends EffectTemplate {

	@XmlAttribute(name = "skill_id")
	protected int skillId;

	@Override
	public void applyEffect(final Effect effect) {
		effect.addToEffectedController();
	}

	@Override
	public void endEffect(Effect effect) {
		super.endEffect(effect);
		if (effect.isEndedByTime() && effect.getEffected() != null && !effect.getEffected().isDead() && effect.getEffected().isSpawned()
			&& effect.getEffector() != null && effect.getEffector().isSpawned()) {
			float tx = effect.getTargetX();
			float ty = effect.getTargetY();
			float tz = effect.getTargetZ();
			if (tx == 0f && ty == 0f && tz == 0f) {
				tx = effect.getEffected().getX();
				ty = effect.getEffected().getY();
				tz = effect.getEffected().getZ();
			}
			SkillEngine.getInstance().applyEffectsDirectly(skillId, effect.getEffector(), effect.getEffected(), tx, ty, tz);
		}
	}

	public int getSkillId() {
		return skillId;
	}
}
