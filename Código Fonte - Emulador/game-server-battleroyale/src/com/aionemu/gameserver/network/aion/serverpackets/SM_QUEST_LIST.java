package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Minimal empty active-quest list packet preserved for Classic 5.0 client login handshake compatibility.
 */
public class SM_QUEST_LIST extends AionServerPacket {

	public SM_QUEST_LIST() {
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(0x01); // unk
		writeH(0); // 0 active quests
	}
}
