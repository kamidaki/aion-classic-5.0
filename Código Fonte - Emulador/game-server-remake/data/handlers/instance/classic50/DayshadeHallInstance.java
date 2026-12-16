package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Dayshade Hall (IDGods_Descent_Q) - Classic 5.0 progression instance with 9 static doors.
 *
 * @author Lost Academy Group
 */
@InstanceID(300620000)
public class DayshadeHallInstance extends AbstractClassic50Instance {

	public DayshadeHallInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 2700;
	}

	@Override
	public void onInstanceCreate() {
		super.onInstanceCreate();
		openDoors(70, 98);
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 799648:
				openDoors(16, 43, 54, 75);
				notifyPlayers("The inner seals of Dayshade Hall have been unlocked.");
				break;
			case 800285:
			case 800286:
			case 800288:
			case 800289:
			case 800291:
			case 800292:
				if (bossKills.incrementAndGet() >= 3) {
					openDoors(82, 145, 150);
					markCompleted("All chambers of Dayshade Hall are now open!");
				}
				break;
			default:
				break;
		}
	}
}
