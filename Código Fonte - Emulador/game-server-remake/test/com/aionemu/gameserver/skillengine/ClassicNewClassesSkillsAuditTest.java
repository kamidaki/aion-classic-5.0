package com.aionemu.gameserver.skillengine;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.File;
import java.util.List;

import javax.xml.XMLConstants;
import javax.xml.bind.JAXBContext;
import javax.xml.bind.Unmarshaller;
import javax.xml.validation.SchemaFactory;

import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.controllers.attack.AttackStatus;
import com.aionemu.gameserver.dataholders.SkillBoosterData;
import com.aionemu.gameserver.dataholders.SkillData;
import com.aionemu.gameserver.skillengine.effect.BlendingEffect;
import com.aionemu.gameserver.skillengine.effect.BlinkAtkEffect;
import com.aionemu.gameserver.skillengine.effect.BoostSkillCastingTimeEffect;
import com.aionemu.gameserver.skillengine.effect.ControlEffect;
import com.aionemu.gameserver.skillengine.effect.ConvertHealEffect;
import com.aionemu.gameserver.skillengine.effect.MpAtkDrainInstantEffect;
import com.aionemu.gameserver.skillengine.effect.NoReduceSpellATKInstantEffect;
import com.aionemu.gameserver.skillengine.effect.ProcHealInstantEffect;
import com.aionemu.gameserver.skillengine.effect.ProcMpAtkDrainInstantEffect;
import com.aionemu.gameserver.skillengine.effect.SilenceEffect;
import com.aionemu.gameserver.skillengine.effect.SkillCooltimeResetEffect;
import com.aionemu.gameserver.skillengine.effect.SkillLauncherEffect;
import com.aionemu.gameserver.skillengine.effect.SpellAttackInstantEffect;
import com.aionemu.gameserver.skillengine.effect.StatSynergyEffect;
import com.aionemu.gameserver.skillengine.effect.StatdownEffect;
import com.aionemu.gameserver.skillengine.effect.StatupEffect;
import com.aionemu.gameserver.skillengine.effect.TargetLockEffect;
import com.aionemu.gameserver.skillengine.model.HitType;
import com.aionemu.gameserver.skillengine.model.SkillBoosterTemplate;
import com.aionemu.gameserver.skillengine.model.SkillTemplate;

/**
 * Validates full XSD compliance for skill_templates.xml & skill_boosters.xml,
 * plus Classic 5.0 audit fixes for Revenant, Brawler, Luminess, Phoenix, Soul Reaper & ALL_SHARED.
 *
 * @author Lost Academy Group
 */
class ClassicNewClassesSkillsAuditTest {

	private static SkillData skillData;
	private static SkillBoosterData skillBoosterData;

	@BeforeAll
	static void loadStaticData() throws Exception {
		JAXBContext ctx = JAXBContext.newInstance(SkillData.class);
		Unmarshaller u = ctx.createUnmarshaller();
		u.setSchema(SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI)
			.newSchema(new File("data/static_data/skills/skills.xsd")));
		skillData = (SkillData) u.unmarshal(new File("data/static_data/skills/skill_templates.xml"));
		assertNotNull(skillData);

		JAXBContext bCtx = JAXBContext.newInstance(SkillBoosterData.class);
		Unmarshaller bu = bCtx.createUnmarshaller();
		bu.setSchema(SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI)
			.newSchema(new File("data/static_data/skills/skill_boosters.xsd")));
		skillBoosterData = (SkillBoosterData) bu.unmarshal(new File("data/static_data/skills/skill_boosters.xml"));
		assertNotNull(skillBoosterData);
	}

	@Test
	void skillBoosterDataLoadsAll153OfficialRulesAndComputesSteps() {
		assertEquals(153, skillBoosterData.size());
		// 4404 RB_BladeAssault_G1: Effect4_Reserved_Cond1_Prob (+20 per 500 MB, min 0, max 200)
		List<SkillBoosterTemplate> ba = skillBoosterData.getBoostersForSkill(4404);
		assertTrue(ba.size() >= 2);
		SkillBoosterTemplate probRule = ba.stream()
			.filter(b -> b.getApplicationEffect() == SkillBoosterTemplate.EffectType.EFFECT4_COND_PROB)
			.findFirst().orElseThrow();
		assertEquals(0, probRule.computeBonus(499));
		assertEquals(20, probRule.computeBonus(500));
		assertEquals(100, probRule.computeBonus(2500));
		assertEquals(200, probRule.computeBonus(9000)); // capped at 200 permille

		// 4431 RB_OblivionDash_G1: Self_Chain_Count (+1 per 1000 MB above 1000, max 4)
		SkillBoosterTemplate dashRule = skillBoosterData.getBoostersForSkill(4431).stream()
			.filter(b -> b.getApplicationEffect() == SkillBoosterTemplate.EffectType.SELF_CHAIN_COUNT)
			.findFirst().orElseThrow();
		assertEquals(0, dashRule.computeBonus(1000));
		assertEquals(1, dashRule.computeBonus(2000));
		assertEquals(4, dashRule.computeBonus(9000));
	}

	@Test
	void revenantBrawlerLuminessPhoenixFixesMatchOfficialClassic50() {
		// Revenant
		assertTrue(skillData.getSkillTemplate(2424).getEffectTemplate(1) instanceof SpellAttackInstantEffect);
		assertEquals(621, skillData.getSkillTemplate(2424).getEffectTemplate(1).getValue());
		assertTrue(skillData.getSkillTemplate(2436).getEffectTemplate(2) instanceof StatdownEffect);
		assertEquals(1, skillData.getSkillTemplate(2436).getEffectTemplate(1).getEnchantAddDmg());
		assertTrue(skillData.getSkillTemplate(2450).getEffectTemplate(3) instanceof SilenceEffect);
		assertTrue(skillData.getSkillTemplate(2479).getEffectTemplate(2) instanceof StatupEffect);
		assertEquals(0, skillData.getSkillTemplate(2435).getPenaltySkillId());
		SkillTemplate revCounter = skillData.getSkillTemplate(2492);
		assertEquals(List.of(AttackStatus.PARRY, AttackStatus.RESIST), revCounter.getCounterSkills());
		assertEquals(6000, revCounter.getCounterTime());
		assertEquals(200, skillData.getSkillTemplate(2390).getPveDamage());
		assertTrue(skillData.getSkillTemplate(2679).isGlideOnly());

		// Brawler
		assertTrue(skillData.getSkillTemplate(3172).getEffectTemplate(1) instanceof ControlEffect);
		assertEquals(HitType.PARRY_OR_RESIST, skillData.getSkillTemplate(2956).getEffectTemplate(1).getHitType());
		assertEquals(8799, skillData.getSkillTemplate(2731).getPenaltySkillId());
		assertTrue(skillData.getSkillTemplate(2731).isGlideOnly());
		assertEquals(8674, skillData.getSkillTemplate(2924).getPenaltySkillId());
		assertEquals(8802, skillData.getSkillTemplate(3985).getPenaltySkillId());
		assertEquals(180, skillData.getSkillTemplate(2775).getPveDamage());

		// Luminess
		for (int id = 3371; id <= 3376; id++) {
			SkillTemplate ba = skillData.getSkillTemplate(id);
			assertTrue(ba.getEffectTemplate(1) instanceof BlinkAtkEffect, "LU_BackAttack " + id);
			assertEquals(9025, ba.getPenaltySkillId());
		}
		assertTrue(skillData.getSkillTemplate(9025).getEffectTemplate(1) instanceof SkillCooltimeResetEffect);
		assertEquals(10, ((BoostSkillCastingTimeEffect) skillData.getSkillTemplate(9023).getEffectTemplate(2)).getChange().get(0).getValue());
		assertEquals(12, ((BoostSkillCastingTimeEffect) skillData.getSkillTemplate(9024).getEffectTemplate(2)).getChange().get(0).getValue());
		assertEquals(4, skillData.getSkillTemplate(3221).getEffectTemplate(1).getEnchantAddDmg());
		assertEquals(120, skillData.getSkillTemplate(3221).getPveDamage());
		assertTrue(skillData.getSkillTemplate(3219).isGlideOnly());

		// Phoenix
		assertEquals(4, skillData.getSkillTemplate(4005).getEffectTemplate(1).getEnchantAddDmg());
		assertEquals(30, skillData.getSkillTemplate(4005).getPvpDamage());
		assertEquals("rapidshot5", skillData.getSkillTemplate(4076).getMotion().getName());
	}

	@Test
	void soulReaperFixesMatchOfficialClassic50() {
		// 4404..4408 RB_BladeAssault: e3 stack-Blending + e4 SkillLauncher prob_permille=0 + enchant_add_dmg=1 + pve_damage
		SkillTemplate ba1 = skillData.getSkillTemplate(4404);
		assertTrue(ba1.getEffectTemplate(3) instanceof BlendingEffect);
		assertEquals(0, ((SkillLauncherEffect) ba1.getEffectTemplate(4)).getProbPermille());
		assertEquals(1, ba1.getEffectTemplate(1).getEnchantAddDmg());
		assertEquals(120, ba1.getPveDamage());

		// 4419..4423, 4439 RB_SoulDevour: MpAtkDrainInstantEffect
		for (int id : new int[] { 4419, 4420, 4421, 4422, 4423, 4439 }) {
			assertTrue(skillData.getSkillTemplate(id).getEffectTemplate(1) instanceof MpAtkDrainInstantEffect, "SoulDevour " + id);
		}
		assertEquals(8674, skillData.getSkillTemplate(4439).getPenaltySkillId());

		// 4427..4429 RB_WhisperOfDarkness: ultra_skill + ultra_damage_boost=300 + enchant_add_dmg=4
		for (int id : new int[] { 4427, 4428, 4429 }) {
			SkillTemplate wod = skillData.getSkillTemplate(id);
			assertTrue(wod.isUltraSkill());
			assertEquals(300, wod.getUltraDamageBoost());
			assertEquals(4, wod.getEffectTemplate(1).getEnchantAddDmg());
		}

		// 4432..4434 RB_Execution: target_valid_hppercent 20/30/40, e2 NoReduceSpellATK, e3 prob_permille=50, 9641..9643 populated
		assertEquals(20, skillData.getSkillTemplate(4432).getProperties().getTargetValidHpPercent());
		assertEquals(30, skillData.getSkillTemplate(4433).getProperties().getTargetValidHpPercent());
		assertEquals(40, skillData.getSkillTemplate(4434).getProperties().getTargetValidHpPercent());
		assertEquals(50, ((SkillLauncherEffect) skillData.getSkillTemplate(4432).getEffectTemplate(3)).getProbPermille());
		assertTrue(skillData.getSkillTemplate(9641).getEffectTemplate(1) instanceof NoReduceSpellATKInstantEffect);
		assertTrue(skillData.getSkillTemplate(9643).getEffectTemplate(1) instanceof NoReduceSpellATKInstantEffect);

		// 4440 RB_Isolation_G1: e1 TargetLockEffect
		assertTrue(skillData.getSkillTemplate(4440).getEffectTemplate(1) instanceof TargetLockEffect);

		// 7 Soul Reaper Passives: StatSynergyEffect on e2
		for (int id : new int[] { 4448, 4452, 4456, 4464, 4468, 4472, 4491 }) {
			assertTrue(skillData.getSkillTemplate(id).getEffectTemplate(2) instanceof StatSynergyEffect, "Passive " + id);
		}

		// Populated procs & stonebody blending
		assertTrue(skillData.getSkillTemplate(4495).getEffectTemplate(1) instanceof ConvertHealEffect);
		assertTrue(skillData.getSkillTemplate(9603).getEffectTemplate(1) instanceof ProcHealInstantEffect);
		assertTrue(skillData.getSkillTemplate(9607).getEffectTemplate(1) instanceof StatdownEffect);
		assertTrue(skillData.getSkillTemplate(9637).getEffectTemplate(1) instanceof ProcMpAtkDrainInstantEffect);
		assertTrue(skillData.getSkillTemplate(9644).getEffectTemplate(2) instanceof BlendingEffect);
	}
}
