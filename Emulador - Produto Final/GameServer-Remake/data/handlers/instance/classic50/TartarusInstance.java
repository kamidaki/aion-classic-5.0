package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Tartarus (Map 300310000) - Aion Classic 5.0 instance handler.
 *
 * @author Lost Academy Group
 */
@InstanceID(300310000)
public class TartarusInstance extends AbstractClassic50Instance {

	public TartarusInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 3600;
	}

	@Override
	public void onInstanceCreate() {
		super.onInstanceCreate();
	}

	@Override
	public void onEnterInstance(Player player) {
		super.onEnterInstance(player);
		notifyPlayers("Entered Tartarus (Raksang).");
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		int kills = mobKills.incrementAndGet();
		if (npc.getObjectTemplate().getRating().name().equals("HERO")
			|| npc.getObjectTemplate().getRating().name().equals("LEGENDARY")) {
			int bosses = bossKills.incrementAndGet();
			if (bosses >= 1) {
				markCompleted("Tartarus cleared! All key bosses defeated.");
			}
		} else if (1 == 0 && kills >= 10) {
			markCompleted("Tartarus objective completed.");
		}
	}
}
