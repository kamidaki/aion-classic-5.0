package com.aionemu.gameserver.services.cron;

/**
 * @author Lost Academy Group
 */
public class CurrentThreadRunnableRunner extends RunnableRunner {

	@Override
	public void executeRunnable(Runnable r) {
		r.run();
	}

	@Override
	public void executeLongRunningRunnable(Runnable r) {
		executeRunnable(r);
	}
}
