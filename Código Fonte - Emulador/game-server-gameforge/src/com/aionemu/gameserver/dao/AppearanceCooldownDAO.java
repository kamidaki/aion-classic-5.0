package com.aionemu.gameserver.dao;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;
import com.aionemu.gameserver.configs.main.CustomConfig;

/**
 * Persists per-player cooldown timestamps for FREE Modify Appearance & Change Gender
 * edits (default 5 hours via {@code gameserver.appearance.cooldown_hours}).
 */
public final class AppearanceCooldownDAO {

	private static final Logger log = LoggerFactory.getLogger(AppearanceCooldownDAO.class);
	private static volatile boolean tableEnsured = false;

	private AppearanceCooldownDAO() {
	}

	public static void ensureTable() {
		if (tableEnsured) {
			return;
		}
		synchronized (AppearanceCooldownDAO.class) {
			if (tableEnsured) {
				return;
			}
			try (Connection con = DatabaseFactory.getConnection();
				 Statement st = con.createStatement()) {
				st.executeUpdate(
					"CREATE TABLE IF NOT EXISTS `player_appearance_cooldown` (" +
					"  `player_id` INT NOT NULL," +
					"  `last_edit_ms` BIGINT NOT NULL DEFAULT 0," +
					"  PRIMARY KEY (`player_id`)" +
					") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4"
				);
				tableEnsured = true;
			} catch (SQLException e) {
				log.error("[Appearance] Failed to ensure player_appearance_cooldown table", e);
			}
		}
	}

	public static long getLastEditMs(int playerId) {
		ensureTable();
		try (Connection con = DatabaseFactory.getConnection();
			 PreparedStatement ps = con.prepareStatement("SELECT `last_edit_ms` FROM `player_appearance_cooldown` WHERE `player_id` = ?")) {
			ps.setInt(1, playerId);
			try (ResultSet rs = ps.executeQuery()) {
				if (rs.next()) {
					return rs.getLong(1);
				}
			}
		} catch (SQLException e) {
			log.error("[Appearance] Failed to load cooldown for player {}", playerId, e);
		}
		return 0L;
	}

	public static void recordEditNow(int playerId) {
		recordEditAt(playerId, System.currentTimeMillis());
	}

	public static void recordEditAt(int playerId, long timestampMs) {
		ensureTable();
		try (Connection con = DatabaseFactory.getConnection();
			 PreparedStatement ps = con.prepareStatement(
				 "INSERT INTO `player_appearance_cooldown` (`player_id`, `last_edit_ms`) VALUES (?, ?) " +
				 "ON DUPLICATE KEY UPDATE `last_edit_ms` = VALUES(`last_edit_ms`)")) {
			ps.setInt(1, playerId);
			ps.setLong(2, timestampMs);
			ps.executeUpdate();
		} catch (SQLException e) {
			log.error("[Appearance] Failed to persist cooldown for player {}", playerId, e);
		}
	}

	public static long getCooldownDurationMs() {
		return Math.max(0, CustomConfig.APPEARANCE_EDIT_COOLDOWN_HOURS) * 3_600_000L;
	}

	public static long getRemainingCooldownMs(int playerId) {
		return computeRemainingMs(getLastEditMs(playerId), System.currentTimeMillis(), getCooldownDurationMs());
	}

	public static long computeRemainingMs(long lastEditMs, long nowMs, long cooldownDurationMs) {
		if (lastEditMs <= 0L || cooldownDurationMs <= 0L) {
			return 0L;
		}
		long elapsed = nowMs - lastEditMs;
		return elapsed >= cooldownDurationMs ? 0L : (cooldownDurationMs - elapsed);
	}

	public static String formatRemaining(long remainingMs, boolean english) {
		long totalSec = Math.max(1L, (remainingMs + 999L) / 1000L);
		long hours = totalSec / 3600L;
		long mins = (totalSec % 3600L) / 60L;
		long secs = totalSec % 60L;
		if (hours > 0) {
			return english ? String.format("%dh %dm", hours, mins) : String.format("%dh %dmin", hours, mins);
		}
		if (mins > 0) {
			return english ? String.format("%dm %ds", mins, secs) : String.format("%dmin %ds", mins, secs);
		}
		return secs + "s";
	}
}
