package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.List;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassQuest;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattleQuestState;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * @author Lost Academy Group
 */
public class S_PROGRESS_ACHIEVEMENT extends AionServerPacket {

	private final List<BattlePassQuest> battlePassQuests;

	public S_PROGRESS_ACHIEVEMENT(List<BattlePassQuest> battlePassQuests) {
		this.battlePassQuests = battlePassQuests;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(this.battlePassQuests.size());
		for (BattlePassQuest quest : this.battlePassQuests) {
			writeQ(quest.getObjectId());
			writeC(quest.getState().getValue());
			writeD(quest.getStep());
			writeD(0);
			writeD(0);
			writeD(0);
			writeD(0);
			writeD(0);
			// Official Classic 5.0 wire layout (Game.dll @ 0x8C7810 & official PCAPs): 34 bytes/entry (36B for 1 entry)
			// [rbx+0x21]: 0 = in-progress update, 1 = completed/reward notification flag
			writeC(quest.getState() == BattleQuestState.START ? 0 : 1);
		}
	}
}
