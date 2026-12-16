package com.aionemu.gameserver.services.player;

import java.time.Clock;
import java.time.DayOfWeek;
import java.time.LocalDate;
import java.time.ZoneId;
import java.time.ZonedDateTime;
import java.time.temporal.TemporalAdjusters;

/**
 * Pure {@code java.time} calendar engine for automatic 12-month Daeva Pass seasons
 * and deterministic Aion Look Shop rotation cycles anchored strictly in {@code America/Sao_Paulo}.
 * <p>
 * Rules:
 * <ul>
 *   <li>Month 1 (Jan) -> {@code temporada_01} ... Month 12 (Dec) -> {@code temporada_12}</li>
 *   <li>Starts day 01 at {@code 00:00:00 America/Sao_Paulo}, ends on the exact transition into
 *       day 01 of the next month (handling 28/29/30/31-day months, leap years, DST, and Dec->Jan rollover)</li>
 *   <li>Each real calendar occurrence gets a unique {@code seasonCycle = year * 100 + month}
 *       (e.g. {@code 202612 -> 202701}) so player progress NEVER mixes across months or years</li>
 *   <li>Injectable {@link Clock} enables deterministic unit tests for every calendar boundary</li>
 * </ul>
 *
 * @author Lost Academy Group
 */
public final class BattlePassSeasonCalendar {

	public static final ZoneId DEFAULT_ZONE = ZoneId.of("America/Sao_Paulo");

	public record SeasonWindow(
		int year,
		int month,
		int seasonCycle,
		long startEpochSec,
		long missionEndEpochSec,
		long rewardEndEpochSec,
		long endEpochSec
	) {}

	public record ShopCycleWindow(
		long cycleIndex,
		long cycleStartMs,
		long cycleEndMs,
		int cycleEndEpochSec,
		long seed,
		int currentMonth
	) {}

	private BattlePassSeasonCalendar() {
	}

	public static SeasonWindow activeWindow(Clock clock, ZoneId zone) {
		ZoneId tz = zone != null ? zone : DEFAULT_ZONE;
		ZonedDateTime now = ZonedDateTime.now(clock != null ? clock : Clock.system(tz)).withZoneSameInstant(tz);
		LocalDate firstDay = now.toLocalDate().withDayOfMonth(1);
		ZonedDateTime start = firstDay.atStartOfDay(tz);
		ZonedDateTime nextMonthStart = firstDay.plusMonths(1).atStartOfDay(tz);

		long startSec = start.toEpochSecond();
		long endSec = nextMonthStart.toEpochSecond();
		// Keep missions & reward claiming open right up until the exact final second of the month
		long missionEndSec = endSec - 1L;
		long rewardEndSec = endSec - 1L;
		int year = firstDay.getYear();
		int month = firstDay.getMonthValue();
		int seasonCycle = year * 100 + month;
		return new SeasonWindow(year, month, seasonCycle, startSec, missionEndSec, rewardEndSec, endSec);
	}

	public static int currentMonth(Clock clock, ZoneId zone) {
		ZoneId tz = zone != null ? zone : DEFAULT_ZONE;
		return ZonedDateTime.now(clock != null ? clock : Clock.system(tz)).withZoneSameInstant(tz).getMonthValue();
	}

	public static long nextDailyResetMillis(Clock clock, ZoneId zone) {
		ZoneId tz = zone != null ? zone : DEFAULT_ZONE;
		ZonedDateTime now = ZonedDateTime.now(clock != null ? clock : Clock.system(tz)).withZoneSameInstant(tz);
		ZonedDateTime todayNine = now.toLocalDate().atTime(9, 0).atZone(tz);
		ZonedDateTime next = now.isBefore(todayNine) ? todayNine : todayNine.plusDays(1);
		return next.toInstant().toEpochMilli();
	}

	public static long nextWeeklyResetMillis(Clock clock, ZoneId zone) {
		ZoneId tz = zone != null ? zone : DEFAULT_ZONE;
		ZonedDateTime now = ZonedDateTime.now(clock != null ? clock : Clock.system(tz)).withZoneSameInstant(tz);
		ZonedDateTime candidate = now.toLocalDate()
			.with(TemporalAdjusters.nextOrSame(DayOfWeek.WEDNESDAY))
			.atTime(9, 0)
			.atZone(tz);
		if (!now.isBefore(candidate)) {
			candidate = candidate.plusWeeks(1);
		}
		return candidate.toInstant().toEpochMilli();
	}

	public static boolean isWednesdayInZone(Clock clock, ZoneId zone) {
		ZoneId tz = zone != null ? zone : DEFAULT_ZONE;
		ZonedDateTime now = ZonedDateTime.now(clock != null ? clock : Clock.system(tz)).withZoneSameInstant(tz);
		return now.getDayOfWeek() == DayOfWeek.WEDNESDAY;
	}

	/**
	 * Computes deterministic shop rotation windows aligned to local midnight in {@code America/Sao_Paulo}
	 * (e.g., for {@code hours = 12}: {@code 00:00..12:00} and {@code 12:00..24:00} BRT).
	 */
	public static ShopCycleWindow activeShopCycle(Clock clock, ZoneId zone, int rotationHours) {
		ZoneId tz = zone != null ? zone : DEFAULT_ZONE;
		int hours = Math.max(1, rotationHours);
		ZonedDateTime now = ZonedDateTime.now(clock != null ? clock : Clock.system(tz)).withZoneSameInstant(tz);
		LocalDate today = now.toLocalDate();
		int slotInDay = now.getHour() / hours;
		int slotsPerDay = Math.max(1, (24 + hours - 1) / hours);
		long cycleIndex = today.toEpochDay() * slotsPerDay + slotInDay;

		ZonedDateTime slotStart = today.atTime(Math.min(23, slotInDay * hours), 0).atZone(tz);
		ZonedDateTime slotEnd = slotStart.plusHours(hours);
		long startMs = slotStart.toInstant().toEpochMilli();
		long endMs = slotEnd.toInstant().toEpochMilli();
		int endSec = (int) Math.max(0L, endMs / 1000L);
		long seed = deriveSeed(cycleIndex);
		return new ShopCycleWindow(cycleIndex, startMs, endMs, endSec, seed, today.getMonthValue());
	}

	public static long deriveSeed(long cycleIndex) {
		long z = cycleIndex * 0x9E3779B97F4A7C15L + 0x517CC1B727220A95L;
		z = (z ^ (z >>> 30)) * 0xBF58476D1CE4E5B9L;
		z = (z ^ (z >>> 27)) * 0x94D049BB133111EBL;
		return z ^ (z >>> 31);
	}
}
