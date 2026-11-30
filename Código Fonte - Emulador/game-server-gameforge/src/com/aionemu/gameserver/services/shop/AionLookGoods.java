package com.aionemu.gameserver.services.shop;

import com.aionemu.gameserver.model.Gender;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.model.templates.item.ItemUseLimits;

/**
 * Immutable catalog entry for the unified database-backed Aion Look (SHIFT+R -> SHOP) store.
 */
public final class AionLookGoods {

	public enum ShopSubType {
		SKIN,
		STIGMA,
		FOOD,
		SCROLL,
		CANDY,
		PET;

		public static ShopSubType fromString(String value) {
			if (value == null) return SKIN;
			try {
				return ShopSubType.valueOf(value.trim().toUpperCase());
			} catch (IllegalArgumentException e) {
				return SKIN;
			}
		}
	}

	public static final int CAT_SKINS          = 1;
	public static final int CAT_SKINS_REMODELS = 1;
	public static final int CAT_STIGMAS        = 2;
	public static final int CAT_CANDIES        = 3;
	public static final int CAT_CANDIES_PETS   = 3;
	public static final int CAT_PETS           = 4;
	public static final int CAT_FOODS_SCROLLS  = 5;

	private final int id;
	private final int itemId;
	private final int itemCount;
	private final int price;
	private final int category;
	private final ShopSubType subType;
	private final int label;
	private final String race;
	private final String gender;
	private final String playerClass;
	private final String displayName;
	private final boolean visible;
	private final int sold;

	public AionLookGoods(int id, int itemId, int itemCount, int price, int category,
			ShopSubType subType, int label, String race, String gender, String playerClass,
			String displayName, boolean visible, int sold) {
		this.id = id;
		this.itemId = itemId;
		this.itemCount = Math.max(1, itemCount);
		this.price = Math.max(0, price);
		this.category = category;
		this.subType = subType == null ? ShopSubType.SKIN : subType;
		this.label = label;
		this.race = normalizeFilter(race);
		this.gender = normalizeFilter(gender);
		this.playerClass = normalizeFilter(playerClass);
		this.displayName = displayName == null ? "" : displayName;
		this.visible = visible;
		this.sold = sold;
	}

	private static String normalizeFilter(String raw) {
		if (raw == null || raw.isBlank()) return "ALL";
		return raw.trim().toUpperCase();
	}

	public int getId() { return id; }
	public int getItemId() { return itemId; }
	public int getItemCount() { return itemCount; }
	public int getPrice() { return price; }
	public int getCategory() { return category; }
	public ShopSubType getSubType() { return subType; }
	public int getLabel() { return label; }
	public String getRace() { return race; }
	public String getGender() { return gender; }
	public String getPlayerClass() { return playerClass; }
	public String getDisplayName() { return displayName; }

	public String resolveLocalizedName(boolean english) {
		if (com.aionemu.gameserver.dataholders.DataManager.ITEM_DATA != null) {
			ItemTemplate tpl = com.aionemu.gameserver.dataholders.DataManager.ITEM_DATA.getItemTemplate(itemId);
			if (tpl != null) {
				String loc = tpl.getName(english);
				if (loc != null && !loc.isEmpty()) {
					return loc;
				}
			}
		}
		return displayName;
	}

	public boolean isVisible() { return visible; }
	public int getSold() { return sold; }

	public boolean matchesRaceAndGender(Race playerRace, Gender playerGender, ItemTemplate template) {
		if (playerRace == null || playerGender == null) return false;
		if (!"ALL".equals(this.race) && !this.race.equals(playerRace.name())) {
			return false;
		}
		if (!"ALL".equals(this.gender) && !this.gender.equals(playerGender.name())) {
			return false;
		}
		if (template != null) {
			Race tmplRace = template.getRace();
			if (tmplRace != null && tmplRace != Race.PC_ALL && tmplRace != playerRace) {
				return false;
			}
			ItemUseLimits limits = template.getUseLimits();
			if (limits != null && limits.getGenderPermitted() != null && limits.getGenderPermitted() != playerGender) {
				return false;
			}
		}
		return true;
	}

	public boolean isUsableBy(Race playerRace, Gender playerGender, PlayerClass pClass, ItemTemplate template) {
		if (!matchesRaceAndGender(playerRace, playerGender, template)) {
			return false;
		}
		if (pClass != null) {
			if (!"ALL".equals(this.playerClass) && !this.playerClass.equals(pClass.name())) {
				return false;
			}
			if (template != null && !template.isClassSpecific(pClass)) {
				return false;
			}
		}
		return true;
	}
}
