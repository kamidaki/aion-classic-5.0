package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.ArrayList;
import java.util.List;
import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.sync.ClientTemplateSyncService;

/**
 * @author Lost Academy Group
 */
public class CM_BR_ITEM_QUERY extends AionClientPacket {

	private static final int MAX_IDS_PER_REQUEST = 64;
	private List<Integer> itemIds;

	public CM_BR_ITEM_QUERY(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		itemIds = new ArrayList<>();
		if (getRemainingBytes() < 2) {
			return;
		}
		int count = Math.min(readUH(), MAX_IDS_PER_REQUEST);
		for (int i = 0; i < count && getRemainingBytes() >= 4; i++) {
			int id = readD();
			if (id > 0) {
				itemIds.add(id);
			}
		}
		if (getRemainingBytes() > 0) {
			readB(getRemainingBytes());
		}
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null && player.isOnline() && itemIds != null && !itemIds.isEmpty()) {
			ClientTemplateSyncService.getInstance().syncItemsByIds(player, itemIds);
		}
	}
}
