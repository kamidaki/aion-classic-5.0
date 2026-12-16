package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_RES_EXP_REWARD_RESULT;

/**
 * Opcode wire 0x022A (nat 0x014A) - C_REQ_EXP_REWARD (Game.dll 0x1804F52D3).
 * Payload: [D rewardId] (4 bytes). Responds with S_RES_EXP_REWARD_RESULT (0x01B4).
 *
 * @author Lost Academy Group
 */
public class CM_REQ_EXP_REWARD extends AionClientPacket {

	private int rewardId;

	public CM_REQ_EXP_REWARD(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		rewardId = readD();
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player == null)
			return;
		sendPacket(new SM_RES_EXP_REWARD_RESULT(rewardId, false));
	}
}
