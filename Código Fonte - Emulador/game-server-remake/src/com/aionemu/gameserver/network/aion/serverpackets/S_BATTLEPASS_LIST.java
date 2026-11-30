package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Map;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassReward;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassSeason;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.PlayerBattlePass;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * S_BATTLEPASS_LIST (0x0117) - 2 bytes count + 232 bytes per season (wire verified).
 * Always sends passType = 2 (100% unlocked for all players — zero VIP/Premium distinction)
 * and writes reward claim flags in strict level order (1..100).
 */
public class S_BATTLEPASS_LIST extends AionServerPacket {

	private final PlayerBattlePass pass;

	public S_BATTLEPASS_LIST(Player player) {
		this.pass = player != null ? player.getPlayerBattlePass() : null;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		if (this.pass == null || this.pass.getBattlePassSeason() == null || this.pass.getBattlePassSeason().isEmpty()) {
			writeH(0);
			return;
		}

		writeH(this.pass.getBattlePassSeason().size());
		final int passType = 2; // 100% unlocked for EVERY player

		for (BattlePassSeason season : this.pass.getBattlePassSeason().values()) {
			writeD(season != null ? season.getId() : 0);
			writeD(1); // active
			writeD(passType);
			writeD(season != null ? season.getLevel() : 1);
			writeD(season != null ? (int) season.getExp() : 0);
			writeD(0);
			writeD(0);
			writeD(0);

			Map<Integer, BattlePassReward> rewards = season != null ? season.getRewards() : null;
			for (int lv = 1; lv <= 100; lv++) {
				BattlePassReward r = rewards != null ? rewards.get(lv) : null;
				writeC(r != null && r.isRewarded() ? 1 : 0);
				writeC(r != null && r.isUnlockReward() ? 1 : 0);
			}
		}
	}
}
