package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * The Red Throne: Telos (IDLDF1_H) - Classic 5.0 endgame 6-player boss dungeon.
 *
 * @author Lost Academy Group
 */
@InstanceID(300560000)
public class RedThroneTelosInstance extends AbstractClassic50Instance {

	public RedThroneTelosInstance(WorldMapInstance instance) {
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
			case 219368:
				bossKills.incrementAndGet();
				markCompleted("The boss of The Red Throne: Telos has been defeated!");
				break;
			case 219396:
				bossKills.incrementAndGet();
				notifyPlayers("A Red Throne sentinel has fallen.");
				break;
			default:
				break;
		}
	}
}
