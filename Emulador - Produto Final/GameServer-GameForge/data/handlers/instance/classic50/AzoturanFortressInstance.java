package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Azoturan Fortress (IDLF3_Castle_Lehpar) - Classic Elyos Lepharist fortress.
 *
 * @author Lost Academy Group
 */
@InstanceID(310100000)
public class AzoturanFortressInstance extends AbstractClassic50Instance {

	public AzoturanFortressInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 700373:
				notifyPlayers("The Azoturan Fortress barrier has fallen!");
				break;
			case 214507:
			case 214509:
			case 214511:
			case 214513:
			case 214515:
				if (bossKills.incrementAndGet() >= 3) {
					markCompleted("Azoturan Fortress commanders defeated!");
				}
				break;
			default:
				break;
		}
	}
}
