package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Burning Blood Fortress (IDDragon_Twin) - Classic 5.0 6-player boss instance.
 *
 * @author Lost Academy Group
 */
@InstanceID(300660000)
public class BurningBloodFortressInstance extends AbstractClassic50Instance {

	public BurningBloodFortressInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 2700;
	}

	@Override
	public float getExpMultiplier() {
		return 2.0f;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 801979:
			case 801980:
				if (bossKills.incrementAndGet() >= 2) {
					markCompleted("The Burning Blood Fortress guardians have fallen! Arch Dyad's Treasure is unlocked.");
				} else {
					notifyPlayers("One fortress guardian has been defeated.");
				}
				break;
			default:
				break;
		}
	}
}
