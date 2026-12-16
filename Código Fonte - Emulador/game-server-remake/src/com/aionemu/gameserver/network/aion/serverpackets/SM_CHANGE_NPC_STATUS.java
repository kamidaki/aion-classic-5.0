package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x009F (159) - S_CHANGE_NPC_STATUS (Game.dll 0x1808BB4B0).
 * Updates an NPC's status byte, target object ID, and parameter.
 * Wire (13 bytes): [D npcObjectId][C status][D targetObjectId][D param]
 *
 * @author Lost Academy Group
 */
public class SM_CHANGE_NPC_STATUS extends AionServerPacket {

	private final int npcObjectId;
	private final int status;
	private final int targetObjectId;
	private final int param;

	public SM_CHANGE_NPC_STATUS(int npcObjectId, int status, int targetObjectId, int param) {
		this.npcObjectId = npcObjectId;
		this.status = status;
		this.targetObjectId = targetObjectId;
		this.param = param;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(npcObjectId);
		writeC(status);
		writeD(targetObjectId);
		writeD(param);
	}
}
