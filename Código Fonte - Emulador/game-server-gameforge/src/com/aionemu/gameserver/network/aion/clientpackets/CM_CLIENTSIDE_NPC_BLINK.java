package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;

/**
 * Wire 0x015F (native 0x00CD) - C_CLIENTSIDE_NPC_BLINK (Game.dll 0x1808BB5AF..0x1808BB5D6).
 * Client acknowledgment immediately following S_CLIENTSIDE_NPC_BLINK (0x00B9).
 * Payload (4 bytes): [D npcObjectId]
 *
 * @author Lost Academy Group
 */
public class CM_CLIENTSIDE_NPC_BLINK extends AionClientPacket {

	private int npcObjectId;

	public CM_CLIENTSIDE_NPC_BLINK(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		if (getRemainingBytes() >= 4) {
			npcObjectId = readD();
		} else {
			readB(getRemainingBytes());
		}
	}

	@Override
	protected void runImpl() {
		// Client-side NPC blink acknowledgment (no server response expected by Game.dll).
	}

	public int getNpcObjectId() {
		return npcObjectId;
	}
}
