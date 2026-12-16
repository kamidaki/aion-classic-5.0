package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_CONQUEROR_PROTECTOR;

/**
 * Wire 0x01A7 (native 0x00C5) - C_REQUEST_SERIAL_KILLER_LIST (Game.dll 0x1805B5120, 0 bytes).
 * Requests the current Conqueror/Protector / Serial Killer list for the map.
 *
 * @author Lost Academy Group
 */
public class CM_SERIAL_KILLER_LIST extends AionClientPacket {

	public CM_SERIAL_KILLER_LIST(int opcode, Set<State> validStates) {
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
		if (player == null) {
			return;
		}
		sendPacket(SM_CONQUEROR_PROTECTOR.emptyList());
	}
}
