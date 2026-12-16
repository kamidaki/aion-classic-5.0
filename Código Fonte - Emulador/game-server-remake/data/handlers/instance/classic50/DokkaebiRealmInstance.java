package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Dokkaebi Realm (IDDokkaebi) - Classic 5.0 6-player dungeon.
 *
 * @author Lost Academy Group
 */
@InstanceID(300670000)
public class DokkaebiRealmInstance extends AbstractClassic50Instance {

	public DokkaebiRealmInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 2700;
	}

	@Override
	public float getExpMultiplier() {
		return 2.0f;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 283045:
				bossKills.incrementAndGet();
				markCompleted("Enraged Gangcheol has been defeated! Claim your treasure boxes before exiting.");
				break;
			case 283044:
			case 283046:
			case 220350:
			case 220383:
				bossKills.incrementAndGet();
				notifyPlayers("A Dokkaebi guardian has fallen.");
				break;
			default:
				break;
		}
	}
}
