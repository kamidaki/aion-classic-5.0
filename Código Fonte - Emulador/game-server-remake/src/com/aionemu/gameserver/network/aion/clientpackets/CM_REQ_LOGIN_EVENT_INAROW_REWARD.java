package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_RESULT_PASSPORT_FIRST;

/**
 * Opcode wire 0x0232 - C_REQ_LOGIN_EVENT_INAROW_REWARD.
 * Payload: [D eventId][D rewardDay] (8 bytes). Responds with S_RESULT_PASSPORT_FIRST (0x0132).
 */
public class CM_REQ_LOGIN_EVENT_INAROW_REWARD extends AionClientPacket {

	private int eventId;
	private int rewardDay;

	public CM_REQ_LOGIN_EVENT_INAROW_REWARD(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		eventId = readD();
		rewardDay = getRemainingBytes() >= 4 ? readD() : 0;
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null) {
			sendPacket(new SM_RESULT_PASSPORT_FIRST(eventId, rewardDay, 0, 0));
		}
	}
}
