package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Arena of Fate (IDEvent_damage_01) - Classic 5.0 solo damage trial.
 *
 * @author Lost Academy Group
 */
@InstanceID(330040000)
public class ArenaOfFateInstance extends AbstractClassic50Instance {

	public ArenaOfFateInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 180; // Oficial Classic 5.0 client_world_damage.xml (time_limit=180)
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 283244:
				bossKills.incrementAndGet();
				markCompleted("Ultimate Atrocity defeated! Arena of Fate trial complete.");
				break;
			default:
				break;
		}
	}
}
