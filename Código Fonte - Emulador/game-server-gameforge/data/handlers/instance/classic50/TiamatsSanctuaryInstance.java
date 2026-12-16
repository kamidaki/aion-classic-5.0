package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Tiamat's Sanctuary (IDDragonlord) - Classic 5.0 endgame 6-player raid.
 *
 * @author Lost Academy Group
 */
@InstanceID(301000000)
public class TiamatsSanctuaryInstance extends AbstractClassic50Instance {

	public TiamatsSanctuaryInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 3600;
	}

	@Override
	public float getExpMultiplier() {
		return 2.5f;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 224223:
				if (bossKills.incrementAndGet() >= 1) {
					markCompleted("Brigade General Terath has been defeated! Bonus treasure chests are available.");
				}
				break;
			default:
				break;
		}
	}
}
