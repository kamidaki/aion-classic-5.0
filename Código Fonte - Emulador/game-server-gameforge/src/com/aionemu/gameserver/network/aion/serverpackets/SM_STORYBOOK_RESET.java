package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x014F (335) - S_USER_STORY_BOOK_RESET (8 bytes).
 * Game.dll 0x1808CB750: [D playerObjId][D resetFlag].
 *
 * @author Lost Academy Group
 */
public class SM_STORYBOOK_RESET extends AionServerPacket {

	private final int playerObjId;
	private final int resetFlag;

	public SM_STORYBOOK_RESET(int playerObjId, int resetFlag) {
		this.playerObjId = playerObjId;
		this.resetFlag = resetFlag;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(playerObjId);
		writeD(resetFlag);
	}
}
