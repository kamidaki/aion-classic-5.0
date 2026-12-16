package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x015B (347) - S_CLEAN_GUILD_IN_LOBBY (6 bytes).
 * Game.dll 0x1808B5FE0: [C mode][C result][D legionId].
 *
 * @author Lost Academy Group
 */
public class SM_LEGION_CLEAN_LOBBY extends AionServerPacket {

	private final int mode;
	private final int result;
	private final int legionId;

	public SM_LEGION_CLEAN_LOBBY(int mode, int result, int legionId) {
		this.mode = mode;
		this.result = result;
		this.legionId = legionId;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeC(mode);
		writeC(result);
		writeD(legionId);
	}
}
