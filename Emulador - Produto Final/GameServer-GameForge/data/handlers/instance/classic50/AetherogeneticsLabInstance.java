package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Aetherogenetics Lab (IDLF3Lp) - Classic Elyos dungeon with 7 static doors.
 *
 * @author Lost Academy Group
 */
@InstanceID(310050000)
public class AetherogeneticsLabInstance extends AbstractClassic50Instance {

	public AetherogeneticsLabInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	public void onInstanceCreate() {
		super.onInstanceCreate();
		openDoors(169, 170);
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 212173:
			case 212177:
				if (bossKills.incrementAndGet() >= 2) {
					markCompleted("Aetherogenetics Lab research ward cleared!");
				}
				break;
			default:
				break;
		}
	}
}
