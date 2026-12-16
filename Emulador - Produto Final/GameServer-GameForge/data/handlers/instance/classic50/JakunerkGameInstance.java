package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Jakunerk Game (IDPogusgame) - Classic 5.0 24-player event instance.
 *
 * @author Lost Academy Group
 */
@InstanceID(330010000)
public class JakunerkGameInstance extends AbstractClassic50Instance {

	public JakunerkGameInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 1500;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 800298:
				bossKills.incrementAndGet();
				markCompleted("Killios has been defeated! Claim the Jakunerk Treasure Boxes.");
				break;
			case 800290:
			case 800291:
				bossKills.incrementAndGet();
				break;
			default:
				break;
		}
	}
}
