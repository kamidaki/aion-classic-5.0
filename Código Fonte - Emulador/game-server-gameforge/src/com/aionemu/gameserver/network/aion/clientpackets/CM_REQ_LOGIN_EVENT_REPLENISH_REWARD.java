package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.LoginEventService;

/**
 * Opcode wire 0x0233 (nat 0x0141) - C_REQ_LOGIN_EVENT_REPLENISH_REWARD (Game.dll 0x1802B0278).
 * Payload: [D eventId] (4 bytes). Responds with S_LOGIN_EVENT_INFO (0x01AA).
 *
 * @author Lost Academy Group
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
			LoginEventService.getInstance().claimReplenishReward(player, eventId);
		}
	}
}
