package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_CHARACTER_CHANGE_RESULT;

/**
 * Opcode wire 0x0228 - C_CHARACTER_CHANGE_REQUEST.
 * Payload: [D targetOrFlag] (4 bytes). Responds with S_CHARACTER_CHANGE_RESULT (0x01B6).
 *
 * @author Lost Academy Group
 */
public class CM_CHARACTER_CHANGE_REQUEST extends AionClientPacket {

	@SuppressWarnings("unused")
	private int targetOrFlag;

	public CM_CHARACTER_CHANGE_REQUEST(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		targetOrFlag = getRemainingBytes() >= 4 ? readD() : 0;
	}

	@Override
	protected void runImpl() {
		sendPacket(new SM_CHARACTER_CHANGE_RESULT(0));
	}
}
