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
 * Strictly STANDARD-only pass: {@code passType = 0} (Basic/Standard track ONLY; no Premium track),
 * with reward claim flags written in strict level order (1..100) and unlock flags permanently 0.
 *
 * @author Lost Academy Group
 */
public class S_BATTLEPASS_LIST extends AionServerPacket {

	/** Standard-only pass type verified in Game.dll (0x48D27D/0x48E617): 1 = Standard track ONLY, 2 = Premium. */
	public static final int STANDARD_PASS_TYPE = 1;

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

		for (BattlePassSeason season : this.pass.getBattlePassSeason().values()) {
			writeD(season != null ? season.getId() : 0);
			writeD(1); // active
			writeD(STANDARD_PASS_TYPE);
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
}
