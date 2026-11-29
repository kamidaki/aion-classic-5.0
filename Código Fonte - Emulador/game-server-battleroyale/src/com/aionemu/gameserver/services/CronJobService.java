package com.aionemu.gameserver.services;

import com.aionemu.gameserver.services.cron.CronService;
import com.aionemu.gameserver.services.player.BattlePassService;

/**
 * @author Lost Academy Team & Durak
 */
public class CronJobService {

	private static final CronJobService INSTANCE = new CronJobService();

	private CronJobService() {
		scheduleBattlePassReset();
	}

	public static CronJobService getInstance() {
		return INSTANCE;
	}

	private void scheduleBattlePassReset() {
		CronService.getInstance().schedule(() -> BattlePassService.getInstance().onRestart(), "0 0 9 ? * * *");
	}
}
