package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.ArrayList;
import java.util.List;
import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.shop.AionLookShopService;
import com.aionemu.gameserver.services.shop.AionLookShopService.PurchaseOrder;

/**
 * @author Lost Academy Group
 */
public class CM_AIONLOOK_SHOP_BUY extends AionClientPacket {

	private List<PurchaseOrder> orders;

	public CM_AIONLOOK_SHOP_BUY(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		// Prototipos de pacotes sao clonados raso: sempre instanciar lista nova por pacote!
		orders = new ArrayList<>();
		if (getRemainingBytes() < 2) {
			return;
		}
		int count = readUH();
		int safeCount = Math.min(count, 32);
		for (int i = 0; i < safeCount && getRemainingBytes() >= 6; i++) {
			int goodsId = readD();
			int quantity = readUH();
			if (goodsId > 0 && quantity >= 1 && quantity <= 100) {
				orders.add(new PurchaseOrder(goodsId, quantity));
			}
		}
		if (getRemainingBytes() > 0) {
			readB(getRemainingBytes());
		}
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null && player.isOnline() && orders != null && !orders.isEmpty()) {
			AionLookShopService.getInstance().handlePurchase(player, orders);
		}
	}
}
