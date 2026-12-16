package com.aionemu.gameserver.skillengine.model;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlEnum;
import javax.xml.bind.annotation.XmlType;

/**
 * Official Classic 5.0 skill booster rule from client_skill_booster.xml
 * (Soul Reaper PhyAttack <-> MagicalSkillBoost hybrid scaling).
 *
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "SkillBoosterTemplate")
public class SkillBoosterTemplate {

	@XmlEnum
	public enum BaseStat {
		PHY_ATTACK,
		MAGICAL_SKILL_BOOST
	}

	@XmlEnum
	public enum ApplicationType {
		ADD,
		SUBTRACT,
		CHANGE
	}

	@XmlEnum
	public enum EffectType {
		SKILL_ATK_INSTANT,
		DASH_ATK,
		SPELL_ATK_INSTANT,
		SPELL_ATK_DRAIN_INSTANT,
		PROC_ATK_INSTANT,
		PROC_HEAL_INSTANT,
		DELAY_TIME,
		EFFECT1_REMAIN,
		EFFECT2_REMAIN,
		EFFECT1_COND_PROB,
		EFFECT3_COND_PROB,
		EFFECT4_COND_PROB,
		FIRST_TARGET_DISTANCE,
		TARGET_MAX_COUNT,
		TARGET_RANGE_OPT2,
		SELF_CHAIN_COUNT,
		SYSTEM_FIRE_FX_1,
		SYSTEM_FIRE_FX_2
	}

	@XmlAttribute(required = true)
	private int id;
	@XmlAttribute(name = "skill_id", required = true)
	private int skillId;
	@XmlAttribute(name = "skill_name", required = true)
	private String skillName;
	@XmlAttribute(name = "base_stat", required = true)
	private BaseStat baseStat;
	@XmlAttribute(name = "min_stat")
	private int minStat;
	@XmlAttribute(name = "step_stat")
	private int stepStat = 1;
	@XmlAttribute(name = "application_type", required = true)
	private ApplicationType applicationType;
	@XmlAttribute(name = "application_effect", required = true)
	private EffectType applicationEffect;
	@XmlAttribute(name = "effect_value")
	private int effectValue;
	@XmlAttribute(name = "max_effect_value")
	private int maxEffectValue;

	public int getId() {
		return id;
	}

	public int getSkillId() {
		return skillId;
	}

	public String getSkillName() {
		return skillName;
	}

	public BaseStat getBaseStat() {
		return baseStat;
	}

	public int getMinStat() {
		return minStat;
	}

	public int getStepStat() {
		return stepStat;
	}

	public ApplicationType getApplicationType() {
		return applicationType;
	}

	public EffectType getApplicationEffect() {
		return applicationEffect;
	}

	public int getEffectValue() {
		return effectValue;
	}

	public int getMaxEffectValue() {
		return maxEffectValue;
	}

	public int computeBonus(int currentStatValue) {
		if (applicationType == ApplicationType.CHANGE || effectValue == 0 || stepStat <= 0)
			return 0;
		if (currentStatValue <= minStat)
			return 0;
		int steps = (currentStatValue - minStat) / stepStat;
		if (steps <= 0)
			return 0;
		long raw = (long) steps * effectValue;
		if (maxEffectValue > 0 && raw > maxEffectValue)
			raw = maxEffectValue;
		return (int) raw;
	}
}
