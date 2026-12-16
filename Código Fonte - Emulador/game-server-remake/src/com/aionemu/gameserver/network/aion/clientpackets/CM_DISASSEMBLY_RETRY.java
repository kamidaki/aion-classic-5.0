package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Collections;
import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_DISASSEMBLY_RETRY_RESULT;

/**
 * Opcode wire 0x0223 (nat 0x0151) - C_DISASSEMBLY_RETRY (Game.dll 0x180896EC0).
 * Payload: [Q itemUniqueId][D retryIndex][C flag] (13 bytes).
 *
 * @author Lost Academy Group
 */
public class CM_DISASSEMBLY_RETRY extends AionClientPacket {

	private long itemUniqueId;
	private int retryIndex;
	@SuppressWarnings("unused")
	private int flag;

	public CM_DISASSEMBLY_RETRY(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		itemUniqueId = readQ();
		retryIndex = readD();
		flag = readUC();
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player == null)
			return;
		sendPacket(new SM_DISASSEMBLY_RETRY_RESULT(itemUniqueId, retryIndex, 0, 0L, Collections.emptyList()));
	}
}
