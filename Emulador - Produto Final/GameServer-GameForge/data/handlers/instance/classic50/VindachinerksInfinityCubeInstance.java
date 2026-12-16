package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Vindachinerk's Infinity Cube (IDCubeQ) - Classic 5.0 solo timed cube challenge.
 *
 * @author Lost Academy Group
 */
@InstanceID(300710000)
public class VindachinerksInfinityCubeInstance extends AbstractClassic50Instance {

	public VindachinerksInfinityCubeInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 1200;
	}

	@Override
	public void handleUseItemFinish(Player player, Npc npc) {
		if (npc.getNpcId() == 701593) {
			notifyPlayers("Infinity Cube mechanism activated!");
		}
	}
}
