package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x0030 (48) - S_DELETE_MAINTAIN_SKILL (Game.dll 0x1808A130F).
 * Removes a maintained skill ID from the client's maintain skill list and unhighlights the skill icon.
 * Wire (3 bytes): [C flag][H skillId]
 *
 * @author Lost Academy Group
 */
public class SM_DELETE_MAINTAIN_SKILL extends AionServerPacket {

	private final int flag;
	private final int skillId;

	public SM_DELETE_MAINTAIN_SKILL(int skillId) {
		this(0, skillId);
	}

	public SM_DELETE_MAINTAIN_SKILL(int flag, int skillId) {
		this.flag = flag;
		this.skillId = skillId;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeC(flag);
		writeH(skillId);
	}
}
