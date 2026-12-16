package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Map;

import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassReward;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassSeason;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * S_BATTLEPASS_UPDATED (0x0118) - Exactly 232 bytes per season (wire verified).
 * Strictly STANDARD-only pass ({@code passType = 1}) with claim flags in level order (1..100).
 *
 * @author Lost Academy Group
 */
public class S_BATTLEPASS_UPDATED extends AionServerPacket {

	private final BattlePassSeason season;

	public S_BATTLEPASS_UPDATED(BattlePassSeason season) {
		this.season = season;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(this.season != null ? this.season.getId() : 0);
		writeD(1); // active
		writeD(S_BATTLEPASS_LIST.STANDARD_PASS_TYPE);
		writeD(season != null ? season.getLevel() : 1);
		writeD(season != null ? (int) season.getExp() : 0);
		writeD(0);
		writeD(0);
		writeD(0);

		Map<Integer, BattlePassReward> rewards = season != null ? season.getRewards() : null;
		for (int lv = 1; lv <= 100; lv++) {
			BattlePassReward r = rewards != null ? rewards.get(lv) : null;
			writeC(r != null && r.isRewarded() ? 1 : 0);
			writeC(0); // No Premium/Unlock track
		}
	}
}
