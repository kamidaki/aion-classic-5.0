package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x0162 (354) - S_GUILD_TREE_ACTIVE_INFO (8 bytes).
 * Game.dll 0x1808B58A0: [D legionId][D activeTreeId].
 *
 * @author Lost Academy Group
 */
public class SM_LEGION_TREE_ACTIVE_INFO extends AionServerPacket {

	private final int legionId;
	private final int activeTreeId;

	public SM_LEGION_TREE_ACTIVE_INFO(int legionId, int activeTreeId) {
		this.legionId = legionId;
		this.activeTreeId = activeTreeId;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(legionId);
		writeD(activeTreeId);
	}
}
