package com.aionemu.gameserver.skillengine;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.File;
import java.util.HashSet;
import java.util.Set;

import javax.xml.XMLConstants;
import javax.xml.bind.JAXBContext;
import javax.xml.bind.Unmarshaller;
import javax.xml.validation.SchemaFactory;

import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.controllers.attack.AttackStatus;
import com.aionemu.gameserver.dataholders.SkillData;
import com.aionemu.gameserver.dataholders.SkillTreeData;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.stats.container.StatEnum;
import com.aionemu.gameserver.skillengine.change.Func;
import com.aionemu.gameserver.skillengine.effect.BoostHateEffect;
import com.aionemu.gameserver.skillengine.effect.BoostSkillCastingTimeEffect;
import com.aionemu.gameserver.skillengine.effect.BoostSkillCostEffect;
import com.aionemu.gameserver.skillengine.effect.CaseHealEffect;
import com.aionemu.gameserver.skillengine.effect.ControlEffect;
import com.aionemu.gameserver.skillengine.effect.MPHealEffect;
import com.aionemu.gameserver.skillengine.effect.MPHealInstantEffect;
import com.aionemu.gameserver.skillengine.effect.OneTimeBoostHealEffect;
import com.aionemu.gameserver.skillengine.effect.ProcHealInstantEffect;
import com.aionemu.gameserver.skillengine.effect.ProcMPHealInstantEffect;
import com.aionemu.gameserver.skillengine.effect.ProvokerEffect;
import com.aionemu.gameserver.skillengine.effect.ShieldEffect;
import com.aionemu.gameserver.skillengine.effect.SilenceEffect;
import com.aionemu.gameserver.skillengine.effect.StatdownEffect;
import com.aionemu.gameserver.skillengine.effect.StatupEffect;
import com.aionemu.gameserver.skillengine.model.HitType;
import com.aionemu.gameserver.skillengine.model.SkillLearnTemplate;
import com.aionemu.gameserver.skillengine.model.SkillTemplate;

/**
 * Validates full XSD compliance, Priest/Cleric/Chanter skill_tree.xml isolation,
 * and Classic 5.0 Cleric & Chanter audit fixes.
 *
 * @author Lost Academy Group
 */
class PriestSkillsAuditTest {

	private static SkillData skillData;
	private static SkillTreeData skillTreeData;

	@BeforeAll
	static void loadStaticData() throws Exception {
		JAXBContext ctx = JAXBContext.newInstance(SkillData.class);
		Unmarshaller u = ctx.createUnmarshaller();
		u.setSchema(SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI)
			.newSchema(new File("data/static_data/skills/skills.xsd")));
		skillData = (SkillData) u.unmarshal(new File("data/static_data/skills/skill_templates.xml"));
		assertNotNull(skillData);

		JAXBContext treeCtx = JAXBContext.newInstance(SkillTreeData.class);
		Unmarshaller tu = treeCtx.createUnmarshaller();
		tu.setSchema(SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI)
			.newSchema(new File("data/static_data/skill_tree/skill_tree.xsd")));
		skillTreeData = (SkillTreeData) tu.unmarshal(new File("data/static_data/skill_tree/skill_tree.xml"));
		assertNotNull(skillTreeData);
	}

	@Test
	void priestClericChanterSkillTreeIsIsolated() {
		Set<Integer> chanterSkills = new HashSet<>();
		Set<Integer> clericSkills = new HashSet<>();
		Set<Integer> priestSkills = new HashSet<>();
		for (int lv = 1; lv <= 80; lv++) {
			for (SkillLearnTemplate t : skillTreeData.getTemplatesFor(PlayerClass.CHANTER, lv, Race.ELYOS))
				if (t.getClassId() == PlayerClass.CHANTER)
					chanterSkills.add(t.getSkillId());
			for (SkillLearnTemplate t : skillTreeData.getTemplatesFor(PlayerClass.CLERIC, lv, Race.ELYOS))
				if (t.getClassId() == PlayerClass.CLERIC)
					clericSkills.add(t.getSkillId());
			for (SkillLearnTemplate t : skillTreeData.getTemplatesFor(PlayerClass.PRIEST, lv, Race.ELYOS))
				if (t.getClassId() == PlayerClass.PRIEST)
					priestSkills.add(t.getSkillId());
		}
		// Chanter must not contain illegal Cleric skills (e.g. 1021 Invincible Veil, 1032 Benevolence, 1054 Blessed Shield)
		assertTrue(chanterSkills.size() <= 290, "Chanter should have <=290 official skills, got " + chanterSkills.size());
		assertTrue(!chanterSkills.contains(1021), "Chanter must not learn Cleric Invincible Veil");
		assertTrue(!chanterSkills.contains(1054), "Chanter must not learn Cleric Blessed Shield");
		assertTrue(clericSkills.contains(1021) && clericSkills.contains(1054), "Cleric must learn Cleric skills");
		assertTrue(priestSkills.size() <= 17, "Base PRIEST must only hold client base CLERIC skills, got " + priestSkills.size());
		assertTrue(priestSkills.contains(6), "Base PRIEST must hold P_EQUIP_EnhancedChain_G1 (6)");
	}

	@Test
	void clericFixesMatchOfficialClassic50() {
		// 1027/1028 PR_SufferMemory: flat ADD -50 / -150 (not PERCENT -50!)
		StatdownEffect sm1 = (StatdownEffect) skillData.getSkillTemplate(1027).getEffectTemplate(3);
		assertEquals(Func.ADD, sm1.getChange().get(0).getFunc());
		assertEquals(-50, sm1.getChange().get(0).getValue());
		StatdownEffect sm2 = (StatdownEffect) skillData.getSkillTemplate(1028).getEffectTemplate(3);
		assertEquals(Func.ADD, sm2.getChange().get(0).getFunc());
		assertEquals(-150, sm2.getChange().get(0).getValue());

		// 1031 PR_InvinsibleWall_G1: 12s, value=10000; 3076 PR_InvinsibleVeill_G2: 10s, value=10000
		assertEquals(12000, skillData.getSkillTemplate(1031).getEffectTemplate(1).getDuration2());
		assertEquals(10000, skillData.getSkillTemplate(1031).getEffectTemplate(1).getValue());
		assertEquals(10000, skillData.getSkillTemplate(3076).getEffectTemplate(4).getDuration2());
		assertEquals(10000, skillData.getSkillTemplate(3076).getEffectTemplate(4).getValue());

		// 1032 PR_HealersHand_G1: 1 effect only
		assertEquals(1, skillData.getSkillTemplate(1032).getEffects().getEffects().size());

		// 1039/2128/2135/2151/3067 PR_MemoryBlur: BoostHate + MPHealInstant + MPHeal + penalty 8796 (populated)
		SkillTemplate mb = skillData.getSkillTemplate(1039);
		assertEquals(8796, mb.getPenaltySkillId());
		assertTrue(mb.getEffectTemplate(1) instanceof BoostHateEffect);
		assertTrue(mb.getEffectTemplate(2) instanceof MPHealInstantEffect);
		assertTrue(mb.getEffectTemplate(3) instanceof MPHealEffect);
		assertEquals(3, skillData.getSkillTemplate(8796).getEffects().getEffects().size());

		// 1048/2138 PR_Stigma_Suggestion: BoostHate + BoostSkillCost + penalty 8849 (populated)
		SkillTemplate sug = skillData.getSkillTemplate(1048);
		assertEquals(8849, sug.getPenaltySkillId());
		assertTrue(sug.getEffectTemplate(1) instanceof BoostHateEffect);
		assertTrue(sug.getEffectTemplate(2) instanceof BoostSkillCostEffect);
		assertEquals(2, skillData.getSkillTemplate(8849).getEffects().getEffects().size());

		// 1054/3078/3671 PR_BlessedShield_G1..G3: shield 1854/2410/3134 & OneTimeBoostHeal +100% (not 256!)
		for (int[] pair : new int[][] { { 1054, 1854 }, { 3078, 2410 }, { 3671, 3134 } }) {
			SkillTemplate bs = skillData.getSkillTemplate(pair[0]);
			assertEquals(pair[1], ((ShieldEffect) bs.getEffectTemplate(1)).getValue());
			assertEquals(100, ((OneTimeBoostHealEffect) bs.getEffectTemplate(2)).getChange().get(0).getValue());
		}

		// 3079 PR_HealLife_G2: count=6, HEAL_SKILL_BOOST +50% (not +6%!)
		OneTimeBoostHealEffect hl2 = (OneTimeBoostHealEffect) skillData.getSkillTemplate(3079).getEffectTemplate(1);
		assertEquals(6, hl2.getCount());
		assertEquals(50, hl2.getChange().get(0).getValue());

		// 1093..2146 PR_Meditation: 10s (+1s AbstractOverTimeEffect tick buffer = 11000ms), 246/381/507/633
		assertEquals(11000, skillData.getSkillTemplate(1093).getEffectTemplate(1).getDuration2());
		assertEquals(246, skillData.getSkillTemplate(1093).getEffectTemplate(1).getValue());
		assertEquals(633, skillData.getSkillTemplate(2146).getEffectTemplate(1).getValue());

		// 1121 PR_SagesWisdom_G2: 15s, +50%
		BoostSkillCastingTimeEffect sw2 = (BoostSkillCastingTimeEffect) skillData.getSkillTemplate(1121).getEffectTemplate(1);
		assertEquals(15000, sw2.getDuration2());
		assertEquals(50, sw2.getChange().get(0).getValue());

		// 3992 PR_RapidRegeneration_AD_G1: BLOCK_OR_RESIST & 9177 proc has SPEED +10%
		assertEquals(HitType.BLOCK_OR_RESIST, skillData.getSkillTemplate(3992).getEffectTemplate(1).getHitType());
		assertEquals(3, ((StatupEffect) skillData.getSkillTemplate(9177).getEffectTemplate(1)).getChange().size());

		// 8828 PR_BindingHeal_G3_Buff & 9126 PR_HealingGrace_sys populated; 3847 penalty 9126
		assertTrue(skillData.getSkillTemplate(8828).getEffectTemplate(1) instanceof ProcHealInstantEffect);
		assertEquals(9126, skillData.getSkillTemplate(3847).getPenaltySkillId());
		assertTrue(skillData.getSkillTemplate(9126).getEffectTemplate(1) instanceof CaseHealEffect);

		// 1033 PR_CallLightning_G1: value=2243, pvp_damage=60; 1177 PR_AbysalBolt_G1: enchant_add_dmg=1
		assertEquals(2243, skillData.getSkillTemplate(1033).getEffectTemplate(1).getValue());
		assertEquals(60, skillData.getSkillTemplate(1033).getPvpDamage());
		assertEquals(1, skillData.getSkillTemplate(1177).getEffectTemplate(1).getEnchantAddDmg());
	}

	@Test
	void chanterFixesMatchOfficialClassic50() {
		// 1225/1226 CH_ParryFocus: 15s, PARRY +1000/+1500 and MAGIC_SKILL_BOOST_RESIST +1000/+1500
		StatupEffect pf2 = (StatupEffect) skillData.getSkillTemplate(1226).getEffectTemplate(1);
		assertEquals(15000, pf2.getDuration2());
		assertEquals(2, pf2.getChange().size());
		assertEquals(StatEnum.MAGIC_SKILL_BOOST_RESIST, pf2.getChange().get(1).getStat());
		assertEquals(1500, pf2.getChange().get(1).getValue());

		// 1227/1228/1271/3682 CH_ParryingStrike: PARRY + RESIST counter
		for (int id : new int[] { 1227, 1228, 1271, 3682 }) {
			SkillTemplate ps = skillData.getSkillTemplate(id);
			assertTrue(ps.getCounterSkills().contains(AttackStatus.PARRY));
			assertTrue(ps.getCounterSkills().contains(AttackStatus.RESIST));
		}

		// 1315 CH_NightWish_G1: +25% Physical Attack
		assertEquals(25, ((StatupEffect) skillData.getSkillTemplate(1315).getEffectTemplate(1)).getChange().get(0).getValue());

		// 1328 CH_Providence_G1: e3 BoostSkillCastingTime +10%
		assertEquals(3, skillData.getSkillTemplate(1328).getEffects().getEffects().size());
		assertTrue(skillData.getSkillTemplate(1328).getEffectTemplate(3) instanceof BoostSkillCastingTimeEffect);

		// 1992 CH_SteelStance_G1 (PARRYHIT) & 2564 CH_SteelStance_UP_G1 (RESISTHIT)
		assertTrue(skillData.getSkillTemplate(1992).getEffectTemplate(1) instanceof ProvokerEffect);
		assertEquals(HitType.PARRYHIT, skillData.getSkillTemplate(1992).getEffectTemplate(1).getHitType());
		assertEquals(HitType.RESISTHIT, skillData.getSkillTemplate(2564).getEffectTemplate(1).getHitType());

		// 1999 CH_SlowCrash_G1: value=762, e3 Silence (not BoostSkillCastingTime!)
		assertEquals(762, skillData.getSkillTemplate(1999).getEffectTemplate(1).getValue());
		assertTrue(skillData.getSkillTemplate(1999).getEffectTemplate(3) instanceof SilenceEffect);

		// 2286/2287 CH_SoaredRock: e3 Silence
		assertTrue(skillData.getSkillTemplate(2286).getEffectTemplate(3) instanceof SilenceEffect);
		assertTrue(skillData.getSkillTemplate(2287).getEffectTemplate(3) instanceof SilenceEffect);

		// 2539 CH_PowerVitality: 10s, +700; 2540 CH_EnhancedPowerAttack: 600/300/300; 3173 CH_Control_G1: ControlEffect
		assertEquals(10000, skillData.getSkillTemplate(2539).getEffectTemplate(2).getDuration2());
		assertEquals(700, ((StatupEffect) skillData.getSkillTemplate(2539).getEffectTemplate(2)).getChange().get(0).getValue());
		assertEquals(600, ((StatupEffect) skillData.getSkillTemplate(2540).getEffectTemplate(2)).getChange().get(0).getValue());
		assertTrue(skillData.getSkillTemplate(3173).getEffectTemplate(1) instanceof ControlEffect);

		// 1213 CH_Chakra penalty 8797 populated; 8594 Magic Mantra IV +120/+150; 1235 enchant_add_dmg=2; 1229 pve_damage=300
		assertEquals(8797, skillData.getSkillTemplate(1213).getPenaltySkillId());
		assertTrue(skillData.getSkillTemplate(8797).getEffectTemplate(1) instanceof ProcMPHealInstantEffect);
		assertEquals(120, ((StatupEffect) skillData.getSkillTemplate(8594).getEffectTemplate(1)).getChange().get(0).getValue());
		assertEquals(150, ((StatupEffect) skillData.getSkillTemplate(8594).getEffectTemplate(2)).getChange().get(0).getValue());
		assertEquals(2, skillData.getSkillTemplate(1235).getEffectTemplate(1).getEnchantAddDmg());
		assertEquals(300, skillData.getSkillTemplate(1229).getPveDamage());
	}
}
