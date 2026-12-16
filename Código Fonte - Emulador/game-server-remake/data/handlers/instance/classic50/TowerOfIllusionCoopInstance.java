package instance.classic50;

import java.util.concurrent.atomic.AtomicInteger;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Tower of Illusion (Coop) (IDInfinity_Party - Map 300640000).
 * Cooperative multi-floor illusion boss gauntlet with countdown timer and floor progression.
 *
 * @author Lost Academy Group
 */
@InstanceID(300640000)
public class TowerOfIllusionCoopInstance extends AbstractClassic50Instance {

	private final AtomicInteger currentFloor = new AtomicInteger(1);

	public TowerOfIllusionCoopInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 1800;
	}

	@Override
	public void onInstanceCreate() {
		super.onInstanceCreate();
	}

	@Override
	public void onEnterInstance(Player player) {
		super.onEnterInstance(player);
		notifyPlayers("Welcome to Tower of Illusion (Co-op) - Floor " + currentFloor.get() + ".");
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		mobKills.incrementAndGet();
		if (npc.getObjectTemplate().getRating().name().equals("HERO")
			|| npc.getObjectTemplate().getRating().name().equals("LEGENDARY")) {
			int cleared = bossKills.incrementAndGet();
			int nextFloor = currentFloor.incrementAndGet();
			if (cleared >= 4) {
				markCompleted("Tower of Illusion (Co-op) conquered! All Illusion Bosses defeated.");
			} else {
				notifyPlayers("Floor " + cleared + " cleared! Advance to Floor " + nextFloor + ".");
			}
		}
	}
}
