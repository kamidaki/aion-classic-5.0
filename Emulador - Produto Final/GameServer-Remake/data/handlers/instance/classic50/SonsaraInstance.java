package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Sonsara (IDSunshara_Isle_War - Map 300680000).
 * Classic 5.0 timed island battlefield with PvP and PvE commander objectives.
 *
 * @author Lost Academy Group
 */
@InstanceID(300680000)
public class SonsaraInstance extends AbstractClassic50Instance {

	public SonsaraInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 1200;
	}

	@Override
	public void onInstanceCreate() {
		super.onInstanceCreate();
	}

	@Override
	public void onEnterInstance(Player player) {
		super.onEnterInstance(player);
		notifyPlayers("Entered Sonsara Isle War. Defeat rival forces and island commanders!");
	}

	@Override
	public boolean onDie(Player player, Creature lastAttacker) {
		if (lastAttacker != null && lastAttacker.getActingCreature() instanceof Player killer && killer != player) {
			notifyPlayers(killer.getName() + " defeated " + player.getName() + " on Sonsara Isle.");
		}
		return false;
	}

	@Override
	public void onDie(Npc npc) {
		super.onDie(npc);
		int kills = mobKills.incrementAndGet();
		if (npc.getObjectTemplate().getRating().name().equals("HERO")
			|| npc.getObjectTemplate().getRating().name().equals("LEGENDARY")
			|| kills >= 15) {
			markCompleted("Sonsara Isle War objective achieved!");
		}
	}
}
