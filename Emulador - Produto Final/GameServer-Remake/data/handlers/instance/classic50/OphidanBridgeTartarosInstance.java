package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Ophidan Bridge / IDTartaros (Map 300590000) - Aion Classic 5.0 instance handler.
 *
 * @author Lost Academy Group
 */
@InstanceID(300590000)
public class OphidanBridgeTartarosInstance extends AbstractClassic50Instance {

	public OphidanBridgeTartarosInstance(WorldMapInstance instance) {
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
		notifyPlayers("Entered Ophidan Bridge / Tartaros. Advance across the bridge and defeat the commander.");
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		mobKills.incrementAndGet();
		if (npc.getObjectTemplate().getRating().name().equals("HERO")
			|| npc.getObjectTemplate().getRating().name().equals("LEGENDARY")) {
			if (bossKills.incrementAndGet() >= 1) {
				markCompleted("Ophidan Bridge / Tartaros cleared!");
			}
		}
	}
}
