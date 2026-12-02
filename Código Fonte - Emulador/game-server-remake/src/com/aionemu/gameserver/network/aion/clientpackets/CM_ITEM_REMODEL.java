package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.item.ItemRemodelService;

/**
 * @author Lost Academy Team & Durak
 */
public class CM_ITEM_REMODEL extends AionClientPacket {

	private int keepItemId;
	private int extractItemId;

	public CM_ITEM_REMODEL(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		// Classic 5.0 C_CHANGE_ITEM_SKIN (0x02D8, Game.dll 0x1805917D7..0x18059180E): 12 bytes [D npcId][D keepItemId][D extractItemId]
		readD(); // npcId
		keepItemId = readD();
		extractItemId = readD();
		if (getRemainingBytes() >= 4) {
			readD(); // legacy optional field
		}
	}

	@Override
	protected void runImpl() {
		Player activePlayer = getConnection().getActivePlayer();
		ItemRemodelService.remodelItem(activePlayer, keepItemId, extractItemId);
	}
}
