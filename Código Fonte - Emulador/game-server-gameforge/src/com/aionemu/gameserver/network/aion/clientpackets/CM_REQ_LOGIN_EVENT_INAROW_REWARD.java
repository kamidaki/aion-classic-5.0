package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.LoginEventService;

/**
 * Opcode wire 0x0232 (nat 0x0140) - C_REQ_LOGIN_EVENT_INAROW_REWARD (Game.dll 0x18089A30E).
 * Payload: [D eventId][D rewardDay] (8 bytes). Responds with S_LOGIN_EVENT_INFO (0x01AA).
 *
 * @author Lost Academy Group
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
			LoginEventService.getInstance().claimInarowReward(player, eventId, rewardDay);
		}
	}
}
