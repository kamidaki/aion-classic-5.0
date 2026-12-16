package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x010B (267) - S_NPSHOP_GOODS_CHANGE.
 * Game.dll 0x1808C74C0: [D changeType] (1 = goods added, 2 = goods updated/removed).
 *
 * @author Lost Academy Group
 */
public class SM_NPSHOP_GOODS_CHANGE extends AionServerPacket {

	public static final int TYPE_ADDED = 1;
	public static final int TYPE_UPDATED = 2;

	private final int changeType;

	public SM_NPSHOP_GOODS_CHANGE(int changeType) {
		this.changeType = changeType;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(changeType);
	}
}
