package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_RESULT_PASSPORT_FIRST;

/**
 * Opcode wire 0x0233 - C_REQ_LOGIN_EVENT_REPLENISH_REWARD.
 * Payload: [D eventId] (4 bytes). Responds with S_RESULT_PASSPORT_FIRST (0x0132).
 */
public class CM_REQ_LOGIN_EVENT_REPLENISH_REWARD extends AionClientPacket {

	private int eventId;

	public CM_REQ_LOGIN_EVENT_REPLENISH_REWARD(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		eventId = readD();
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null) {
			sendPacket(new SM_RESULT_PASSPORT_FIRST(eventId, 0, 0, 0));
		}
	}
}
