package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x004B (75) - S_REMOVE_XCHG (Game.dll 0x1808A1C63).
 * Removes an item from the active trade/exchange window.
 * Wire (5 bytes): [C isPartner (0=self, 1=partner)][D itemObjectId]
 *
 * @author Lost Academy Group
 */
public class SM_EXCHANGE_REMOVE_ITEM extends AionServerPacket {

	private final boolean partner;
	private final int itemObjectId;

	public SM_EXCHANGE_REMOVE_ITEM(boolean partner, int itemObjectId) {
		this.partner = partner;
		this.itemObjectId = itemObjectId;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeC(partner ? 1 : 0);
		writeD(itemObjectId);
	}
}
