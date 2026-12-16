package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.LegionBuffService;

/**
 * Opcode wire 0x019D (nat 0x010F) - C_GUILD_REQUEST_ACTIVE_TREE (Game.dll 0x18078E786).
 * Payload: [D treeId] (4 bytes).
 *
 * @author Lost Academy Group
 */
public class CM_LEGION_ACTIVE_TREE extends AionClientPacket {

	private int treeId;

	public CM_LEGION_ACTIVE_TREE(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		treeId = readD();
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null) {
			LegionBuffService.getInstance().setActiveTree(player, treeId);
		}
	}
}
