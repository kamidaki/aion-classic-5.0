package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x01BB (443) - S_REMOVE_SKILL_SKIN (2 bytes).
 * Game.dll 0x1808D0F60: [H skinId].
 *
 * @author Lost Academy Group
 */
public class SM_REMOVE_SKILL_SKIN extends AionServerPacket {

	private final int skinId;

	public SM_REMOVE_SKILL_SKIN(int skinId) {
		this.skinId = skinId;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(skinId);
	}
}
