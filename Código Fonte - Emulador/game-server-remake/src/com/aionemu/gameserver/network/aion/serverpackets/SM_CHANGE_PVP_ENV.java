package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x00BD (189) - S_CHANGE_PVP_ENV (Game.dll 0x1808BEA20).
 * Updates a single dynamic PvP environment rule on the client.
 * Wire (10 bytes): [C enabled][C ruleType (0..2)][D targetA][D targetB]
 *
 * @author Lost Academy Group
 */
public class SM_CHANGE_PVP_ENV extends AionServerPacket {

	private final boolean enabled;
	private final int ruleType;
	private final int targetA;
	private final int targetB;

	public SM_CHANGE_PVP_ENV(boolean enabled, int ruleType, int targetA, int targetB) {
		this.enabled = enabled;
		this.ruleType = ruleType;
		this.targetA = targetA;
		this.targetB = targetB;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeC(enabled ? 1 : 0);
		writeC(ruleType);
		writeD(targetA);
		writeD(targetB);
	}
}
