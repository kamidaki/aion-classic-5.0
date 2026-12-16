package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.ArrayList;
import java.util.List;
import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.LegionBuffService;
import com.aionemu.gameserver.services.LegionBuffService.BuyRequest;

/**
 * Opcode wire 0x019C (nat 0x010E) - C_GUILD_USER_BUY_BUFF (Game.dll 0x180897F20).
 * Payload: [H count] + count * ([D treeId][D buffId][D level][D param]).
 *
 * @author Lost Academy Group
 */
public class CM_LEGION_BUY_BUFF extends AionClientPacket {

	private List<BuyRequest> requests;

	public CM_LEGION_BUY_BUFF(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		int count = readUH();
		int maxSafe = Math.min(count, getRemainingBytes() / 16);
		requests = new ArrayList<>(maxSafe);
		for (int i = 0; i < maxSafe; i++) {
			int treeId = readD();
			int buffId = readD();
			int level = readD();
			int param = readD();
			requests.add(new BuyRequest(treeId, buffId, level, param));
		}
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null && requests != null && !requests.isEmpty()) {
			LegionBuffService.getInstance().buyBuffs(player, requests);
		}
	}
}
