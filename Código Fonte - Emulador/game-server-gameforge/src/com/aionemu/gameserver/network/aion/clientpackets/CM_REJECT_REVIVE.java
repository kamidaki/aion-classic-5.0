package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;

/**
 * Wire 0x0160 (native 0x0092) - C_REJECT_RESURRECT_BY_OTHER (Game.dll 0x1809F5160, 0 bytes).
 * Sent when a dead player declines a resurrection offer from another player (SM_RESURRECT).
 *
 * @author Lost Academy Team & Durak
 */
public class CM_REJECT_REVIVE extends AionClientPacket {

	public CM_REJECT_REVIVE(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		if (getRemainingBytes() > 0) {
			readB(getRemainingBytes());
		}
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player == null || !player.getResStatus()) {
			return;
		}
		player.setPlayerResActivate(false);
		player.setResurrectionSkill(0);
		player.setResurrectorObjectId(0);
		player.unsetResPosState();
	}
}
