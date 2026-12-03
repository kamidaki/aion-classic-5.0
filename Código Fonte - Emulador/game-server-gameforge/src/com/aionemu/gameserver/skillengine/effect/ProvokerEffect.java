package com.aionemu.gameserver.skillengine.effect;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.commons.utils.Rnd;
import com.aionemu.gameserver.controllers.attack.AttackStatus;
import com.aionemu.gameserver.controllers.observer.ActionObserver;
import com.aionemu.gameserver.controllers.observer.ObserverType;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.skillengine.SkillEngine;
import com.aionemu.gameserver.skillengine.model.Effect;
import com.aionemu.gameserver.skillengine.model.HitType;
import com.aionemu.gameserver.skillengine.model.ProvokeTarget;
import com.aionemu.gameserver.skillengine.model.SkillTemplate;
import com.aionemu.gameserver.skillengine.model.SkillType;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.PositionUtil;

/**
 * @author Lost Academy Team & Durak
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "ProvokerEffect")
public class ProvokerEffect extends ShieldEffect {

	@XmlAttribute(name = "provoke_target")
	protected ProvokeTarget provokeTarget;
	@XmlAttribute(name = "skill_id")
	protected int skillId;

	@Override
	public void applyEffect(Effect effect) {
		effect.addToEffectedController();
	}

	@Override
	public void startEffect(Effect effect) {
		Creature bearer = effect.getEffected();
		if (bearer == null)
			return;
		ObserverType observerType;
		if (hitType == HitType.NMLATK || hitType == HitType.BACKATK || hitType == HitType.CRITICAL) {
			observerType = ObserverType.ATTACK;
		} else if (hitType == HitType.EVERYHIT || hitType == null) {
			observerType = ObserverType.ATTACK_DEFEND;
		} else {
			observerType = ObserverType.ATTACKED;
		}
		effect.addObserver(bearer, new ActionObserver(observerType) {

			@Override
			public void attack(Creature attacked, int attackSkillId) {
				tryApplyEffect(attacked, attackSkillId, null, bearer);
			}

			@Override
			public void attack(Creature attacked, int attackSkillId, AttackStatus status) {
				tryApplyEffect(attacked, attackSkillId, status, bearer);
			}

			@Override
			public void attacked(Creature attacker, int attackSkillId) {
				tryApplyEffect(attacker, attackSkillId, null, bearer);
			}

			@Override
			public void attacked(Creature attacker, int attackSkillId, AttackStatus status) {
				tryApplyEffect(attacker, attackSkillId, status, bearer);
			}

			private void tryApplyEffect(Creature target, int attackSkillId, AttackStatus status, Creature effector) {
				SkillTemplate provoked = DataManager.SKILL_DATA.getSkillTemplate(skillId);
				if (provoked == null)
					return;
				if (shouldApply(effector, target, attackSkillId, status, effect.getSkillId(), provoked)) {
					if (effector instanceof Player player) {
						PacketSendUtility.sendPacket(player,
							SM_SYSTEM_MESSAGE.STR_SKILL_PROC_EFFECT_OCCURRED(provoked.getL10n()));
					}
					Creature provokeTargetCreature = getProvokeTarget(effector, target);
					if (provokeTargetCreature != null)
						SkillEngine.getInstance().applyEffectDirectly(skillId, effector, provokeTargetCreature);
				}
			}
		});
	}

	private boolean shouldApply(Creature effector, Creature target, int attackSkillId, AttackStatus status, int ownerSkillId, SkillTemplate provoked) {
		if (provokeTarget == ProvokeTarget.OPPONENT && target == effector)
			return false;
		// target_race_restriction do proc (5.0): as passivas do Moreth só disparam contra Drakan, Lizardman e Naga
		if (!provoked.canTargetRace(provokeTarget == ProvokeTarget.ME ? effector : target))
			return false;
		if (radius > 0 && !PositionUtil.isInRange(effector, target, radius, false))
			return false;
		if (hitType == HitType.DODGEHIT && (status == null || AttackStatus.getBaseStatus(status) != AttackStatus.DODGE))
			return false;
		if (hitType == HitType.PARRYHIT && (status == null || AttackStatus.getBaseStatus(status) != AttackStatus.PARRY))
			return false;
		if (hitType == HitType.BLOCKHIT && (status == null || AttackStatus.getBaseStatus(status) != AttackStatus.BLOCK))
			return false;
		if (hitType == HitType.RESISTHIT && (status == null || AttackStatus.getBaseStatus(status) != AttackStatus.RESIST))
			return false;
		if (hitType == HitType.BLOCK_OR_RESIST
			&& (status == null || (AttackStatus.getBaseStatus(status) != AttackStatus.BLOCK && AttackStatus.getBaseStatus(status) != AttackStatus.RESIST)))
			return false;
		if (hitType == HitType.PARRY_OR_RESIST
			&& (status == null || (AttackStatus.getBaseStatus(status) != AttackStatus.PARRY && AttackStatus.getBaseStatus(status) != AttackStatus.RESIST)))
			return false;
		if (hitType == HitType.CRITICAL) {
			if (attackSkillId == 0)
				return false;
			if (effector instanceof Player player) {
				if (skillId == 9185 && (player.getSkillList().isSkillPresent(4203) || player.getSkillList().isSkillPresent(4204)))
					return false;
				if (skillId == 9187 && player.getSkillList().isSkillPresent(4204))
					return false;
			}
			if (effector.getEffectController().hasAbnormalEffect(9186) || effector.getEffectController().hasAbnormalEffect(9188) || effector.getEffectController().hasAbnormalEffect(9190))
				return false;
			boolean isCrit = status != null && status.isCritical();
			boolean isShockImmune = false;
			if (target != null) {
				var skillTemplate = DataManager.SKILL_DATA.getSkillTemplate(attackSkillId);
				if (skillTemplate != null && hasShockEffect(skillTemplate)) {
					var ec = target.getEffectController();
					isShockImmune = ec.isAbnormalSet(AbnormalState.STUN) || ec.isAbnormalSet(AbnormalState.STUMBLE)
						|| ec.isAbnormalSet(AbnormalState.SPIN) || ec.isAbnormalSet(AbnormalState.OPENAERIAL)
						|| ec.isAbnormalSet(AbnormalState.STAGGER) || ec.isAbnormalSet(AbnormalState.SANCTUARY);
					if (target instanceof com.aionemu.gameserver.model.gameobjects.Npc npc) {
						isShockImmune = isShockImmune || npc.isBoss() || npc.hasStatic();
					}
				}
			}
			if (!isCrit && !isShockImmune)
				return false;
		}
		// hittypeprob2 = effectN_reserved_cond1_prob2 do cliente, em por mil (Ariel Ring: 500 = 50%, 6 = 0,6%)
		int effectiveProb = hitTypeProb + com.aionemu.gameserver.skillengine.model.SkillBoosterService.getCondProbBonusPermille(effector, ownerSkillId, position);
		float chance = effectiveProb / 10f;
		if (Rnd.chance() >= chance)
			return false;
		if (hitType == null || hitType == HitType.EVERYHIT || hitType == HitType.CRITICAL)
			return true;
		return switch (hitType) {
			case NMLATK -> attackSkillId == 0;
			case PHHIT -> attackSkillId == 0 || (DataManager.SKILL_DATA.getSkillTemplate(attackSkillId) != null && DataManager.SKILL_DATA.getSkillTemplate(attackSkillId).getType() == SkillType.PHYSICAL);
			case MAHIT -> attackSkillId != 0 && DataManager.SKILL_DATA.getSkillTemplate(attackSkillId) != null && DataManager.SKILL_DATA.getSkillTemplate(attackSkillId).getType() == SkillType.MAGICAL;
			case BACKATK -> PositionUtil.isBehind(effector, target);
			case DODGEHIT, PARRYHIT, BLOCKHIT, RESISTHIT, BLOCK_OR_RESIST, PARRY_OR_RESIST -> true;
			default -> true;
		};
	}

	private static boolean hasShockEffect(com.aionemu.gameserver.skillengine.model.SkillTemplate st) {
		if (st.getEffects() != null && st.getEffects().getEffects() != null) {
			for (EffectTemplate et : st.getEffects().getEffects()) {
				if (et instanceof StunEffect || et instanceof StumbleEffect || et instanceof SpinEffect || et instanceof OpenAerialEffect || et instanceof ParalyzeEffect || et instanceof StaggerEffect) {
					return true;
				}
			}
		}
		return false;
	}

	private Creature getProvokeTarget(Creature effector, Creature target) {
		if (provokeTarget == null)
			return target;
		return switch (provokeTarget) {
			case ME -> effector;
			case OPPONENT -> target;
		};
	}

	@Override
	public void endEffect(Effect effect) {
	}
}
