package instance.classic50;

import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.Future;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;

import com.aionemu.gameserver.instance.handlers.GeneralInstanceHandler;
import com.aionemu.gameserver.model.ChatType;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.serverpackets.SM_QUEST_ACTION;
import com.aionemu.gameserver.services.teleport.TeleportService;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.ThreadPoolManager;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Shared thread-safe lifecycle base for Aion Classic 5.0 instance handlers.
 * Manages countdown timers, static door unlocking, boss progression, and clean task disposal.
 *
 * @author Lost Academy Group
 */
public abstract class AbstractClassic50Instance extends GeneralInstanceHandler {

	protected final AtomicBoolean destroyed = new AtomicBoolean(false);
	protected final AtomicBoolean completed = new AtomicBoolean(false);
	protected final AtomicBoolean timerStarted = new AtomicBoolean(false);
	protected final AtomicInteger bossKills = new AtomicInteger(0);
	protected final AtomicInteger mobKills = new AtomicInteger(0);
	private final List<Future<?>> tasks = new CopyOnWriteArrayList<>();
	private volatile long expireTimeMs = 0L;

	protected AbstractClassic50Instance(WorldMapInstance instance) {
		super(instance);
	}

	protected int getDurationSeconds() {
		return 0;
	}

	protected void startTimerIfConfigured() {
		int duration = getDurationSeconds();
		if (duration <= 0 || !timerStarted.compareAndSet(false, true))
			return;
		expireTimeMs = System.currentTimeMillis() + (duration * 1000L);
		if (duration > 300) {
			schedule(() -> notifyPlayers("5 minutes remaining in this instance."), (duration - 300) * 1000L);
		}
		if (duration > 60) {
			schedule(() -> notifyPlayers("1 minute remaining in this instance."), (duration - 60) * 1000L);
		}
		schedule(this::onTimeExpired, duration * 1000L);
	}

	protected void sendRemainingTimer(Player player) {
		if (expireTimeMs <= 0L)
			return;
		int remaining = (int) Math.max(0L, (expireTimeMs - System.currentTimeMillis()) / 1000L);
		if (remaining > 0) {
			PacketSendUtility.sendPacket(player, new SM_QUEST_ACTION(0, remaining));
		}
	}

	protected void onTimeExpired() {
		if (destroyed.get())
			return;
		notifyPlayers("Instance time has expired. Returning to exit location.");
		schedule(() -> {
			if (!destroyed.get()) {
				instance.forEachPlayer(this::leaveInstance);
			}
		}, 5000L);
	}

	protected void markCompleted(String message) {
		if (completed.compareAndSet(false, true) && message != null && !message.isEmpty()) {
			notifyPlayers(message);
		}
	}

	protected void openDoors(int... doorIds) {
		for (int doorId : doorIds) {
			instance.setDoorState(doorId, true);
		}
	}

	protected void notifyPlayers(String message) {
		if (destroyed.get())
			return;
		instance.forEachPlayer(p -> PacketSendUtility.sendMessage(p, message, ChatType.BRIGHT_YELLOW_CENTER));
	}

	protected void schedule(Runnable task, long delayMs) {
		if (destroyed.get())
			return;
		Future<?> f = ThreadPoolManager.getInstance().schedule(() -> {
			if (!destroyed.get()) {
				task.run();
			}
		}, delayMs);
		tasks.add(f);
	}

	@Override
	public void onEnterInstance(Player player) {
		startTimerIfConfigured();
		sendRemainingTimer(player);
	}

	@Override
	public void leaveInstance(Player player) {
		TeleportService.moveToInstanceExit(player, mapId, player.getRace());
	}

	@Override
	public void onLeaveInstance(Player player) {
		super.onLeaveInstance(player);
		if (expireTimeMs > 0L) {
			PacketSendUtility.sendPacket(player, new SM_QUEST_ACTION(0, 0));
		}
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		mobKills.incrementAndGet();
	}

	@Override
	public void onInstanceDestroy() {
		if (destroyed.compareAndSet(false, true)) {
			for (Future<?> task : tasks) {
				if (task != null && !task.isDone()) {
					task.cancel(false);
				}
			}
			tasks.clear();
		}
	}
}
