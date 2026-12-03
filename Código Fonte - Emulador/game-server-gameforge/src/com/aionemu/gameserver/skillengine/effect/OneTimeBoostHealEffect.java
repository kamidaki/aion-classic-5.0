package com.aionemu.gameserver.skillengine.effect;

import java.util.concurrent.atomic.AtomicInteger;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.controllers.observer.ActionObserver;
import com.aionemu.gameserver.controllers.observer.ObserverType;
import com.aionemu.gameserver.skillengine.model.Effect;
import com.aionemu.gameserver.skillengine.model.Skill;
import com.aionemu.gameserver.utils.ThreadPoolManager;

/**
 * @author Lost Academy Team & Durak
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "OneTimeBoostHealEffect")
public class OneTimeBoostHealEffect extends BufEffect {

	@XmlAttribute
	protected int count;

	public int getCount() {
		return count;
	}

	@Override
	public void startEffect(final Effect effect) {
		super.startEffect(effect);
		if (count > 0 && count < 255) {
			final AtomicInteger usedCount = new AtomicInteger(0);
			effect.addObserver(effect.getEffected(), new ActionObserver(ObserverType.ENDSKILLCAST) {

				@Override
				public void endSkillCast(Skill skill) {
					if (skill == null || skill.getSkillId() == effect.getSkillId() || skill.getSkillTemplate() == null
						|| skill.getSkillTemplate().getEffects() == null)
						return;
					boolean hasHpHeal = false;
					boolean hasCastedHot = false;
					for (EffectTemplate et : skill.getSkillTemplate().getEffects().getEffects()) {
						if (et instanceof HealInstantEffect || et instanceof ProcHealInstantEffect
							|| et instanceof CaseHealEffect || et instanceof ConvertHealEffect) {
							hasHpHeal = true;
						} else if (et instanceof HealEffect) {
							hasHpHeal = true;
							hasCastedHot = true;
						}
					}
					if (hasHpHeal && usedCount.incrementAndGet() >= count) {
						// Casted HoTs calculate heal value inside startEffect() after hitTime; defer removal so they receive the boost.
						if (hasCastedHot && !skill.isInstantSkill() && skill.getHitTime() > 0) {
							ThreadPoolManager.getInstance().schedule(effect::endEffect, skill.getHitTime() + 50L);
						} else {
							effect.endEffect();
						}
					}
				}
			});
		}
	}

}
