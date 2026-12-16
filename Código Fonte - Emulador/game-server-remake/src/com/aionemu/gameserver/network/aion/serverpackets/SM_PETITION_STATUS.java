package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x00EF (239) - S_PETITION_STATUS (Game.dll 0x1808C0E10).
 * Reports the player's current GM petition status and queue position.
 * Wire:
 *   [C status (0=none, 1=open, 2=in_progress)][D petitionId][H queuePos]
 *   [S title][S content][C flag1][C flag2][D waitMinutes][S message]
 *
 * @author Lost Academy Group
 */
public class SM_PETITION_STATUS extends AionServerPacket {

	private final int status;
	private final int petitionId;
	private final int queuePosition;
	private final String title;
	private final String content;
	private final int flag1;
	private final int flag2;
	private final int waitMinutes;
	private final String message;

	public SM_PETITION_STATUS() {
		this(0, 0, 0, "", "", 0, 0, 0, "");
	}

	public SM_PETITION_STATUS(int status, int petitionId, int queuePosition, String title, String content,
		int flag1, int flag2, int waitMinutes, String message) {
		this.status = status;
		this.petitionId = petitionId;
		this.queuePosition = queuePosition;
		this.title = title != null ? title : "";
		this.content = content != null ? content : "";
		this.flag1 = flag1;
		this.flag2 = flag2;
		this.waitMinutes = waitMinutes;
		this.message = message != null ? message : "";
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeC(status);
		writeD(petitionId);
		writeH(queuePosition);
		writeS(title);
		writeS(content);
		writeC(flag1);
		writeC(flag2);
		writeD(waitMinutes);
		writeS(message);
	}
}
