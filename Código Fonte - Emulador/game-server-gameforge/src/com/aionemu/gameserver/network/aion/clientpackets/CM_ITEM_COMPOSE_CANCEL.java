package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.item.ItemComposeService;

/**
 * Opcode wire 0x022F (nat 0x0155) - C_CANCEL_ITEM_COMPOSE (Game.dll 0x180231D5F).
 * Payload: [D recipeId] (4 bytes).
 *
 * @author Lost Academy Group
 */
public class CM_ITEM_COMPOSE_CANCEL extends AionClientPacket {

	private int recipeId;

	public CM_ITEM_COMPOSE_CANCEL(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		recipeId = readD();
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null) {
			ItemComposeService.cancel(player, recipeId);
		}
	}
}
