package com.aionemu.gameserver.services;

import java.time.Duration;
import java.time.LocalDate;
import java.time.LocalTime;
import java.time.YearMonth;
import java.time.ZoneId;
import java.time.ZonedDateTime;
import java.time.temporal.ChronoUnit;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicBoolean;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.GameServer;
import com.aionemu.gameserver.configs.main.GSConfig;
import com.aionemu.gameserver.dao.InventoryDAO;
import com.aionemu.gameserver.dao.LoginEventDAO;
import com.aionemu.gameserver.dao.LoginEventDAO.LoginEventProgress;
import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.dataholders.LoginEventData;
import com.aionemu.gameserver.dataholders.LoginEventData.DayReward;
import com.aionemu.gameserver.dataholders.LoginEventData.InarowReward;
import com.aionemu.gameserver.dataholders.LoginEventData.LoginEventTemplate;
import com.aionemu.gameserver.model.DescriptionId;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LOGIN_EVENT_INFO;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LOGIN_EVENT_INFO.Entry;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.services.item.ItemService;
import com.aionemu.gameserver.services.player.QunaService;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.ThreadPoolManager;
import com.aionemu.gameserver.world.World;

/**
 * Classic 5.0 Daeva Attendance / Login Reward Event service.
 * <ul>
 *   <li>Daily reset happens at 09:00 AM server time (official Classic 5.0 UI: "The attendance list is updated every day at 9 AM. Your attendance is registered as soon as you click Reward.").</li>
 *   <li>S 0x01AA ({@link SM_LOGIN_EVENT_INFO}): pushes active attendance events on enter world, daily 09:00 reset, and after every claim/rejection resync.</li>
 *   <li>C 0x022D ({@code C_REQ_LOGIN_EVENT_REWARD}, nat 0x013F): claims today's regular daily attendance reward (strictly once per attendance day per account).</li>
 *   <li>C 0x0232 ({@code C_REQ_LOGIN_EVENT_INAROW_REWARD}, nat 0x0140): claims consecutive-day milestone chests.</li>
 *   <li>C 0x0233 ({@code C_REQ_LOGIN_EVENT_REPLENISH_REWARD}, nat 0x0141): replenishes missed days for events whose official template enables replenish (Kinah/Quna/item), strictly after claiming today's reward.</li>
 * </ul>
 *
 * @author Lost Academy Group
 */
public final class LoginEventService {

	private static final Logger log = LoggerFactory.getLogger(LoginEventService.class);

	/** Official Classic 5.0 daily attendance reset hour (09:00 AM server local time). */
	public static final int DAILY_RESET_HOUR = 9;

	private final Map<Integer, Map<Integer, LoginEventProgress>> progressByAccount = new ConcurrentHashMap<>();
	private final AtomicBoolean dailyResetScheduled = new AtomicBoolean(false);

	private LoginEventService() {
	}

	public static LoginEventService getInstance() {
		return SingletonHolder.INSTANCE;
	}

	public static ZoneId resolveZone() {
		return GSConfig.TIME_ZONE_ID != null ? GSConfig.TIME_ZONE_ID : ZoneId.systemDefault();
	}

	/**
	 * Resolves the logical attendance day using the official 09:00 AM daily reset.
	 * Example: 2026-12-04 08:59:59 -> 2026-12-03; 2026-12-04 09:00:00 -> 2026-12-04.
	 */
	public static LocalDate currentAttendanceDate() {
		return toAttendanceDate(ZonedDateTime.now(resolveZone()));
	}

	public static LocalDate toAttendanceDate(ZonedDateTime dateTime) {
		return dateTime.minusHours(DAILY_RESET_HOUR).toLocalDate();
	}

	private static int resolveAccountId(Player player) {
		if (player.getAccount() != null && player.getAccount().getId() > 0)
			return player.getAccount().getId();
		return player.getObjectId();
	}

	private static boolean validateCanClaim(Player player) {
		if (player == null || !player.isOnline() || !player.isSpawned()) {
			return false;
		}
		if (GameServer.isShuttingDownSoon()) {
			PacketSendUtility.sendMessage(player, "Attendance rewards cannot be claimed while the server is shutting down.");
			return false;
		}
		if (player.isDead()) {
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_SKILL_CANT_CAST_IN_ABNORMAL_STATE());
			return false;
		}
		if (player.isTrading() || player.hasStore()) {
			PacketSendUtility.sendMessage(player, "You cannot claim attendance rewards while trading or using a private store.");
			return false;
		}
		return true;
	}

	private void ensureDailyResetScheduled() {
		if (!dailyResetScheduled.compareAndSet(false, true)) {
			return;
		}
		try {
			scheduleNextDailyReset();
		} catch (Exception e) {
			// Unit-test environments without ThreadPoolManager initialized
			dailyResetScheduled.set(false);
		}
	}

	private void scheduleNextDailyReset() {
		ZoneId zone = resolveZone();
		ZonedDateTime now = ZonedDateTime.now(zone);
		ZonedDateTime nextReset = now.with(LocalTime.of(DAILY_RESET_HOUR, 0, 5));
		if (!nextReset.isAfter(now)) {
			nextReset = nextReset.plusDays(1);
		}
		long delayMs = Math.max(1000L, Duration.between(now, nextReset).toMillis());
		ThreadPoolManager.getInstance().schedule(() -> {
			try {
				refreshOnlinePlayers();
			} finally {
				scheduleNextDailyReset();
			}
		}, delayMs);
	}

	private void refreshOnlinePlayers() {
		World.getInstance().forEachPlayer(player -> {
			if (player != null && player.isOnline()) {
				onEnterWorld(player);
			}
		});
	}

	private Map<Integer, LoginEventProgress> getAccountProgress(int accountId) {
		return progressByAccount.computeIfAbsent(accountId, id -> {
			try {
				return new ConcurrentHashMap<>(LoginEventDAO.loadByAccount(id));
			} catch (Exception e) {
				log.warn("LoginEvent: failed to load DB progress for account {}: {}", id, e.getMessage());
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
		ensureDailyResetScheduled();
		LoginEventData data = DataManager.LOGIN_EVENT_DATA;
		if (data == null || data.getActiveEvents().isEmpty()) {
			PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(true, List.of()));
			return;
		}
		int accountId = resolveAccountId(player);
		LocalDate today = currentAttendanceDate();
		ZoneId zone = resolveZone();
		List<Entry> entries = new ArrayList<>();
		for (LoginEventTemplate event : data.getActiveEvents()) {
			if (!isEventOpenOn(event, today)) {
				continue;
			}
			LoginEventProgress progress = getOrCreateProgress(accountId, event);
			synchronized (progress) {
				if (resetIfNewCycle(event, progress, today)) {
					persistProgressOnly(progress);
				}
				entries.add(buildEntry(event, progress, today, zone));
			}
		}
		PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(true, entries));
	}

	public boolean claimDailyReward(Player player, int eventId) {
		if (!validateCanClaim(player))
			return false;
		LoginEventTemplate event = getActiveEvent(eventId);
		LocalDate today = currentAttendanceDate();
		ZoneId zone = resolveZone();
		if (event == null || !isEventOpenOn(event, today)) {
			PacketSendUtility.sendMessage(player, "This Daeva Attendance event is not currently active.");
			onEnterWorld(player);
			return false;
		}

		int accountId = resolveAccountId(player);
		String todayStr = today.toString();

		LoginEventProgress progress = getOrCreateProgress(accountId, event);
		synchronized (progress) {
			if (resetIfNewCycle(event, progress, today)) {
				persistProgressOnly(progress);
			}
			if (isAlreadyClaimedToday(progress, today)) {
				PacketSendUtility.sendMessage(player, "You have already claimed today's Daeva Attendance reward. Attendance resets daily at 9:00 AM.");
				PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(buildEntry(event, progress, today, zone))));
				return false;
			}
			int nextDayNumber = progress.getClaimedDays() + 1;
			DayReward reward = event.getDay(nextDayNumber);
			if (reward == null) {
				PacketSendUtility.sendMessage(player, "You have already claimed all rewards for this Daeva Attendance cycle.");
				PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(buildEntry(event, progress, today, zone))));
				return false;
			}
			if (player.getLevel() < reward.getMinLevel()) {
				sendInvalidLevelMessage(player, reward.getMinLevel(), reward.getItemId());
				return false;
			}
			if (!hasInventoryRoom(player, reward.getItemId(), reward.getCount())) {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_ATTENDANCE_INAROW_BAG_FULL());
				return false;
			}
			if (ItemService.addItem(player, reward.getItemId(), reward.getCount(), true) > 0) {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_ATTENDANCE_INAROW_BAG_FULL());
				return false;
			}
			progress.setClaimedDays(nextDayNumber);
			progress.setLastClaimDate(todayStr);
			persistSafely(player, progress);
			PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(buildEntry(event, progress, today, zone))));
			log.info("LoginEvent: {} (account {}) claimed day {} of event {} (item {} x{}, attendanceDate={})",
				player.getName(), accountId, nextDayNumber, eventId, reward.getItemId(), reward.getCount(), todayStr);
			return true;
		}
	}

	public boolean claimInarowReward(Player player, int eventId, int requestedRewardDayOrIndex) {
		if (!validateCanClaim(player))
			return false;
		LoginEventTemplate event = getActiveEvent(eventId);
		LocalDate today = currentAttendanceDate();
		ZoneId zone = resolveZone();
		if (event == null || !isEventOpenOn(event, today) || event.getInarows().isEmpty()) {
			PacketSendUtility.sendMessage(player, "This Daeva Attendance bonus reward is not currently available.");
			onEnterWorld(player);
			return false;
		}

		int accountId = resolveAccountId(player);
		LoginEventProgress progress = getOrCreateProgress(accountId, event);
		synchronized (progress) {
			if (resetIfNewCycle(event, progress, today)) {
				persistProgressOnly(progress);
			}
			int nextIdx = progress.getInarowClaimed();
			if (nextIdx < 0 || nextIdx >= event.getInarows().size()) {
				PacketSendUtility.sendMessage(player, "You have already claimed all attendance milestone rewards.");
				PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(buildEntry(event, progress, today, zone))));
				return false;
			}
			InarowReward milestone = event.getInarows().get(nextIdx);
			if (requestedRewardDayOrIndex > 0 && requestedRewardDayOrIndex != milestone.getRequiredDays()
				&& requestedRewardDayOrIndex != milestone.getIndex() && requestedRewardDayOrIndex != nextIdx) {
				PacketSendUtility.sendMessage(player, "Please claim attendance milestone rewards in order.");
				PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(buildEntry(event, progress, today, zone))));
				return false;
			}
			if (progress.getClaimedDays() < milestone.getRequiredDays()) {
				PacketSendUtility.sendMessage(player, "You need " + milestone.getRequiredDays() + " attendance days to claim this bonus reward.");
				PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(buildEntry(event, progress, today, zone))));
				return false;
			}
			if (!hasInventoryRoom(player, milestone.getItemId(), milestone.getCount())) {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_ATTENDANCE_INAROW_BAG_FULL());
				return false;
			}
			if (ItemService.addItem(player, milestone.getItemId(), milestone.getCount(), true) > 0) {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_ATTENDANCE_INAROW_BAG_FULL());
				return false;
			}
			progress.setInarowClaimed(nextIdx + 1);
			persistSafely(player, progress);
			PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(buildEntry(event, progress, today, zone))));
			log.info("LoginEvent: {} (account {}) claimed inarow #{} (day {}) of event {} (item {} x{})",
				player.getName(), accountId, milestone.getIndex(), milestone.getRequiredDays(), eventId, milestone.getItemId(),
				milestone.getCount());
			return true;
		}
	}

	public boolean claimReplenishReward(Player player, int eventId) {
		if (!validateCanClaim(player))
			return false;
		LoginEventTemplate event = getActiveEvent(eventId);
		LocalDate today = currentAttendanceDate();
		ZoneId zone = resolveZone();
		if (event == null || !isEventOpenOn(event, today)) {
			PacketSendUtility.sendMessage(player, "This Daeva Attendance event is not currently active.");
			onEnterWorld(player);
			return false;
		}
		if (!event.supportsReplenish()) {
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_ATTENDANCE_REPLENISH_FAIL());
			PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(buildEntry(event, getOrCreateProgress(resolveAccountId(player), event), today, zone))));
			return false;
		}

		int accountId = resolveAccountId(player);
		LoginEventProgress progress = getOrCreateProgress(accountId, event);
		synchronized (progress) {
			if (resetIfNewCycle(event, progress, today)) {
				persistProgressOnly(progress);
			}
			Entry current = buildEntry(event, progress, today, zone);
			if (current.canClaimToday()) {
				PacketSendUtility.sendMessage(player, "Claim today's Daeva Attendance reward before making up missed days.");
				PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(current)));
				return false;
			}
			if (current.replenishAvailable() <= 0) {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_ATTENDANCE_REPLENISH_FAIL());
				PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(current)));
				return false;
			}
			int nextDayNumber = progress.getClaimedDays() + 1;
			DayReward reward = event.getDay(nextDayNumber);
			if (reward == null) {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_ATTENDANCE_REPLENISH_FAIL());
				PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(current)));
				return false;
			}
			if (player.getLevel() < reward.getMinLevel()) {
				sendInvalidLevelMessage(player, reward.getMinLevel(), reward.getItemId());
				return false;
			}
			if (!hasInventoryRoom(player, reward.getItemId(), reward.getCount())) {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_ATTENDANCE_INAROW_BAG_FULL());
				return false;
			}
			if (!chargeReplenishCost(player, event)) {
				return false;
			}
			if (ItemService.addItem(player, reward.getItemId(), reward.getCount(), true) > 0) {
				refundReplenishCost(player, event);
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_ATTENDANCE_INAROW_BAG_FULL());
				return false;
			}
			progress.setClaimedDays(nextDayNumber);
			progress.setReplenishUsed(progress.getReplenishUsed() + 1);
			persistSafely(player, progress);
			PacketSendUtility.sendPacket(player, new SM_LOGIN_EVENT_INFO(false, List.of(buildEntry(event, progress, today, zone))));
			log.info("LoginEvent: {} (account {}) replenished day {} of event {} (cost {} {}, item {} x{})",
				player.getName(), accountId, nextDayNumber, eventId, event.getReplenishCost(), event.getReplenishCostType(),
				reward.getItemId(), reward.getCount());
			return true;
		}
	}

	private static void sendInvalidLevelMessage(Player player, int minLevel, int itemId) {
		ItemTemplate tpl = DataManager.ITEM_DATA != null ? DataManager.ITEM_DATA.getItemTemplate(itemId) : null;
		if (tpl != null && tpl.getNameId() > 0) {
			PacketSendUtility.sendPacket(player,
				SM_SYSTEM_MESSAGE.STR_MSG_ATTEND_REWARD_INVALID_LEVEL(minLevel, new DescriptionId(tpl.getNameId())));
		} else {
			String itemName = tpl != null && tpl.getName() != null ? tpl.getName() : ("Item #" + itemId);
			PacketSendUtility.sendPacket(player,
				SM_SYSTEM_MESSAGE.STR_MSG_ATTEND_REWARD_INVALID_LEVEL(minLevel, itemName));
		}
	}

	public static boolean isAlreadyClaimedToday(LoginEventProgress progress, LocalDate attendanceToday) {
		if (progress == null || attendanceToday == null)
			return false;
		String last = progress.getLastClaimDate();
		if (last == null || last.isEmpty())
			return false;
		try {
			LocalDate lastDate = LocalDate.parse(last);
			// Guard against clock skew / future date as well as same attendance day
			return !lastDate.isBefore(attendanceToday);
		} catch (Exception e) {
			return attendanceToday.toString().equals(last);
		}
	}

	private static LocalDate resolveCycleStartDate(LoginEventTemplate event, LocalDate attendanceToday) {
		if (event != null && event.getStartDate() != null && !event.getStartDate().isEmpty()) {
			try {
				return LocalDate.parse(event.getStartDate());
			} catch (Exception ignored) {
			}
		}
		return attendanceToday.withDayOfMonth(1);
	}

	private static LocalDate resolveCycleEndExclusiveDate(LoginEventTemplate event, LocalDate cycleStart, LocalDate attendanceToday) {
		if (event != null && event.getEndDate() != null && !event.getEndDate().isEmpty()) {
			try {
				return LocalDate.parse(event.getEndDate()).plusDays(1);
			} catch (Exception ignored) {
			}
		}
		int totalDays = event != null ? event.getDays().size() : 28;
		return cycleStart.plusDays(Math.max(totalDays, attendanceToday.lengthOfMonth()));
	}

	public static boolean isEventOpenOn(LoginEventTemplate event, LocalDate attendanceToday) {
		if (event == null || !event.isActive() || attendanceToday == null)
			return false;
		if (event.getStartDate() != null && !event.getStartDate().isEmpty()) {
			try {
				if (attendanceToday.isBefore(LocalDate.parse(event.getStartDate())))
					return false;
			} catch (Exception ignored) {
			}
		}
		if (event.getEndDate() != null && !event.getEndDate().isEmpty()) {
			try {
				if (attendanceToday.isAfter(LocalDate.parse(event.getEndDate())))
					return false;
			} catch (Exception ignored) {
			}
		}
		return true;
	}

	public static boolean resetIfNewCycle(LoginEventProgress progress, LocalDate today) {
		return resetIfNewCycle(null, progress, today);
	}

	public static boolean resetIfNewCycle(LoginEventTemplate event, LoginEventProgress progress, LocalDate today) {
		if (progress == null || today == null)
			return false;
		String last = progress.getLastClaimDate();
		if (last == null || last.isEmpty())
			return false;
		try {
			LocalDate lastDate = LocalDate.parse(last);
			boolean newCycle;
			if (event != null && event.getStartDate() != null && !event.getStartDate().isEmpty()) {
				LocalDate cycleStart = resolveCycleStartDate(event, today);
				newCycle = lastDate.isBefore(cycleStart);
			} else {
				newCycle = YearMonth.from(lastDate).isBefore(YearMonth.from(today));
			}
			if (newCycle) {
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

	public static Entry buildEntry(LoginEventTemplate event, LoginEventProgress progress, LocalDate attendanceToday) {
		return buildEntry(event, progress, attendanceToday, resolveZone());
	}

	public static Entry buildEntry(LoginEventTemplate event, LoginEventProgress progress, LocalDate attendanceToday, ZoneId zone) {
		resetIfNewCycle(event, progress, attendanceToday);
		int totalDays = event.getDays().size();
		int claimed = Math.max(0, Math.min(progress.getClaimedDays(), totalDays));
		boolean canClaimToday = claimed < totalDays && !isAlreadyClaimedToday(progress, attendanceToday);

		LocalDate cycleStart = resolveCycleStartDate(event, attendanceToday);
		LocalDate cycleEndExclusive = resolveCycleEndExclusiveDate(event, cycleStart, attendanceToday);
		long startEpochSec = cycleStart.atTime(DAILY_RESET_HOUR, 0).atZone(zone).toEpochSecond();
		long endEpochSec = cycleEndExclusive.atTime(DAILY_RESET_HOUR, 0).atZone(zone).toEpochSecond();

		int elapsedDays = (int) Math.min(totalDays, Math.max(1L, ChronoUnit.DAYS.between(cycleStart, attendanceToday) + 1));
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
		String type = event.getReplenishCostType().toLowerCase(Locale.ROOT);
		long cost = event.getReplenishCost();
		return switch (type) {
			case "qina", "kinah" -> {
				if (!player.getInventory().tryDecreaseKinah(cost)) {
					PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_NOT_ENOUGH_MONEY());
					yield false;
				}
				yield true;
			}
			case "quna" -> {
				if (!QunaService.spend(player, cost, QunaService.CODE_NONE, true)) {
					PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_ATTENDANCE_REPLENISH_NEED_GOLD());
					yield false;
				}
				yield true;
			}
			case "item" -> {
				if (event.getReplenishItemId() <= 0 || !player.getInventory().decreaseByItemId(event.getReplenishItemId(), cost)) {
					PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_ATTENDANCE_REPLENISH_NEED_GOLD());
					yield false;
				}
				yield true;
			}
			default -> {
				PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_ATTENDANCE_REPLENISH_FAIL());
				yield false;
			}
		};
	}

	private static void refundReplenishCost(Player player, LoginEventTemplate event) {
		String type = event.getReplenishCostType().toLowerCase(Locale.ROOT);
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
		} catch (Exception e) {
			log.debug("LoginEvent: could not persist progress reset (account={}, event={}): {}",
				progress.getAccountId(), progress.getEventId(), e.getMessage());
		}
	}

	private static void persistSafely(Player player, LoginEventProgress progress) {
		try {
			InventoryDAO.store(player);
			if (!LoginEventDAO.store(progress)) {
				log.error("LoginEvent: failed to persist progress to DB for account={} event={} claimedDays={}",
					progress.getAccountId(), progress.getEventId(), progress.getClaimedDays());
			}
		} catch (Exception e) {
			log.debug("LoginEvent: skipped DB persistence (account={}, event={}): {}",
				progress.getAccountId(), progress.getEventId(), e.getMessage());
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
