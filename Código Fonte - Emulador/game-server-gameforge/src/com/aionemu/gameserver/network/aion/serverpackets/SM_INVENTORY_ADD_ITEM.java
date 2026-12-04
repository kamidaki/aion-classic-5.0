package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.model.gameobjects.Item;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.items.storage.ItemStorage;
import com.aionemu.gameserver.model.templates.item.ItemTemplate;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.network.aion.iteminfo.ItemInfoBlob;
import com.aionemu.gameserver.services.item.ItemPacketService.ItemAddType;

/**
 * @author Lost Academy Team & Durak
 */
public class SM_INVENTORY_ADD_ITEM extends AionServerPacket {

	private final List<Item> items;
	private Player player;
	private ItemAddType addType;

	public SM_INVENTORY_ADD_ITEM(Item item, Player player, ItemAddType addType) {
		this(Collections.singletonList(item), player, addType);
	}

	public SM_INVENTORY_ADD_ITEM(List<Item> items, Player player, ItemAddType addType) {
		this.player = player;
		this.items = items;
		this.addType = addType;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		// Classic 5.0 S_ADD_INVENTORY (0x001B) header verified via Game.dll 0x1808a9d10 & official EU PCAPs:
		// [D reason (ItemAddType mask)][C isSilent (0)][C playSound (1)]
		// - reason != 0 triggers client chat acquisition log ("You have acquired [item:...]") inside 0x18077a190.
		// - playSound == 1 triggers item pickup SFX (0x180ad6070 for 1 item, 0x18019a580(0x59) for multi-item).
		// Only silent/bulk/unlock loads (null, SERVER_GENERATED, ALL_SLOT, PARTIAL_WITH_SLOT) send 6 zero bytes.
		if (addType != null && addType != ItemAddType.SERVER_GENERATED && addType != ItemAddType.ALL_SLOT
			&& addType != ItemAddType.PARTIAL_WITH_SLOT) {
			writeD(addType.getMask());
			writeC(0);
			writeC(1);
		} else {
			writeB(new byte[6]);
		}
		writeH(items.size());
		for (Item item : items)
			writeItemInfo(item);
	}

	private void writeItemInfo(Item item) {
		ItemTemplate itemTemplate = item.getItemTemplate();

		writeD(item.getObjectId());
		writeD(itemTemplate.getTemplateId());

		// In 5.0 Classic, no string localization is written here!
		ItemInfoBlob.getFullBlob(player, item).writeMe(getBuf());

		// Classic 5.0 wire verified (pacotes oficiais S_ADD_INVENTORY):
		// O tail_slot enviado ao adicionar itens ao cubo é sempre 0xFFFF (65535).
		// Se o servidor enviar um número de slot diferente de 0xFFFF (como 2 para o 2º slot do cubo),
		// o cliente Aion interpreta como slot de equipamento (2 = SUB_HAND), substituindo a Off-Hand!
		writeH(0xFFFF);
		writeC(item.getItemTemplate().isCloth() ? 1 : 0);
	}
}
