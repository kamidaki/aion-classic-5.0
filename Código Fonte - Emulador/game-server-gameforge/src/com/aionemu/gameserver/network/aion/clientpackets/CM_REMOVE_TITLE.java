package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;

/**
 * Wire 0x011E (native 0x008C) - C_REMOVE_TITLE (Game.dll 0x18060FFBD).
 * Removes/deletes an expired or player-deleted title.
 * Payload (4 bytes): [D titleId]
 *
 * @author Lost Academy Group
 */
public class CM_REMOVE_TITLE extends AionClientPacket {

	private int titleId;

	public CM_REMOVE_TITLE(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		titleId = readD();
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player == null || titleId <= 0) {
			return;
		}
		player.getTitleList().removeTitle(titleId);
	}
}
