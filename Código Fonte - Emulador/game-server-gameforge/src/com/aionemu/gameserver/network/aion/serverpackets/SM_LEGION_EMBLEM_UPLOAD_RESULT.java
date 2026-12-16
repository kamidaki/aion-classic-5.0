package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x00D3 (211) - S_GUILD_EMBLEM_UPLOAD_RESULT (Game.dll 0x1808B2720).
 * Notifies the client whether the custom legion emblem upload succeeded.
 * Wire (1 byte): [C result] (0 = success -> STR 0x13D963, non-zero = failure -> STR 0x156136)
 *
 * @author Lost Academy Group
 */
public class SM_LEGION_EMBLEM_UPLOAD_RESULT extends AionServerPacket {

	private final int result;

	public SM_LEGION_EMBLEM_UPLOAD_RESULT(boolean success) {
		this(success ? 0 : 1);
	}

	public SM_LEGION_EMBLEM_UPLOAD_RESULT(int result) {
		this.result = result;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeC(result);
	}
}
