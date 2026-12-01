package com.aionemu.gameserver.services.shop;

import java.util.ArrayList;
import java.util.Collections;
import java.util.EnumMap;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Random;
import java.util.concurrent.ScheduledFuture;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.configs.main.CustomConfig;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.ChatType;
import com.aionemu.gameserver.model.Gender;
import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.gameobjects.LetterType;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.network.aion.serverpackets.SM_AIONLOOK_SHOP_LIST;
import com.aionemu.gameserver.network.aion.serverpackets.SM_MESSAGE;
import com.aionemu.gameserver.services.item.ItemService;
import com.aionemu.gameserver.services.l10n.ClientL10n;
import com.aionemu.gameserver.services.mail.SystemMailService;
import com.aionemu.gameserver.services.player.QunaService;
import com.aionemu.gameserver.services.shop.AionLookGoods.ShopSubType;
import com.aionemu.gameserver.services.sync.ClientTemplateSyncService;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.ThreadPoolManager;
import com.aionemu.gameserver.world.World;

/**
 * Unified database-backed Aion Look (SHIFT+R -> SHOP) catalog & 12-hour rotation service.
 * Identical catalog, tabs, prices, race/gender/class rules and 12h rotation across all GameServers.
 */
public final class AionLookShopService {

	private static final Logger log = LoggerFactory.getLogger(AionLookShopService.class);
	private static final AionLookShopService INSTANCE = new AionLookShopService();

	private static final String MSG_NOT_ENOUGH_QUNA_TEXT = "Você não possui Quna suficiente para esta compra.";
	private static final int MAX_CHUNK_ITEMS = 40;
	private static final long TICK_INTERVAL_MS = 60_000L;

	public record PurchaseOrder(int goodsId, int quantity) {}

	private volatile List<AionLookGoods> fullCatalog = Collections.emptyList();
	private volatile Map<Integer, AionLookGoods> goodsById = Collections.emptyMap();
	private volatile long currentCycleIndex = -1L;
	private volatile long currentCycleStartMs = 0L;
	private volatile long currentSeed = 0L;
	private ScheduledFuture<?> maintenanceTask;

	private AionLookShopService() {
	}

	public static AionLookShopService getInstance() {
		return INSTANCE;
	}

	public synchronized void start() {
		AionLookShopDAO.ensureTables();
		refreshCatalogAndRotation(false);
		if (maintenanceTask != null) {
			maintenanceTask.cancel(false);
		}
		maintenanceTask = ThreadPoolManager.getInstance().scheduleAtFixedRate(
			() -> refreshCatalogAndRotation(true), TICK_INTERVAL_MS, TICK_INTERVAL_MS);
		log.info("[AionLookShop] Started: {} DB items loaded, rotation={}h (skins={}, candies={}, pets={})",
			fullCatalog.size(), CustomConfig.AIONLOOK_SHOP_ROTATION_HOURS,
			CustomConfig.AIONLOOK_SHOP_SKINS_PER_ROTATION,
			CustomConfig.AIONLOOK_SHOP_CANDIES_PER_ROTATION,
			CustomConfig.AIONLOOK_SHOP_PETS_PER_ROTATION);
	}

	public synchronized void stop() {
		if (maintenanceTask != null) {
			maintenanceTask.cancel(false);
			maintenanceTask = null;
		}
	}

	public long getRotationPeriodMs() {
		return Math.max(1, CustomConfig.AIONLOOK_SHOP_ROTATION_HOURS) * 3_600_000L;
	}

	public int getRotationEndEpochSec() {
		long endMs = currentCycleStartMs + getRotationPeriodMs();
		return (int) Math.max(0L, endMs / 1000L);
	}

	public synchronized void refreshCatalogAndRotation(boolean broadcastOnRotate) {
		long now = System.currentTimeMillis();
		long periodMs = getRotationPeriodMs();
		long targetCycle = now / periodMs;

		if (currentCycleIndex < 0) {
			AionLookShopDAO.RotationState saved = AionLookShopDAO.loadRotationState();
			if (saved != null && saved.cycleIndex() == targetCycle) {
				currentCycleIndex = saved.cycleIndex();
				currentCycleStartMs = saved.cycleStartMs();
				currentSeed = saved.seed();
			}
		}

		boolean rotated = false;
		if (currentCycleIndex != targetCycle) {
			currentCycleIndex = targetCycle;
			currentCycleStartMs = targetCycle * periodMs;
			currentSeed = deriveSeed(targetCycle);
			AionLookShopDAO.saveRotationState(currentCycleIndex, currentCycleStartMs, currentSeed);
			rotated = true;
			log.info("[AionLookShop] Rotated Aion Look Shop to 12h cycle #{} (seed={})", currentCycleIndex, currentSeed);
		}

		List<AionLookGoods> raw = AionLookShopDAO.loadVisibleGoods();
		applyCatalog(raw, currentSeed);

		if (rotated && broadcastOnRotate) {
			for (Player p : World.getInstance().getAllPlayers()) {
				if (p != null && p.isOnline() && p.isSpawned()) {
					sendShopCatalog(p);
				}
			}
		}
	}

	private static final java.util.regex.Pattern EXCLUDED_KEYWORDS = java.util.regex.Pattern.compile(
		"(test|teste|event|evento|special|especial)", java.util.regex.Pattern.CASE_INSENSITIVE);

	private static boolean hasExcludedKeyword(String text) {
		return text != null && !text.isEmpty() && EXCLUDED_KEYWORDS.matcher(text).find();
	}

	public synchronized void applyCatalog(List<AionLookGoods> rawGoods, long seed) {
		List<AionLookGoods> validated = new ArrayList<>();
		Map<Integer, AionLookGoods> byId = new HashMap<>();

		for (AionLookGoods g : rawGoods) {
			if (!g.isVisible() || g.getItemId() <= 0 || g.getPrice() <= 0) {
				continue;
			}
			if (hasExcludedKeyword(g.getDisplayName())) {
				continue;
			}
			if (DataManager.ITEM_DATA != null) {
				ItemTemplate tpl = DataManager.ITEM_DATA.getItemTemplate(g.getItemId());
				if (tpl == null) {
					continue;
				}
				if (hasExcludedKeyword(tpl.getName(true)) || hasExcludedKeyword(tpl.getName(false))) {
					continue;
				}
			}
			validated.add(g);
			byId.put(g.getId(), g);
		}

		this.fullCatalog = Collections.unmodifiableList(validated);
		this.goodsById = Collections.unmodifiableMap(byId);
		this.currentSeed = seed;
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

	public List<AionLookGoods> getActiveCatalogFor(Race race, Gender gender, PlayerClass playerClass) {
		List<AionLookGoods> catalog = this.fullCatalog;
		if (catalog == null || catalog.isEmpty() || race == null || gender == null) {
			return Collections.emptyList();
		}

		EnumMap<ShopSubType, List<AionLookGoods>> byType = new EnumMap<>(ShopSubType.class);
		for (ShopSubType st : ShopSubType.values()) {
			byType.put(st, new ArrayList<>());
		}

		for (AionLookGoods g : catalog) {
			ItemTemplate tpl = DataManager.ITEM_DATA != null ? DataManager.ITEM_DATA.getItemTemplate(g.getItemId()) : null;
			if (g.isUsableBy(race, gender, playerClass, tpl)) {
				byType.get(g.getSubType()).add(g);
			}
		}

		long seed = this.currentSeed;
		long rgHash = bucketKey(race, gender).hashCode();
		long rgcHash = (bucketKey(race, gender) + ":" + (playerClass == null ? "ALL" : playerClass.name())).hashCode();

		List<AionLookGoods> active = new ArrayList<>();
		active.addAll(selectRotated(byType.get(ShopSubType.SKIN), CustomConfig.AIONLOOK_SHOP_SKINS_PER_ROTATION, seed ^ rgcHash ^ 0x1111L));
		active.addAll(byType.get(ShopSubType.STIGMA));
		active.addAll(selectRotated(byType.get(ShopSubType.CANDY), CustomConfig.AIONLOOK_SHOP_CANDIES_PER_ROTATION, seed ^ rgHash ^ 0x3333L));
		active.addAll(selectRotated(byType.get(ShopSubType.PET), CustomConfig.AIONLOOK_SHOP_PETS_PER_ROTATION, seed ^ rgHash ^ 0x5555L));
		active.addAll(byType.get(ShopSubType.FOOD));
		active.addAll(byType.get(ShopSubType.SCROLL));
		return active;
	}

	public List<AionLookGoods> getActiveCatalogFor(Player player) {
		if (player == null) return Collections.emptyList();
		return getActiveCatalogFor(player.getRace(), player.getGender(), player.getPlayerClass());
	}

	/**
	 * Sends the unified DB Aion Look Shop catalog + non-BR server capability flags
	 * (bit 0 = FreeFly, bit 4 = DB Aion Look Shop, bit 5 = Template L10n Sync).
	 */
	public void sendShopCatalog(Player player) {
		if (player == null || !player.isOnline()) return;

		int capFlags = 0x10 | 0x20; // DB Aion Look Shop + Template L10n Sync
		if (CustomConfig.FREE_FLY_EVERYWHERE) capFlags |= 0x01;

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
		ClientTemplateSyncService.getInstance().syncItemsByIds(player, shopItemIds);
	}

	public void handlePurchase(Player player, List<PurchaseOrder> orders) {
		if (player == null || !player.isOnline() || orders == null || orders.isEmpty()) {
			return;
		}
		if (player.isDead() || player.isTrading()) {
			PacketSendUtility.sendMessage(player, ClientL10n.pick(player,
				"Cannot purchase items in your current state.",
				"Nao e possivel comprar itens neste estado."));
			return;
		}

		List<AionLookGoods> active = getActiveCatalogFor(player);
		Map<Integer, AionLookGoods> allowed = new HashMap<>(active.size() * 2);
		for (AionLookGoods g : active) {
			allowed.put(g.getId(), g);
		}

		List<AionLookGoods> resolvedGoods = new ArrayList<>(orders.size());
		List<Integer> resolvedQty = new ArrayList<>(orders.size());
		long totalQuna = 0L;

		for (PurchaseOrder order : orders) {
			if (order == null || order.quantity() < 1 || order.quantity() > 100) {
				PacketSendUtility.sendMessage(player, ClientL10n.pick(player,
					"Invalid quantity.",
					"Quantidade invalida."));
				return;
			}
			AionLookGoods goods = allowed.get(order.goodsId());
			if (goods == null) {
				PacketSendUtility.sendMessage(player, ClientL10n.pick(player,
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
						ClientL10n.pick(player, "AION Look Purchase", "Compra AION Look"),
						ClientL10n.pick(player,
							"Your inventory was full. Your AION Look item has been delivered by express mail.",
							"Seu inventario estava cheio. O item comprado no AION Look foi entregue por correio expresso."),
						g.getItemId(),
						remaining,
						0,
						LetterType.EXPRESS);
				}
				delivered++;
				final int goodsId = g.getId();
				final int soldQty = qty;
				ThreadPoolManager.getInstance().execute(() -> AionLookShopDAO.incrementSold(goodsId, soldQty));
			}

			log.info("[AionLookShop] {} purchased {} line(s) for {} Quna", player.getName(), delivered, totalQuna);
		}
	}

	public int getTotalCatalogSize() {
		return fullCatalog.size();
	}

	public AionLookGoods getGoodsById(int id) {
		return goodsById.get(id);
	}

	private static String bucketKey(Race race, Gender gender) {
		return (race == null ? "NONE" : race.name()) + ":" + (gender == null ? "NONE" : gender.name());
	}

	private static long deriveSeed(long cycleIndex) {
		long z = cycleIndex * 0x9E3779B97F4A7C15L + 0x517CC1B727220A95L;
		z = (z ^ (z >>> 30)) * 0xBF58476D1CE4E5B9L;
		z = (z ^ (z >>> 27)) * 0x94D049BB133111EBL;
		return z ^ (z >>> 31);
	}
}
