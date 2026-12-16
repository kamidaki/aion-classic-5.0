package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_CHARACTER_CHANGE_RESULT;

/**
 * Opcode wire 0x03DE - C_CHARACTER_CHANGE_CANCEL.
 * Payload: 0 bytes. Responds with S_CHARACTER_CHANGE_RESULT (0x01B6).
 *
 * @author Lost Academy Group
 */
public class CM_CHARACTER_CHANGE_CANCEL extends AionClientPacket {

	public CM_CHARACTER_CHANGE_CANCEL(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		// 0 bytes
	}

	@Override
	protected void runImpl() {
		sendPacket(new SM_CHARACTER_CHANGE_RESULT(0));
	}
}
