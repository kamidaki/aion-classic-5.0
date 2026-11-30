package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collection;
import java.util.Collections;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassQuest;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * S_CREATE_ACHIEVEMENT_EVENT (0x0112) - 66 bytes per quest (Classic 5.0 wire verified).
 * Fixed real Unix epoch timestamps instead of legacy XMLGregorianCalendar.getMillisecond().
 */
public class S_CREATE_ACHIEVEMENT_EVENT extends AionServerPacket {

	private final Collection<BattlePassQuest> quests;

	public S_CREATE_ACHIEVEMENT_EVENT(Player player) {
		this.quests = (player != null && player.getPlayerBattlePass() != null && player.getPlayerBattlePass().getBattlePassQuest() != null)
			? player.getPlayerBattlePass().getBattlePassQuest().values()
			: Collections.emptyList();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(this.quests.size());
		for (BattlePassQuest quest : this.quests) {
			writeC(1); // active
			writeQ(quest.getObjectId()); // objectId
			writeD(quest.getId()); // event/mission id
			writeD(0);
			writeD(0);
			writeC(6); // type (Daeva Pass scheduled mission)
			writeC(0);
			writeC(quest.getState().getValue()); // state (1=START, 2=REWARD, 3=COMPLETE)
			writeD(quest.getStep()); // step/progress
			writeC(0);
			writeD(0);
			writeD(0);
			writeD(0);
			writeD(0);
			writeD(0);
			long startSec = quest.getStartDate() != null ? (quest.getStartDate().getTime() / 1000L) : (System.currentTimeMillis() / 1000L);
			long endSec = quest.getEndateDate() != null ? (quest.getEndateDate().getTime() / 1000L) : (startSec + 86400L);
			writeQ(startSec); // start (Unix seconds)
			writeQ(endSec);   // end (Unix seconds)
			writeC(0);        // Classic 5.0 trailing byte (66 bytes per quest)
		}
	}
}
