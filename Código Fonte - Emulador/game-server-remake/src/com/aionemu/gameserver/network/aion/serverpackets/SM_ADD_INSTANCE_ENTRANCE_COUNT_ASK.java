package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x0134 (308) - S_ADD_INSTANCE_ENTRANCE_COUNT_ASK (8 bytes).
 * Game.dll 0x1808A69A0: [D worldOrItemId][D count].
 *
 * @author Lost Academy Group
 */
public class SM_ADD_INSTANCE_ENTRANCE_COUNT_ASK extends AionServerPacket {

	private final int worldOrItemId;
	private final int count;

	public SM_ADD_INSTANCE_ENTRANCE_COUNT_ASK(int worldOrItemId, int count) {
		this.worldOrItemId = worldOrItemId;
		this.count = count;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(worldOrItemId);
		writeD(count);
	}
}
