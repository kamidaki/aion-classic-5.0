package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Draupnir Grotto (IDDF3_Dragon_Boss) - Classic 5.0 6-player boss dungeon with 10 static doors.
 *
 * @author Lost Academy Group
 */
@InstanceID(300480000)
public class DraupnirGrottoInstance extends AbstractClassic50Instance {

	public DraupnirGrottoInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 2700;
	}

	@Override
	public void onInstanceCreate() {
		super.onInstanceCreate();
		openDoors(3);
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 219025:
			case 219026:
			case 219027:
			case 219028:
			case 219029:
			case 219030:
			case 219031:
				int kills = bossKills.incrementAndGet();
				if (kills == 2) openDoors(4, 6, 7, 8);
				else if (kills == 4) openDoors(10, 11, 12, 13, 101);
				else if (kills >= 6) markCompleted("Draupnir Grotto has been cleared!");
				break;
			default:
				break;
		}
	}
}
