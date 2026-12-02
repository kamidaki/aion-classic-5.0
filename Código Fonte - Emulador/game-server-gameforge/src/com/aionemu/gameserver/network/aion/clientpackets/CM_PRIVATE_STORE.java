package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.trade.TradePSItem;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.PrivateStoreService;

/**
 * @author Lost Academy Team & Durak
 */
public class CM_PRIVATE_STORE extends AionClientPacket {

	private TradePSItem[] tradePSItems;

	public CM_PRIVATE_STORE(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		// Classic 5.0 C_PERSONAL_SHOP (0x0135, Game.dll 0x1805F6460..0x1805F64D0):
		// [H itemCount] + n * ([D itemObjId][D itemId][H count][D price]) — 14 bytes/item (4-byte price)
		int itemCount = readUH();
		tradePSItems = new TradePSItem[itemCount];
		for (int i = 0; i < itemCount; i++) {
			int itemObjId = readD();
			int itemId = readD();
			int count = readUH();
			long price = Integer.toUnsignedLong(readD());
			tradePSItems[i] = new TradePSItem(itemObjId, itemId, count, price);
		}
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (tradePSItems.length <= 0)
			PrivateStoreService.closePrivateStore(player);
		else
			PrivateStoreService.createStoreWithItems(player, tradePSItems);
	}
}
