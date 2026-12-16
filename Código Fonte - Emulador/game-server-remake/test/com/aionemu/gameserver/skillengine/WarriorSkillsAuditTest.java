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
import com.aionemu.gameserver.dataholders.SkillData;
import com.aionemu.gameserver.skillengine.effect.BoostSkillCastingTimeEffect;
import com.aionemu.gameserver.skillengine.effect.DeboostHealEffect;
import com.aionemu.gameserver.skillengine.effect.ProcHealInstantEffect;
import com.aionemu.gameserver.skillengine.effect.ProcMPHealInstantEffect;
import com.aionemu.gameserver.skillengine.effect.ProvokerEffect;
import com.aionemu.gameserver.skillengine.effect.StatdownEffect;
import com.aionemu.gameserver.skillengine.effect.StatupEffect;
import com.aionemu.gameserver.skillengine.effect.StunEffect;
import com.aionemu.gameserver.skillengine.model.HitType;
import com.aionemu.gameserver.skillengine.model.SkillTemplate;

/**
 * Validates full XSD compliance of skill_templates.xml and verifies Classic 5.0 Gladiator & Templar audit fixes.
 *
 * @author Lost Academy Group
 */
class WarriorSkillsAuditTest {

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
	void gladiatorFixesMatchOfficialClassic50() {
		// 245 FI_BerserkStance_G1: 2 effects (StatUp +80% PhyAtk / -10% AtkSpd, StatDown -50% PhyDef)
		SkillTemplate berserk = skillData.getSkillTemplate(245);
		assertEquals(2, berserk.getEffects().getEffects().size());
		assertEquals(2, berserk.getEffectTemplate(1).getChange().size());

		// 383 FI_EnergyWing_G1: 30s duration on e2, e3, e4
		SkillTemplate wings = skillData.getSkillTemplate(383);
		assertEquals(30000, wings.getEffectTemplate(2).getDuration2());
		assertEquals(30000, wings.getEffectTemplate(3).getDuration2());
		assertEquals(30000, wings.getEffectTemplate(4).getDuration2());

		// 2525 FI_JumpingSlash_G1: penalty 8774, stun 500ms
		SkillTemplate jumpSlash = skillData.getSkillTemplate(2525);
		assertEquals(8774, jumpSlash.getPenaltySkillId());
		assertEquals(500, jumpSlash.getEffectTemplate(2).getDuration2());

		// 9179 FI_VigorBody_UP_AD_G1_Proc: ProcHealInstant 400 + ProcMPHealInstant 400
		SkillTemplate vigorProc = skillData.getSkillTemplate(9179);
		assertEquals(2, vigorProc.getEffects().getEffects().size());
		assertTrue(vigorProc.getEffectTemplate(1) instanceof ProcHealInstantEffect);
		assertEquals(400, vigorProc.getEffectTemplate(1).getValue());
		assertTrue(vigorProc.getEffectTemplate(2) instanceof ProcMPHealInstantEffect);
		assertEquals(400, vigorProc.getEffectTemplate(2).getValue());

		// 3852 FI_Re_PowerSlash_G1: pve_damage 120, enchant_add_dmg 1
		SkillTemplate rePower = skillData.getSkillTemplate(3852);
		assertEquals(120, rePower.getPveDamage());
		assertEquals(1, rePower.getEffectTemplate(1).getEnchantAddDmg());

		// 2670 ALL_GlideATK_FI: glide_only=true, motion=AirDash
		SkillTemplate glideFi = skillData.getSkillTemplate(2670);
		assertTrue(glideFi.isGlideOnly());
		assertEquals("AirDash", glideFi.getMotion().getName());
	}

	@Test
	void templarFixesMatchOfficialClassic50() {
		// 417 KN_GrandProtection_G1 (Bodyguard I): Protect + StatUp AllAttackRatio +100
		SkillTemplate bg1 = skillData.getSkillTemplate(417);
		assertEquals(2, bg1.getEffects().getEffects().size());
		assertTrue(bg1.getEffectTemplate(2) instanceof StatupEffect);
		assertEquals(2, bg1.getEffectTemplate(2).getChange().size());

		// 438-440, 466 KN_Sentinel_G1..G4: StatUp MaxHP + StatUp PVP_DEFEND_RATIO +40
		for (int id : new int[] { 438, 439, 440, 466 }) {
			SkillTemplate sentinel = skillData.getSkillTemplate(id);
			assertEquals(2, sentinel.getEffects().getEffects().size(), "KN_Sentinel " + id);
			assertTrue(sentinel.getEffectTemplate(2) instanceof StatupEffect);
		}

		// 465 KN_ShieldCharge_G4: value=269, pve_damage=300, e2=Stun 2000ms
		SkillTemplate shieldBash4 = skillData.getSkillTemplate(465);
		assertEquals(300, shieldBash4.getPveDamage());
		assertEquals(269, shieldBash4.getEffectTemplate(1).getValue());
		assertTrue(shieldBash4.getEffectTemplate(2) instanceof StunEffect);
		assertEquals(2000, shieldBash4.getEffectTemplate(2).getDuration2());

		// 503-505, 2044, 3533 KN_BrainBreak_G1..G5: 4 effects including HealBoost -300 and BoostSkillCastingTime Heal -80%
		for (int id : new int[] { 503, 504, 505, 2044, 3533 }) {
			SkillTemplate bb = skillData.getSkillTemplate(id);
			assertEquals(4, bb.getEffects().getEffects().size(), "KN_BrainBreak " + id);
			assertTrue(bb.getEffectTemplate(3) instanceof StatdownEffect);
			assertTrue(bb.getEffectTemplate(4) instanceof BoostSkillCastingTimeEffect);
		}

		// 3062 KN_CounterOffensive_G1: BLOCK + RESIST
		SkillTemplate counter = skillData.getSkillTemplate(3062);
		assertEquals(List.of(AttackStatus.BLOCK, AttackStatus.RESIST), counter.getCounterSkills());

		// 3986 KN_CounterOffensive_AD_G1: Provoker BLOCK_OR_RESIST
		SkillTemplate cry = skillData.getSkillTemplate(3986);
		assertEquals(HitType.BLOCK_OR_RESIST, ((ProvokerEffect) cry.getEffectTemplate(1)).getHitType());

		// 1971/1972 KN_Intimidation -> penalty 8870 with delay_ids 100 217 218 219
		assertEquals(8870, skillData.getSkillTemplate(1971).getPenaltySkillId());
		assertEquals(8870, skillData.getSkillTemplate(1972).getPenaltySkillId());
		// 3054 KN_DefendShield_G2 -> penalty 8827 with DeboostHeal
		assertEquals(8827, skillData.getSkillTemplate(3054).getPenaltySkillId());
		assertTrue(skillData.getSkillTemplate(8827).getEffectTemplate(1) instanceof DeboostHealEffect);

		// 3790/4254 KN_BloodySlash_G1/G2: pvp=75, pve=250, enchant_add_dmg=1
		assertEquals(75, skillData.getSkillTemplate(3790).getPvpDamage());
		assertEquals(250, skillData.getSkillTemplate(3790).getPveDamage());
		assertEquals(1, skillData.getSkillTemplate(3790).getEffectTemplate(1).getEnchantAddDmg());
	}
}
