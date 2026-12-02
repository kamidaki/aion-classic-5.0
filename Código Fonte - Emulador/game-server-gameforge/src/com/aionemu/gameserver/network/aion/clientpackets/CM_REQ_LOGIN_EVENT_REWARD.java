package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_RESULT_PASSPORT_FIRST;

/**
 * Opcode wire 0x022D - C_REQ_LOGIN_EVENT_REWARD.
 * Payload: [D rewardId] (4 bytes). Responds with S_RESULT_PASSPORT_FIRST (0x0132).
 */
public class CM_REQ_LOGIN_EVENT_REWARD extends AionClientPacket {

	private int rewardId;

	public CM_REQ_LOGIN_EVENT_REWARD(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		rewardId = readD();
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null) {
			sendPacket(new SM_RESULT_PASSPORT_FIRST(rewardId, 0, 0, 0));
		}
	}
}
