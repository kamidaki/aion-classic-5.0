package com.aionemu.gameserver.services;

import java.util.List;
import java.util.Locale;

import com.aionemu.gameserver.dataholders.ClassicItemSystemsData;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.PlayerMoros;
import com.aionemu.gameserver.model.items.ItemSlot;
import com.aionemu.gameserver.model.items.ManaStone;
import com.aionemu.gameserver.model.items.RandomBonusEffect;
import com.aionemu.gameserver.model.skill.PlayerSkillEntry;
import com.aionemu.gameserver.model.stats.calc.functions.StatFunction;
import com.aionemu.gameserver.model.stats.container.StatEnum;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.model.templates.item.enums.ItemGroup;

/**
 * Power Talent (Combat Talent) calculation implementing all canonical Classic 5.0
 * client_combat_power_rule.xml categories loaded in {@link ClassicItemSystemsData}:
 * character_level, character_exp, moros_level, item_quality, item_level,
 * enchant_count, additional_option, enchant_option, skill, and title.
 *
 * @author Lost Academy Group
 */
public final class CombatTalentService {

	private CombatTalentService() {
	}

	public static int calculateCombatPower(Player player) {
		if (player == null || !player.getCommonData().isDaeva() || DataManager.CLASSIC_ITEM_SYSTEMS_DATA == null)
			return 0;
		ClassicItemSystemsData rules = DataManager.CLASSIC_ITEM_SYSTEMS_DATA;
		long total = 0;

		// 1. character_level
		total += rules.getPower("character_level", Integer.toString(player.getLevel()));

		// 2. character_exp (Lv66+ progression milestones in client_combat_power_rule.xml)
		total += characterExpPower(player, rules);

		// 3. moros_level (Moreth, Chronicle of Time — unlocked at Lv 50+ per official Classic 5.0 captures)
		PlayerMoros moros = player.getMoros();
		if (moros != null && moros.getLevel() > 0 && com.aionemu.gameserver.services.player.MorosService.isUnlocked(player)) {
			total += rules.getPower("moros_level", Integer.toString(moros.getLevel()));
		}

		// 4. Equipped items (item_quality, item_level, enchant_count, additional_option, enchant_option)
		if (player.getEquipment() != null) {
			for (Item item : player.getEquipment().getEquippedItems()) {
				if (item != null && (item.getEquipmentSlot() & ItemSlot.MAIN_OFF_OR_SUB_OFF.getSlotIdMask()) == 0) {
					total += calculateItemPower(item);
				}
			}
		}

		// 5. Learned & equipment-assigned skills
		if (player.getSkillList() != null) {
			for (PlayerSkillEntry skill : player.getSkillList().getAllSkills()) {
				total += rules.getPower("skill", Integer.toString(skill.getSkillId()));
			}
		}

		// 6. Active title contribution (if bonus title equipped)
		total += titlePower(player, rules);

		return (int) Math.min(Integer.MAX_VALUE, Math.max(0L, total));
	}

	public static int calculateItemPower(Item item) {
		if (item == null || item.getItemTemplate() == null || DataManager.CLASSIC_ITEM_SYSTEMS_DATA == null)
			return 0;
		ItemTemplate template = item.getItemTemplate();
		if (template.isStigma() || template.getItemGroup() == ItemGroup.POWER_SHARDS)
			return 0;
		ClassicItemSystemsData rules = DataManager.CLASSIC_ITEM_SYSTEMS_DATA;
		long total = basePower(template, rules)
			+ rules.getPower("enchant_count", Integer.toString(item.getEnchantLevel()))
			+ randomBonusPower(item.getBonusStatsEffect(), rules);
		if (item.hasManaStones()) {
			for (ManaStone stone : item.getItemStones()) {
				total += stonePower(stone, rules);
			}
		}
		if (item.hasFusionedItem()) {
			total += basePower(item.getFusionedItemTemplate(), rules)
				+ randomBonusPower(item.getFusionedItemBonusStatsEffect(), rules);
			if (item.hasFusionStones()) {
				for (ManaStone stone : item.getFusionStones()) {
					total += stonePower(stone, rules);
				}
			}
		}
		return (int) Math.min(Integer.MAX_VALUE, Math.max(0L, total));
	}

	private static long characterExpPower(Player player, ClassicItemSystemsData rules) {
		int level = player.getLevel();
		if (level < 66)
			return 0;
		// client_combat_power_rule.xml defines 40 milestones per race (1..40 for Elyos, 41..80 for Asmodians) across Lv66..75
		int levelsCompleted = Math.min(10, level - 65);
		int baseOffset = player.getRace() != null && player.getRace().getRaceId() == 1 ? 40 : 0;
		long total = 0;
		for (int i = 1; i <= levelsCompleted; i++) {
			total += rules.getPower("character_exp", Integer.toString(baseOffset + i));
		}
		return total;
	}

	private static long titlePower(Player player, ClassicItemSystemsData rules) {
		if (DataManager.TITLE_DATA == null)
			return 0;
		int bonusTitleId = player.getCommonData().getBonusTitleId();
		if (bonusTitleId <= 0)
			bonusTitleId = player.getCommonData().getTitleId();
		if (bonusTitleId <= 0)
			return 0;
		var title = DataManager.TITLE_DATA.getTitleTemplate(bonusTitleId);
		if (title == null || title.getModifiers() == null || title.getModifiers().isEmpty())
			return 0;
		return rules.getPower("title", "common");
	}

	private static int basePower(ItemTemplate template, ClassicItemSystemsData rules) {
		if (template == null)
			return 0;
		String quality = template.getItemQuality().name().toLowerCase(Locale.ROOT);
		if (quality.equals("legendary"))
			quality = "legend";
		if (quality.equals("mythic"))
			quality = "divinity";
		return template.getCombatPower() + rules.getPower("item_quality", quality)
			+ rules.getPower("item_level", Integer.toString(template.getLevel()));
	}

	private static long randomBonusPower(RandomBonusEffect effect, ClassicItemSystemsData rules) {
		if (effect == null || effect.getStats() == null)
			return 0;
		long total = 0;
		for (StatFunction fn : effect.getStats()) {
			String key = toClientStatKey(fn.getName(), fn.getValue());
			if (key != null) {
				total += rules.getPower("additional_option", key);
			}
		}
		return total;
	}

	private static int stonePower(ManaStone stone, ClassicItemSystemsData rules) {
		if (stone == null || DataManager.ITEM_DATA == null)
			return 0;
		ItemTemplate template = DataManager.ITEM_DATA.getItemTemplate(stone.getItemId());
		if (template == null)
			return 0;
		if (template.getCombatPower() > 0)
			return template.getCombatPower();
		List<StatFunction> mods = template.getModifiers();
		if (mods == null || mods.isEmpty())
			return 0;
		int total = 0;
		for (StatFunction fn : mods) {
			String key = toClientStatKey(fn.getName(), fn.getValue());
			if (key != null) {
				total += rules.getPower("enchant_option", key);
			}
		}
		return total;
	}

	static String toClientStatKey(StatEnum stat, int value) {
		if (stat == null || value <= 0)
			return null;
		String name = switch (stat) {
			case POWER -> "str";
			case HEALTH -> "vit";
			case ACCURACY -> "dex";
			case AGILITY -> "agi";
			case KNOWLEDGE -> "kno";
			case WILL -> "wil";
			case MAXHP -> "maxhp";
			case MAXMP -> "maxmp";
			case FLY_TIME -> "maxfp";
			case PHYSICAL_ATTACK -> "phyattack";
			case PHYSICAL_ACCURACY -> "hitaccuracy";
			case PHYSICAL_CRITICAL -> "critical";
			case CRITICAL_DAMAGE_BOOST -> "criticaldamageboost";
			case BLOCK -> "block";
			case EVASION -> "dodge";
			case PARRY -> "parry";
			case CONCENTRATION -> "concentration";
			case MAGICAL_CRITICAL -> "magicalcritical";
			case MAGICAL_ACCURACY -> "magicalhitaccuracy";
			case MAGICAL_RESIST -> "magicalresist";
			case BOOST_MAGICAL_SKILL -> "magicalskillboost";
			case MAGIC_SKILL_BOOST_RESIST -> "magicalskillboostresist";
			case HEAL_BOOST -> "healskillboost";
			case PHYSICAL_CRITICAL_RESIST -> "physicalcriticalreducerate";
			case MAGICAL_CRITICAL_RESIST -> "magicalcriticalreducerate";
			case ALLRESIST -> "elementaldefendall";
			case PVP_ATTACK_RATIO, PVE_ATTACK_RATIO -> "allattackratio";
			case PVP_DEFEND_RATIO, PVE_DEFEND_RATIO -> "alldefendratio";
			default -> null;
		};
		return name == null ? null : name + " " + value;
	}
}
