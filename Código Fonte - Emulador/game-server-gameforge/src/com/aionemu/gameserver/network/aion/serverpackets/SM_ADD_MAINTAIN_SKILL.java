package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x002F (47) - S_ADD_MAINTAIN_SKILL (Game.dll 0x1808A128D).
 * Appends a maintained skill ID to the client's maintain skill list and highlights the skill icon.
 * Wire (2 bytes): [H skillId]
 *
 * @author Lost Academy Group
 */
public class SM_ADD_MAINTAIN_SKILL extends AionServerPacket {

	private final int skillId;

	public SM_ADD_MAINTAIN_SKILL(int skillId) {
		this.skillId = skillId;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(skillId);
	}
}
