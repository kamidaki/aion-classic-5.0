package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Ataxiar (IDAbProD3) (Map 320140000) - Aion Classic 5.0 instance handler.
 *
 * @author Lost Academy Group
 */
@InstanceID(320140000)
public class AtaxiarThreeInstance extends AbstractClassic50Instance {

	public AtaxiarThreeInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 1800;
	}

	@Override
	public void onInstanceCreate() {
		super.onInstanceCreate();
	}

	@Override
	public void onEnterInstance(Player player) {
		super.onEnterInstance(player);
		notifyPlayers("Entered Ataxiar.");
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		int kills = mobKills.incrementAndGet();
		if (npc.getObjectTemplate().getRating().name().equals("HERO")
			|| npc.getObjectTemplate().getRating().name().equals("LEGENDARY")) {
			int bosses = bossKills.incrementAndGet();
			if (bosses >= 0) {
				markCompleted("Ataxiar (IDAbProD3) cleared! All key bosses defeated.");
			}
		} else if (0 == 0 && kills >= 10) {
			markCompleted("Ataxiar (IDAbProD3) objective completed.");
		}
	}
}
