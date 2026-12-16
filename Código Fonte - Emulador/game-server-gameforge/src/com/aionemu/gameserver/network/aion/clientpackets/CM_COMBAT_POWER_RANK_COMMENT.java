package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.ranking.RankingService;

/**
 * Opcode wire 0x01F4 (nat 0x0134) - C_COMBAT_POWER_RANK_COMMENT (Game.dll 0x180899EF0).
 * Payload: [S comment] (max 15 UTF-16 chars). Responds with S_COMBAT_POWER_RANK_COMMENT_RESULT (0x01A1).
 *
 * @author Lost Academy Group
 */
public class CM_COMBAT_POWER_RANK_COMMENT extends AionClientPacket {

	private String comment;

	public CM_COMBAT_POWER_RANK_COMMENT(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		comment = getRemainingBytes() >= 2 ? readS() : "";
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null) {
			RankingService.getInstance().setRankComment(player, comment);
		}
	}
}
