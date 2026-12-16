package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Phaistos' Disc (IDPHAISTOS_DISC) - Classic 5.0 6-player endgame dungeon.
 *
 * @author Lost Academy Group
 */
@InstanceID(300580000)
public class PhaistosDiscInstance extends AbstractClassic50Instance {

	public PhaistosDiscInstance(WorldMapInstance instance) {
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
			case 219820:
			case 219831:
			case 219832:
			case 219833:
				if (bossKills.incrementAndGet() >= 4) {
					markCompleted("Phaistos' Disc has been cleared! Use the exit portal to depart.");
				}
				break;
			default:
				break;
		}
	}
}
