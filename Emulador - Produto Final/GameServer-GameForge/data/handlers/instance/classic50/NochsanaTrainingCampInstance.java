package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Nochsana Training Camp (IDAb1_MiniCastle) - Classic Abyss training fortress.
 *
 * @author Lost Academy Group
 */
@InstanceID(300030000)
public class NochsanaTrainingCampInstance extends AbstractClassic50Instance {

	public NochsanaTrainingCampInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 256694:
				notifyPlayers("The Nochsana Fortress Gate has been breached!");
				break;
			case 256693:
				bossKills.incrementAndGet();
				markCompleted("Nochsana General defeated! Nochsana Training Camp cleared.");
				break;
			default:
				break;
		}
	}
}
