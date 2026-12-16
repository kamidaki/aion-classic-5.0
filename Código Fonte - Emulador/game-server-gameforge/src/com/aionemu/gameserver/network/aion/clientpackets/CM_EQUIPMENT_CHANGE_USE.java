package com.aionemu.gameserver.network.aion.clientpackets;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.equipmentset.EquipSettingActivator;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.network.aion.serverpackets.SM_UPDATE_PLAYER_APPEARANCE;
import com.aionemu.gameserver.restrictions.PlayerRestrictions;
import com.aionemu.gameserver.utils.PacketSendUtility;

import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.stream.Collectors;

/**
 * @author Lost Academy Group
 */
public class CM_EQUIPMENT_CHANGE_USE extends AionClientPacket {

	private int size;
	private List<EquipSettingActivator> items;

	public CM_EQUIPMENT_CHANGE_USE(int opcode, State state, State... restStates) {
		super(opcode, state, restStates);
	}

	public CM_EQUIPMENT_CHANGE_USE(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		size = readH();
		this.items = new ArrayList<>(size);
		for (int i = 0; i < size; i++) {
			int action = readD(); // 0 equip, 1 unEquip
			int slot = readD();
			int itemObjId = readD();
			items.add(new EquipSettingActivator(action, slot, itemObjId));
		}
	}

	@Override
	protected void runImpl() {
		final Player player = getConnection().getActivePlayer();
		if (player == null)
			return;

		if (!PlayerRestrictions.canChangeEquip(player))
			return;

		int unequipItemsSlot = 0;
		items = items.stream().sorted((o1, o2) -> Integer.valueOf(o2.getAction()).compareTo(Integer.valueOf(o1.getAction()))).collect(Collectors.toList());

		for (EquipSettingActivator em : items) {
			if (em.getAction() == 1) {
				unequipItemsSlot++;
			}
		}

		if (player.getInventory().getFreeSlots() < unequipItemsSlot) {
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_WAREHOUSE_FULL_INVENTORY());
			return;
		}

		for (EquipSettingActivator em : items) {
			if (em.getAction() == 1) {
				player.getEquipment().unEquipItemForMacros(em.getItemObj());
			} else {
				player.getEquipment().equipItemForMacros(em.getItemObj(), em.getSlot());
			}
		}
		player.updateLastEquip();
		PacketSendUtility.broadcastPacket(player, new SM_UPDATE_PLAYER_APPEARANCE(player.getObjectId(), player.getEquipment().getEquippedForAppearance()), true);
	}
}
