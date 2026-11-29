package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Minimal empty completed-quest list packet (0x007A) preserved for Classic 5.0 client login handshake compatibility.
 */
public class SM_QUEST_COMPLETED_LIST extends AionServerPacket {

	public SM_QUEST_COMPLETED_LIST() {
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(0x01);
		writeH(0);
	}
}
