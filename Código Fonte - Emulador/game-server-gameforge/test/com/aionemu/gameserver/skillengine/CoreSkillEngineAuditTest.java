package com.aionemu.gameserver.skillengine;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.File;
import java.io.StringReader;
import java.util.ArrayList;
import java.util.List;

import javax.xml.XMLConstants;
import javax.xml.bind.JAXBContext;
import javax.xml.bind.Unmarshaller;
import javax.xml.validation.SchemaFactory;

import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.controllers.attack.AttackStatus;
import com.aionemu.gameserver.dataholders.MotionData;
import com.aionemu.gameserver.dataholders.SkillData;
import com.aionemu.gameserver.dataholders.SkillTreeData;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.templates.item.enums.ItemGroup;
import com.aionemu.gameserver.skillengine.effect.BlinkAtkEffect;
import com.aionemu.gameserver.skillengine.effect.EffectTemplate;
import com.aionemu.gameserver.skillengine.effect.MpAtkDrainInstantEffect;
import com.aionemu.gameserver.skillengine.effect.ProcMpAtkDrainInstantEffect;
import com.aionemu.gameserver.skillengine.effect.ProvokerEffect;
import com.aionemu.gameserver.skillengine.effect.SkillLauncherEffect;
import com.aionemu.gameserver.skillengine.model.ChainSkills;
import com.aionemu.gameserver.skillengine.model.Effect;
import com.aionemu.gameserver.skillengine.model.HitType;
import com.aionemu.gameserver.skillengine.model.SkillLearnTemplate;
import com.aionemu.gameserver.skillengine.model.SkillTemplate;
import com.aionemu.gameserver.skillengine.model.WeaponTypeWrapper;

/**
 * Behavioral and schema-binding verification tests for Classic 5.0 Core SkillEngine fixes.
 *
 * @author Lost Academy Group
 */
class CoreSkillEngineAuditTest {

	@Test
	void skillsXsdValidatesNewClassic50AttributesAndEffects() throws Exception {
		String xml = """
			<?xml version="1.0" encoding="UTF-8"?>
			<skill_data>
				<skill_template skill_id="59901" name_en="Test Core 5.0" nameId="1" stack="TEST_CORE" lvl="1"
					skilltype="MAGICAL" skillsubtype="ATTACK" tslot="DEBUFF" activation="ACTIVE" duration="0"
					pve_damage="300" counter_skill="PARRY RESIST" counter_time="6000" glide_only="true"
					ultra_skill="true" ultra_damage_boost="300">
					<properties first_target="TARGET" target_type="ONLYONE" target_valid_hppercent="20" />
					<effects>
						<blinkatk e="1" distance="15" />
						<spellatkinstant e="2" value="500" delta="10" element="DARK" enchant_add_dmg="4" preeffect="1" />
						<mpatkdraininstant e="3" value="92" delta="2" mp_percent="100" element="DARK" />
						<skilllauncher e="4" skill_id="59902" prob="50" preeffect="2" />
					</effects>
				</skill_template>
				<skill_template skill_id="59902" name_en="Test Provoker" nameId="2" stack="TEST_PROV" lvl="1"
					skilltype="MAGICAL" skillsubtype="BUFF" tslot="NOSHOW" activation="PASSIVE" duration="0">
					<properties first_target="ME" />
					<effects>
						<provoker e="1" skill_id="59903" provoke_target="ME" hittype="BLOCK_OR_RESIST" hittypeprob2="1000" />
						<provoker e="2" skill_id="59903" provoke_target="ME" hittype="PARRY_OR_RESIST" hittypeprob2="1000" />
						<procmpatkdraininstant e="3" value="100" delta="1" mp_percent="100" element="WATER" />
					</effects>
				</skill_template>
			</skill_data>
			""";

		JAXBContext ctx = JAXBContext.newInstance(SkillData.class);
		Unmarshaller u = ctx.createUnmarshaller();
		u.setSchema(SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI)
			.newSchema(new File("data/static_data/skills/skills.xsd")));
		SkillData data = (SkillData) u.unmarshal(new StringReader(xml));

		SkillTemplate st1 = data.getSkillTemplate(59901);
		assertNotNull(st1);
		assertEquals(300, st1.getPveDamage());
		assertEquals(List.of(AttackStatus.PARRY, AttackStatus.RESIST), st1.getCounterSkills());
		assertEquals(AttackStatus.PARRY, st1.getCounterSkill());
		assertEquals(6000, st1.getCounterTime());
		assertTrue(st1.isGlideOnly());
		assertTrue(st1.isUltraSkill());
		assertEquals(300, st1.getUltraDamageBoost());
		assertEquals(20, st1.getProperties().getTargetValidHpPercent());

		List<EffectTemplate> e1 = st1.getEffects().getEffects();
		assertTrue(e1.get(0) instanceof BlinkAtkEffect);
		assertEquals(4, e1.get(1).getEnchantAddDmg());
		assertTrue(e1.get(2) instanceof MpAtkDrainInstantEffect);
		assertTrue(e1.get(3) instanceof SkillLauncherEffect);

		SkillTemplate st2 = data.getSkillTemplate(59902);
		assertNotNull(st2);
		List<EffectTemplate> e2 = st2.getEffects().getEffects();
		assertEquals(HitType.BLOCK_OR_RESIST, ((ProvokerEffect) e2.get(0)).getHitType());
		assertEquals(HitType.PARRY_OR_RESIST, ((ProvokerEffect) e2.get(1)).getHitType());
		assertTrue(e2.get(2) instanceof ProcMpAtkDrainInstantEffect);
	}

	@Test
	void motionDataLoadsAllClassic50WeaponsAndMotions() throws Exception {
		JAXBContext ctx = JAXBContext.newInstance(MotionData.class);
		Unmarshaller u = ctx.createUnmarshaller();
		u.setSchema(SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI)
			.newSchema(new File("data/static_data/skills/motion_times.xsd")));
		MotionData motionData = (MotionData) u.unmarshal(new File("data/static_data/skills/motion_times.xml"));

		assertTrue(motionData.size() > 250, "MotionData should contain Classic 5.0 motions");
		assertNotNull(motionData.getMotionTime("ElecATK1"), "Revenant 2blade motion should be loaded");
		assertNotNull(motionData.getMotionTime("LUBackATK"), "Luminess dimensionsword motion should be loaded");
		assertNotNull(motionData.getMotionTime("BMShortP"), "Brawler gauntlet motion should be loaded");
		assertNotNull(motionData.getMotionTime("RBFinalATK"), "Soul Reaper runesword motion should be loaded");
		assertNotNull(motionData.getMotionTime("RapidShot5"), "Phoenix gun motion should be loaded");

		// WeaponTypeWrapper normalizes GUN_1H to GUN
		assertEquals(new WeaponTypeWrapper(ItemGroup.GUN, null), new WeaponTypeWrapper(ItemGroup.GUN_1H, null));
		assertEquals(new WeaponTypeWrapper(ItemGroup.GUN, ItemGroup.GUN), new WeaponTypeWrapper(ItemGroup.GUN_1H, ItemGroup.GUN_1H));
	}

	@Test
	void chainSkillsCategoryComparisonIsCaseInsensitive() {
		ChainSkills chains = new ChainSkills();
		chains.updateChain("FI_Chain_1th", null, 5000, false);
		chains.updateChain("fi_chain_1th", null, 5000, false);
		assertEquals(2, chains.getCurrentChainCount("FI_CHAIN_1TH"));
		assertTrue(chains.getPreviousChainSkill().getCategory().isEmpty());
	}

	@Test
	void effectSuccessEffectsPreservePositionOrder() throws Exception {
		String xml = """
			<?xml version="1.0" encoding="UTF-8"?>
			<skill_data>
				<skill_template skill_id="59905" name_en="Order Test" nameId="5" stack="ORDER_TEST" lvl="1"
					skilltype="MAGICAL" skillsubtype="BUFF" tslot="BUFF" activation="ACTIVE" duration="0">
					<properties first_target="ME" />
					<effects>
						<dummy e="1" duration2="1000" />
						<dummy e="2" duration2="2000" />
						<dummy e="3" duration2="3000" />
						<dummy e="4" duration2="4000" />
					</effects>
				</skill_template>
			</skill_data>
			""";
		JAXBContext ctx = JAXBContext.newInstance(SkillData.class);
		SkillData data = (SkillData) ctx.createUnmarshaller().unmarshal(new StringReader(xml));
		SkillTemplate st = data.getSkillTemplate(59905);
		Effect effect = new Effect(null, null, st, 1);
		// Insert out of order
		effect.addSuccessEffect(st.getEffectTemplate(4));
		effect.addSuccessEffect(st.getEffectTemplate(2));
		effect.addSuccessEffect(st.getEffectTemplate(1));
		effect.addSuccessEffect(st.getEffectTemplate(3));
		List<Integer> positions = new ArrayList<>();
		for (EffectTemplate et : effect.getSuccessEffects())
			positions.add(et.getPosition());
		assertEquals(List.of(1, 2, 3, 4), positions);
	}

	@Test
	void skillTreeDataDoesNotDuplicateAllClassTemplates() throws Exception {
		String xml = """
			<?xml version="1.0" encoding="UTF-8"?>
			<skill_tree>
				<skill classId="ALL" skillId="283" skillLevel="1" name="Remove Shock I" minLevel="1" autolearn="true" race="PC_ALL" />
			</skill_tree>
			""";
		JAXBContext ctx = JAXBContext.newInstance(SkillTreeData.class);
		SkillTreeData tree = (SkillTreeData) ctx.createUnmarshaller().unmarshal(new StringReader(xml));
		List<SkillLearnTemplate> forGlad = tree.getTemplatesFor(PlayerClass.GLADIATOR, 1, Race.ELYOS);
		assertEquals(1, forGlad.size(), "PlayerClass.ALL skill should appear exactly once for a specific class");
		List<SkillLearnTemplate> byId = tree.getTemplatesForSkill(283, PlayerClass.GLADIATOR, Race.ELYOS);
		assertEquals(1, byId.size(), "templatesById should not duplicate PlayerClass.ALL 26 times");
	}
}
