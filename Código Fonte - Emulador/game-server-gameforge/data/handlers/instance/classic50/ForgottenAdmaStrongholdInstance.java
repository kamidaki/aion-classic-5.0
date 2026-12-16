package instance.classic50;

import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.services.player.PlayerReviveService;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Forgotten Adma Stronghold (IDAdmaWar - Map 300730000).
 * Implements official client_instant_dungeon_idwar.xml rules:
 * 30s preparation wait, 1200s battle duration, 10000 base score (5000 late entry),
 * +15 PvP kill / -10 PvP death, PvE boss bonus points, and 5s rebirth timer.
 *
 * @author Lost Academy Group
 */
@InstanceID(300730000)
public class ForgottenAdmaStrongholdInstance extends AbstractClassic50Instance {

	private static final int WAIT_TIME_SEC = 30;
	private static final int DURATION_SEC = 1200;
	private static final int BASE_SCORE_ENTER = 10000;
	private static final int BASE_SCORE_LATE = 5000;
	private static final int PVP_KILL_POINTS = 15;
	private static final int PVP_DEATH_PENALTY = 10;

	private final Map<Integer, Integer> playerScores = new ConcurrentHashMap<>();
	private volatile boolean battleStarted = false;

	public ForgottenAdmaStrongholdInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return DURATION_SEC;
	}

	@Override
	public void onInstanceCreate() {
		super.onInstanceCreate();
		schedule(() -> {
			battleStarted = true;
			notifyPlayers("Forgotten Adma Stronghold battle has begun! Defeat rivals and fortress bosses.");
		}, WAIT_TIME_SEC * 1000L);
	}

	@Override
	public void onEnterInstance(Player player) {
		super.onEnterInstance(player);
		int initial = battleStarted ? BASE_SCORE_LATE : BASE_SCORE_ENTER;
		playerScores.putIfAbsent(player.getObjectId(), initial);
		notifyPlayers(player.getName() + " entered Forgotten Adma Stronghold (Score: " + playerScores.get(player.getObjectId()) + ").");
	}

	@Override
	public boolean onDie(Player player, Creature lastAttacker) {
		playerScores.merge(player.getObjectId(), -PVP_DEATH_PENALTY, (oldVal, delta) -> Math.max(0, oldVal + delta));
		if (lastAttacker != null && lastAttacker.getActingCreature() instanceof Player killer && killer != player) {
			int newScore = playerScores.merge(killer.getObjectId(), PVP_KILL_POINTS, Integer::sum);
			notifyPlayers(killer.getName() + " defeated " + player.getName() + " (+" + PVP_KILL_POINTS + " pts, total: " + newScore + ").");
		}
		schedule(() -> {
			if (!destroyed.get() && player.isOnline() && player.isDead() && player.getWorldId() == mapId) {
				PlayerReviveService.bindRevive(player);
			}
		}, 5000L);
		return false;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		mobKills.incrementAndGet();
		Player winner = npc.getAggroList().getMostPlayerDamage();
		int bonus = switch (npc.getObjectTemplate().getRating()) {
			case LEGENDARY -> 500;
			case HERO -> 250;
			case ELITE -> 50;
			default -> 15;
		};
		if (winner != null) {
			playerScores.merge(winner.getObjectId(), bonus, Integer::sum);
		}
		if (npc.getObjectTemplate().getRating().name().equals("HERO")
			|| npc.getObjectTemplate().getRating().name().equals("LEGENDARY")) {
			if (bossKills.incrementAndGet() >= 5) {
				markCompleted("Forgotten Adma Stronghold bosses vanquished! Final scores tallied.");
			}
		}
	}

	@Override
	protected void onTimeExpired() {
		markCompleted("Forgotten Adma Stronghold time ended! Returning all combatants.");
		super.onTimeExpired();
	}
}
