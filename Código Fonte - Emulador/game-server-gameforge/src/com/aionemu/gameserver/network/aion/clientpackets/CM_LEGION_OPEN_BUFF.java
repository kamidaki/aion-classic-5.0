package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.LegionBuffService;

/**
 * Opcode wire 0x019F (nat 0x010D) - C_GUILD_REQUEST_OPEN_BUFF (Game.dll 0x18078E556 / 0x18089AE50).
 * Payload: [D treeId][D buffId] (8 bytes).
 */
public class CM_LEGION_OPEN_BUFF extends AionClientPacket {

	private int treeId;
	private int buffId;

	public CM_LEGION_OPEN_BUFF(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		treeId = readD();
		buffId = getRemainingBytes() >= 4 ? readD() : 0;
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null) {
			LegionBuffService.getInstance().openBuff(player, treeId, buffId);
		}
	}
}
