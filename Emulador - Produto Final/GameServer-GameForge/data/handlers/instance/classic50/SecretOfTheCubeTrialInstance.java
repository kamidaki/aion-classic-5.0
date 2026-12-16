package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Secret of the Cube Trial (IDCubeM) - Classic 5.0 6-player Lv65-75 trial.
 *
 * @author Lost Academy Group
 */
@InstanceID(300720000)
public class SecretOfTheCubeTrialInstance extends AbstractClassic50Instance {

	public SecretOfTheCubeTrialInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 2700;
	}

	@Override
	public float getExpMultiplier() {
		return 2.5f;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 221750:
				bossKills.incrementAndGet();
				markCompleted("The Infinity Cube guardian has been defeated! Use the exit portal to depart.");
				break;
			default:
				break;
		}
	}
}
