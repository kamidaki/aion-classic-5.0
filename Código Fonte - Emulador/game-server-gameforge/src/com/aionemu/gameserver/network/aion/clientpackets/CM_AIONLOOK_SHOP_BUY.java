package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.ArrayList;
import java.util.List;
import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.shop.AionLookShopService;
import com.aionemu.gameserver.services.shop.AionLookShopService.PurchaseOrder;

public class CM_AIONLOOK_SHOP_BUY extends AionClientPacket {

	private final List<PurchaseOrder> orders = new ArrayList<>();

	public CM_AIONLOOK_SHOP_BUY(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		if (getRemainingBytes() < 2) {
			return;
		}
		int count = readUH();
		int safeCount = Math.min(count, 32);
		for (int i = 0; i < safeCount && getRemainingBytes() >= 6; i++) {
			int goodsId = readD();
			int quantity = readUH();
			orders.add(new PurchaseOrder(goodsId, quantity));
		}
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null && player.isOnline() && !orders.isEmpty()) {
			AionLookShopService.getInstance().handlePurchase(player, orders);
		}
	}
}
