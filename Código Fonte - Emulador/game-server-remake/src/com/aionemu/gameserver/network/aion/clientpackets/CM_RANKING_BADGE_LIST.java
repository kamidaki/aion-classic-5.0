package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.ranking.RankingService;

/**
 * Opcode wire 0x01BB (nat 0x00F9) - C_REQUEST_RANKING_BADGE_LIST (Game.dll 0x1801B7E81).
 * Payload: [D targetPlayerObjId] (4 bytes). Responds with S_RANKING_BADGE_LIST (0x013A).
 *
 * @author Lost Academy Group
 */
public class CM_RANKING_BADGE_LIST extends AionClientPacket {

	private int targetPlayerObjId;

	public CM_RANKING_BADGE_LIST(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		targetPlayerObjId = readD();
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player == null)
			return;
		int queryId = targetPlayerObjId != 0 ? targetPlayerObjId : player.getObjectId();
		sendPacket(RankingService.getInstance().buildBadgeListPacket(queryId));
	}
}
