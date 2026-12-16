package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x012A (298) - S_RESPONSE_CHANNEL_CHATTING_TELLER.
 * Game.dll 0x1808CA370: [S name][C flag].
 *
 * @author Lost Academy Group
 */
public class SM_CHANNEL_CHAT_TELLER extends AionServerPacket {

	private final String name;
	private final int flag;

	public SM_CHANNEL_CHAT_TELLER(String name, int flag) {
		this.name = name != null ? name : "";
		this.flag = flag;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeS(name);
		writeC(flag);
	}
}
