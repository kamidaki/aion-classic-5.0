package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.player.BattlePassService;
import com.aionemu.gameserver.services.shop.AionLookShopService;
import com.aionemu.gameserver.services.sync.ClientTemplateSyncService;

/**
 * Receives client language (-lang:ENG -> 0, -lang:BRA -> 1) from version.dll
 * and triggers localized item/NPC sync, Aion Look DB Shop catalog, and Daeva Pass L10n sync.
 *
 * @author Lost Academy Group
 */
public class CM_BR_CLIENT_INFO extends AionClientPacket {

	private int langCode;

	public CM_BR_CLIENT_INFO(int opcode, Set<State> validStates) {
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
		AionConnection con = getConnection();
		if (con == null) {
			return;
		}
		String newLang = (langCode == 1) ? "BRA" : "ENG";
		boolean changed = !newLang.equalsIgnoreCase(con.getClientLanguage());
		con.setClientLanguage(newLang);

		Player player = con.getActivePlayer();
		if (player != null && player.isOnline()) {
			player.setClientLanguage(newLang);
			ClientTemplateSyncService.getInstance().syncInitialTemplates(player, changed);
			if (changed) {
				AionLookShopService.getInstance().sendShopCatalog(player);
				BattlePassService.getInstance().sendClientSync(player);
			}
		}
	}
}
