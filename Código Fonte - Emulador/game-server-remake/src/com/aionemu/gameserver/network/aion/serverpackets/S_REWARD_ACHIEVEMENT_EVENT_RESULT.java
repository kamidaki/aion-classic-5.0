package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassQuest;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * @author Lost Academy Group
 */
public class S_REWARD_ACHIEVEMENT_EVENT_RESULT extends AionServerPacket {

	private final BattlePassQuest battlePassQuest;

	public S_REWARD_ACHIEVEMENT_EVENT_RESULT(BattlePassQuest battlePassQuest) {
		this.battlePassQuest = battlePassQuest;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		// Official Classic 5.0 wire layout (Game.dll @ 0x8C83E0 & official PCAPs): 15 bytes total
		// [C 1][D eventId][Q objectId][C 0 (+0x0D)][C state (+0x0E)]
		writeC(1); // don't touch
		writeD(this.battlePassQuest.getId());
		writeQ(this.battlePassQuest.getObjectId());
		writeC(0);
		writeC(this.battlePassQuest.getState().getValue());
	}
}
