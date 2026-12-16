package com.aionemu.loginserver.dao;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.List;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;
import com.aionemu.loginserver.service.HardwareTelemetryServer.ClientFingerprint;

/**
 * Persists every auto-created account together with all collected client trackers
 * (IP, MAC, HDD serial, composite SHA-256 Machine ID, Registry MachineGuid, SMBIOS UUID,
 * CPU signature, Windows ProductId) to enforce the 3-accounts-per-24h anti-abuse limit.
 *
 * @author Lost Academy Group
 */
public final class AccountCreationLogDAO {

	private static final Logger log = LoggerFactory.getLogger(AccountCreationLogDAO.class);

	private AccountCreationLogDAO() {
	}

	public static void ensureTable() {
		if (DatabaseFactory.isDegraded()) {
			return;
		}
		String ddl = """
			CREATE TABLE IF NOT EXISTS `account_creation_log` (
				`id` INT NOT NULL AUTO_INCREMENT,
				`account_id` INT NOT NULL,
				`account_name` VARCHAR(64) NOT NULL,
				`ip` VARCHAR(64) NOT NULL DEFAULT '',
				`mac` VARCHAR(64) NOT NULL DEFAULT '',
				`hdd_serial` VARCHAR(128) NOT NULL DEFAULT '',
				`machine_id` VARCHAR(128) NOT NULL DEFAULT '',
				`machine_guid` VARCHAR(128) NOT NULL DEFAULT '',
				`smbios_uuid` VARCHAR(128) NOT NULL DEFAULT '',
				`cpu_sig` VARCHAR(128) NOT NULL DEFAULT '',
				`product_id` VARCHAR(128) NOT NULL DEFAULT '',
				`created_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
				PRIMARY KEY (`id`),
				INDEX `idx_acl_created` (`created_at`),
				INDEX `idx_acl_account` (`account_id`),
				INDEX `idx_acl_ip` (`ip`),
				INDEX `idx_acl_mac` (`mac`),
				INDEX `idx_acl_hdd` (`hdd_serial`),
				INDEX `idx_acl_mid` (`machine_id`),
				INDEX `idx_acl_guid` (`machine_guid`),
				INDEX `idx_acl_smbios` (`smbios_uuid`)
			) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
			""";
		try (Connection con = DatabaseFactory.getConnection(); Statement st = con.createStatement()) {
			st.execute(ddl);
		} catch (SQLException e) {
			log.error("[AccountCreationLogDAO] Failed to ensure account_creation_log table: {}", e.getMessage(), e);
		}
	}

	/**
	 * Counts distinct accounts created within the last 24 hours that match ANY of the non-empty
	 * trackers (IP, MAC, HDD Serial, Machine ID, Registry MachineGuid, or SMBIOS UUID).
	 */
	public static int countCreationsLast24Hours(String ip, ClientFingerprint fp) {
		List<String> clauses = new ArrayList<>();
		List<String> params = new ArrayList<>();

		addMatcher(clauses, params, "ip", ip);
		if (fp != null) {
			addMatcher(clauses, params, "mac", fp.mac());
			addMatcher(clauses, params, "hdd_serial", fp.hddSerial());
			addMatcher(clauses, params, "machine_id", fp.machineId());
			addMatcher(clauses, params, "machine_guid", fp.machineGuid());
			addMatcher(clauses, params, "smbios_uuid", fp.smbiosUuid());
		}

		if (clauses.isEmpty()) {
			return 0;
		}

		String sql = "SELECT COUNT(DISTINCT account_id) FROM `account_creation_log` "
			+ "WHERE `created_at` >= (NOW() - INTERVAL 1 DAY) AND (" + String.join(" OR ", clauses) + ")";

		try (Connection con = DatabaseFactory.getConnection(); PreparedStatement ps = con.prepareStatement(sql)) {
			for (int i = 0; i < params.size(); i++) {
				ps.setString(i + 1, params.get(i));
			}
			try (ResultSet rs = ps.executeQuery()) {
				if (rs.next()) {
					return rs.getInt(1);
				}
			}
		} catch (SQLException e) {
			log.error("[AccountCreationLogDAO] Failed counting 24h auto-creations for ip={}: {}", ip, e.getMessage());
		}
		return 0;
	}

	public static void recordCreation(int accountId, String accountName, String ip, ClientFingerprint fp) {
		String sql = """
			INSERT INTO `account_creation_log`
			(`account_id`, `account_name`, `ip`, `mac`, `hdd_serial`, `machine_id`, `machine_guid`, `smbios_uuid`, `cpu_sig`, `product_id`)
			VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
			""";
		try (Connection con = DatabaseFactory.getConnection(); PreparedStatement ps = con.prepareStatement(sql)) {
			ps.setInt(1, accountId);
			ps.setString(2, safe(accountName, 64));
			ps.setString(3, safe(ip, 64));
			ps.setString(4, fp != null ? safe(fp.mac(), 64) : "");
			ps.setString(5, fp != null ? safe(fp.hddSerial(), 128) : "");
			ps.setString(6, fp != null ? safe(fp.machineId(), 128) : "");
			ps.setString(7, fp != null ? safe(fp.machineGuid(), 128) : "");
			ps.setString(8, fp != null ? safe(fp.smbiosUuid(), 128) : "");
			ps.setString(9, fp != null ? safe(fp.cpuSig(), 128) : "");
			ps.setString(10, fp != null ? safe(fp.productId(), 128) : "");
			ps.executeUpdate();
		} catch (SQLException e) {
			log.error("[AccountCreationLogDAO] Failed recording creation for accountId={}: {}", accountId, e.getMessage());
		}
	}

	/**
	 * Backfills MAC and HDD serial reported by GameServer ({@code CM_ACCOUNT_CONNECTION_INFO})
	 * onto recent creation log rows so even clients without port 2107 telemetry remain tracked by MAC & HDD.
	 */
	public static void enrichTrackers(int accountId, String mac, String hddSerial) {
		String normMac = mac == null ? "" : mac.trim().toUpperCase().replace(':', '-');
		String normHdd = hddSerial == null ? "" : hddSerial.trim();
		if (normMac.isEmpty() && normHdd.isEmpty()) {
			return;
		}
		String sql = """
			UPDATE `account_creation_log`
			SET `mac` = CASE WHEN `mac` = '' THEN ? ELSE `mac` END,
			    `hdd_serial` = CASE WHEN `hdd_serial` = '' THEN ? ELSE `hdd_serial` END
			WHERE `account_id` = ?
			""";
		try (Connection con = DatabaseFactory.getConnection(); PreparedStatement ps = con.prepareStatement(sql)) {
			ps.setString(1, safe(normMac, 64));
			ps.setString(2, safe(normHdd, 128));
			ps.setInt(3, accountId);
			ps.executeUpdate();
		} catch (SQLException e) {
			log.debug("[AccountCreationLogDAO] Could not enrich trackers for accountId={}: {}", accountId, e.getMessage());
		}
	}

	private static void addMatcher(List<String> clauses, List<String> params, String column, String value) {
		if (value == null) {
			return;
		}
		String trimmed = value.trim();
		if (trimmed.isEmpty() || "00-00-00-00-00-00".equals(trimmed)) {
			return;
		}
		clauses.add("`" + column + "` = ?");
		params.add(trimmed);
	}

	private static String safe(String s, int maxLen) {
		if (s == null) {
			return "";
		}
		String t = s.trim();
		return t.length() > maxLen ? t.substring(0, maxLen) : t;
	}
}
