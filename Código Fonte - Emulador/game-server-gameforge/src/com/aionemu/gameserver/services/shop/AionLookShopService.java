package com.aionemu.gameserver.services.shop;

import java.time.Clock;
import java.time.ZoneId;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Random;
import java.util.concurrent.ScheduledFuture;
import java.util.function.BiConsumer;
import java.util.function.ToIntFunction;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.dataholders.AionLookShopData;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.ChatType;
import com.aionemu.gameserver.model.Gender;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.gameobjects.LetterType;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.templates.aion_look_shop.AionLookCategoryTemplate;
import com.aionemu.gameserver.model.templates.aion_look_shop.AionLookRotationTemplate;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.network.aion.serverpackets.SM_AIONLOOK_SHOP_LIST;
import com.aionemu.gameserver.network.aion.serverpackets.SM_MESSAGE;
import com.aionemu.gameserver.services.item.ItemService;
import com.aionemu.gameserver.services.mail.SystemMailService;
import com.aionemu.gameserver.services.player.BattlePassSeasonCalendar;
import com.aionemu.gameserver.services.player.BattlePassSeasonCalendar.ShopCycleWindow;
import com.aionemu.gameserver.services.player.QunaService;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.ThreadPoolManager;
import com.aionemu.gameserver.world.World;

/**
 * Unified Static-Data Aion Look Shop (SHIFT+R -> SHOP) catalog & deterministic rotation service.
 * <ul>
 *   <li>Single Source of Truth: categories, rotation schedule, and all shop goods load strictly from
 *       {@code /data/static_data/aion_look_shop/} — ZERO database catalog/rotation tables.</li>
 *   <li>Deterministic 12-hour rotation anchored in {@code America/Sao_Paulo}.</li>
 *   <li>Dynamic 3-month exclusivity enforcement via {@link CosmeticExclusivityIndex} against
 *       {@code /data/static_data/battle_pass/} in BOTH catalog filtering AND purchase validation.</li>
 *   <li>100% identical class across GameForge, Remake, and Battle Royale (server-specific capability
 *       flags and template sync callbacks are injected at boot).</li>
 * </ul>
 *
 * @author Lost Academy Group
 */
public final class AionLookShopService {

	private static final Logger log = LoggerFactory.getLogger(AionLookShopService.class);
	private static final AionLookShopService INSTANCE = new AionLookShopService();

	private static final String MSG_NOT_ENOUGH_QUNA_TEXT = "Você não possui Quna suficiente para esta compra.";
	private static final int MAX_CHUNK_ITEMS = 40;
	private static final long TICK_INTERVAL_MS = 60_000L;

	public record PurchaseOrder(int goodsId, int quantity) {}

	private volatile Clock clock = Clock.system(BattlePassSeasonCalendar.DEFAULT_ZONE);
	private volatile ToIntFunction<Player> capabilityFlagsProvider = AionLookShopService::defaultCapabilityFlags;
	private volatile BiConsumer<Player, List<Integer>> templateSyncCallback = null;

	private volatile List<AionLookGoods> fullCatalog = Collections.emptyList();
	private volatile Map<Integer, AionLookGoods> goodsById = Collections.emptyMap();
	private volatile List<AionLookCategoryTemplate> categories = Collections.emptyList();
	private volatile AionLookRotationTemplate rotationConfig = new AionLookRotationTemplate();
	private volatile CosmeticExclusivityIndex exclusivityIndex = CosmeticExclusivityIndex.EMPTY;
	private volatile ShopCycleWindow activeCycle;
	private ScheduledFuture<?> maintenanceTask;

	private AionLookShopService() {
	}

	public static AionLookShopService getInstance() {
		return INSTANCE;
	}

	public void setClock(Clock clock) {
		this.clock = clock != null ? clock : Clock.system(BattlePassSeasonCalendar.DEFAULT_ZONE);
	}

	public void configureRuntimeHooks(
		ToIntFunction<Player> capabilityFlagsProvider,
		BiConsumer<Player, List<Integer>> templateSyncCallback
	) {
		if (capabilityFlagsProvider != null) {
			this.capabilityFlagsProvider = capabilityFlagsProvider;
		}
		if (templateSyncCallback != null) {
			this.templateSyncCallback = templateSyncCallback;
		}
	}

	public synchronized void start() {
		AionLookShopData shopData = DataManager.AION_LOOK_SHOP_DATA;
		if (shopData == null) {
			log.error("[AionLookShop] DataManager.AION_LOOK_SHOP_DATA is null — check /data/static_data/aion_look_shop/");
			return;
		}
		loadFromStaticData(shopData, DataManager.EXCLUSIVITY_INDEX);
		refreshRotation(false);

		if (maintenanceTask != null) {
			maintenanceTask.cancel(false);
		}
		maintenanceTask = ThreadPoolManager.getInstance().scheduleAtFixedRate(
			() -> refreshRotation(true), TICK_INTERVAL_MS, TICK_INTERVAL_MS);

		log.info("[AionLookShop] Started from static_data: {} items across {} categories, rotation={}h ({}), exclusivity={}m ({} tracked cosmetics).",
			fullCatalog.size(), categories.size(), rotationConfig.getHours(), rotationConfig.getZoneId(),
			rotationConfig.getDaevaPassExclusivityMonths(), exclusivityIndex.getTrackedItemCount());
	}

	public synchronized void loadFromStaticData(AionLookShopData shopData, CosmeticExclusivityIndex exclusivity) {
		this.rotationConfig = shopData.getRotation() != null ? shopData.getRotation() : new AionLookRotationTemplate();
		this.categories = shopData.getCategories();
		this.fullCatalog = shopData.getAllGoods();
		Map<Integer, AionLookGoods> byId = new HashMap<>(this.fullCatalog.size() * 2);
		for (AionLookGoods g : this.fullCatalog) {
			byId.put(g.getId(), g);
		}
		this.goodsById = Collections.unmodifiableMap(byId);
		this.exclusivityIndex = exclusivity != null ? exclusivity : CosmeticExclusivityIndex.EMPTY;
		this.clock = Clock.system(this.rotationConfig.getZoneId());
	}

	public synchronized void stop() {
		if (maintenanceTask != null) {
			maintenanceTask.cancel(false);
			maintenanceTask = null;
		}
	}

	public int getRotationEndEpochSec() {
		ShopCycleWindow cycle = this.activeCycle;
		if (cycle == null) {
			cycle = computeCurrentCycle();
		}
		return cycle.cycleEndEpochSec();
	}

	public int getCurrentMonth() {
		ShopCycleWindow cycle = this.activeCycle;
		return cycle != null ? cycle.currentMonth() : computeCurrentCycle().currentMonth();
	}

	public ShopCycleWindow computeCurrentCycle() {
		ZoneId tz = rotationConfig.getZoneId();
		return BattlePassSeasonCalendar.activeShopCycle(clock, tz, rotationConfig.getHours());
	}

	public synchronized void refreshRotation(boolean broadcastOnRotate) {
		ShopCycleWindow next = computeCurrentCycle();
		boolean rotated = (activeCycle == null || activeCycle.cycleIndex() != next.cycleIndex()
			|| activeCycle.currentMonth() != next.currentMonth());
		this.activeCycle = next;

		if (rotated) {
			log.info("[AionLookShop] Active rotation cycle #{} (month={}, seed={}, tz={})",
				next.cycleIndex(), next.currentMonth(), next.seed(), rotationConfig.getZoneId());
			if (broadcastOnRotate) {
				for (Player p : World.getInstance().getAllPlayers()) {
					if (p != null && p.isOnline() && p.isSpawned()) {
						sendShopCatalog(p);
					}
				}
			}
		}
	}

	/**
	 * Returns {@code true} if the item is currently blocked by the dynamic 3-month Daeva Pass exclusivity rule.
	 */
	public boolean isBlockedByDaevaPassExclusivity(int itemId, int currentMonth) {
		int months = rotationConfig.getDaevaPassExclusivityMonths();
		return exclusivityIndex.isLocked(itemId, currentMonth, months);
	}

	public List<AionLookGoods> getActiveCatalogFor(Race race, Gender gender, PlayerClass playerClass) {
		ShopCycleWindow cycle = this.activeCycle != null ? this.activeCycle : computeCurrentCycle();
		return getActiveCatalogFor(race, gender, playerClass, cycle);
	}

	public List<AionLookGoods> getActiveCatalogFor(Race race, Gender gender, PlayerClass playerClass, ShopCycleWindow cycle) {
		List<AionLookGoods> catalog = this.fullCatalog;
		if (catalog == null || catalog.isEmpty() || race == null || gender == null || cycle == null) {
			return Collections.emptyList();
		}

		final int currentMonth = cycle.currentMonth();
		final long seed = cycle.seed();
		final long rgHash = bucketKey(race, gender).hashCode();
		final long rgcHash = (bucketKey(race, gender) + ":" + (playerClass == null ? "ALL" : playerClass.name())).hashCode();

		Map<Integer, List<AionLookGoods>> byCategory = new HashMap<>(categories.size() * 2);
		for (AionLookCategoryTemplate cat : categories) {
			byCategory.put(cat.getId(), new ArrayList<>());
		}

		for (AionLookGoods g : catalog) {
			if (isBlockedByDaevaPassExclusivity(g.getItemId(), currentMonth)) {
				continue;
			}
			List<AionLookGoods> bucket = byCategory.get(g.getCategory());
			if (bucket == null) {
				continue;
			}
			ItemTemplate tpl = DataManager.ITEM_DATA != null ? DataManager.ITEM_DATA.getItemTemplate(g.getItemId()) : null;
			if (g.isUsableBy(race, gender, playerClass, tpl)) {
				bucket.add(g);
			}
		}

		List<AionLookGoods> active = new ArrayList<>();
		for (AionLookCategoryTemplate cat : categories) {
			List<AionLookGoods> pool = byCategory.getOrDefault(cat.getId(), Collections.emptyList());
			if (cat.isRotating() && cat.getPerRotation() > 0) {
				long bucketHash = cat.isFilterByClass() ? rgcHash : rgHash;
				active.addAll(selectRotated(pool, cat.getPerRotation(), seed ^ bucketHash ^ (long) cat.getSeedSalt()));
			} else {
				active.addAll(pool);
			}
		}
		return active;
	}

	public List<AionLookGoods> getActiveCatalogFor(Player player) {
		if (player == null) {
			return Collections.emptyList();
		}
		return getActiveCatalogFor(player.getRace(), player.getGender(), player.getPlayerClass());
	}

	public void sendShopCatalog(Player player) {
		if (player == null || !player.isOnline()) {
			return;
		}
		int capFlags = capabilityFlagsProvider.applyAsInt(player);
		List<AionLookGoods> items = getActiveCatalogFor(player);
		int rotationEnd = getRotationEndEpochSec();

		if (items.isEmpty()) {
			PacketSendUtility.sendPacket(player, new SM_AIONLOOK_SHOP_LIST(0, 1, capFlags, rotationEnd, Collections.emptyList()));
			return;
		}

		int totalChunks = (items.size() + MAX_CHUNK_ITEMS - 1) / MAX_CHUNK_ITEMS;
		for (int chunkIdx = 0; chunkIdx < totalChunks; chunkIdx++) {
			int from = chunkIdx * MAX_CHUNK_ITEMS;
			int to = Math.min(items.size(), from + MAX_CHUNK_ITEMS);
			PacketSendUtility.sendPacket(player,
				new SM_AIONLOOK_SHOP_LIST(chunkIdx, totalChunks, capFlags, rotationEnd, items.subList(from, to)));
		}

		List<Integer> shopItemIds = new ArrayList<>(items.size());
		for (AionLookGoods g : items) {
			if (g.getItemId() > 0) {
				shopItemIds.add(g.getItemId());
			}
		}
		BiConsumer<Player, List<Integer>> sync = this.templateSyncCallback;
		if (sync != null && !shopItemIds.isEmpty()) {
			sync.accept(player, shopItemIds);
		}
	}

	public void handlePurchase(Player player, List<PurchaseOrder> orders) {
		if (player == null || !player.isOnline() || orders == null || orders.isEmpty()) {
			return;
		}
		if (player.isDead() || player.isTrading()) {
			PacketSendUtility.sendMessage(player, pickLang(player,
				"Cannot purchase items in your current state.",
				"Nao e possivel comprar itens neste estado."));
			return;
		}

		ShopCycleWindow cycle = this.activeCycle != null ? this.activeCycle : computeCurrentCycle();
		List<AionLookGoods> active = getActiveCatalogFor(player.getRace(), player.getGender(), player.getPlayerClass(), cycle);
		Map<Integer, AionLookGoods> allowed = new HashMap<>(active.size() * 2);
		for (AionLookGoods g : active) {
			allowed.put(g.getId(), g);
		}

		List<AionLookGoods> resolvedGoods = new ArrayList<>(orders.size());
		List<Integer> resolvedQty = new ArrayList<>(orders.size());
		long totalQuna = 0L;

		for (PurchaseOrder order : orders) {
			if (order == null || order.quantity() < 1 || order.quantity() > 100) {
				PacketSendUtility.sendMessage(player, pickLang(player,
					"Invalid quantity.",
					"Quantidade invalida."));
				return;
			}
			AionLookGoods rawGoods = goodsById.get(order.goodsId());
			if (rawGoods != null && isBlockedByDaevaPassExclusivity(rawGoods.getItemId(), cycle.currentMonth())) {
				PacketSendUtility.sendMessage(player, pickLang(player,
					"This item is currently exclusive to the Daeva Pass.",
					"Este item esta atualmente exclusivo do Daeva Pass."));
				sendShopCatalog(player);
				return;
			}
			AionLookGoods goods = allowed.get(order.goodsId());
			if (goods == null) {
				PacketSendUtility.sendMessage(player, pickLang(player,
					"Item unavailable in the current rotation or incompatible with your race/gender/class.",
					"Item indisponivel na rotacao atual ou incompativel com sua raca/genero/classe."));
				sendShopCatalog(player);
				return;
			}
			try {
				long lineCost = Math.multiplyExact((long) goods.getPrice(), (long) order.quantity());
				totalQuna = Math.addExact(totalQuna, lineCost);
			} catch (ArithmeticException ex) {
				return;
			}
			resolvedGoods.add(goods);
			resolvedQty.add(order.quantity());
		}

		if (totalQuna <= 0L) {
			return;
		}

		synchronized (player) {
			if (QunaService.getBalance(player) < totalQuna) {
				PacketSendUtility.sendPacket(player, new SM_MESSAGE(0, null, MSG_NOT_ENOUGH_QUNA_TEXT, ChatType.WHITE_CENTER));
				return;
			}

			if (!QunaService.spend(player, totalQuna, QunaService.CODE_NONE, true)) {
				PacketSendUtility.sendPacket(player, new SM_MESSAGE(0, null, MSG_NOT_ENOUGH_QUNA_TEXT, ChatType.WHITE_CENTER));
				return;
			}

			int delivered = 0;
			for (int i = 0; i < resolvedGoods.size(); i++) {
				AionLookGoods g = resolvedGoods.get(i);
				int qty = resolvedQty.get(i);
				long totalItemCount = (long) g.getItemCount() * qty;

				long remaining = ItemService.addItem(player, g.getItemId(), totalItemCount);
				if (remaining > 0) {
					SystemMailService.sendMail(
						"AION Look",
						player.getName(),
						pickLang(player, "AION Look Purchase", "Compra AION Look"),
						pickLang(player,
							"Your inventory was full. Your AION Look item has been delivered by express mail.",
							"Seu inventario estava cheio. O item comprado no AION Look foi entregue por correio expresso."),
						g.getItemId(),
						remaining,
						0,
						LetterType.EXPRESS);
				}
				delivered++;
			}

			log.info("[AionLookShop] {} purchased {} line(s) for {} Quna (cycle={})",
				player.getName(), delivered, totalQuna, cycle.cycleIndex());
		}
	}

	public int getTotalCatalogSize() { return fullCatalog.size(); }
	public AionLookGoods getGoodsById(int id) { return goodsById.get(id); }
	public List<AionLookCategoryTemplate> getCategories() { return categories; }
	public AionLookRotationTemplate getRotationConfig() { return rotationConfig; }

	private static int defaultCapabilityFlags(Player player) {
		return 0x10 | 0x20; // Aion Look Shop + Template L10n Sync
	}

	private static List<AionLookGoods> selectRotated(List<AionLookGoods> pool, int limit, long seed) {
		if (pool == null || pool.isEmpty() || limit <= 0) {
			return Collections.emptyList();
		}
		if (pool.size() <= limit) {
			return new ArrayList<>(pool);
		}
		List<AionLookGoods> copy = new ArrayList<>(pool);
		Collections.shuffle(copy, new Random(seed));
		return new ArrayList<>(copy.subList(0, limit));
	}

	private static String pickLang(Player player, String en, String pt) {
		return (player != null && "BRA".equalsIgnoreCase(player.getClientLanguage())) ? pt : en;
	}

	private static String bucketKey(Race race, Gender gender) {
		return (race == null ? "NONE" : race.name()) + ":" + (gender == null ? "NONE" : gender.name());
	}
}
