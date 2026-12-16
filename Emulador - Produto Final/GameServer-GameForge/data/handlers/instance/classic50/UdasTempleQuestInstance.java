package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Udas Temple Solo Quest (IDTemple_UpQ) - Classic 5.0 solo mission instance.
 *
 * @author Lost Academy Group
 */
@InstanceID(300151000)
public class UdasTempleQuestInstance extends AbstractClassic50Instance {

	public UdasTempleQuestInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 281655:
				bossKills.incrementAndGet();
				markCompleted("Quest target defeated! Use the exit portal to depart.");
				break;
			default:
				break;
		}
	}
}
