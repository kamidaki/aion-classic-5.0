package com.aionemu.loginserver.controller;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.loginserver.configs.Config;
import com.aionemu.loginserver.dao.AccountCreationLogDAO;
import com.aionemu.loginserver.service.HardwareTelemetryServer;
import com.aionemu.loginserver.service.HardwareTelemetryServer.ClientFingerprint;

/**
 * Enforces the daily auto-create account limit (default: max 3 accounts per 24 hours)
 * across IP, MAC, HDD serial, SHA-256 Machine ID, Windows MachineGuid, and SMBIOS UUID.
 *
 * @author Lost Academy Group
 */
public final class AccountCreationGuard {

	private static final Logger log = LoggerFactory.getLogger(AccountCreationGuard.class);

	private AccountCreationGuard() {
	}

	public static synchronized boolean canAutoCreate(String ip, String accountName) {
		int maxPerDay = Config.AUTO_CREATE_MAX_PER_DAY;
		if (maxPerDay <= 0) {
			return true;
		}
		ClientFingerprint fp = HardwareTelemetryServer.getInstance().getLatestForIp(ip);
		int count = AccountCreationLogDAO.countCreationsLast24Hours(ip, fp);
		if (count >= maxPerDay) {
			log.warn("[AutoCreateGuard] BLOCKED auto-create for '{}' from ip={} (count={}/{} in 24h, mac={}, hdd={}, machineId={})",
				accountName, ip, count, maxPerDay,
				fp != null ? fp.mac() : "none",
				fp != null ? fp.hddSerial() : "none",
				fp != null ? fp.machineId() : "none");
			return false;
		}
		return true;
	}

	public static void recordCreated(int accountId, String accountName, String ip) {
		ClientFingerprint fp = HardwareTelemetryServer.getInstance().getLatestForIp(ip);
		AccountCreationLogDAO.recordCreation(accountId, accountName, ip, fp);
		log.info("[AutoCreateGuard] Recorded new auto-created account '{}' (id={}) ip={} mac={} machineId={}",
			accountName, accountId, ip,
			fp != null ? fp.mac() : "pending",
			fp != null ? fp.machineId() : "none");
	}
}
