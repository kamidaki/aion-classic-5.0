package com.aionemu.gameserver.services;

import java.time.LocalDate;
import java.time.YearMonth;
import java.time.ZoneOffset;
import java.time.temporal.ChronoUnit;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.GameServer;
import com.aionemu.gameserver.dao.InventoryDAO;
import com.aionemu.gameserver.dao.LoginEventDAO;
import com.aionemu.gameserver.dao.LoginEventDAO.LoginEventProgress;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.dataholders.LoginEventData;
import com.aionemu.gameserver.dataholders.LoginEventData.DayReward;
import com.aionemu.gameserver.dataholders.LoginEventData.InarowReward;
import com.aionemu.gameserver.dataholders.LoginEventData.LoginEventTemplate;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LOGIN_EVENT_INFO;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LOGIN_EVENT_INFO.Entry;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.services.item.ItemService;
import com.aionemu.gameserver.services.player.QunaService;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * Classic 5.0 Login Reward Event (Attendance) service.
 * <ul>
 *   <li>S 0x01AA ({@link SM_LOGIN_EVENT_INFO}): pushes active attendance events on enter world and after every claim.</li>
 *   <li>C 0x0235 ({@code C_REQ_LOGIN_EVENT_REWARD}, nat 0x013F): claims today's regular daily attendance reward.</li>
 *   <li>C 0x0232 ({@code C_REQ_LOGIN_EVENT_INAROW_REWARD}, nat 0x0140): claims consecutive-day milestone chests.</li>
 *   <li>C 0x0233 ({@code C_REQ_LOGIN_EVENT_REPLENISH_REWARD}, nat 0x0141): replenishes missed days for Kinah/Quna/item.</li>
 * </ul>
 */
public final class LoginEventService {

	private static final Logger log = LoggerFactory.getLogger(LoginEventService.class);

	private final Map<Integer, Map<Integer, LoginEventProgress>> progressByAccount = new ConcurrentHashMap<>();

	private LoginEventService() {
	}

	public static LoginEventService getInstance() {
		return SingletonHolder.INSTANCE;
	}

	private static int resolveAccountId(Player player) {
		if (player.getAccount() != null && player.getAccount().getId() > 0)
			return player.getAccount().getId();
		return player.getObjectId();
	}

	private static boolean canClaim(Player player) {
		return player != null && player.isOnline() && player.isSpawned() && !player.isDead()
			&& !player.isTrading() && !player.hasStore() && !GameServer.isShuttingDownSoon();
	}

	private Map<Integer, LoginEventProgress> getAccountProgress(int accountId) {
		return progressByAccount.computeIfAbsent(accountId, id -> {
			try {
				return new ConcurrentHashMap<>(LoginEventDAO.loadByAccount(id));
			} catch (Exception e) {
				return new ConcurrentHashMap<>();
			}
		});
	}

	private LoginEventProgress getOrCreateProgress(int accountId, LoginEventTemplate event) {
		return getAccountProgress(accountId).computeIfAbsent(event.getId(),
			eid -> new LoginEventProgress(accountId, eid, event.getAttendType(), 0, "", 0, 0));
	}

	public void onEnterWorld(Player player) {
		if (player == null)
			return;
		LoginEventData data = DataManager.LOGIN_EVENT_DATA;
		if (data == null || data.getActiveEvents().isEmpty()) {
			PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(true, List.of()));
			return;
		}
		int accountId = resolveAccountId(player);
		LocalDate today = LocalDate.now(ZoneOffset.UTC);
		List<Entry> entries = new ArrayList<>();
		for (LoginEventTemplate event : data.getActiveEvents()) {
			LoginEventProgress progress = getOrCreateProgress(accountId, event);
			synchronized (progress) {
				if (resetIfNewCycle(progress, today)) {
					persistProgressOnly(progress);
				}
				entries.add(buildEntry(event, progress, today));
			}
		}
		PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(true, entries));
	}

	public boolean claimDailyReward(Player player, int eventId) {
		if (!canClaim(player))
			return false;
		LoginEventTemplate event = getActiveEvent(eventId);
		if (event == null)
			return false;

		int accountId = resolveAccountId(player);
		LocalDate today = LocalDate.now(ZoneOffset.UTC);
		String todayStr = today.toString();

		LoginEventProgress progress = getOrCreateProgress(accountId, event);
		synchronized (progress) {
			resetIfNewCycle(progress, today);
			if (todayStr.equals(progress.getLastClaimDate())) {
				return false;
			}
			int nextDayNumber = progress.getClaimedDays() + 1;
			DayReward reward = event.getDay(nextDayNumber);
			if (reward == null) {
				return false;
			}
			if (player.getLevel() < reward.getMinLevel()) {
				return false;
			}
			if (!hasInventoryRoom(player, reward.getItemId(), reward.getCount())) {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_FULL_INVENTORY());
				return false;
			}
			if (ItemService.addItem(player, reward.getItemId(), reward.getCount(), true) > 0) {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_FULL_INVENTORY());
				return false;
			}
			progress.setClaimedDays(nextDayNumber);
			progress.setLastClaimDate(todayStr);
			persistSafely(player, progress);
			PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(buildEntry(event, progress, today))));
			log.info("LoginEvent: {} claimed day {} of event {} (item {} x{})", player.getName(), nextDayNumber, eventId, reward.getItemId(),
				reward.getCount());
			return true;
		}
	}

	public boolean claimInarowReward(Player player, int eventId, int requestedRewardDayOrIndex) {
		if (!canClaim(player))
			return false;
		LoginEventTemplate event = getActiveEvent(eventId);
		if (event == null || event.getInarows().isEmpty())
			return false;

		int accountId = resolveAccountId(player);
		LocalDate today = LocalDate.now(ZoneOffset.UTC);

		LoginEventProgress progress = getOrCreateProgress(accountId, event);
		synchronized (progress) {
			resetIfNewCycle(progress, today);
			int nextIdx = progress.getInarowClaimed();
			if (nextIdx < 0 || nextIdx >= event.getInarows().size()) {
				return false;
			}
			InarowReward milestone = event.getInarows().get(nextIdx);
			if (requestedRewardDayOrIndex > 0 && requestedRewardDayOrIndex != milestone.getRequiredDays()
				&& requestedRewardDayOrIndex != milestone.getIndex() && requestedRewardDayOrIndex != nextIdx) {
				return false;
			}
			if (progress.getClaimedDays() < milestone.getRequiredDays()) {
				return false;
			}
			if (!hasInventoryRoom(player, milestone.getItemId(), milestone.getCount())) {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_FULL_INVENTORY());
				return false;
			}
			if (ItemService.addItem(player, milestone.getItemId(), milestone.getCount(), true) > 0) {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_FULL_INVENTORY());
				return false;
			}
			progress.setInarowClaimed(nextIdx + 1);
			persistSafely(player, progress);
			PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(buildEntry(event, progress, today))));
			log.info("LoginEvent: {} claimed inarow #{} (day {}) of event {} (item {} x{})", player.getName(), milestone.getIndex(),
				milestone.getRequiredDays(), eventId, milestone.getItemId(), milestone.getCount());
			return true;
		}
	}

	public boolean claimReplenishReward(Player player, int eventId) {
		if (!canClaim(player))
			return false;
		LoginEventTemplate event = getActiveEvent(eventId);
		if (event == null || !event.supportsReplenish())
			return false;

		int accountId = resolveAccountId(player);
		LocalDate today = LocalDate.now(ZoneOffset.UTC);

		LoginEventProgress progress = getOrCreateProgress(accountId, event);
		synchronized (progress) {
			resetIfNewCycle(progress, today);
			Entry current = buildEntry(event, progress, today);
			if (current.canClaimToday() || current.replenishAvailable() <= 0) {
				return false;
			}
			int nextDayNumber = progress.getClaimedDays() + 1;
			DayReward reward = event.getDay(nextDayNumber);
			if (reward == null || player.getLevel() < reward.getMinLevel()) {
				return false;
			}
			if (!hasInventoryRoom(player, reward.getItemId(), reward.getCount())) {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_FULL_INVENTORY());
				return false;
			}
			if (!chargeReplenishCost(player, event)) {
				return false;
			}
			if (ItemService.addItem(player, reward.getItemId(), reward.getCount(), true) > 0) {
				refundReplenishCost(player, event);
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_FULL_INVENTORY());
				return false;
			}
			progress.setClaimedDays(nextDayNumber);
			progress.setReplenishUsed(progress.getReplenishUsed() + 1);
			persistSafely(player, progress);
			PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(buildEntry(event, progress, today))));
			log.info("LoginEvent: {} replenished day {} of event {} (cost {} {}, item {} x{})", player.getName(), nextDayNumber, eventId,
				event.getReplenishCost(), event.getReplenishCostType(), reward.getItemId(), reward.getCount());
			return true;
		}
	}

	public static boolean resetIfNewCycle(LoginEventProgress progress, LocalDate today) {
		if (progress == null || today == null)
			return false;
		String last = progress.getLastClaimDate();
		if (last == null || last.isEmpty())
			return false;
		try {
			LocalDate lastDate = LocalDate.parse(last);
			if (YearMonth.from(lastDate).isBefore(YearMonth.from(today))) {
				progress.setClaimedDays(0);
				progress.setLastClaimDate("");
				progress.setReplenishUsed(0);
				progress.setInarowClaimed(0);
				return true;
			}
		} catch (Exception ignored) {
		}
		return false;
	}

	public static Entry buildEntry(LoginEventTemplate event, LoginEventProgress progress, LocalDate today) {
		resetIfNewCycle(progress, today);
		int totalDays = event.getDays().size();
		int claimed = Math.max(0, Math.min(progress.getClaimedDays(), totalDays));
		boolean canClaimToday = claimed < totalDays && !today.toString().equals(progress.getLastClaimDate());

		LocalDate cycleStart = today.withDayOfMonth(1);
		LocalDate cycleEnd = cycleStart.plusDays(Math.max(totalDays, today.lengthOfMonth()));
		long startEpochSec = cycleStart.atStartOfDay().toEpochSecond(ZoneOffset.UTC);
		long endEpochSec = cycleEnd.atStartOfDay().toEpochSecond(ZoneOffset.UTC);

		int elapsedDays = (int) Math.min(totalDays, Math.max(1L, ChronoUnit.DAYS.between(cycleStart, today) + 1));
		int replenishAvailable = 0;
		if (event.supportsReplenish()) {
			int remainingCapacity = totalDays - claimed - (canClaimToday ? 1 : 0);
			int missedDays = elapsedDays - claimed - (canClaimToday ? 1 : 0);
			replenishAvailable = Math.max(0, Math.min(remainingCapacity, missedDays));
		}

		return new Entry(
			event.getId(),
			event.getAttendType(),
			claimed,
			canClaimToday,
			replenishAvailable,
			Math.max(0, progress.getInarowClaimed()),
			startEpochSec,
			endEpochSec
		);
	}

	private static LoginEventTemplate getActiveEvent(int eventId) {
		LoginEventData data = DataManager.LOGIN_EVENT_DATA;
		if (data == null)
			return null;
		LoginEventTemplate event = data.getEvent(eventId);
		return event != null && event.isActive() ? event : null;
	}

	private static boolean chargeReplenishCost(Player player, LoginEventTemplate event) {
		String type = event.getReplenishCostType().toLowerCase(java.util.Locale.ROOT);
		long cost = event.getReplenishCost();
		return switch (type) {
			case "qina", "kinah" -> {
				if (!player.getInventory().tryDecreaseKinah(cost)) {
					PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_NOT_ENOUGH_MONEY());
					yield false;
				}
				yield true;
			}
			case "quna" -> QunaService.spend(player, cost, QunaService.CODE_NONE, true);
			case "item" -> event.getReplenishItemId() > 0 && player.getInventory().decreaseByItemId(event.getReplenishItemId(), cost);
			default -> false;
		};
	}

	private static void refundReplenishCost(Player player, LoginEventTemplate event) {
		String type = event.getReplenishCostType().toLowerCase(java.util.Locale.ROOT);
		long cost = event.getReplenishCost();
		switch (type) {
			case "qina", "kinah" -> player.getInventory().increaseKinah(cost);
			case "quna" -> QunaService.addToAccount(resolveAccountId(player), cost);
			case "item" -> {
				if (event.getReplenishItemId() > 0)
					ItemService.addItem(player, event.getReplenishItemId(), cost, true);
			}
			default -> {
			}
		}
	}

	private static boolean hasInventoryRoom(Player player, int itemId, long count) {
		if (DataManager.ITEM_DATA == null)
			return true;
		ItemTemplate template = DataManager.ITEM_DATA.getItemTemplate(itemId);
		if (template == null)
			return false;
		return ItemService.hasInventorySpace(player.getInventory(), template, count);
	}

	private static void persistProgressOnly(LoginEventProgress progress) {
		try {
			LoginEventDAO.store(progress);
		} catch (Exception ignored) {
		}
	}

	private static void persistSafely(Player player, LoginEventProgress progress) {
		try {
			InventoryDAO.store(player);
			LoginEventDAO.store(progress);
		} catch (Exception ignored) {
			// Unit-test environments without active DB pool
		}
	}

	public void onPlayerLogout(Player player) {
		if (player != null) {
			onAccountLogout(resolveAccountId(player));
		}
	}

	public void onAccountLogout(int accountId) {
		progressByAccount.remove(accountId);
	}

	private static class SingletonHolder {
		private static final LoginEventService INSTANCE = new LoginEventService();
	}
}
