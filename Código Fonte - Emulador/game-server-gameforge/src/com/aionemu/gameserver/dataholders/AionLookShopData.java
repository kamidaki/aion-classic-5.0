package com.aionemu.gameserver.dataholders;

import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Pattern;

import javax.xml.bind.Unmarshaller;
import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlRootElement;
import javax.xml.bind.annotation.XmlTransient;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.GameServerError;
import com.aionemu.gameserver.model.templates.aion_look_shop.AionLookCategoriesBlock;
import com.aionemu.gameserver.model.templates.aion_look_shop.AionLookCategoryTemplate;
import com.aionemu.gameserver.model.templates.aion_look_shop.AionLookGoodsTemplate;
import com.aionemu.gameserver.model.templates.aion_look_shop.AionLookItemsBlock;
import com.aionemu.gameserver.model.templates.aion_look_shop.AionLookRotationTemplate;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.services.shop.AionLookGoods;

/**
 * Single Source of Truth for the Aion Look Shop (SHIFT+R -> SHOP) catalog, categories,
 * and deterministic rotation configuration loaded strictly from
 * {@code /data/static_data/aion_look_shop/} ({@code <aion_look_shop_data>}).
 *
 * @author Lost Academy Group
 */
@XmlRootElement(name = "aion_look_shop_data")
@XmlAccessorType(XmlAccessType.FIELD)
public class AionLookShopData {

	private static final Logger log = LoggerFactory.getLogger(AionLookShopData.class);
	private static final Pattern EXCLUDED_KEYWORDS = Pattern.compile(
		"(test|teste|event|evento|special|especial)", Pattern.CASE_INSENSITIVE);

	@XmlElement(name = "categories")
	private List<AionLookCategoriesBlock> categoriesBlocks;

	@XmlElement(name = "rotation")
	private AionLookRotationTemplate rotation;

	@XmlElement(name = "items")
	private List<AionLookItemsBlock> itemsBlocks;

	@XmlTransient
	private List<AionLookCategoryTemplate> categories = Collections.emptyList();
	@XmlTransient
	private Map<Integer, AionLookCategoryTemplate> categoriesById = Collections.emptyMap();
	@XmlTransient
	private List<AionLookGoods> allGoods = Collections.emptyList();
	@XmlTransient
	private Map<Integer, AionLookGoods> goodsById = Collections.emptyMap();

	void afterUnmarshal(Unmarshaller u, Object parent) {
		indexAll();
	}

	public void indexAll() {
		if (rotation == null) {
			rotation = new AionLookRotationTemplate();
		}

		Map<Integer, AionLookCategoryTemplate> catById = new LinkedHashMap<>();
		if (categoriesBlocks != null) {
			for (AionLookCategoriesBlock block : categoriesBlocks) {
				for (AionLookCategoryTemplate c : block.getCategories()) {
					c.compile();
					if (catById.put(c.getId(), c) != null) {
						throw new GameServerError("AionLookShopData: duplicate category id=" + c.getId());
					}
				}
			}
		}
		List<AionLookCategoryTemplate> sortedCats = new ArrayList<>(catById.values());
		sortedCats.sort(Comparator.comparingInt(AionLookCategoryTemplate::getId));

		List<AionLookGoods> goodsList = new ArrayList<>();
		Map<Integer, AionLookGoods> byId = new LinkedHashMap<>();
		if (itemsBlocks != null) {
			for (AionLookItemsBlock block : itemsBlocks) {
				for (AionLookGoodsTemplate tpl : block.getGoods()) {
					AionLookGoods goods = new AionLookGoods(
						tpl.getId(),
						tpl.getItemId(),
						tpl.getItemCount(),
						tpl.getPrice(),
						block.getCategory(),
						block.getSubType(),
						tpl.getLabel(),
						tpl.getRace(),
						tpl.getGender(),
						tpl.getPlayerClass(),
						tpl.getDisplayName(),
						tpl.isVisible()
					);
					if (byId.put(goods.getId(), goods) != null) {
						throw new GameServerError("AionLookShopData: duplicate goods id=" + goods.getId());
					}
					goodsList.add(goods);
				}
			}
		}

		this.categories = Collections.unmodifiableList(sortedCats);
		this.categoriesById = Collections.unmodifiableMap(catById);
		this.allGoods = Collections.unmodifiableList(goodsList);
		this.goodsById = Collections.unmodifiableMap(byId);

		this.categoriesBlocks = null;
		this.itemsBlocks = null;
	}

	/**
	 * Validates all static goods against {@link ItemData} and filters excluded internal/test items.
	 */
	public void linkAndValidate(ItemData itemData) {
		if (categories.isEmpty()) {
			throw new GameServerError("AionLookShopData: no shop categories defined in categories.xml");
		}
		List<AionLookGoods> validated = new ArrayList<>(allGoods.size());
		Map<Integer, AionLookGoods> validatedById = new LinkedHashMap<>(allGoods.size() * 2);
		int skipped = 0;

		for (AionLookGoods g : allGoods) {
			if (!g.isVisible() || g.getItemId() <= 0 || g.getPrice() <= 0) {
				skipped++;
				continue;
			}
			if (!categoriesById.containsKey(g.getCategory())) {
				throw new GameServerError("AionLookShopData: goods id=" + g.getId() + " references unknown category=" + g.getCategory());
			}
			if (hasExcludedKeyword(g.getDisplayName())) {
				skipped++;
				continue;
			}
			if (itemData != null) {
				ItemTemplate tpl = itemData.getItemTemplate(g.getItemId());
				if (tpl == null) {
					skipped++;
					continue;
				}
				if (hasExcludedKeyword(tpl.getName(true)) || hasExcludedKeyword(tpl.getName(false))) {
					skipped++;
					continue;
				}
			}
			validated.add(g);
			validatedById.put(g.getId(), g);
		}

		this.allGoods = Collections.unmodifiableList(validated);
		this.goodsById = Collections.unmodifiableMap(validatedById);

		log.info("Validated AionLookShopData [categories={}, goods={}, skipped={}, rotation={}h tz={}, exclusivity={}m]",
			categories.size(), this.allGoods.size(), skipped, rotation.getHours(), rotation.getZoneId(),
			rotation.getDaevaPassExclusivityMonths());
	}

	private static boolean hasExcludedKeyword(String text) {
		return text != null && !text.isEmpty() && EXCLUDED_KEYWORDS.matcher(text).find();
	}

	public AionLookRotationTemplate getRotation() { return rotation; }
	public List<AionLookCategoryTemplate> getCategories() { return categories; }
	public AionLookCategoryTemplate getCategoryById(int id) { return categoriesById.get(id); }
	public List<AionLookGoods> getAllGoods() { return allGoods; }
	public AionLookGoods getGoodsById(int id) { return goodsById.get(id); }
	public int size() { return allGoods.size(); }

	public static AionLookShopData forTesting(
		List<AionLookCategoryTemplate> cats,
		AionLookRotationTemplate rot,
		List<AionLookGoods> goods
	) {
		AionLookShopData data = new AionLookShopData();
		data.rotation = rot != null ? rot : new AionLookRotationTemplate();
		data.categories = cats != null ? List.copyOf(cats) : Collections.emptyList();
		Map<Integer, AionLookCategoryTemplate> catMap = new LinkedHashMap<>();
		for (AionLookCategoryTemplate c : data.categories) {
			catMap.put(c.getId(), c);
		}
		data.categoriesById = Collections.unmodifiableMap(catMap);
		data.allGoods = goods != null ? List.copyOf(goods) : Collections.emptyList();
		Map<Integer, AionLookGoods> gMap = new LinkedHashMap<>();
		for (AionLookGoods g : data.allGoods) {
			gMap.put(g.getId(), g);
		}
		data.goodsById = Collections.unmodifiableMap(gMap);
		return data;
	}
}
