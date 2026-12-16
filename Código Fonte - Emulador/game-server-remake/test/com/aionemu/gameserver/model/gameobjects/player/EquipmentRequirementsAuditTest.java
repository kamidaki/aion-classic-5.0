package com.aionemu.gameserver.model.gameobjects.player;

import static org.junit.jupiter.api.Assertions.*;

import java.io.File;
import java.time.ZoneId;
import java.util.Set;

import javax.xml.bind.JAXBContext;

import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

import com.aionemu.gameserver.configs.main.GSConfig;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.dataholders.ItemData;
import com.aionemu.gameserver.dataholders.PlayerExperienceTable;
import com.aionemu.gameserver.dataholders.SkillData;
import com.aionemu.gameserver.dataholders.SkillTreeData;
import com.aionemu.gameserver.model.Gender;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.account.Account;
import com.aionemu.gameserver.model.account.PlayerAccountData;
import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.items.ItemSlot;
import com.aionemu.gameserver.model.skill.PlayerSkillEntry;
import com.aionemu.gameserver.model.skill.PlayerSkillList;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.model.templates.item.enums.ItemGroup;
import com.aionemu.gameserver.skillengine.effect.WeaponDualEffect;
import com.aionemu.gameserver.skillengine.model.SkillLearnTemplate;

/**
 * Exhaustive automated verification of universal server-side equipment requirement validation
 * (Part I §1 of the Classic 5.0 General Audit):
 * <ul>
 *   <li>Character meeting all requirements (weapons, shields, armors, dual-wield)</li>
 *   <li>Character missing required equip skill (e.g. Phoenix attempting to equip a Shield)</li>
 *   <li>Character with insufficient level</li>
 *   <li>Character with incompatible class</li>
 *   <li>Administrative / GM account (accessLevel = 10) — ZERO bypass permitted</li>
 *   <li>Different weapon, armor, shield, and dual-wield categories + mislabeled item regression</li>
 * </ul>
 *
 * @author Lost Academy Group
 */
class EquipmentRequirementsAuditTest {

	private static ItemData itemData;
	private static SkillTreeData skillTreeData;

	@BeforeAll
	static void loadStaticData() throws Exception {
		GSConfig.TIME_ZONE_ID = ZoneId.of("America/Sao_Paulo");
		itemData = (ItemData) JAXBContext.newInstance(ItemData.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/items/item_templates.xml"));
		DataManager.ITEM_DATA = itemData;

		skillTreeData = (SkillTreeData) JAXBContext.newInstance(SkillTreeData.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/skill_tree/skill_tree.xml"));
		DataManager.SKILL_TREE_DATA = skillTreeData;

		DataManager.SKILL_DATA = (SkillData) JAXBContext.newInstance(SkillData.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/skills/skill_templates.xml"));

		DataManager.PLAYER_EXPERIENCE_TABLE = (PlayerExperienceTable) JAXBContext.newInstance(PlayerExperienceTable.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/player_experience_table.xml"));
	}

	private static Player createTestPlayer(PlayerClass playerClass, int level, Race race, byte accessLevel, boolean learnClassSkills)
		throws Exception {
		PlayerCommonData pcd = new PlayerCommonData(100001);
		pcd.setName("Audit_" + playerClass.name());
		pcd.setPlayerClass(playerClass);
		pcd.setRace(race);
		pcd.setGender(Gender.MALE);
		pcd.setLevel(level);

		Account account = new Account(999);
		account.setAccessLevel(accessLevel);
		Player player = new Player(new PlayerAccountData(pcd, new PlayerAppearance()), account);

		PlayerSkillList skillList = new PlayerSkillList();
		if (learnClassSkills) {
			PlayerClass startClass = playerClass.getStartingClass() != playerClass ? playerClass.getStartingClass() : null;
			for (int lvl = 1; lvl <= level; lvl++) {
				if (lvl < 10 && startClass != null) {
					for (SkillLearnTemplate tpl : skillTreeData.getTemplatesFor(startClass, lvl, race)) {
						if (tpl.isAutolearn() && !tpl.isStigma()) {
							skillList.addSkill(player, tpl.getSkillId(), tpl.getSkillLevel());
						}
					}
				}
				for (SkillLearnTemplate tpl : skillTreeData.getTemplatesFor(playerClass, lvl, race)) {
					if (tpl.isAutolearn() && !tpl.isStigma()) {
						skillList.addSkill(player, tpl.getSkillId(), tpl.getSkillLevel());
					}
				}
			}
		}
		player.setSkillList(skillList);

		// Attach AbyssRank with default Grade 9 Soldier so verifyRankLimits works offline
		AbyssRank abyssRank = new AbyssRank(0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0L);
		player.setAbyssRank(abyssRank);

		return player;
	}

	private static Item findFirstItem(ItemGroup group, int minLvl, int maxLvl) {
		for (ItemTemplate tpl : itemData.getItemTemplates()) {
			if (tpl.getItemGroup() == group
				&& tpl.getLevel() >= minLvl
				&& tpl.getLevel() <= maxLvl
				&& tpl.getRace() == Race.PC_ALL
				&& tpl.getUseLimits().getGenderPermitted() == null
				&& tpl.getUseLimits().getGuildLevelPermitted() == 0) {
				return new Item(500001, tpl);
			}
		}
		fail("No item found for group=" + group + " in level range " + minLvl + ".." + maxLvl);
		return null;
	}

	@Test
	void phoenixCannotEquipShieldEvenWhenAllClassesRestrictMatches() throws Exception {
		// Mercenary Shield (115000011) has restrict="3 3 3 ..." across all classes, but requires Equip Shield skill (7 or 14)
		ItemTemplate shieldTpl = itemData.getItemTemplate(115000011);
		assertNotNull(shieldTpl, "Mercenary Shield 115000011 must exist");
		assertEquals(ItemGroup.SHIELD, shieldTpl.getItemGroup());
		assertArrayEquals(new int[] { 7, 14 }, shieldTpl.getRequiredSkills());

		Player phoenix = createTestPlayer(PlayerClass.PHOENIX, 50, Race.ELYOS, (byte) 0, true);
		assertFalse(phoenix.getSkillList().isSkillPresent(7), "Phoenix must NOT have Shield skill 7");
		assertFalse(phoenix.getSkillList().isSkillPresent(14), "Phoenix must NOT have Shield skill 14");

		Item shield = new Item(600001, shieldTpl);
		assertFalse(phoenix.getEquipment().canUseItemRequirements(shield, false),
			"Phoenix WITHOUT shield skill MUST be blocked from equipping a shield");

		// Compare with Templar & Cleric who DO have shield skill
		Player templar = createTestPlayer(PlayerClass.TEMPLAR, 50, Race.ELYOS, (byte) 0, true);
		assertTrue(templar.getEquipment().canUseItemRequirements(shield, false),
			"Templar WITH shield skill MUST be allowed to equip a shield");

		Player cleric = createTestPlayer(PlayerClass.CLERIC, 50, Race.ELYOS, (byte) 0, true);
		assertTrue(cleric.getEquipment().canUseItemRequirements(shield, false),
			"Cleric WITH shield skill (14) MUST be allowed to equip a shield");
	}

	@Test
	void adminAndGmAccountsHaveZeroBypassForEquipmentRequirements() throws Exception {
		ItemTemplate shieldTpl = itemData.getItemTemplate(115000011);
		Item shield = new Item(600002, shieldTpl);
		Item plate = findFirstItem(ItemGroup.PL_TORSO, 10, 30);

		for (byte accessLevel : new byte[] { 1, 3, 5, 10 }) {
			Player adminPhoenix = createTestPlayer(PlayerClass.PHOENIX, 55, Race.ELYOS, accessLevel, true);
			assertFalse(adminPhoenix.getEquipment().canUseItemRequirements(shield, false),
				"Admin/GM (accessLevel=" + accessLevel + ") Phoenix MUST NOT bypass shield skill requirement");
			assertFalse(adminPhoenix.getEquipment().canUseItemRequirements(plate, false),
				"Admin/GM (accessLevel=" + accessLevel + ") Phoenix MUST NOT bypass plate armor skill requirement");

			Player lowLevelAdminTemplar = createTestPlayer(PlayerClass.TEMPLAR, 1, Race.ELYOS, accessLevel, true);
			assertFalse(lowLevelAdminTemplar.getEquipment().canUseItemRequirements(plate, false),
				"Admin/GM (accessLevel=" + accessLevel + ") Lv1 Templar MUST NOT bypass level requirement");
		}
	}

	@Test
	void validatesWeaponsArmorsLevelsClassesAndSkillsAcrossCategories() throws Exception {
		// 1. All requirements met
		Player phoenix50 = createTestPlayer(PlayerClass.PHOENIX, 50, Race.ELYOS, (byte) 0, true);
		ItemTemplate revolverTpl = itemData.getItemTemplate(101800054); // Novice Phoenix's Aether Revolver
		assertNotNull(revolverTpl);
		assertTrue(phoenix50.getEquipment().canUseItemRequirements(new Item(600010, revolverTpl), false),
			"Phoenix with Gun skill MUST equip Aether Revolver");
		Item leather = findFirstItem(ItemGroup.LT_TORSO, 1, 15);
		assertTrue(phoenix50.getEquipment().canUseItemRequirements(leather, false),
			"Phoenix with Leather skill MUST equip Leather armor");
		Item robe = findFirstItem(ItemGroup.RB_TORSO, 1, 15);
		assertTrue(phoenix50.getEquipment().canUseItemRequirements(robe, false),
			"Phoenix with Basic Clothing skill MUST equip Robe armor");

		// 2. Missing skill -> blocked (even for compatible class if skill not learned)
		Player phoenixNoSkills = createTestPlayer(PlayerClass.PHOENIX, 50, Race.ELYOS, (byte) 0, false);
		assertFalse(phoenixNoSkills.getEquipment().canUseItemRequirements(new Item(600011, revolverTpl), false),
			"Phoenix WITHOUT Gun skill MUST NOT equip Aether Revolver");
		assertFalse(phoenixNoSkills.getEquipment().canUseItemRequirements(leather, false),
			"Phoenix WITHOUT Leather skill MUST NOT equip Leather armor");

		// 3. Insufficient level -> blocked
		ItemTemplate lv50Revolver = itemData.getItemTemplate(101800055); // Elder Flame Revolver (Lv 50)
		assertNotNull(lv50Revolver);
		Player phoenix10 = createTestPlayer(PlayerClass.PHOENIX, 10, Race.ELYOS, (byte) 0, true);
		assertFalse(phoenix10.getEquipment().canUseItemRequirements(new Item(600012, lv50Revolver), false),
			"Lv10 Phoenix MUST NOT equip Lv50 Elder Flame Revolver");

		// 4. Incompatible class -> blocked
		Player sorcerer50 = createTestPlayer(PlayerClass.SORCERER, 50, Race.ELYOS, (byte) 0, true);
		assertFalse(sorcerer50.getEquipment().canUseItemRequirements(leather, false),
			"Sorcerer MUST NOT equip Leather armor");
		Item chain = findFirstItem(ItemGroup.CH_TORSO, 1, 15);
		assertFalse(sorcerer50.getEquipment().canUseItemRequirements(chain, false),
			"Sorcerer MUST NOT equip Chain armor");
		Item plate = findFirstItem(ItemGroup.PL_TORSO, 10, 25);
		assertFalse(sorcerer50.getEquipment().canUseItemRequirements(plate, false),
			"Sorcerer MUST NOT equip Plate armor");
		assertFalse(sorcerer50.getEquipment().canUseItemRequirements(new Item(600013, revolverTpl), false),
			"Sorcerer MUST NOT equip Phoenix Revolver");

		// 5. Dual-wield skill driven (no class hardcoding!)
		assertTrue(WeaponDualEffect.hasDualWieldEffect(phoenix50),
			"Phoenix WITH Advanced Dual-Wielding I (19) MUST be allowed to dual-wield");
		assertFalse(WeaponDualEffect.hasDualWieldEffect(phoenixNoSkills),
			"Phoenix WITHOUT skill 19 MUST NOT be allowed to dual-wield (no class hardcoding)");

		Player templar50 = createTestPlayer(PlayerClass.TEMPLAR, 50, Race.ELYOS, (byte) 0, true);
		assertFalse(WeaponDualEffect.hasDualWieldEffect(templar50),
			"Templar WITHOUT dual-wield skill MUST NOT dual-wield");

		Player gladiatorNoStigma = createTestPlayer(PlayerClass.GLADIATOR, 50, Race.ELYOS, (byte) 0, true);
		assertFalse(WeaponDualEffect.hasDualWieldEffect(gladiatorNoStigma),
			"Gladiator WITHOUT Dual-Wield Stigma (19/360) MUST NOT dual-wield");
		gladiatorNoStigma.getSkillList().addSkill(gladiatorNoStigma, 19, 1);
		assertTrue(WeaponDualEffect.hasDualWieldEffect(gladiatorNoStigma),
			"Gladiator WITH Dual-Wield Stigma skill 19 MUST be allowed to dual-wield");
		assertFalse(WeaponDualEffect.hasDualWieldEffectExcluding(gladiatorNoStigma, Set.of(19)),
			"Removing Gladiator's only Dual-Wield skill MUST revoke dual-wield eligibility");
	}

	@Test
	void previouslyMislabeledWeaponsAndArrowsHaveCorrectItemGroups() {
		assertEquals(ItemGroup.SWORD, itemData.getItemTemplate(100001382).getItemGroup(), "Tahabata Sword must be SWORD");
		assertEquals(ItemGroup.MACE, itemData.getItemTemplate(100101024).getItemGroup(), "Deep Sea Mace must be MACE");
		assertEquals(ItemGroup.DAGGER, itemData.getItemTemplate(100201185).getItemGroup(), "Deep Sea Dagger must be DAGGER");
		assertEquals(ItemGroup.ORB, itemData.getItemTemplate(100501043).getItemGroup(), "Valentine Orb must be ORB");
		assertEquals(ItemGroup.SPELLBOOK, itemData.getItemTemplate(100601095).getItemGroup(), "Valentine Spellbook must be SPELLBOOK");
		assertEquals(ItemGroup.GREATSWORD, itemData.getItemTemplate(100901032).getItemGroup(), "Valentine Greatsword must be GREATSWORD");
		assertEquals(ItemGroup.POLEARM, itemData.getItemTemplate(101300986).getItemGroup(), "Valentine Polearm must be POLEARM");
		assertEquals(ItemGroup.STAFF, itemData.getItemTemplate(101501055).getItemGroup(), "Valentine Staff must be STAFF");
		assertEquals(ItemGroup.BOW, itemData.getItemTemplate(101701071).getItemGroup(), "Valentine Bow must be BOW");
		assertEquals(ItemGroup.ARROW, itemData.getItemTemplate(163000003).getItemGroup(), "Arrow 163000003 must be ARROW, not CL_SHIELD");
		assertEquals(0L, itemData.getItemTemplate(163000003).getItemSlot(), "ARROW must have 0 valid equipment slot mask");
	}
}
