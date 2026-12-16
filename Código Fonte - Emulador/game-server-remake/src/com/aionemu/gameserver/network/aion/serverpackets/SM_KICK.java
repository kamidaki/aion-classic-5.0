package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x006C (108) - S_KICK (Game.dll 0x1808A225F -> 0x1807795D0).
 * Notifies the client of a server-initiated disconnect/kick with optional system message ID.
 * Wire (7 bytes): [H kickType][C messageFlag][D messageId]
 *
 * @author Lost Academy Group
 */
public class SM_KICK extends AionServerPacket {

	private final int kickType;
	private final int messageFlag;
	private final int messageId;

	public SM_KICK(int kickType) {
		this(kickType, 0, 0);
	}

	public SM_KICK(int kickType, int messageFlag, int messageId) {
		this.kickType = kickType;
		this.messageFlag = messageFlag;
		this.messageId = messageId;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(kickType);
		writeC(messageFlag);
		writeD(messageId);
	}
}
