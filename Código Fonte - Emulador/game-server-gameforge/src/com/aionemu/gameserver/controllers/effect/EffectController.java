package com.aionemu.gameserver.controllers.effect;

import java.util.*;
import java.util.concurrent.locks.StampedLock;
import java.util.function.Predicate;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.EmotionType;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.state.CreatureState;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ABNORMAL_EFFECT;
import com.aionemu.gameserver.network.aion.serverpackets.SM_EMOTION;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.skillengine.effect.*;
import com.aionemu.gameserver.skillengine.model.*;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * @author Lost Academy Team & Durak
 */
public class EffectController {

	private final Creature owner;
	private final StampedLock lock = new StampedLock();
	private volatile Map<String, Effect> passiveEffectMap = Collections.emptyMap();
	private final Map<String, Effect> abnormalEffectMap = new LinkedHashMap<>();
	private int abnormals;

	public EffectController(Creature owner) {
		this.owner = owner;
	}

	public Creature getOwner() {
		return owner;
	}

	public void addEffect(Effect nextEffect) {
		Map<String, Effect> mapToUpdate = getMapForEffect(nextEffect);

		boolean useEffectId = true;
		if (nextEffect.isPassive()) {
			Effect existingEffect;
			long stamp = lock.readLock();
			try {
				existingEffect = mapToUpdate.get(nextEffect.getStack());
			} finally {
				lock.unlockRead(stamp);
			}
			if (existingEffect != null && existingEffect.isPassive()) {
				// check stack level
				if (existingEffect.getSkillStackLvl() > nextEffect.getSkillStackLvl())
					return;

				// check skill level (when stack level same)
				if (existingEffect.getSkillStackLvl() == nextEffect.getSkillStackLvl() && existingEffect.getSkillLevel() > nextEffect.getSkillLevel())
					return;

				existingEffect.endEffect();
				useEffectId = false;
			}
		}

		if (isBlendingStack(nextEffect)) {
			Effect existingSameStack;
			long stamp = lock.readLock();
			try {
				existingSameStack = mapToUpdate.get(nextEffect.getStack());
			} finally {
				lock.unlockRead(stamp);
			}
			if (existingSameStack != null) {
				int nextStacks = Math.min(15, Math.max(nextEffect.getCarvedSignet(), existingSameStack.getCarvedSignet() + 1));
				nextEffect.setCarvedSignet(nextStacks);
			} else if (nextEffect.getCarvedSignet() <= 0) {
				nextEffect.setCarvedSignet(1);
			}
		}

		if (useEffectId) {
			// idea here is that effects with same effectId shouldn't stack, effect with higher basic lvl takes priority
			if (searchConflict(mapToUpdate, nextEffect)) {
				if (!nextEffect.isPassive() && nextEffect.getTargetSlot() != SkillTargetSlot.DEBUFF)
					nextEffect.setEffectResult(EffectResult.CONFLICT);
				return;
			}
		}
		endConflictedEffect(mapToUpdate, nextEffect);
		checkEffectCooldownId(nextEffect);

		// max 3 aura effects or 1 toggle skill in noshoweffects
		if (isNoShowToggle(nextEffect)) {
			int mts = nextEffect.getSkillSubType() == SkillSubType.CHANT ? 3 : 1;
			// Rangers & Riders are allowed to use 2 Toggle skills. There might be a pattern.
			if (nextEffect.getEffector() instanceof Player player && (player.getPlayerClass() == PlayerClass.RANGER
				)) {
				mts = 2;
			}
			List<Effect> filteredMap = nextEffect.getSkillSubType() == SkillSubType.CHANT ? getAuraEffects() : getNoShowToggleEffectsExceptAuras();
			if (filteredMap.size() >= mts)
				filteredMap.getFirst().endEffect();
		}

		// max 4 chants
		if (nextEffect.isChant()) {
			List<Effect> chants = filterEffects(abnormalEffectMap, e -> !isNoShowToggle(e) && e.isChant());
			if (chants.size() >= 4)
				chants.getFirst().endEffect();
		}
		put(mapToUpdate, nextEffect);

		nextEffect.startEffect();

		if (!nextEffect.isPassive())
			broadCastEffects(nextEffect);
	}

	protected final void put(Effect nextEffect) {
		put(getMapForEffect(nextEffect), nextEffect);
	}

	private void put(Map<String, Effect> mapToUpdate, Effect nextEffect) {
		Effect existing;
		long rStamp = lock.readLock();
		try {
			existing = mapToUpdate.get(nextEffect.getStack());
		} finally {
			lock.unlockRead(rStamp);
		}
		if (existing != null && existing != nextEffect) {
			existing.endEffect(false);
		}
		long stamp = lock.writeLock();
		try {
			mapToUpdate.put(nextEffect.getStack(), nextEffect);
		} finally {
			lock.unlockWrite(stamp);
		}
	}

	private void endConflictedEffect(Map<String, Effect> effectMap, Effect newEffect) {
		int conflictId = newEffect.getSkillTemplate().getConflictId();
		if (conflictId == 0)
			return;
		Effect effectToEnd = findFirstEffect(effectMap, effect -> effect.getSkillTemplate().getConflictId() == conflictId);
		if (effectToEnd != null)
			effectToEnd.endEffect();
	}

	private boolean searchConflict(Map<String, Effect> mapToUpdate, Effect nextEffect) {
		if (checkExtraEffect(mapToUpdate, nextEffect))
			return false;
		List<Effect> effectsToEnd = null;
		long stamp = lock.readLock();
		try {
			for (Effect effect : mapToUpdate.values()) {
				if (!canConflict(effect, nextEffect))
					continue;
				boolean conflicted = false;
				for (EffectTemplate et : effect.getEffectTemplates()) {
					if (et.getEffectId() == 0)
						continue;
					for (EffectTemplate et2 : nextEffect.getEffectTemplates()) {
						if (et2.getEffectId() == 0)
							continue;
						if ((et.getEffectId() == et2.getEffectId()) || (et instanceof SilenceEffect && et2 instanceof SilenceEffect)) {
							if (et.getBasicLvl() > et2.getBasicLvl()) {
								return true;
							}
							conflicted = true;
						}
					}
				}
				if (conflicted) {
					if (effectsToEnd == null)
						effectsToEnd = new ArrayList<>(2);
					effectsToEnd.add(effect);
				}
			}
		} finally {
			lock.unlockRead(stamp);
		}
		if (effectsToEnd != null) {
			for (Effect effectToEnd : effectsToEnd) {
				if (isBlendingStack(nextEffect)) {
					int nextStacks = Math.min(15, Math.max(nextEffect.getCarvedSignet(), effectToEnd.getCarvedSignet() + 1));
					nextEffect.setCarvedSignet(nextStacks);
				}
				effectToEnd.endEffect(effectToEnd.getTargetSlot() != nextEffect.getTargetSlot());
			}
		}
		return false;
	}

	private static boolean isBlendingStack(Effect effect) {
		if (effect == null || effect.getStack() == null)
			return false;
		return effect.getStack().startsWith("LU_BLENDE") || effect.getStack().startsWith("GU_ARCANEDISCHARGE");
	}

	/**
	 * @return True if {@code newEffectTemplate} is in conflict with another existing effect.
	 */
	public boolean isConflicting(Effect newEffect) {
		if (newEffect.isPassive() || newEffect.getTargetSlot() == SkillTargetSlot.DEBUFF)
			return false;
		Map<String, Effect> mapForEffect = getMapForEffect(newEffect.getSkillTemplate(), false);
		long stamp = lock.readLock();
		try {
			for (Effect currentEffect : mapForEffect.values()) {
				if (!canConflict(currentEffect, newEffect))
					continue;
				for (EffectTemplate newEffectTemplate : newEffect.getEffectTemplates()) {
					if (newEffectTemplate.getEffectId() == 0)
						continue;
					for (EffectTemplate currentEffectTemplate : currentEffect.getEffectTemplates()) {
						if (currentEffectTemplate.getEffectId() == 0)
							continue;
						if ((currentEffectTemplate.getEffectId() == newEffectTemplate.getEffectId())
							|| (currentEffectTemplate instanceof SilenceEffect && newEffectTemplate instanceof SilenceEffect)) {
							if (currentEffectTemplate.getBasicLvl() > newEffectTemplate.getBasicLvl() && !(currentEffectTemplate instanceof HideEffect)) {
								return true;
							}
						}
					}
				}
			}
		} finally {
			lock.unlockRead(stamp);
		}
		return false;
	}

	private static boolean canConflict(Effect e1, Effect e2) {
		if (e1.getTargetSlot() == e2.getTargetSlot())
			return true;
		if (!Collections.disjoint(e1.getPossibleConflictEffectTypes(), e2.getPossibleConflictEffectTypes()))
			return true; // a few effect types can even conflict on differing target slots (example: Barricade of Steel and Holy Shield)
		return false;
	}

	private boolean checkExtraEffect(Map<String, Effect> effectMap, Effect nextEffect) {
		if (nextEffect.isPassive() || nextEffect.getDispelCategory() != DispelCategoryType.EXTRA)
			return false;
		Effect extraEffect = findFirstEffect(effectMap, effect -> effect.getDispelCategory() == DispelCategoryType.EXTRA
			&& !effect.getSkillTemplate().getStack().startsWith("IDSEAL_BOSS_VRITRA_BUFF"));
		if (extraEffect != null) {
			extraEffect.endEffect();
			return true;
		}
		return false;
	}

	private List<Effect> getAuraEffects() {
		return filterEffects(abnormalEffectMap, effect -> isNoShowToggle(effect) && effect.getSkillSubType() == SkillSubType.CHANT);
	}

	private List<Effect> getNoShowToggleEffectsExceptAuras() {
		return filterEffects(abnormalEffectMap, effect -> isNoShowToggle(effect) && effect.getSkillSubType() != SkillSubType.CHANT);
	}

	private void checkEffectCooldownId(Effect effect) {
		if (effect.isPassive() || effect.getTargetSlot() == SkillTargetSlot.NOSHOW)
			return;
		int cdId = effect.getSkillTemplate().getCooldownId();
		if (cdId == 1)
			return;
		int size = 1;
		switch (cdId) {
			case 273: // Erosion & Flamecage
			case 353: // Lockdown & Dazing Severe Blow
				size = 2;
				break;
			case 6:
				size = 10;
				break;
		}
		List<Effect> effects = filterEffects(abnormalEffectMap,
			e -> !isNoShowToggle(e) && e.getTargetSlot() == effect.getTargetSlot() && e.getSkillTemplate().getCooldownId() == cdId);
		if (effects.size() >= size)
			effects.getFirst().endEffect();
		// archer buffs
		if (cdId >= 2020 && cdId <= 2030) {
			int count = 0;
			Effect toRemove = null;
			for (Effect eff : getAbnormalEffectsToShow()) {
				switch (eff.getSkillTemplate().getCooldownId()) {
					case 2020: // Dodging
					case 2022: // Focused Shots
					case 2024: // Aiming
					case 2026: // Bestial Fury
					case 2028: // Hunter's Eye
					case 2030: // Strong Shots
						if (toRemove == null)
							toRemove = eff;
						if (++count >= 2) {
							toRemove.endEffect();
							return;
						}
						break;
				}
			}
		}
	}

	private Map<String, Effect> getMapForEffect(Effect effect) {
		return getMapForEffect(effect.getSkillTemplate(), true);
	}

	private Map<String, Effect> getMapForEffect(SkillTemplate template, boolean initialize) {
		return template.isPassive() ? getPassiveEffectMap(initialize) : abnormalEffectMap;
	}

	private Map<String, Effect> getPassiveEffectMap(boolean initialize) {
		if (initialize && passiveEffectMap == Collections.EMPTY_MAP) {
			synchronized (this) {
				if (passiveEffectMap == Collections.EMPTY_MAP)
					passiveEffectMap = new LinkedHashMap<>();
			}
		}
		return passiveEffectMap;
	}

	public Effect getAbnormalEffect(String stack) {
		long stamp = lock.readLock();
		try {
			return abnormalEffectMap.get(stack);
		} finally {
			lock.unlockRead(stamp);
		}
	}

	public boolean hasAbnormalEffect(Predicate<Effect> predicate) {
		return findFirstEffect(abnormalEffectMap, predicate) != null;
	}

	public boolean hasAbnormalEffect(int skillId) {
		return hasAbnormalEffect(effect -> effect.getSkillId() == skillId);
	}

	public boolean isUnderNormalShield() {
		return hasAbnormalEffect(e -> (e.getShieldDefense() & ShieldType.NORMAL.getId()) == ShieldType.NORMAL.getId());
	}

	public void broadCastEffects(Effect effect) {
		int slot = SkillTargetSlot.FULLSLOTS;
		if (effect != null && effect.getTargetSlot() != null) {
			slot = effect.getTargetSlot() == SkillTargetSlot.NONE ? SkillTargetSlot.NOSHOW.getId() : effect.getTargetSlot().getId();
		}
		List<Effect> effects = getAbnormalEffectsToTargetSlot(slot);
		PacketSendUtility.broadcastPacket(getOwner(), new SM_ABNORMAL_EFFECT(getOwner(), abnormals, effects, slot, effect));
	}

	public void clearEffect(Effect effect, boolean broadCastEffects) {
		Map<String, Effect> effectMap = getMapForEffect(effect.getSkillTemplate(), false);
		long stamp = lock.writeLock();
		try {
			Effect oldEffect = effectMap.get(effect.getStack());
			if (oldEffect != null) {
				if (!oldEffect.equals(effect))
					return; // effect in map was already replaced by a newer one (e.g. when toggling many auras), so there's no need to re-broadcast
				effectMap.remove(effect.getStack());
			}
		} finally {
			lock.unlockWrite(stamp);
		}
		if (broadCastEffects)
			broadCastEffects(effect);
	}

	public Effect findBySkillId(int skillId) {
		SkillTemplate skillTemplate = DataManager.SKILL_DATA.getSkillTemplate(skillId);
		if (skillTemplate == null)
			throw new NullPointerException("Skill with ID " + skillId + " does not exist");
		return findFirstEffect(getMapForEffect(skillTemplate, false), effect -> effect.getSkillId() == skillId);
	}

	public void removeEffect(int skillId) {
		Effect effect = findBySkillId(skillId);
		if (effect != null)
			effect.endEffect();
	}

	public void removeHideEffects() {
		removeEffects(abnormalEffectMap, Effect::isHideEffect);
	}

	public void removePetOrderUnSummonEffects() {
		removeEffects(abnormalEffectMap, Effect::isPetOrderUnSummonEffect);
	}

	public void removeParalyzeEffects() {
		removeEffects(abnormalEffectMap, Effect::isParalyzeEffect);
	}

	public void removeStunEffects() {
		removeEffects(abnormalEffectMap, Effect::isStunEffect);
	}

	public void removeBlendingNoteEffects() {
		removeEffects(abnormalEffectMap, effect -> {
			String stack = effect.getStack();
			return stack != null && (stack.startsWith("LU_BLEND") || stack.startsWith("LU_BURSTE"));
		});
	}

	public void removeForteBlessEffects() {
		removeEffects(abnormalEffectMap, effect -> {
			String stack = effect.getStack();
			if (stack != null && (stack.startsWith("LU_FORTES_G") || stack.startsWith("LU_FORTEP_G") || stack.startsWith("LU_FORTES_AD") || stack.startsWith("LU_FORTEP_AD")))
				return true;
			return BoostContextSkillEffect.grants(effect, "LuminesBless");
		});
	}

	/**
	 * Removes Transform effects from owner. For more info see {@link TransformEffect} it doesn't remove Avatar transforms (TODO find out on retail)
	 */
	public void removeTransformEffects() {
		removeEffects(abnormalEffectMap, effect -> {
			for (EffectTemplate et : effect.getEffectTemplates()) {
				if (et instanceof TransformEffect && ((TransformEffect) et).getTransformType() != TransformType.AVATAR)
					return true;
			}
			return false;
		});
	}

	public void removeInstanceEffects() {
		removeEffects(abnormalEffectMap, effect -> {
			if (effect.getDispelCategory() == DispelCategoryType.NPC_BUFF)
				return true;
			for (EffectTemplate et : effect.getEffectTemplates()) {
				if (et instanceof TransformEffect te && te.getTransformType() == TransformType.FORM1)
					return true;
			}
			return false;
		});
	}

	private void removeEffects(Map<String, Effect> mapForEffect, Predicate<Effect> predicate) {
		for (Effect effect : filterEffects(mapForEffect, predicate))
			effect.endEffect();
	}

	private Effect findFirstEffect(Map<String, Effect> effectMap, Predicate<Effect> filter) {
		long stamp = lock.readLock();
		try {
			for (Effect effect : effectMap.values()) {
				if (filter.test(effect))
					return effect;
			}
		} finally {
			lock.unlockRead(stamp);
		}
		return null;
	}

	public List<Effect> getAllEffects() {
		long stamp = lock.readLock();
		try {
			List<Effect> effects = new ArrayList<>(abnormalEffectMap.values());
			effects.addAll(passiveEffectMap.values());
			return effects;
		} finally {
			lock.unlockRead(stamp);
		}
	}

	private List<Effect> filterEffects(Map<String, Effect> effectMap, Predicate<Effect> filter) {
		List<Effect> effects = new ArrayList<>();
		long stamp = lock.readLock();
		try {
			for (Effect effect : effectMap.values()) {
				if (filter.test(effect))
					effects.add(effect);
			}
		} finally {
			lock.unlockRead(stamp);
		}
		return effects;
	}

	/**
	 * Removes all effects by given dispel slot type
	 */
	public void removeByDispelSlotType(DispelSlotType dispelSlotType) {
		removeByDispelEffect(null, dispelSlotType, 255, 100, 100);
	}

	public boolean removeByEffectId(int effectId, int dispelLevel, int power) {
		return removeByEffectId(abnormalEffectMap, effectId, dispelLevel, power);
	}

	private boolean removeByEffectId(Map<String, Effect> effectMap, int effectId, int dispelLevel, int power) {
		Effect effectToEnd = findFirstEffect(effectMap,
			effect -> effect.getReqDispelLevel() <= dispelLevel && effect.containsEffectId(effectId) && removePower(effect, power));
		if (effectToEnd != null) {
			effectToEnd.endEffect();
			return true;
		} else {
			return false;
		}
	}

	public int removeByDispelEffect(EffectType effectType, DispelSlotType dispelSlotType, int count, int dispelLevel, int power) {
		return removeByDispelEffect(abnormalEffectMap, effectType, dispelSlotType, count, dispelLevel, power);
	}

	private int removeByDispelEffect(Map<String, Effect> effectMap, EffectType effectType, DispelSlotType dispelSlotType, int count, int dispelLevel,
		int power) {
		boolean isShockBreak = effectType == EffectType.STUN || effectType == EffectType.STUMBLE || effectType == EffectType.SPIN
			|| effectType == EffectType.OPENAERIAL || effectType == EffectType.STAGGER;
		List<Effect> effectsToEnd = new ArrayList<>();
		long stamp = lock.readLock();
		try {
			for (Effect effect : effectMap.values()) {
				// check count
				if (count <= 0)
					break;
				if (!isDispellable(effect))
					continue;
				if (!isShockBreak && effect.getDispelCategory() == DispelCategoryType.NEVER)
					continue;
				if (effectType != null) {
					if (!effect.getSkillTemplate().hasAnyEffect(effectType))
						continue;
					if (effectType.equals(EffectType.STUN) && effect.getSkillId() == 11904) { // avatar skill irremovable by Remove Shock TODO: logic
						continue;
					}
				}
				if (dispelSlotType != null) {
					if (effect.getTargetSlot() != SkillTargetSlot.of(dispelSlotType))
						continue;
				}
				// check dispel level
				if (effect.getReqDispelLevel() > dispelLevel)
					continue;

				if (removePower(effect, power)) {
					effectsToEnd.add(effect);
					count--;
				}
			}
		} finally {
			lock.unlockRead(stamp);
		}
		for (Effect effect : effectsToEnd)
			effect.endEffect();
		return count;
	}

	/**
	 * Calculates effects that will be removed and reduces their power. Used only in DispelBuffCounterAtkEffect
	 * 
	 * @return number of effects that will be removed
	 */
	public int calculateBuffsOrEffectorDebuffsToRemove(Effect effect, int count, int dispelLevel, int power) {
		int dispelledEffectCount = 0;
		long stamp = lock.readLock();
		try {
			for (Effect ef : abnormalEffectMap.values()) {
				if (count == 0)
					break;
				if (!isDispellable(ef))
					continue;
				DispelCategoryType dispelCat = ef.getDispelCategory();
				SkillTargetSlot targetSlot = ef.getSkillTemplate().getTargetSlot();

				if (targetSlot != SkillTargetSlot.BUFF && targetSlot != SkillTargetSlot.DEBUFF && dispelCat != DispelCategoryType.ALL)
					continue;

				// remove only debuffs of the effector
				if (targetSlot == SkillTargetSlot.DEBUFF && !effect.getEffector().equals(ef.getEffector()))
					continue;

				switch (dispelCat) {
					case ALL:
					case BUFF:// DispelBuffCounterAtkEffect
						if (ef.getReqDispelLevel() <= dispelLevel && removePower(ef, power)) {
							ef.setDesignatedDispelEffect(effect);
							dispelledEffectCount++;
							count--;
						}
						break;
				}
			}
		} finally {
			lock.unlockRead(stamp);
		}
		return dispelledEffectCount;
	}

	public void removeEffectByDispelCat(DispelCategoryType dispelCat, SkillTargetSlot targetSlot, int count, int dispelLevel, int power) {
		List<Effect> effectsToEnd = new ArrayList<>();
		boolean insufficientDispelPower = false;
		boolean insufficientDispelLevel = false;
		long stamp = lock.readLock();
		try {
			for (Effect effect : abnormalEffectMap.values()) {
				if (count == 0)
					break;
				if (!isDispellable(effect))
					continue;
				if (effect.getTargetSlot() != targetSlot)
					continue;

				boolean remove = false;
				switch (dispelCat) {
					case ALL:// DispelDebuffEffect
						if ((effect.getDispelCategory() == DispelCategoryType.ALL || effect.getDispelCategory() == DispelCategoryType.DEBUFF_MENTAL
							|| effect.getDispelCategory() == DispelCategoryType.DEBUFF_PHYSICAL) && effect.getReqDispelLevel() <= dispelLevel)
							remove = true;
						break;
					case DEBUFF_MENTAL:// DispelDebuffMentalEffect
						if ((effect.getDispelCategory() == DispelCategoryType.ALL || effect.getDispelCategory() == DispelCategoryType.DEBUFF_MENTAL)
							&& effect.getReqDispelLevel() <= dispelLevel)
							remove = true;
						break;
					case DEBUFF_PHYSICAL:// DispelDebuffPhysicalEffect
						if ((effect.getDispelCategory() == DispelCategoryType.ALL || effect.getDispelCategory() == DispelCategoryType.DEBUFF_PHYSICAL)
							&& effect.getReqDispelLevel() <= dispelLevel)
							remove = true;
						break;
					case BUFF:// DispelBuffEffect or DispelBuffCounterAtkEffect
						if (effect.getDispelCategory() == DispelCategoryType.BUFF && effect.getReqDispelLevel() <= dispelLevel)
							remove = true;
						break;
					case STUN:
						if (effect.getDispelCategory() == DispelCategoryType.STUN)
							remove = true;
						break;
					case NPC_BUFF:// DispelNpcBuff
						if (effect.getDispelCategory() == DispelCategoryType.NPC_BUFF)
							remove = true;
						break;
					case NPC_DEBUFF_PHYSICAL:// DispelNpcDebuff
						if (effect.getDispelCategory() == DispelCategoryType.NPC_DEBUFF_PHYSICAL)
							remove = true;
						break;
				}

				if (remove) {
					if (removePower(effect, power)) {
						effectsToEnd.add(effect);
						count--;
					} else if (owner instanceof Player) {
						insufficientDispelPower = true;
					}
				} else
					insufficientDispelLevel = true;
			}
		} finally {
			lock.unlockRead(stamp);
		}
		for (Effect effect : effectsToEnd) // end outside lock so broadcasting effects can't cause deadlocks
			effect.endEffect();
		if (owner instanceof Player) {
			if (insufficientDispelPower)
				PacketSendUtility.sendPacket((Player) owner, SM_SYSTEM_MESSAGE.STR_MSG_NOT_ENOUGH_DISPELCOUNT());
			if (insufficientDispelLevel)
				PacketSendUtility.sendPacket((Player) owner, SM_SYSTEM_MESSAGE.STR_MSG_NOT_ENOUGH_DISPELLEVEL());
		}
	}

	private boolean isNoShowToggle(Effect effect) {
		return effect.getTargetSlot() == SkillTargetSlot.NOSHOW && effect.isToggle();
	}

	private boolean isDispellable(Effect effect) {
		if (isNoShowToggle(effect))
			return false;
		if (effect.isSanctuaryEffect())
			return false;
		// skip effects that are about to be removed by another dispel effect
		if (effect.getDesignatedDispelEffect() != null)
			return false;
		// effects with duration 86400000 cant be dispelled
		// TODO recheck
		if (effect.getDuration() >= 86400000 && !isRemovableEffect(effect))
			return false;
		return true;
	}

	public void dispelBuffCounterAtkEffect(Effect effect) {
		List<Effect> effectsToEnd = filterEffects(abnormalEffectMap, e -> effect.equals(e.getDesignatedDispelEffect()));
		for (Effect ef : effectsToEnd) {
			ef.endEffect();
		}
	}

	// TODO this should be removed
	private boolean isRemovableEffect(Effect effect) {
		int skillId = effect.getSkillId();
		switch (skillId) {
			case 20941:
			case 20942:
			case 19370:
			case 19371:
			case 19372:
			case 20530:
			case 20531:
			case 19345:
			case 19346:
			case 21438:
			case 21121:
			case 21124:
				// TODO
				return true;
			default:
				return false;
		}
	}

	private boolean removePower(Effect effect, int power) {
		return effect.removePower(power) <= 0;
	}

	/**
	 * Removes all effects from controllers and ends them appropriately Passive effect will not be removed
	 */
	public void removeAllEffects() {
		removeAllEffects(false);
	}

	public void removeAllEffects(boolean logout) {
		List<Effect> effects;
		if (logout) { // remove all effects on logout
			effects = getAllEffects();
		} else {
			effects = filterEffects(abnormalEffectMap, this::canRemoveOnDie);
		}
		for (Effect effect : effects) // end outside lock so broadcasting effects can't cause deadlocks
			effect.endEffect(false);
		if (!logout)
			broadCastEffects(null);
	}

	protected boolean canRemoveOnDie(Effect effect) {
		return effect.canRemoveOnDie();
	}

	public boolean isUnderFear() {
		return isAbnormalSet(AbnormalState.FEAR);
	}

	public boolean isConfused() {
		return isAbnormalSet(AbnormalState.CONFUSE);
	}

	/**
	 * @return copy of abnormals list
	 */
	public List<Effect> getAbnormalEffects() {
		return filterEffects(abnormalEffectMap, e -> !isNoShowToggle(e));
	}

	/**
	 * @return list of displayable effects matching the given slot bitmask
	 */
	public List<Effect> getAbnormalEffectsToTargetSlot(final int slot) {
		return filterEffects(abnormalEffectMap, e -> {
			SkillTargetSlot ts = e.getTargetSlot();
			if (ts == null || ts == SkillTargetSlot.NOSHOW || ts == SkillTargetSlot.NONE)
				return false;
			return slot == SkillTargetSlot.FULLSLOTS || (slot & ts.getId()) != 0;
		});
	}

	/**
	 * @return list of effects to display as top icons
	 */
	public List<Effect> getAbnormalEffectsToShow() {
		return filterEffects(abnormalEffectMap, e -> {
			SkillTargetSlot ts = e.getTargetSlot();
			return ts != null && ts != SkillTargetSlot.NOSHOW && ts != SkillTargetSlot.NONE;
		});
	}

	public void setAbnormal(AbnormalState state) {
		owner.getObserveController().notifyAbnormalSettedObservers(state);
		abnormals |= state.getId();

		// TODO move to observer?
		// if player is sitting when setting certain abnormal states, he is forcefully made to stand up
		if (owner instanceof Player && owner.isInState(CreatureState.RESTING)) {
			if (isInAnyAbnormalState(AbnormalState.AUTOMATICALLY_STANDUP)) {
				owner.unsetState(CreatureState.RESTING);
				PacketSendUtility.broadcastPacket((Player) owner, new SM_EMOTION(owner, EmotionType.STAND), true);
			}
		}
	}

	public void unsetAbnormal(AbnormalState state) {
		int count = 0;
		long stamp = lock.readLock();
		try {
			for (Effect effect : abnormalEffectMap.values()) {
				if ((effect.getAbnormals() & state.getId()) == state.getId()) {
					if (++count == 2)
						return;
				}
			}
		} finally {
			lock.unlockRead(stamp);
		}
		abnormals &= ~state.getId();
	}

	/**
	 * Used for checking unique abnormal states
	 */
	public boolean isAbnormalSet(AbnormalState state) {
		if (state == AbnormalState.NONE)
			return abnormals == 0;
		return (abnormals & state.getId()) == state.getId();
	}

	/**
	 * Used for compound abnormal state checks
	 */
	public boolean isInAnyAbnormalState(AbnormalState state) {
		if (state == AbnormalState.NONE)
			return abnormals == 0;
		return (abnormals & state.getId()) != 0;
	}

	public int getAbnormals() {
		return abnormals;
	}

	public boolean isEmpty() {
		return abnormalEffectMap.isEmpty();
	}

	public void resetDesignatedDispelEffect(Effect effect) {
		long stamp = lock.readLock();
		try {
			for (Effect ef : abnormalEffectMap.values()) {
				if (effect.equals(ef.getDesignatedDispelEffect())) {
					ef.resetDesignatedDispelEffect();
				}
			}
		} finally {
			lock.unlockRead(stamp);
		}
	}
}
