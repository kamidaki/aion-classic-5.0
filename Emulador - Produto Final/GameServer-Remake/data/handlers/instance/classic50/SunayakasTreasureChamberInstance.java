package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Sunayaka's Treasure Chamber (IDEvent_01) - Classic 5.0 timed treasure event instance.
 *
 * @author Lost Academy Group
 */
@InstanceID(300690000)
public class SunayakasTreasureChamberInstance extends AbstractClassic50Instance {

	public SunayakasTreasureChamberInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 900;
	}

	@Override
	public void onEnterInstance(Player player) {
		super.onEnterInstance(player);
		notifyPlayers("Claim the Ancient Treasure Boxes before time runs out!");
	}
}
