package ai.portals;

import com.aionemu.gameserver.ai.AIName;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;

/**
 * NPC teleporter system removed in Battle Royale GameServer; falls back to generic PortalAI.
 *
 * @author xTz
 */
@AIName("portal_request")
public class PortalRequestAI extends PortalAI {

	public PortalRequestAI(Npc owner) {
		super(owner);
	}

	@Override
	protected void handleUseItemFinish(Player player) {
		super.handleUseItemFinish(player);
	}
}
