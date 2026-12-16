package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x01A1 (417) - S_COMBAT_POWER_RANK_COMMENT_RESULT.
 * Game.dll 0x1808D24F0: [C success][S comment].
 *
 * @author Lost Academy Group
 */
public class SM_COMBAT_POWER_RANK_COMMENT_RESULT extends AionServerPacket {

	private final boolean success;
	private final String comment;

	public SM_COMBAT_POWER_RANK_COMMENT_RESULT(boolean success, String comment) {
		this.success = success;
		this.comment = comment != null ? comment : "";
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeC(success ? 1 : 0);
		writeS(comment);
	}
}
