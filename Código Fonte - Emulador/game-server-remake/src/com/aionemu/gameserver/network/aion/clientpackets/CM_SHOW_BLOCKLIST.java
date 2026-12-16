package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_BLOCK_LIST;

/**
 * Send when the client requests the blocklist
 *
 * @author Lost Academy Group
 */
public class CM_SHOW_BLOCKLIST extends AionClientPacket {

	public CM_SHOW_BLOCKLIST(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	public CM_SHOW_BLOCKLIST(int opcode, State state, State... restStates) {
		super(opcode, state, restStates);
	}

	@Override
	protected void readImpl() {
	}

	@Override
	protected void runImpl() {
		sendPacket(new SM_BLOCK_LIST());
	}
}
