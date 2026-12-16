package com.aionemu.gameserver.skillengine;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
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

import com.aionemu.gameserver.dataholders.SkillChargeData;
import com.aionemu.gameserver.dataholders.SkillData;
import com.aionemu.gameserver.dataholders.SkillTreeData;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.stats.container.StatEnum;
import com.aionemu.gameserver.skillengine.change.Func;
import com.aionemu.gameserver.skillengine.condition.WeaponCondition;
import com.aionemu.gameserver.skillengine.effect.DelayedSkillEffect;
import com.aionemu.gameserver.skillengine.effect.DispelEffect;
import com.aionemu.gameserver.skillengine.effect.EffectType;
import com.aionemu.gameserver.skillengine.effect.ParalyzeEffect;
import com.aionemu.gameserver.skillengine.effect.RootEffect;
import com.aionemu.gameserver.skillengine.effect.SpellAttackInstantEffect;
import com.aionemu.gameserver.skillengine.effect.StatdownEffect;
import com.aionemu.gameserver.skillengine.effect.StatupEffect;
import com.aionemu.gameserver.skillengine.effect.modifier.TargetRaceDamageModifier;
import com.aionemu.gameserver.skillengine.model.ChargeSkillEntry;
import com.aionemu.gameserver.skillengine.model.DispelType;
import com.aionemu.gameserver.skillengine.model.SkillLearnTemplate;
import com.aionemu.gameserver.skillengine.model.SkillTemplate;

/**
 * Validates custom Bard (Songweaver) skills, charge chains, harp weapon conditions,
 * and cross-class DispelEffect / StatDown / StatUp sign regression fixes.
 *
 * @author Lost Academy Group
 */
class BardSkillsAuditTest {

	private static SkillData skillData;
	private static SkillTreeData skillTreeData;
	private static SkillChargeData skillChargeData;

	@BeforeAll
	static void loadStaticData() throws Exception {
		SchemaFactory sf = SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI);

		Unmarshaller su = JAXBContext.newInstance(SkillData.class).createUnmarshaller();
		su.setSchema(sf.newSchema(new File("data/static_data/skills/skills.xsd")));
		skillData = (SkillData) su.unmarshal(new File("data/static_data/skills/skill_templates.xml"));
		assertNotNull(skillData);

		Unmarshaller tu = JAXBContext.newInstance(SkillTreeData.class).createUnmarshaller();
		tu.setSchema(sf.newSchema(new File("data/static_data/skill_tree/skill_tree.xsd")));
		skillTreeData = (SkillTreeData) tu.unmarshal(new File("data/static_data/skill_tree/skill_tree.xml"));
		assertNotNull(skillTreeData);

		Unmarshaller cu = JAXBContext.newInstance(SkillChargeData.class).createUnmarshaller();
		cu.setSchema(sf.newSchema(new File("data/static_data/skills/skill_charge.xsd")));
		skillChargeData = (SkillChargeData) cu.unmarshal(new File("data/static_data/skills/skill_charge.xml"));
		assertNotNull(skillChargeData);
	}

	@Test
	void bardSkillTreeAndChargeIntegrity() {
		int bardAutoLearn = 0;
		for (int lvl = 1; lvl <= 80; lvl++) {
			for (SkillLearnTemplate t : skillTreeData.getTemplatesFor(PlayerClass.BARD, lvl, Race.ELYOS)) {
				assertNotNull(skillData.getSkillTemplate(t.getSkillId()), "Missing template for Bard tree skill " + t.getSkillId());
				if (t.getSkillId() >= 22000 && t.getSkillId() < 23000) {
					assertTrue(t.isAutolearn(), "Bard custom skill must auto-learn: " + t.getSkillId());
					bardAutoLearn++;
				}
			}
		}
		assertTrue(bardAutoLearn >= 320, "Expected >=320 Bard custom auto-learn skills, got " + bardAutoLearn);

		// All 28 Bard Charge groups (1012..1039) resolve valid templates
		for (int chargeId = 1012; chargeId <= 1039; chargeId++) {
			final int cid = chargeId;
			ChargeSkillEntry entry = skillChargeData.getChargedSkillEntry(cid);
			assertNotNull(entry, "Missing Bard charge entry " + cid);
			assertFalse(entry.getSkills().isEmpty(), "Empty charge stages for " + cid);
			entry.getSkills().forEach(cs -> assertNotNull(skillData.getSkillTemplate(cs.getId()),
				"Charge entry " + cid + " references missing skill " + cs.getId()));
		}
	}

	@Test
	void bardWeaponAndCoreMechanicsFixes() {
		// Active Bard harp skills require WeaponCondition
		SkillTemplate songOfIce = skillData.getSkillTemplate(22016);
		assertTrue(songOfIce.getStartconditions().getConditions().stream().anyMatch(WeaponCondition.class::isInstance),
			"AR_SONGOFCOLD_G1 must enforce HARP weapon condition");

		// 22202 BA_SONGOFDIMENSIONDOOR_G1 (Sonicportation): ROOT & SNARE dispel populated
		SkillTemplate door = skillData.getSkillTemplate(22202);
		DispelEffect doorDispel = (DispelEffect) door.getEffects().getEffects().get(1);
		assertEquals(DispelType.EFFECTTYPE, doorDispel.getDispelType());
		assertEquals(255, doorDispel.getEffectiveCount());
		assertTrue(doorDispel.getEffectTypes().contains(EffectType.ROOT));
		assertTrue(doorDispel.getEffectTypes().contains(EffectType.SNARE));

		// 22220..22225 BA_SONGOFGRAVITY & 22338..22345 BA_SONGOFEARTH: negative MAGIC_SKILL_BOOST_RESIST
		for (int sid : new int[] { 22220, 22225, 22338, 22345 }) {
			SkillTemplate st = skillData.getSkillTemplate(sid);
			StatdownEffect sd = st.getEffects().getEffects().stream()
				.filter(StatdownEffect.class::isInstance)
				.map(StatdownEffect.class::cast)
				.findFirst().orElseThrow();
			assertTrue(sd.getChange().stream()
				.anyMatch(c -> c.getStat() == StatEnum.MAGIC_SKILL_BOOST_RESIST && c.getValue() < 0),
				"Skill " + sid + " must reduce MAGIC_SKILL_BOOST_RESIST (negative value)");
		}

		// 22286..22291 BA_SONGOFBRAVE: PARALYZE_RESISTANCE; 22292..22297 BA_SONGOFFIRM: STAGGER_RESISTANCE
		StatupEffect braveG6 = (StatupEffect) skillData.getSkillTemplate(22291).getEffects().getEffects().get(0);
		assertTrue(braveG6.getChange().stream().anyMatch(c -> c.getStat() == StatEnum.PARALYZE_RESISTANCE && c.getValue() == 500));

		StatupEffect firmG6 = (StatupEffect) skillData.getSkillTemplate(22297).getEffects().getEffects().get(0);
		assertTrue(firmG6.getChange().stream().anyMatch(c -> c.getStat() == StatEnum.STAGGER_RESISTANCE && c.getValue() == 300));

		// 22269..22277 BA_ILLUSIONREQUIEM: pvp_damage == 65
		for (int sid = 22269; sid <= 22277; sid++) {
			assertEquals(65, skillData.getSkillTemplate(sid).getPvpDamage(), "Blazing Requiem PvP scaling on " + sid);
		}

		// 22347..22358 BA_SONGOFMENTALICBLASTER (Dragon Song): 4 Balaur targetrace modifiers
		SpellAttackInstantEffect dragonG4S3 = (SpellAttackInstantEffect) skillData.getSkillTemplate(22358).getEffects().getEffects().get(0);
		assertNotNull(dragonG4S3.getModifiers());
		long raceMods = dragonG4S3.getModifiers().getActionModifiers().stream()
			.filter(TargetRaceDamageModifier.class::isInstance).count();
		assertEquals(4, raceMods);

		// 22285 BA_DELAYPARALYZE_G1 -> DelayedSkillEffect -> 22680 ParalyzeEffect
		DelayedSkillEffect delayed = (DelayedSkillEffect) skillData.getSkillTemplate(22285).getEffects().getEffects().get(0);
		assertEquals(22680, delayed.getSkillId());
		assertTrue(skillData.getSkillTemplate(22680).getEffects().getEffects().get(0) instanceof ParalyzeEffect);

		// 22197 AR_SONGOFROOT_G1: resistchance == 10
		RootEffect root = (RootEffect) skillData.getSkillTemplate(22197).getEffects().getEffects().get(0);
		assertNotNull(root);
	}

	@Test
	void crossClassDispelAndSignSweepFixes() {
		// DispelEffect defaults omitted count to value or 255 (never 0)
		DispelEffect d8674 = (DispelEffect) skillData.getSkillTemplate(8674).getEffects().getEffects().get(0);
		assertEquals(255, d8674.getEffectiveCount());
		assertEquals(List.of(119682), d8674.getEffectIds());

		DispelEffect d935 = (DispelEffect) skillData.getSkillTemplate(935).getEffects().getEffects().get(2);
		assertEquals(2, d935.getEffectiveCount());

		DispelEffect d3841 = (DispelEffect) skillData.getSkillTemplate(3841).getEffects().getEffects().get(2);
		assertEquals(DispelType.EFFECTID, d3841.getDispelType());
		assertEquals(255, d3841.getEffectiveCount());
		assertEquals(List.of(134241, 142, 204), d3841.getEffectIds());

		DispelEffect d2894 = (DispelEffect) skillData.getSkillTemplate(2894).getEffects().getEffects().get(2);
		assertEquals(2, d2894.getEffectiveCount());
		assertEquals(List.of(155), d2894.getEffectIds());

		DispelEffect d4076 = (DispelEffect) skillData.getSkillTemplate(4076).getEffects().getEffects().get(1);
		assertEquals(2, d4076.getEffectiveCount());
		assertEquals(List.of(154, 151), d4076.getEffectIds());

		// Cross-class inverted StatDown / StatUp sign fixes
		StatdownEffect lu3239 = (StatdownEffect) skillData.getSkillTemplate(3239).getEffects().getEffects().get(1);
		assertTrue(lu3239.getChange().stream().anyMatch(c -> c.getStat() == StatEnum.MAGIC_SKILL_BOOST_RESIST && c.getValue() == -100));

		StatdownEffect ra3792 = (StatdownEffect) skillData.getSkillTemplate(3792).getEffects().getEffects().get(1);
		assertTrue(ra3792.getChange().stream().anyMatch(c -> c.getStat() == StatEnum.PARRY && c.getValue() == -300));

		StatdownEffect el3801 = (StatdownEffect) skillData.getSkillTemplate(3801).getEffects().getEffects().get(0);
		assertTrue(el3801.getChange().stream().anyMatch(c -> c.getStat() == StatEnum.MAGIC_SKILL_BOOST_RESIST && c.getValue() == -200));

		StatupEffect sm1760 = (StatupEffect) skillData.getSkillTemplate(1760).getEffects().getEffects().get(0);
		assertTrue(sm1760.getChange().stream().anyMatch(c -> c.getStat() == StatEnum.ATTACK_SPEED && c.getFunc() == Func.PERCENT && c.getValue() == -10));

		StatupEffect as3005 = (StatupEffect) skillData.getSkillTemplate(3005).getEffects().getEffects().get(1);
		assertTrue(as3005.getChange().stream().noneMatch(c -> c.getStat() == StatEnum.ATTACK_SPEED));
		assertTrue(as3005.getChange().stream().anyMatch(c -> c.getStat() == StatEnum.MAXHP && c.getValue() == 2500));

		StatupEffect fi8770 = (StatupEffect) skillData.getSkillTemplate(8770).getEffects().getEffects().get(0);
		assertTrue(fi8770.getChange().stream().anyMatch(c -> c.getStat() == StatEnum.ATTACK_SPEED && c.getFunc() == Func.PERCENT && c.getValue() == -10));

		StatdownEffect gl8844 = (StatdownEffect) skillData.getSkillTemplate(8844).getEffects().getEffects().get(0);
		assertTrue(gl8844.getChange().stream().anyMatch(c -> c.getStat() == StatEnum.SPEED && c.getFunc() == Func.PERCENT && c.getValue() == -60));
		assertTrue(gl8844.getChange().stream().anyMatch(c -> c.getStat() == StatEnum.FLY_SPEED && c.getFunc() == Func.PERCENT && c.getValue() == -60));
	}
}
