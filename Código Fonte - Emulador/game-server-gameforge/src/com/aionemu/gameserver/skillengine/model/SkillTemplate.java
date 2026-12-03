package com.aionemu.gameserver.skillengine.model;

import java.util.List;

import javax.xml.bind.annotation.*;

import com.aionemu.gameserver.controllers.attack.AttackStatus;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.templates.L10n;
import com.aionemu.gameserver.skillengine.action.Actions;
import com.aionemu.gameserver.skillengine.action.ItemUseAction;
import com.aionemu.gameserver.skillengine.condition.*;
import com.aionemu.gameserver.skillengine.effect.EffectTemplate;
import com.aionemu.gameserver.skillengine.effect.EffectType;
import com.aionemu.gameserver.skillengine.effect.Effects;
import com.aionemu.gameserver.skillengine.periodicaction.PeriodicActions;
import com.aionemu.gameserver.skillengine.properties.Properties;

/**
 * @author Lost Academy Team & Durak
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "skillTemplate")
public class SkillTemplate implements L10n {

	private Properties properties;
	private Conditions startconditions;
	private Conditions useconditions;
	private Conditions endconditions;
	private Effects effects;
	private Actions actions;
	@XmlElement(name = "periodicactions")
	private PeriodicActions periodicActions;
	private Motion motion;

	@XmlAttribute(name = "skill_id", required = true)
	private int skillId;
	@XmlAttribute(name = "name_en")
	private String nameEn;
	@XmlAttribute(name = "name_pt")
	private String namePt;
	@Deprecated
	@XmlAttribute
	private String name;
	@XmlAttribute(required = true)
	private int nameId;
	@XmlAttribute(required = true)
	private String stack;
	@XmlAttribute(name = "group", required = false)
	private String group;
	@XmlAttribute
	private int cooldownId;
	@XmlAttribute(name = "delayId")
	private int delayId;
	@XmlAttribute
	private int lvl;
	@XmlAttribute(name = "skilltype", required = true)
	private SkillType type = SkillType.NONE;
	@XmlAttribute(name = "skillsubtype", required = true)
	private SkillSubType subType;
	@XmlAttribute(name = "skill_category")
	private SkillCategory skillCategory = SkillCategory.NONE;
	@XmlAttribute(name = "tslot")
	private SkillTargetSlot targetSlot;
	@XmlAttribute(name = "tslot_level")
	private int targetSlotLevel;
	@XmlAttribute(name = "dispel_category")
	private DispelCategoryType dispelCategory = DispelCategoryType.NONE;
	@XmlAttribute(name = "req_dispel_level")
	private int reqDispelLevel;
	@XmlAttribute(name = "req_dispel_count")
	private int reqDispelCount;
	@XmlAttribute(name = "activation", required = true)
	private ActivationAttribute activationAttribute;
	/**
	 * target_race_restriction do cliente 5.0: só vale contra alvo de uma destas raças. Das 8 skills que têm a marca, 3 são os procs do Moreth
	 * (Drakan, Lizardman e Naga) e 5 são as ativas do Moros_Victory. Lista vazia = sem restrição.
	 */
	@XmlList
	@XmlAttribute(name = "target_races")
	private List<Race> targetRaces;
	@XmlAttribute(required = true)
	private int duration;
	@XmlAttribute(name = "toggle_timer")
	private int toggleTimer;
	@XmlAttribute(name = "cooldown")
	private int cooldown;
	@XmlAttribute(name = "cooldown_delta_lv")
	private int cooldownDeltaLv;
	@XmlAttribute(name = "penalty_skill_id")
	private int penaltySkillId;
	@XmlAttribute(name = "penalty_skill_send_msg")
	private boolean penaltySkillSendMsg = false;
	@XmlAttribute(name = "pvp_damage")
	private int pvpDamage;
	@XmlAttribute(name = "pve_damage")
	private int pveDamage;
	@XmlAttribute(name = "pvp_duration")
	private int pvpDuration;
	@XmlAttribute(name = "chain_skill_prob")
	private int chainSkillProb = 100;
	@XmlAttribute(name = "cancel_rate")
	private int cancelRate;
	@XmlAttribute(name = "stance")
	private boolean stance;
	@XmlAttribute(name = "avatar")
	private boolean isDeityAvatar;
	@XmlAttribute(name = "ground")
	private boolean isGroundSkill;// TODO remove!
	@XmlAttribute(name = "ammospeed")
	private int ammoSpeed;
	@XmlAttribute(name = "conflict_id")
	private int conflictId;
	@XmlList
	@XmlAttribute(name = "counter_skill")
	private List<AttackStatus> counterSkills;
	@XmlAttribute(name = "counter_time")
	private int counterTime;
	@XmlAttribute(name = "glide_only")
	private boolean glideOnly = false;
	@XmlAttribute(name = "ultra_skill")
	private boolean ultraSkill = false;
	@XmlAttribute(name = "ultra_damage_boost")
	private int ultraDamageBoost;
	@XmlAttribute(name = "noremoveatdie")
	private boolean noRemoveOnDie = false;
	@XmlAttribute(name = "no_save_on_logout")
	private boolean noSaveOnLogout = false;
	@XmlAttribute(name = "stigma")
	private StigmaType stigmaType = StigmaType.NONE;
	@XmlAttribute(name = "applymcrit")
	private boolean applyMcrit = true;
	@XmlAttribute(name = "hostile_type")
	private HostileType hostileType = HostileType.NONE;
	@XmlAttribute(name = "name_desc")
	private String nameDesc;
	@XmlAttribute(name = "unpottable")
	private boolean unpottable = false;

	public String getNameDesc() {
		return nameDesc;
	}

	public boolean isUnpottable() {
		return unpottable;
	}

	public Properties getProperties() {
		return properties;
	}

	public Conditions getStartconditions() {
		return startconditions;
	}

	public Conditions getUseconditions() {
		return useconditions;
	}

	public Effects getEffects() {
		return effects;
	}

	public Actions getActions() {
		return actions;
	}

	public PeriodicActions getPeriodicActions() {
		return periodicActions;
	}

	public Motion getMotion() {
		return motion;
	}

	public int getSkillId() {
		return skillId;
	}

	public String getName() {
		if (namePt != null && !namePt.isEmpty()) {
			return namePt;
		}
		if (name != null && !name.isEmpty()) {
			return name;
		}
		return nameEn == null ? "" : nameEn;
	}

	public String getNameEn() {
		if (nameEn != null && !nameEn.isEmpty()) {
			return nameEn;
		}
		if (name != null && !name.isEmpty()) {
			return name;
		}
		return namePt == null ? "" : namePt;
	}

	@Override
	public int getL10nId() {
		return nameId;
	}

	public String getStack() {
		return stack;
	}

	public String getGroup() {
		return group;
	}

	public int getLvl() {
		return lvl;
	}

	public SkillType getType() {
		return type;
	}

	public SkillSubType getSubType() {
		return subType;
	}

	public SkillTargetSlot getTargetSlot() {
		return targetSlot != null ? targetSlot : SkillTargetSlot.NONE;
	}

	public int getTargetSlotLevel() {
		return targetSlotLevel;
	}

	public DispelCategoryType getDispelCategory() {
		return dispelCategory;
	}

	public int getReqDispelLevel() {
		return reqDispelLevel;
	}

	public int getReqDispelCount() {
		return reqDispelCount;
	}

	public int getDuration() {
		return duration;
	}

	public int getToggleTimer() {
		return toggleTimer;
	}

	public StigmaType getStigmaType() {
		return stigmaType;
	}

	/**
	 * @return as raças de alvo que a skill aceita, ou vazio se ela vale contra qualquer um
	 */
	public List<Race> getTargetRaces() {
		return targetRaces == null ? List.of() : targetRaces;
	}

	/**
	 * @return true se a skill pode ser usada contra {@code target} (sem restrição de raça, ou com a raça dele na lista)
	 */
	public boolean canTargetRace(Creature target) {
		return targetRaces == null || targetRaces.isEmpty() || target != null && targetRaces.contains(target.getRace());
	}

	public ActivationAttribute getActivationAttribute() {
		return activationAttribute;
	}

	public boolean isPassive() {
		return activationAttribute == ActivationAttribute.PASSIVE;
	}

	public boolean isToggle() {
		return activationAttribute == ActivationAttribute.TOGGLE;
	}

	public boolean isProvoked() {
		return activationAttribute == ActivationAttribute.PROVOKED;
	}

	public boolean isMaintain() {
		return activationAttribute == ActivationAttribute.MAINTAIN;
	}

	public boolean isActive() {
		return activationAttribute == ActivationAttribute.ACTIVE;
	}

	public boolean isCharge() {
		return activationAttribute == ActivationAttribute.CHARGE;
	}

	public EffectTemplate getEffectTemplate(int position) {
		return effects != null && effects.getEffects().size() >= position ? effects.getEffects().get(position - 1) : null;

	}

	public int getCooldown() {
		return cooldown;
	}

	public int getCooldownDeltaLv() {
		return cooldownDeltaLv;
	}

	public int getPenaltySkillId() {
		return penaltySkillId;
	}

	public boolean shouldPenaltySkillSendMsg() {
		return penaltySkillSendMsg;
	}

	public int getPvpDamage() {
		return pvpDamage;
	}

	public int getPveDamage() {
		return pveDamage;
	}

	public int getPvpDuration() {
		return pvpDuration;
	}

	public int getChainSkillProb() {
		return chainSkillProb > 0 ? chainSkillProb : 100;
	}

	public int getCancelRate() {
		return cancelRate;
	}

	public boolean isStance() {
		return stance;
	}

	public boolean isCastDurationAffectedByCastSpeed() {
		if (isDeityAvatar())
			return false;
		if (hasAnyEffect(EffectType.SLEEP, EffectType.FEAR, EffectType.RETURN, EffectType.ESCAPE))
			return false; // sleep and fear skills are no longer affected by cast speed since 1.5.0.5
		if (getActions() != null && getActions().getActions().stream().anyMatch(action -> action instanceof ItemUseAction)) // e.g. Herb Treatment
			return false;
		return true;
	}

	public boolean hasAnyEffect(EffectType... effectTypes) {
		return hasAnyEffect(false, effectTypes);
	}

	public boolean hasAnyEffect(boolean checkSubEffects, EffectType... effectTypes) {
		if (effects == null)
			return false;
		if (effects.hasAnyEffectType(effectTypes))
			return true;
		if (checkSubEffects) {
			for (EffectTemplate et : effects.getEffects()) {
				if (et.getSubEffect() != null) {
					if (DataManager.SKILL_DATA.getSkillTemplate(et.getSubEffect().getSkillId()).hasAnyEffect(effectTypes)) // should we check recursively?
						return true;
				}
			}
		}
		return false;
	}

	/**
	 * @return resurrectbase is excluded because of different behavior
	 */
	public boolean hasResurrectEffect() {
		return hasAnyEffect(EffectType.RESURRECT, EffectType.RESURRECTPOSITIONAL);
	}

	public boolean hasEvadeEffect() {
		return hasAnyEffect(EffectType.EVADE);
	}

	public boolean hasRecallInstant() {
		return hasAnyEffect(EffectType.RECALLINSTANT);
	}

	/**
	 * Separates private per-skill cooldown keys (delayId == 0 && cooldownId == 0) from shared delayId/cooldownId groups (1..65535),
	 * preventing cross-namespace collisions when a skillId matches another skill's delayId.
	 */
	public static final int PRIVATE_COOLDOWN_ID_OFFSET = 1_000_000;

	public int getCooldownId() {
		if (delayId > 0) {
			return delayId;
		}
		if (cooldownId > 0) {
			return cooldownId;
		}
		return PRIVATE_COOLDOWN_ID_OFFSET + skillId;
	}

	public int getRawDelayId() {
		return delayId;
	}

	public int getDelayId() {
		return getCooldownId();
	}

	public boolean isDeityAvatar() {
		return isDeityAvatar;
	}

	public boolean isGroundSkill() {
		return isGroundSkill;
	}

	public AttackStatus getCounterSkill() {
		return counterSkills != null && !counterSkills.isEmpty() ? counterSkills.get(0) : null;
	}

	public List<AttackStatus> getCounterSkills() {
		return counterSkills == null ? List.of() : counterSkills;
	}

	public int getCounterTime() {
		return counterTime;
	}

	public boolean isGlideOnly() {
		return glideOnly;
	}

	public boolean isUltraSkill() {
		return ultraSkill;
	}

	public int getUltraDamageBoost() {
		return ultraDamageBoost;
	}

	public int getAmmoSpeed() {
		return ammoSpeed;
	}

	public int getConflictId() {
		return conflictId;
	}

	public boolean isNoRemoveOnDie() {
		return noRemoveOnDie;
	}

	public boolean isNoSaveOnLogout() {
		return noSaveOnLogout;
	}

	public boolean isMultiCast() {
		ChainCondition chainCondition = getChainCondition();
		return chainCondition != null && chainCondition.getAllowedActivations() > 1;
	}

	public boolean isForteSkill() {
		if (stack != null && (stack.startsWith("LU_FORTES") || stack.startsWith("LU_FORTEP")))
			return false;
		if (name != null && name.contains("(Forte)"))
			return true;
		if (stack != null) {
			String upper = stack.toUpperCase();
			if (upper.contains("_FORTE_"))
				return true;
			if (upper.startsWith("LU_") && upper.contains("_HIGH_"))
				return true;
		}
		return false;
	}

	public ContextSkillCondition getContextSkillCondition() {
		if (startconditions != null) {
			for (Condition cond : startconditions.getConditions()) {
				if (cond instanceof ContextSkillCondition)
					return (ContextSkillCondition) cond;
			}
		}
		return null;
	}

	public boolean isContextOrForteSkill() {
		return getContextSkillCondition() != null || isForteSkill();
	}

	public SkillTemplate getBaseContextSkillTemplate() {
		if (stack != null) {
			String upper = stack.toUpperCase();
			if (upper.contains("_HIGH_") || upper.contains("_FORTE_")) {
				String baseStack = stack.replaceFirst("(?i)_HIGH_", "_").replaceFirst("(?i)_FORTE_", "_");
				java.util.List<SkillTemplate> templates = DataManager.SKILL_DATA.getSkillTemplatesByStack(baseStack);
				if (templates != null && !templates.isEmpty()) {
					return templates.get(0);
				}
			}
		}
		return null;
	}

	public ChainCondition getChainCondition() {
		if (startconditions != null) {
			for (Condition cond : startconditions.getConditions()) {
				if (cond instanceof ChainCondition)
					return (ChainCondition) cond;
			}
		}
		return null;
	}

	public SkillChargeCondition getSkillChargeCondition() {
		if (startconditions != null) {
			for (Condition cond : startconditions.getConditions()) {
				if (cond instanceof SkillChargeCondition)
					return (SkillChargeCondition) cond;
			}
		}

		return null;
	}

	public HpCondition getHpCondition() {
		if (startconditions != null) {
			for (Condition c : startconditions.getConditions())
				if (c instanceof HpCondition) {
					return ((HpCondition) c);
				}
		}
		return null;
	}

	public PlayerMovedCondition getMovedCondition() {
		if (startconditions != null) {
			for (Condition c : startconditions.getConditions()) {
				if (c instanceof PlayerMovedCondition) {
					return ((PlayerMovedCondition) c);
				}
			}
		}
		if (useconditions != null) {
			for (Condition c : useconditions.getConditions()) {
				if (c instanceof PlayerMovedCondition) {
					return ((PlayerMovedCondition) c);
				}
			}
		}
		return null;
	}

	public Conditions getEndConditions() {
		return endconditions;
	}

	public SkillCategory getSkillCategory() {
		return skillCategory;
	}

	public boolean isMcritApplied() {
		return applyMcrit;
	}

	public HostileType getHostileType() {
		return hostileType;
	}
}
