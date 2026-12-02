package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Tartarus (IDTartaros) - Classic 5.0 6-player dungeon.
 */
@InstanceID(300590000)
public class TartarusInstance extends AbstractClassic50Instance {

	public TartarusInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 3600;
	}

	@Override
	public float getExpMultiplier() {
		return 2.0f;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 283026:
				bossKills.incrementAndGet();
				markCompleted("The final boss of Tartarus has been defeated! Collect the reward chests.");
				break;
			case 217425:
			case 217451:
			case 217456:
				bossKills.incrementAndGet();
				notifyPlayers("A Tartarus Sealguard has been defeated.");
				break;
			default:
				break;
		}
	}
}
