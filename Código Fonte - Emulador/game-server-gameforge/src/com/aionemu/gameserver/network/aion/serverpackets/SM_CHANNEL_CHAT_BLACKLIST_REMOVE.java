package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x012D (301) - S_REMOVE_CHANNEL_CHATTING_BLACKLIST.
 * Game.dll 0x1808CA2A0: [S name].
 *
 * @author Lost Academy Group
 */
public class SM_CHANNEL_CHAT_BLACKLIST_REMOVE extends AionServerPacket {

	private final String name;

	public SM_CHANNEL_CHAT_BLACKLIST_REMOVE(String name) {
		this.name = name != null ? name : "";
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeS(name);
	}
}
