package com.aionemu.gameserver.services;

import java.util.Collections;
import java.util.List;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.dao.ServerVariablesDAO;
import com.aionemu.gameserver.utils.ThreadPoolManager;

/**
 * @author Lost Academy Team & Durak
 */
public class PeriodicSaveService {

	private static final Logger log = LoggerFactory.getLogger(PeriodicSaveService.class);

	private final List<PeriodicSaveTask> tasks;

	public static PeriodicSaveService getInstance() {
		return SingletonHolder.instance;
	}

	private PeriodicSaveService() {
		tasks = Collections.singletonList(new ServerRunTimeSaveTask());
	}

	/**
	 * Save data on shutdown
	 */
	public void onShutdown() {
		log.info("Starting data save on shutdown.");
		tasks.forEach(PeriodicSaveTask::storeDataAndCancel);
		log.info("Data successfully saved.");
	}

	private class ServerRunTimeSaveTask extends PeriodicSaveTask {

		private ServerRunTimeSaveTask() {
			super(TimeUnit.MINUTES.toMillis(2));
		}

		@Override
		public void run() {
			ServerVariablesDAO.store("serverLastRun", System.currentTimeMillis());
		}
	}

	private abstract class PeriodicSaveTask implements Runnable {

		private final Future<?> future;

		private PeriodicSaveTask(long delayMillis) {
			this.future = ThreadPoolManager.getInstance().scheduleAtFixedRate(this, delayMillis, delayMillis);
		}

		private void storeDataAndCancel() {
			future.cancel(false);
			run();
		}
	}

	private static class SingletonHolder {

		protected static final PeriodicSaveService instance = new PeriodicSaveService();
	}
}
