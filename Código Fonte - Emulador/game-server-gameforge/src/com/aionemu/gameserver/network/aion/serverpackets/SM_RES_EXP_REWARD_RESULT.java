package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x01B4 (436) - S_RES_EXP_REWARD_RESULT.
 * Game.dll 0x1808D6160: [H count] + count * ([D rewardId][C success]) (2 + 5*n bytes).
 *
 * @author Lost Academy Group
 */
public class SM_RES_EXP_REWARD_RESULT extends AionServerPacket {

	public record ExpRewardResult(int rewardId, boolean success) {
	}

	private final List<ExpRewardResult> results;

	public SM_RES_EXP_REWARD_RESULT(int rewardId, boolean success) {
		this(List.of(new ExpRewardResult(rewardId, success)));
	}

	public SM_RES_EXP_REWARD_RESULT(List<ExpRewardResult> results) {
		this.results = results != null ? results : Collections.emptyList();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(results.size());
		for (ExpRewardResult result : results) {
			writeD(result.rewardId());
			writeC(result.success() ? 1 : 0);
		}
	}
}
