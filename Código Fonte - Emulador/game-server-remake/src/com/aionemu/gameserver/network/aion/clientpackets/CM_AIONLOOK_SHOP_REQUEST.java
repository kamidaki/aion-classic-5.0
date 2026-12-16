package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.shop.AionLookShopService;

/**
 * @author Lost Academy Group
 */
public class CM_AIONLOOK_SHOP_REQUEST extends AionClientPacket {

	private int langCode = -1;

	public CM_AIONLOOK_SHOP_REQUEST(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		if (getRemainingBytes() >= 1) {
			langCode = readUC();
		}
		if (getRemainingBytes() > 0) {
			readB(getRemainingBytes());
		}
	}

	@Override
	protected void runImpl() {
		if (langCode == 0 || langCode == 1) {
			getConnection().setClientLanguage(langCode == 1 ? "BRA" : "ENG");
		}
		Player player = getConnection().getActivePlayer();
		if (player != null && player.isOnline()) {
			AionLookShopService.getInstance().sendShopCatalog(player);
		}
	}
}
