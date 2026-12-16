package instance.classic50;

import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Dranium Battlefield (IDDranamine_War) - Classic 5.0 8v8 PvPvE battlefield.
 *
 * @author Lost Academy Group
 */
@InstanceID(300650000)
public class DraniumBattlefieldInstance extends AbstractClassic50Instance {

	public DraniumBattlefieldInstance(WorldMapInstance instance) {
		super(instance);
	}

	@Override
	protected int getDurationSeconds() {
		return 1200;
	}

	private final java.util.concurrent.atomic.AtomicInteger elyosScore = new java.util.concurrent.atomic.AtomicInteger(0);
	private final java.util.concurrent.atomic.AtomicInteger asmoScore = new java.util.concurrent.atomic.AtomicInteger(0);

	@Override
	public boolean onDie(Player player, Creature lastAttacker) {
		if (lastAttacker != null && lastAttacker.getActingCreature() instanceof Player killer) {
			if (killer.getRace() != player.getRace()) {
				switch (killer.getRace()) {
					case ELYOS -> elyosScore.addAndGet(100);
					case ASMODIANS -> asmoScore.addAndGet(100);
					default -> {}
				}
			}
		}
		return super.onDie(player, lastAttacker);
	}

	@Override
	protected void onTimeExpired() {
		notifyPlayers("Dranium Battlefield concluded! Elyos: " + elyosScore.get() + " | Asmodians: " + asmoScore.get());
		super.onTimeExpired();
	}
}
