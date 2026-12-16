package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Beast Rival War (IDEvent_04) - Classic 5.0 6-player timed event arena.
 *
 * @author Lost Academy Group
 */
@InstanceID(300900000)
public class BeastRivalWarInstance extends AbstractClassic50Instance {

	public BeastRivalWarInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 1200;
	}
}
