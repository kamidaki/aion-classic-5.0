package com.aionemu.gameserver.dao;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;

/**
 * MySQL + SQLite HA persistence for Classic 5.0 Login Reward Event (Attendance) progress.
 *
 * @author Lost Academy Group
 */
public final class LoginEventDAO {

	private static final Logger log = LoggerFactory.getLogger(LoginEventDAO.class);
	private static volatile boolean tableChecked = false;

	private static final String CREATE_MYSQL = "CREATE TABLE IF NOT EXISTS `player_login_event` (" +
		"  `account_id` INT NOT NULL," +
		"  `event_id` INT NOT NULL," +
		"  `attend_type` TINYINT NOT NULL DEFAULT 4," +
		"  `claimed_days` INT NOT NULL DEFAULT 0," +
		"  `last_claim_date` VARCHAR(16) NOT NULL DEFAULT ''," +
		"  `replenish_used` INT NOT NULL DEFAULT 0," +
		"  `inarow_claimed` INT NOT NULL DEFAULT 0," +
		"  PRIMARY KEY (`account_id`, `event_id`)" +
		") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";

	private static final String CREATE_SQLITE = "CREATE TABLE IF NOT EXISTS player_login_event (" +
		"  account_id INTEGER NOT NULL," +
		"  event_id INTEGER NOT NULL," +
		"  attend_type INTEGER NOT NULL DEFAULT 4," +
		"  claimed_days INTEGER NOT NULL DEFAULT 0," +
		"  last_claim_date TEXT NOT NULL DEFAULT ''," +
		"  replenish_used INTEGER NOT NULL DEFAULT 0," +
		"  inarow_claimed INTEGER NOT NULL DEFAULT 0," +
		"  PRIMARY KEY (account_id, event_id)" +
		")";

	public static final class LoginEventProgress {
		private final int accountId;
		private final int eventId;
		private final int attendType;
		private int claimedDays;
		private String lastClaimDate;
		private int replenishUsed;
		private int inarowClaimed;

		public LoginEventProgress(int accountId, int eventId, int attendType, int claimedDays, String lastClaimDate, int replenishUsed,
			int inarowClaimed) {
			this.accountId = accountId;
			this.eventId = eventId;
			this.attendType = attendType;
			this.claimedDays = claimedDays;
			this.lastClaimDate = lastClaimDate == null ? "" : lastClaimDate;
			this.replenishUsed = replenishUsed;
			this.inarowClaimed = inarowClaimed;
		}

		public int getAccountId() {
			return accountId;
		}

		public int getEventId() {
			return eventId;
		}

		public int getAttendType() {
			return attendType;
		}

		public int getClaimedDays() {
			return claimedDays;
		}

		public void setClaimedDays(int claimedDays) {
			this.claimedDays = claimedDays;
		}

		public String getLastClaimDate() {
			return lastClaimDate;
		}

		public void setLastClaimDate(String lastClaimDate) {
			this.lastClaimDate = lastClaimDate == null ? "" : lastClaimDate;
		}

		public int getReplenishUsed() {
			return replenishUsed;
		}

		public void setReplenishUsed(int replenishUsed) {
			this.replenishUsed = replenishUsed;
		}

		public int getInarowClaimed() {
			return inarowClaimed;
		}

		public void setInarowClaimed(int inarowClaimed) {
			this.inarowClaimed = inarowClaimed;
		}
	}

	private LoginEventDAO() {
	}

	private static void ensureTable(Connection con) {
		if (!tableChecked) {
			try (Statement s = con.createStatement()) {
				boolean isSqlite = con.getMetaData().getDatabaseProductName().toLowerCase(Locale.ROOT).contains("sqlite");
				s.executeUpdate(isSqlite ? CREATE_SQLITE : CREATE_MYSQL);
				tableChecked = true;
			} catch (Exception e) {
				log.warn("Could not ensure player_login_event table: " + e.getMessage());
			}
		}
	}

	public static Map<Integer, LoginEventProgress> loadByAccount(int accountId) {
		Map<Integer, LoginEventProgress> map = new HashMap<>();
		try (Connection con = DatabaseFactory.getConnection()) {
			ensureTable(con);
			try (PreparedStatement stmt = con.prepareStatement(
				"SELECT event_id, attend_type, claimed_days, last_claim_date, replenish_used, inarow_claimed FROM player_login_event WHERE account_id = ?")) {
				stmt.setInt(1, accountId);
				try (ResultSet rs = stmt.executeQuery()) {
					while (rs.next()) {
						int eventId = rs.getInt("event_id");
						map.put(eventId, new LoginEventProgress(
							accountId,
							eventId,
							rs.getInt("attend_type"),
							rs.getInt("claimed_days"),
							rs.getString("last_claim_date"),
							rs.getInt("replenish_used"),
							rs.getInt("inarow_claimed")
						));
					}
				}
			}
		} catch (Exception e) {
			log.warn("Could not load login event progress for account {}: {}", accountId, e.getMessage());
		}
		return map;
	}

	public static boolean store(LoginEventProgress p) {
		if (p == null || p.getAccountId() <= 0 || p.getEventId() <= 0)
			return false;
		try (Connection con = DatabaseFactory.getConnection()) {
			ensureTable(con);
			try (PreparedStatement stmt = con.prepareStatement(
				"REPLACE INTO player_login_event (account_id, event_id, attend_type, claimed_days, last_claim_date, replenish_used, inarow_claimed) VALUES (?, ?, ?, ?, ?, ?, ?)")) {
				stmt.setInt(1, p.getAccountId());
				stmt.setInt(2, p.getEventId());
				stmt.setInt(3, p.getAttendType());
				stmt.setInt(4, p.getClaimedDays());
				stmt.setString(5, p.getLastClaimDate());
				stmt.setInt(6, p.getReplenishUsed());
				stmt.setInt(7, p.getInarowClaimed());
				stmt.executeUpdate();
				return true;
			}
		} catch (SQLException e) {
			log.error("Could not store login event progress for account " + p.getAccountId(), e);
			return false;
		}
	}
}
