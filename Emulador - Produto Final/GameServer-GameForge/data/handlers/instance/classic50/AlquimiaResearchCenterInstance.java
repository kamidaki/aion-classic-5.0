package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Alquimia Research Centre (IDDF3_LP) - Classic Asmodian dungeon with 2 static doors.
 *
 * @author Lost Academy Group
 */
@InstanceID(320110000)
public class AlquimiaResearchCenterInstance extends AbstractClassic50Instance {

	public AlquimiaResearchCenterInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 213935:
			case 213938:
			case 213939:
			case 213947:
				if (bossKills.incrementAndGet() >= 3) {
					markCompleted("Alquimia Research Centre cleared!");
				}
				break;
			default:
				break;
		}
	}
}
