package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Udas Temple (IDTemple_Up) - Classic 6-player dungeon with 4 static doors.
 *
 * @author Lost Academy Group
 */
@InstanceID(300150000)
public class UdasTempleInstance extends AbstractClassic50Instance {

	public UdasTempleInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 215782:
			case 215783:
				openDoors(99);
				notifyPlayers("An Udas Temple chamber door has opened.");
				break;
			case 215793:
			case 281655:
				bossKills.incrementAndGet();
				openDoors(99);
				markCompleted("Udas Temple boss defeated!");
				break;
			default:
				break;
		}
	}
}
