package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x0132 (306) - S_RESULT_PASSPORT_FIRST (13 bytes).
 * Game.dll 0x1808A5AF0: [D eventId][D rewardDay][C resultFlag][D param].
 *
 * @author Lost Academy Group
 */
public class SM_RESULT_PASSPORT_FIRST extends AionServerPacket {

	private final int eventId;
	private final int rewardDay;
	private final int resultFlag;
	private final int param;

	public SM_RESULT_PASSPORT_FIRST(int eventId, int rewardDay, int resultFlag, int param) {
		this.eventId = eventId;
		this.rewardDay = rewardDay;
		this.resultFlag = resultFlag;
		this.param = param;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(eventId);
		writeD(rewardDay);
		writeC(resultFlag);
		writeD(param);
	}
}
