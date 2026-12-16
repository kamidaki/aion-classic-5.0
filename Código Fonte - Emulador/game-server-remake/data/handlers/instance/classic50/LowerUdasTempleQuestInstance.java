package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Lower Udas Temple Solo Quest (IDTemple_LowQ) - Classic 5.0 solo mission instance.
 *
 * @author Lost Academy Group
 */
@InstanceID(300161000)
public class LowerUdasTempleQuestInstance extends AbstractClassic50Instance {

	public LowerUdasTempleQuestInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 216531:
				bossKills.incrementAndGet();
				markCompleted("Zhanim the Librarian defeated!");
				break;
			default:
				break;
		}
	}

	@Override
	public void handleUseItemFinish(Player player, Npc npc) {
		if (npc.getNpcId() == 700604) {
			deleteAliveNpcs(216530);
			notifyPlayers("Ancient Traps disarmed!");
		}
	}
}
