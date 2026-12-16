package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Bloody Aster (IDFist_01) - Classic 5.0 hard solo combat trial.
 *
 * @author Lost Academy Group
 */
@InstanceID(330030000)
public class BloodyAsterInstance extends AbstractClassic50Instance {

	public BloodyAsterInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 1200;
	}

	@Override
	public float getExpMultiplier() {
		return 2.5f;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 220123:
				bossKills.incrementAndGet();
				markCompleted("Mask of Hate has been defeated! Claim the XP Treasure Chest.");
				break;
			case 220169:
				notifyPlayers("Bloody Aster treasure claimed!");
				break;
			default:
				break;
		}
	}
}
