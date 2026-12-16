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
import com.aionemu.gameserver.model.stats.container.StatEnum;
import com.aionemu.gameserver.skillengine.change.Change;
import com.aionemu.gameserver.skillengine.effect.AlwaysResistEffect;
import com.aionemu.gameserver.skillengine.effect.BoostSkillCastingTimeEffect;
import com.aionemu.gameserver.skillengine.effect.CurseEffect;
import com.aionemu.gameserver.skillengine.effect.DeformEffect;
import com.aionemu.gameserver.skillengine.effect.DispelEffect;
import com.aionemu.gameserver.skillengine.effect.OneTimeBoostSkillAttackEffect;
import com.aionemu.gameserver.skillengine.effect.RandomMoveLocEffect;
import com.aionemu.gameserver.skillengine.effect.ReflectorEffect;
import com.aionemu.gameserver.skillengine.effect.SleepEffect;
import com.aionemu.gameserver.skillengine.effect.StatdownEffect;
import com.aionemu.gameserver.skillengine.effect.StatupEffect;
import com.aionemu.gameserver.skillengine.model.DispelCategoryType;
import com.aionemu.gameserver.skillengine.model.HitType;
import com.aionemu.gameserver.skillengine.model.SkillTemplate;

/**
 * Validates full XSD compliance and Classic 5.0 Sorcerer & Spiritmaster audit fixes.
 *
 * @author Lost Academy Group
 */
class MageSkillsAuditTest {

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
	void sorcererFixesMatchOfficialClassic50() {
		// 1366..1369, 1386 MA_IgnicBurn_G1..G5: e2 StatDown MAGICAL_RESIST -200
		for (int id : new int[] { 1366, 1367, 1368, 1369, 1386 }) {
			StatdownEffect e2 = (StatdownEffect) skillData.getSkillTemplate(id).getEffectTemplate(2);
			assertEquals(-200, e2.getChange().get(0).getValue(), "MA_IgnicBurn " + id);
		}

		// 1377..1380, 1390 MA_StoneSkin_G1..G5: e2 StatUp PVP_DEFEND_RATIO +500
		for (int id : new int[] { 1377, 1378, 1379, 1380, 1390 }) {
			StatupEffect e2 = (StatupEffect) skillData.getSkillTemplate(id).getEffectTemplate(2);
			assertEquals(500, e2.getChange().get(0).getValue(), "MA_StoneSkin " + id);
		}

		// 1435..1438, 2213 WI_WindCutter_G1..G5: replaced obsolete bleed with StatDown ElementalDefendAll -150 (20s)
		for (int id : new int[] { 1435, 1436, 1437, 1438, 2213 }) {
			SkillTemplate wc = skillData.getSkillTemplate(id);
			assertTrue(wc.getEffectTemplate(2) instanceof StatdownEffect, "WI_WindCutter " + id);
			assertEquals(20000, wc.getEffectTemplate(2).getDuration2());
			assertEquals(4, ((StatdownEffect) wc.getEffectTemplate(2)).getChange().size());
		}

		// 1440 WI_IllusionDance_G1: added missing e3 AlwaysResist (value=2, 10s)
		SkillTemplate ill = skillData.getSkillTemplate(1440);
		assertEquals(3, ill.getEffects().getEffects().size());
		assertTrue(ill.getEffectTemplate(3) instanceof AlwaysResistEffect);
		assertEquals(2, ill.getEffectTemplate(3).getValue());

		// 1495 WI_Sleep_G1: e1 Sleep + e2 Deform (model=0), no legacy StatUp
		SkillTemplate slp = skillData.getSkillTemplate(1495);
		assertEquals(2, slp.getEffects().getEffects().size());
		assertTrue(slp.getEffectTemplate(1) instanceof SleepEffect);
		assertTrue(slp.getEffectTemplate(2) instanceof DeformEffect);

		// 2316/2317 Scarecrow/Corn Sleep: e1 Sleep + e2 Deform
		for (int id : new int[] { 2316, 2317 }) {
			SkillTemplate s = skillData.getSkillTemplate(id);
			assertEquals(2, s.getEffects().getEffects().size());
			assertTrue(s.getEffectTemplate(2) instanceof DeformEffect);
		}

		// 2534 WI_TurnedMirror_G1: no duplicate e1 collision; 8771 has +3000 MAGICAL_ACCURACY
		SkillTemplate tm = skillData.getSkillTemplate(2534);
		assertEquals(2, tm.getEffects().getEffects().size());
		assertTrue(tm.getEffectTemplate(1) instanceof RandomMoveLocEffect);
		assertTrue(tm.getEffectTemplate(2) instanceof DispelEffect);
		assertEquals(8771, tm.getPenaltySkillId());
		OneTimeBoostSkillAttackEffect tmSys = (OneTimeBoostSkillAttackEffect) skillData.getSkillTemplate(8771).getEffectTemplate(1);
		assertEquals(1, tmSys.getChange().size());
		assertEquals(StatEnum.MAGICAL_ACCURACY, tmSys.getChange().get(0).getStat());
		assertEquals(3000, tmSys.getChange().get(0).getValue());

		// 1433 / 3634 Wi_IcyShield & 8590 proc
		assertEquals(155, ((ReflectorEffect) skillData.getSkillTemplate(1433).getEffectTemplate(1)).getEffectId());
		assertEquals(HitType.EVERYHIT, skillData.getSkillTemplate(3634).getEffectTemplate(1).getHitType());
		SkillTemplate icyProc = skillData.getSkillTemplate(8590);
		assertEquals(3, icyProc.getEffects().getEffects().size());
		BoostSkillCastingTimeEffect icyCast = (BoostSkillCastingTimeEffect) icyProc.getEffectTemplate(3);
		assertEquals(-20, icyCast.getChange().get(0).getValue());

		// 1434 WI_ZeroPoint_G1: value=3852, pve_damage=163, pvp_damage=45; 1557 WI_BurningSoul_G1: enchant_add_dmg=2
		SkillTemplate zp = skillData.getSkillTemplate(1434);
		assertEquals(3852, zp.getEffectTemplate(1).getValue());
		assertEquals(163, zp.getPveDamage());
		assertEquals(45, zp.getPvpDamage());
		assertEquals(2, skillData.getSkillTemplate(1557).getEffectTemplate(1).getEnchantAddDmg());
	}

	@Test
	void spiritmasterFixesMatchOfficialClassic50() {
		// 1663, 2217, 2223, 2237 EL_Enfeeblement_G1..G4: negative BoostSkillCastingTime (-50)
		for (int id : new int[] { 1663, 2217, 2223, 2237 }) {
			BoostSkillCastingTimeEffect e3 = (BoostSkillCastingTimeEffect) skillData.getSkillTemplate(id).getEffectTemplate(3);
			assertEquals(-50, e3.getChange().get(0).getValue(), "EL_Enfeeblement " + id + " must slow casting (-50)");
		}

		// 1781 / 1782 EL_FireFear / EL_WaterFear: 3 effects (no legacy StatDown)
		assertEquals(3, skillData.getSkillTemplate(1781).getEffects().getEffects().size());
		assertEquals(3, skillData.getSkillTemplate(1782).getEffects().getEffects().size());

		// 2009 / 3122 EL_EnervationCurse_G1..G2: 20s duration, req_dispel_level=5, -2000/-2200, e2 HEAL_BOOST -700
		SkillTemplate ec1 = skillData.getSkillTemplate(2009);
		assertEquals(5, ec1.getReqDispelLevel());
		assertEquals(20000, ec1.getEffectTemplate(1).getDuration2());
		assertEquals(-2000, ((CurseEffect) ec1.getEffectTemplate(1)).getChange().get(0).getValue());
		StatdownEffect ec1e2 = (StatdownEffect) ec1.getEffectTemplate(2);
		assertEquals(StatEnum.HEAL_BOOST, ec1e2.getChange().get(0).getStat());
		assertEquals(-700, ec1e2.getChange().get(0).getValue());

		SkillTemplate ec2 = skillData.getSkillTemplate(3122);
		assertEquals(5, ec2.getReqDispelLevel());
		assertEquals(20000, ec2.getEffectTemplate(1).getDuration2());
		assertTrue(ec2.getEffectTemplate(2) instanceof StatdownEffect);

		// 2298 / 2299 EL_ElementTransfer_G1..G2: BUFF dispel + e2 ElementalDefendAll +200
		for (int id : new int[] { 2298, 2299 }) {
			SkillTemplate et = skillData.getSkillTemplate(id);
			assertEquals(DispelCategoryType.BUFF, et.getDispelCategory());
			assertEquals(2, et.getEffects().getEffects().size());
			assertEquals(4, ((StatupEffect) et.getEffectTemplate(2)).getChange().size());
		}

		// 2535 / 8772 EL_ConnectBoost_G1: 120s, BOOST_MAGICAL_SKILL +250, MAGICAL_ACCURACY +150
		for (int id : new int[] { 2535, 8772 }) {
			StatupEffect cb = (StatupEffect) skillData.getSkillTemplate(id).getEffectTemplate(1);
			assertEquals(120000, cb.getDuration2());
			for (Change ch : cb.getChange()) {
				if (ch.getStat() == StatEnum.BOOST_MAGICAL_SKILL)
					assertEquals(250, ch.getValue());
				else if (ch.getStat() == StatEnum.MAGICAL_ACCURACY)
					assertEquals(150, ch.getValue());
			}
		}

		// 1755 EL_DrainEnergy_G1: value=292, pvp_damage=130; 2295 EL_VacuumExplosion_G1: enchant_add_dmg=2; 2675 penalty 8847
		SkillTemplate de = skillData.getSkillTemplate(1755);
		assertEquals(292, de.getEffectTemplate(1).getValue());
		assertEquals(130, de.getPvpDamage());
		assertEquals(2, skillData.getSkillTemplate(2295).getEffectTemplate(1).getEnchantAddDmg());
		assertEquals(8847, skillData.getSkillTemplate(2675).getPenaltySkillId());
		assertEquals(160, skillData.getSkillTemplate(1625).getPveDamage());

		// 1968 Remove Shock: arStunLike +2000
		StatupEffect rs = (StatupEffect) skillData.getSkillTemplate(1968).getEffectTemplate(2);
		assertEquals(2000, rs.getChange().get(0).getValue());
	}
}
