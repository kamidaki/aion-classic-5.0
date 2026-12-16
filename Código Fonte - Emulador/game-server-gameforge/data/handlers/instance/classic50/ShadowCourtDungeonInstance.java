package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Shadow Court Dungeon (IDDC1_Arena_3F) - Classic Asmodian dungeon with 11 static doors.
 *
 * @author Lost Academy Group
 */
@InstanceID(320120000)
public class ShadowCourtDungeonInstance extends AbstractClassic50Instance {

	public ShadowCourtDungeonInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	public void onInstanceCreate() {
		super.onInstanceCreate();
		openDoors(1, 4, 27, 28);
	}
}
