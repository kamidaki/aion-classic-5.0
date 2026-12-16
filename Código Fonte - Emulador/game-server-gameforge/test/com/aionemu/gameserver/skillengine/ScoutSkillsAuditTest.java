package com.aionemu.gameserver.skillengine;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.File;

import javax.xml.XMLConstants;
import javax.xml.bind.JAXBContext;
import javax.xml.bind.Unmarshaller;
import javax.xml.validation.SchemaFactory;

import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.dataholders.SkillData;
import com.aionemu.gameserver.skillengine.effect.AlwaysResistEffect;
import com.aionemu.gameserver.skillengine.effect.BoostHateEffect;
import com.aionemu.gameserver.skillengine.effect.ConfuseEffect;
import com.aionemu.gameserver.skillengine.effect.ControlEffect;
import com.aionemu.gameserver.skillengine.effect.DispelDebuffPhysicalEffect;
import com.aionemu.gameserver.skillengine.effect.DispelEffect;
import com.aionemu.gameserver.skillengine.effect.HideEffect;
import com.aionemu.gameserver.skillengine.effect.PolymorphEffect;
import com.aionemu.gameserver.skillengine.effect.ProcMPHealInstantEffect;
import com.aionemu.gameserver.skillengine.effect.ProvokerEffect;
import com.aionemu.gameserver.skillengine.effect.StatdownEffect;
import com.aionemu.gameserver.skillengine.effect.StatupEffect;
import com.aionemu.gameserver.skillengine.effect.WeaponStatboostEffect;
import com.aionemu.gameserver.skillengine.model.HitType;
import com.aionemu.gameserver.skillengine.model.SkillTemplate;

/**
 * Validates full XSD compliance and Classic 5.0 Assassin & Ranger audit fixes.
 *
 * @author Lost Academy Group
 */
class ScoutSkillsAuditTest {

	private static SkillData skillData;

	@BeforeAll
	static void loadAndValidateFullSkillTemplates() throws Exception {
		JAXBContext ctx = JAXBContext.newInstance(SkillData.class);
		Unmarshaller u = ctx.createUnmarshaller();
		u.setSchema(SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI)
			.newSchema(new File("data/static_data/skills/skills.xsd")));
		skillData = (SkillData) u.unmarshal(new File("data/static_data/skills/skill_templates.xml"));
		assertNotNull(skillData);
	}

	@Test
	void assassinFixesMatchOfficialClassic50() {
		// 573 SC_WhisperofWind_G2: AlwaysDodge 10s + AlwaysResist 10s
		SkillTemplate fe2 = skillData.getSkillTemplate(573);
		assertEquals(2, fe2.getEffects().getEffects().size());
		assertEquals(10000, fe2.getEffectTemplate(1).getDuration2());
		assertTrue(fe2.getEffectTemplate(2) instanceof AlwaysResistEffect);

		// 802 AS_BlindingBurst_G1: Blind 20s + StatDown MagicalAccuracy -300
		SkillTemplate bb = skillData.getSkillTemplate(802);
		assertEquals(20000, bb.getEffectTemplate(1).getDuration2());
		assertTrue(bb.getEffectTemplate(2) instanceof StatdownEffect);

		// 926 AS_AlertStance_G1 & 927 AS_AssaultStance_G1: obsolete 4.x penalties removed
		assertEquals(1, skillData.getSkillTemplate(926).getEffects().getEffects().size());
		assertEquals(1, skillData.getSkillTemplate(927).getEffects().getEffects().size());

		// 935 AS_FlyingDagger_G1: e3 Dispel Shield/Protect
		assertTrue(skillData.getSkillTemplate(935).getEffectTemplate(3) instanceof DispelEffect);

		// 1981 & 4256 AS_RepeatEvade_G1..G2: Provoker DODGEHIT
		assertEquals(HitType.DODGEHIT, ((ProvokerEffect) skillData.getSkillTemplate(1981).getEffectTemplate(1)).getHitType());
		assertEquals(HitType.DODGEHIT, ((ProvokerEffect) skillData.getSkillTemplate(4256).getEffectTemplate(1)).getHitType());

		// 2530/2531/3004/3005 AS_AttackRoar: e4 WeaponStatBoost +2m AttackRange, 60s
		for (int id : new int[] { 2530, 2531, 3004, 3005 }) {
			SkillTemplate sf = skillData.getSkillTemplate(id);
			assertEquals(4, sf.getEffects().getEffects().size(), "SlayerForm " + id);
			assertTrue(sf.getEffectTemplate(4) instanceof WeaponStatboostEffect);
		}

		// 3436..3967 Slayer/Werewolf Form Forte/Reboot: Polymorph (NOT Deform!)
		for (int id : new int[] { 3436, 3437, 3438, 3439, 3957, 3958, 3959, 3960, 3964, 3965, 3966, 3967 }) {
			assertTrue(skillData.getSkillTemplate(id).getEffectTemplate(1) instanceof PolymorphEffect, "Skill " + id + " must be PolymorphEffect");
		}

		// 8773 AS_BackTumbling_G1_sys: Hide + Speed +30%
		assertTrue(skillData.getSkillTemplate(8773).getEffectTemplate(1) instanceof HideEffect);
		assertTrue(skillData.getSkillTemplate(8773).getEffectTemplate(2) instanceof StatupEffect);

		// 905 AS_AbysalAssault_G1: 419/20, 815 AS_CorruptingCut_G1: enchant_add_dmg=3
		assertEquals(419, skillData.getSkillTemplate(905).getEffectTemplate(1).getValue());
		assertEquals(3, skillData.getSkillTemplate(815).getEffectTemplate(1).getEnchantAddDmg());
	}

	@Test
	void rangerFixesMatchOfficialClassic50() {
		// 632 RA_PainArrow_G1: value=1934, e2=StatDown PVP_DEFEND_RATIO -300
		SkillTemplate pain = skillData.getSkillTemplate(632);
		assertEquals(1934, pain.getEffectTemplate(1).getValue());
		assertTrue(pain.getEffectTemplate(2) instanceof StatdownEffect);

		// 639 RA_EnchantBow_G1: e2 StatUp PVE_ATTACK_RATIO +200
		assertTrue(skillData.getSkillTemplate(639).getEffectTemplate(2) instanceof StatupEffect);

		// 657/658/729/2082 RA_BreathofNature: e2 MaxHP + penalty 8874
		for (int id : new int[] { 657, 658, 729, 2082 }) {
			SkillTemplate bon = skillData.getSkillTemplate(id);
			assertEquals(8874, bon.getPenaltySkillId());
			assertTrue(bon.getEffectTemplate(2) instanceof StatupEffect);
		}

		// 659/660/714/3570 RA_BreezeofCalm: BoostHate + penalty 8872
		for (int id : new int[] { 659, 660, 714, 3570 }) {
			SkillTemplate boc = skillData.getSkillTemplate(id);
			assertEquals(8872, boc.getPenaltySkillId());
			assertTrue(boc.getEffectTemplate(1) instanceof BoostHateEffect);
		}

		// 724 RA_ResistMind_G1: e1 DispelDebuffPhysical
		assertTrue(skillData.getSkillTemplate(724).getEffectTemplate(1) instanceof DispelDebuffPhysicalEffect);

		// 2529 RA_BreakShot_G1: e3 Confuse
		assertTrue(skillData.getSkillTemplate(2529).getEffectTemplate(3) instanceof ConfuseEffect);

		// 8825 RA_DrainEye_G2_Proc: ProcMPHealInstant 180
		assertTrue(skillData.getSkillTemplate(8825).getEffectTemplate(1) instanceof ProcMPHealInstantEffect);
		assertEquals(180, skillData.getSkillTemplate(8825).getEffectTemplate(1).getValue());

		// 3181 CH_Control_pvp: ControlEffect
		assertTrue(skillData.getSkillTemplate(3181).getEffectTemplate(1) instanceof ControlEffect);
	}
}
