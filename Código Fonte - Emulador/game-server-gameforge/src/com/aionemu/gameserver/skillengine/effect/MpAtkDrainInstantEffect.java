package com.aionemu.gameserver.skillengine.effect;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ATTACK_STATUS.LOG;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ATTACK_STATUS.TYPE;
import com.aionemu.gameserver.skillengine.model.Effect;
import com.aionemu.gameserver.skillengine.model.EffectReserved;
import com.aionemu.gameserver.skillengine.model.EffectReserved.ResourceType;

/**
 * Classic 5.0 {@code MPATKDrain_Instant}: reduces target MP and optionally restores a percentage of drained MP to the caster.
 *
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "MpAtkDrainInstantEffect")
public class MpAtkDrainInstantEffect extends EffectTemplate {

	@XmlAttribute
	protected boolean percent;
	@XmlAttribute(name = "mp_percent")
	protected int mpPercent = 100;

	@Override
	public void calculate(Effect effect) {
		Creature effected = effect.getEffected();
		if (effected == null || effected.getLifeStats() == null)
			return;
		if (!super.calculate(effect, null, null, element))
			return;
		int maxMP = effected.getLifeStats().getMaxMp();
		int baseVal = calculateBaseValue(effect);
		int newValue = percent ? (int) ((long) maxMP * baseVal / 100) : baseVal;

		effect.setReserveds(new EffectReserved(position, newValue, ResourceType.MP, true), false);
	}

	@Override
	public void applyEffect(Effect effect) {
		int mpDamage = effect.getReserveds(position).getValue();
		Creature effected = effect.getEffected();
		Creature effector = effect.getEffector();
		if (effected == null || effected.isDead() || effected.getLifeStats() == null || mpDamage <= 0)
			return;
		int beforeMp = effected.getLifeStats().getCurrentMp();
		int afterMp = effected.getLifeStats().reduceMp(TYPE.DAMAGE_MP, mpDamage, effect.getSkillId(), LOG.MPATTACK);
		int actualDrained = Math.max(0, beforeMp - afterMp);
		if (mpPercent > 0 && actualDrained > 0 && effector != null && effector.getLifeStats() != null && !effector.isDead()) {
			int restore = (int) ((long) actualDrained * mpPercent / 100);
			if (restore > 0)
				effector.getLifeStats().increaseMp(TYPE.MP, restore, effect.getSkillId(), LOG.SPELLATKDRAININSTANT);
		}
	}
}
