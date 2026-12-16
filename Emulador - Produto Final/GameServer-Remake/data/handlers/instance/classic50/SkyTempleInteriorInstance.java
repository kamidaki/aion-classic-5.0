package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Sky Temple Interior (IDDF2Flying) - Classic Asmodian dungeon.
 *
 * @author Lost Academy Group
 */
@InstanceID(320050000)
public class SkyTempleInteriorInstance extends AbstractClassic50Instance {

	public SkyTempleInteriorInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		switch (npc.getNpcId()) {
			case 212833:
			case 212835:
			case 212876:
				if (bossKills.incrementAndGet() >= 3) {
					markCompleted("Sky Temple Interior guardians defeated!");
				}
				break;
			default:
				break;
		}
	}
}
