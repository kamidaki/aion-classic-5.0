package com.aionemu.gameserver.services;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ScheduledFuture;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.services.player.PlayerService;
import com.aionemu.gameserver.utils.ThreadPoolManager;
import com.aionemu.gameserver.world.World;

/**
 * Automatic 30-day inactive account cleaner.
 * <p>
 * Purges accounts whose characters in this GameServer's schema have all been inactive for
 * more than {@code inactivityDays} (minimum 30 days), removing their characters and
 * account-scoped records. Deletes the LoginServer record in {@code aionclassic_ls} ONLY
 * if the account is non-staff ({@code access_level = 0}) and has zero characters left
 * across all three GameServer schemas ({@code aionclassic_gs}, {@code aionclassic_gs2},
 * {@code aionclassic_gs3}).
 *
 * @author Lost Academy Group
 */
public final class InactiveAccountCleaner {

	private static final Logger log = LoggerFactory.getLogger(InactiveAccountCleaner.class);
	private static final InactiveAccountCleaner INSTANCE = new InactiveAccountCleaner();

	public static final int DEFAULT_INACTIVITY_DAYS = 30;
	private static final long RUN_INTERVAL_MS = 24L * 60L * 60L * 1000L; // Daily

	private ScheduledFuture<?> scheduledTask;

	private InactiveAccountCleaner() {
	}

	public static InactiveAccountCleaner getInstance() {
		return INSTANCE;
	}

	public synchronized void start(boolean enabled, int inactivityDays) {
		stop();
		if (!enabled) {
			log.info("[AccountCleaner] Inactive account cleanup is disabled by configuration.");
			return;
		}
		final int safeDays = Math.max(30, inactivityDays);
		scheduledTask = ThreadPoolManager.getInstance().scheduleAtFixedRate(
			() -> runCleanup(safeDays),
			15_000L,
			RUN_INTERVAL_MS
		);
		log.info("[AccountCleaner] Scheduled automatic deletion of accounts inactive > {} days (daily).", safeDays);
	}

	public synchronized void stop() {
		if (scheduledTask != null) {
			scheduledTask.cancel(false);
			scheduledTask = null;
		}
	}

	public int runCleanup(int inactivityDays) {
		int days = Math.max(30, inactivityDays);
		Map<Integer, List<Integer>> inactiveAccounts = findInactiveAccounts(days);
		if (inactiveAccounts.isEmpty()) {
			log.info("[AccountCleaner] No accounts inactive for more than {} days.", days);
			return 0;
		}

		int deletedAccounts = 0;
		int deletedPlayers = 0;

		for (Map.Entry<Integer, List<Integer>> entry : inactiveAccounts.entrySet()) {
			int accountId = entry.getKey();
			if (isAccountOnline(accountId)) {
				continue;
			}
			List<Integer> playerIds = entry.getValue();
			for (int playerId : playerIds) {
				try {
					PlayerService.deletePlayerFromDB(playerId, false);
					deletedPlayers++;
				} catch (Exception e) {
					log.warn("[AccountCleaner] Failed to delete character {} of inactive account {}: {}",
						playerId, accountId, e.getMessage());
				}
			}
			purgeAccountTables(accountId);
			tryDeleteIsolatedLoginAccount(accountId);
			deletedAccounts++;
		}

		log.info("[AccountCleaner] Purged {} inactive account(s) ({} character(s)) inactive > {} days.",
			deletedAccounts, deletedPlayers, days);
		return deletedAccounts;
	}

	private boolean isAccountOnline(int accountId) {
		for (Player p : World.getInstance().getAllPlayers()) {
			if (p != null && p.getAccount() != null && p.getAccount().getId() == accountId) {
				return true;
			}
		}
		return false;
	}

	private Map<Integer, List<Integer>> findInactiveAccounts(int inactivityDays) {
		Map<Integer, List<Integer>> result = new HashMap<>();
		String sql = """
			SELECT p.account_id, p.id
			FROM players p
			INNER JOIN (
				SELECT account_id
				FROM players
				GROUP BY account_id
				HAVING MAX(COALESCE(last_online, creation_date)) < (NOW() - INTERVAL ? DAY)
			) inactive ON inactive.account_id = p.account_id
			""";
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement ps = con.prepareStatement(sql)) {
			ps.setInt(1, inactivityDays);
			try (ResultSet rs = ps.executeQuery()) {
				while (rs.next()) {
					int accId = rs.getInt("account_id");
					int playerId = rs.getInt("id");
					result.computeIfAbsent(accId, k -> new ArrayList<>()).add(playerId);
				}
			}
		} catch (Exception e) {
			log.error("[AccountCleaner] Error querying inactive accounts (> {} days): {}", inactivityDays, e.getMessage(), e);
		}
		return result;
	}

	private void purgeAccountTables(int accountId) {
		String[] statements = {
			"DELETE FROM inventory WHERE item_owner = ? AND item_location = 2",
			"DELETE FROM account_quna WHERE account_id = ?",
			"DELETE FROM player_wardrobe WHERE account_id = ?"
		};
		try (Connection con = DatabaseFactory.getConnection()) {
			for (String sql : statements) {
				try (PreparedStatement ps = con.prepareStatement(sql)) {
					ps.setInt(1, accountId);
					ps.executeUpdate();
				} catch (Exception ignored) {
				}
			}
		} catch (Exception e) {
			log.warn("[AccountCleaner] Error purging account tables for account {}: {}", accountId, e.getMessage());
		}
	}

	private void tryDeleteIsolatedLoginAccount(int accountId) {
		try (Connection con = DatabaseFactory.getConnection()) {
			if (hasCharactersInSchema(con, "aionclassic_gs", accountId)
				|| hasCharactersInSchema(con, "aionclassic_gs2", accountId)
				|| hasCharactersInSchema(con, "aionclassic_gs3", accountId)) {
				return;
			}
			try (PreparedStatement check = con.prepareStatement(
					"SELECT access_level FROM aionclassic_ls.account_data WHERE id = ?")) {
				check.setInt(1, accountId);
				try (ResultSet rs = check.executeQuery()) {
					if (!rs.next() || rs.getInt("access_level") > 0) {
						return;
					}
				}
			}
			try (PreparedStatement delTime = con.prepareStatement("DELETE FROM aionclassic_ls.account_time WHERE account_id = ?")) {
				delTime.setInt(1, accountId);
				delTime.executeUpdate();
			} catch (Exception ignored) {
			}
			try (PreparedStatement delAcc = con.prepareStatement("DELETE FROM aionclassic_ls.account_data WHERE id = ? AND access_level = 0")) {
				delAcc.setInt(1, accountId);
				int rows = delAcc.executeUpdate();
				if (rows > 0) {
					log.info("[AccountCleaner] Deleted isolated inactive login account id={}", accountId);
				}
			}
		} catch (Exception e) {
			log.debug("[AccountCleaner] Skipped login DB cleanup for account {}: {}", accountId, e.getMessage());
		}
	}

	private boolean hasCharactersInSchema(Connection con, String schema, int accountId) {
		try (PreparedStatement ps = con.prepareStatement("SELECT 1 FROM `" + schema + "`.players WHERE account_id = ? LIMIT 1")) {
			ps.setInt(1, accountId);
			try (ResultSet rs = ps.executeQuery()) {
				return rs.next();
			}
		} catch (Exception e) {
			return false;
		}
	}
}
