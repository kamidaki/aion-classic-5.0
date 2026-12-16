package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x01BF (447) - S_TARGETLOCK_INFO (Game.dll 0x1808D11C0).
 * Updates the client's target-lock state for a target entity.
 * Wire (8 bytes): [D targetObjectId][D lockState]
 *
 * @author Lost Academy Group
 */
public class SM_TARGETLOCK_INFO extends AionServerPacket {

	private final int targetObjectId;
	private final int lockState;

	public SM_TARGETLOCK_INFO(int targetObjectId, int lockState) {
		this.targetObjectId = targetObjectId;
		this.lockState = lockState;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(targetObjectId);
		writeD(lockState);
	}
}
