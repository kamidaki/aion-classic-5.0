package com.aionemu.gameserver.dao;

import java.sql.Connection;
import java.sql.DatabaseMetaData;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;
import com.aionemu.gameserver.configs.main.CustomConfig;

/**
 * Persists independent per-player cooldown timestamps for FREE Modify Appearance and
 * Change Gender edits (default 5 hours each via {@code gameserver.appearance.cooldown_hours}).
 *
 * @author Lost Academy Group
 */
public final class AppearanceCooldownDAO {

	private static final Logger log = LoggerFactory.getLogger(AppearanceCooldownDAO.class);
	private static final String TABLE = "player_appearance_cooldown";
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
				boolean sqlite = isSqlite(con);
				String ddl = sqlite
					? "CREATE TABLE IF NOT EXISTS `player_appearance_cooldown` ("
						+ " `player_id` INTEGER NOT NULL PRIMARY KEY,"
						+ " `last_appearance_ms` INTEGER NOT NULL DEFAULT 0,"
						+ " `last_gender_ms` INTEGER NOT NULL DEFAULT 0"
						+ ")"
					: "CREATE TABLE IF NOT EXISTS `player_appearance_cooldown` ("
						+ " `player_id` INT NOT NULL,"
						+ " `last_appearance_ms` BIGINT NOT NULL DEFAULT 0,"
						+ " `last_gender_ms` BIGINT NOT NULL DEFAULT 0,"
						+ " PRIMARY KEY (`player_id`)"
						+ ") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4";
				st.executeUpdate(ddl);
				migrateColumnsIfNeeded(con, st, sqlite);
				tableEnsured = true;
			} catch (SQLException e) {
				log.error("[Appearance] Failed to ensure {} table", TABLE, e);
			}
		}
	}

	private static boolean isSqlite(Connection con) {
		try {
			String prod = con.getMetaData().getDatabaseProductName();
			return prod != null && prod.toLowerCase().contains("sqlite");
		} catch (SQLException e) {
			return false;
		}
	}

	private static void migrateColumnsIfNeeded(Connection con, Statement st, boolean sqlite) throws SQLException {
		boolean hasAppearance = false;
		boolean hasGender = false;
		boolean hasLegacyEdit = false;
		DatabaseMetaData meta = con.getMetaData();
		try (ResultSet rs = meta.getColumns(con.getCatalog(), null, TABLE, null)) {
			while (rs.next()) {
				String col = rs.getString("COLUMN_NAME");
				if (col == null)
					continue;
				if ("last_appearance_ms".equalsIgnoreCase(col))
					hasAppearance = true;
				else if ("last_gender_ms".equalsIgnoreCase(col))
					hasGender = true;
				else if ("last_edit_ms".equalsIgnoreCase(col))
					hasLegacyEdit = true;
			}
		}
		String colType = sqlite ? "INTEGER NOT NULL DEFAULT 0" : "BIGINT NOT NULL DEFAULT 0";
		if (!hasAppearance) {
			st.executeUpdate("ALTER TABLE `" + TABLE + "` ADD COLUMN `last_appearance_ms` " + colType);
			if (hasLegacyEdit) {
				st.executeUpdate("UPDATE `" + TABLE + "` SET `last_appearance_ms` = `last_edit_ms` WHERE `last_appearance_ms` = 0");
			}
		}
		if (!hasGender) {
			st.executeUpdate("ALTER TABLE `" + TABLE + "` ADD COLUMN `last_gender_ms` " + colType);
		}
	}

	public static long getLastEditMs(int playerId) {
		return getLastEditMs(playerId, false);
	}

	public static long getLastEditMs(int playerId, boolean isGenderSwitch) {
		ensureTable();
		String col = isGenderSwitch ? "last_gender_ms" : "last_appearance_ms";
		try (Connection con = DatabaseFactory.getConnection();
			 PreparedStatement ps = con.prepareStatement("SELECT `" + col + "` FROM `" + TABLE + "` WHERE `player_id` = ?")) {
			ps.setInt(1, playerId);
			try (ResultSet rs = ps.executeQuery()) {
				if (rs.next()) {
					return rs.getLong(1);
				}
			}
		} catch (SQLException e) {
			log.error("[Appearance] Failed to load {} cooldown for player {}", isGenderSwitch ? "gender" : "appearance", playerId, e);
		}
		return 0L;
	}

	public static void recordEditNow(int playerId) {
		recordEditNow(playerId, false);
	}

	public static void recordEditNow(int playerId, boolean isGenderSwitch) {
		recordEditAt(playerId, isGenderSwitch, System.currentTimeMillis());
	}

	public static void recordEditAt(int playerId, long timestampMs) {
		recordEditAt(playerId, false, timestampMs);
	}

	public static void recordEditAt(int playerId, boolean isGenderSwitch, long timestampMs) {
		ensureTable();
		String col = isGenderSwitch ? "last_gender_ms" : "last_appearance_ms";
		try (Connection con = DatabaseFactory.getConnection()) {
			try (PreparedStatement upd = con.prepareStatement("UPDATE `" + TABLE + "` SET `" + col + "` = ? WHERE `player_id` = ?")) {
				upd.setLong(1, timestampMs);
				upd.setInt(2, playerId);
				if (upd.executeUpdate() > 0) {
					return;
				}
			}
			try (PreparedStatement ins = con.prepareStatement(
				"INSERT INTO `" + TABLE + "` (`player_id`, `last_appearance_ms`, `last_gender_ms`) VALUES (?, ?, ?)")) {
				ins.setInt(1, playerId);
				ins.setLong(2, isGenderSwitch ? 0L : timestampMs);
				ins.setLong(3, isGenderSwitch ? timestampMs : 0L);
				ins.executeUpdate();
			} catch (SQLException race) {
				// Concurrent first-insert race: retry UPDATE cleanly
				try (PreparedStatement upd = con.prepareStatement("UPDATE `" + TABLE + "` SET `" + col + "` = ? WHERE `player_id` = ?")) {
					upd.setLong(1, timestampMs);
					upd.setInt(2, playerId);
					upd.executeUpdate();
				}
			}
		} catch (SQLException e) {
			log.error("[Appearance] Failed to persist {} cooldown for player {}", isGenderSwitch ? "gender" : "appearance", playerId, e);
		}
	}

	public static long getCooldownDurationMs() {
		return Math.max(0, CustomConfig.APPEARANCE_EDIT_COOLDOWN_HOURS) * 3_600_000L;
	}

	public static long getRemainingCooldownMs(int playerId) {
		return getRemainingCooldownMs(playerId, false);
	}

	public static long getRemainingCooldownMs(int playerId, boolean isGenderSwitch) {
		return computeRemainingMs(getLastEditMs(playerId, isGenderSwitch), System.currentTimeMillis(), getCooldownDurationMs());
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
