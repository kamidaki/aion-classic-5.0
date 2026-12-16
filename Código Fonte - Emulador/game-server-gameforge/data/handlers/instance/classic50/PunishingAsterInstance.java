package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Punishing Aster (IDFist) - Classic 5.0 solo combat trial.
 *
 * @author Lost Academy Group
 */
@InstanceID(330020000)
public class PunishingAsterInstance extends AbstractClassic50Instance {

	public PunishingAsterInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 1200;
	}

	@Override
	public float getExpMultiplier() {
		return 2.0f;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 220166:
				markCompleted("XP Treasure Chest opened! Punishing Aster complete.");
				break;
			default:
				break;
		}
	}
}
