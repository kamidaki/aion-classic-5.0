package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Indratu Fortress (IDLF3_Castle_indratoo) - Classic Elyos Balaur fortress.
 *
 * @author Lost Academy Group
 */
@InstanceID(310090000)
public class IndratuFortressInstance extends AbstractClassic50Instance {

	public IndratuFortressInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 214159:
				bossKills.incrementAndGet();
				markCompleted("Brigadier Indratu has been defeated!");
				break;
			default:
				break;
		}
	}
}
