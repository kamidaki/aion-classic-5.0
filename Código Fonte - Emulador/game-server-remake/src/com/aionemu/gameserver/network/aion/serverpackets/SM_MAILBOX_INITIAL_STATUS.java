package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x01B3 (435) - S_NOTIFY_FINISHED_EXP_REWARD (legacy name SM_MAILBOX_INITIAL_STATUS).
 * Game.dll 0x1808D7030: [H count] + count * [D rewardId].
 *
 * @author Lost Academy Group
 */
public class SM_MAILBOX_INITIAL_STATUS extends AionServerPacket {

	private final List<Integer> finishedRewardIds;

	public SM_MAILBOX_INITIAL_STATUS() {
		this(Collections.emptyList());
	}

	public SM_MAILBOX_INITIAL_STATUS(List<Integer> finishedRewardIds) {
		this.finishedRewardIds = finishedRewardIds != null ? finishedRewardIds : Collections.emptyList();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(finishedRewardIds.size());
		for (int rewardId : finishedRewardIds) {
			writeD(rewardId);
		}
	}
}
