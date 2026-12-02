package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.BlockedPlayer;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_BLOCK_LIST;

/**
 * Wire 0x014B (native 0x00A9) - C_CHANGE_BLOCK_NAME (Game.dll 0x1801A4576).
 * Synchronizes a blocked player's name after a character rename.
 * Payload: [S oldName][S newName]
 */
public class CM_CHANGE_BLOCK_NAME extends AionClientPacket {

	private String oldName;
	private String newName;

	public CM_CHANGE_BLOCK_NAME(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		oldName = getRemainingBytes() >= 2 ? readS() : "";
		newName = getRemainingBytes() >= 2 ? readS() : "";
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player == null || player.getBlockList() == null || oldName.isEmpty()) {
			return;
		}
		BlockedPlayer entry = player.getBlockList().getBlockedPlayer(oldName);
		if (entry != null) {
			sendPacket(new SM_BLOCK_LIST());
		}
	}
}
