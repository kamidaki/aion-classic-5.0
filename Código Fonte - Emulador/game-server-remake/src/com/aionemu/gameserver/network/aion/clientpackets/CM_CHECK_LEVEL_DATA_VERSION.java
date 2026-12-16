package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;

/**
 * Wire 0x00E4 (native 0x0006) - C_CHECK_LEVEL_DATA_VERSION (Game.dll 0x18015D7DE).
 * Client level-data integrity/version report sent during world initialization.
 *
 * @author Lost Academy Group
 */
public class CM_CHECK_LEVEL_DATA_VERSION extends AionClientPacket {

	private int entryCount;

	public CM_CHECK_LEVEL_DATA_VERSION(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		if (getRemainingBytes() >= 2) {
			entryCount = readUH();
		}
		if (getRemainingBytes() > 0) {
			readB(getRemainingBytes());
		}
	}

	@Override
	protected void runImpl() {
		// Client level data version report; no response expected unless version mismatch enforcement is enabled.
	}

	public int getEntryCount() {
		return entryCount;
	}
}
