package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_CHARACTER_CHANGE_RESULT;

/**
 * Opcode wire 0x0229 - C_CHARACTER_CHANGE_APPLY.
 * Payload: variable [C mode][H count] + entries. Responds with S_CHARACTER_CHANGE_RESULT (0x01B6).
 *
 * @author Lost Academy Group
 */
public class CM_CHARACTER_CHANGE_APPLY extends AionClientPacket {

	public CM_CHARACTER_CHANGE_APPLY(int opcode, Set<State> validStates) {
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
		sendPacket(new SM_CHARACTER_CHANGE_RESULT(0));
	}
}
