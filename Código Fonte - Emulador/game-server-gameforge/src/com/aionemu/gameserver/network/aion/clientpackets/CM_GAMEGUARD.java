package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;

/**
 * @author Lost Academy Group
 */
public class CM_GAMEGUARD extends AionClientPacket {

	public CM_GAMEGUARD(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		int size = readD();
		readB(size);
	}

	@Override
	protected void runImpl() {
	}
}
