package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Liberated Beshmundir Temple (IDCatacombs_Hell) - Classic 5.0 high-difficulty catacombs.
 *
 * @author Lost Academy Group
 */
@InstanceID(300490000)
public class LiberatedBeshmundirTempleInstance extends AbstractClassic50Instance {

	public LiberatedBeshmundirTempleInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 3600;
	}

	@Override
	public float getExpMultiplier() {
		return 3.0f;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 219038:
				bossKills.incrementAndGet();
				notifyPlayers("A Catacombs guardian has been defeated.");
				break;
			default:
				break;
		}
	}
}
