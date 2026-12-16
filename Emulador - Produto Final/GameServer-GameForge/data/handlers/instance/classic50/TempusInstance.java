package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Tempus (IDF4Re_Solo) - Classic 5.0 solo timed dungeon.
 *
 * @author Lost Academy Group
 */
@InstanceID(300500000)
public class TempusInstance extends AbstractClassic50Instance {

	public TempusInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 1800;
	}

	@Override
	public float getExpMultiplier() {
		return 2.0f;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 800504:
			case 800505:
			case 800535:
			case 800537:
			case 800551:
				if (bossKills.incrementAndGet() >= 3) {
					markCompleted("Tempus trial complete! Open the treasure chest to claim your reward.");
				}
				break;
			default:
				break;
		}
	}
}
