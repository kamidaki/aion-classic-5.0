package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Misty Hollow (IDLDF1_Gate) - Classic 5.0 Telos gate instance with static door 311.
 *
 * @author Lost Academy Group
 */
@InstanceID(300540000)
public class MistyHollowInstance extends AbstractClassic50Instance {

	public MistyHollowInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 1800;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 219345:
			case 219346:
			case 219347:
				if (bossKills.incrementAndGet() >= 3) {
					openDoors(311);
					markCompleted("The Misty Hollow barrier gate is now open!");
				}
				break;
			default:
				break;
		}
	}
}
