package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x0155 (341) - S_CHANGE_GUILD_JOIN_APPLICANT_INFO.
 * Game.dll 0x1808B3F20: [D playerObjId][S name][C classId][C genderId][H level].
 *
 * @author Lost Academy Group
 */
public class SM_LEGION_APPLICANT_UPDATE extends AionServerPacket {

	private final int playerObjId;
	private final String name;
	private final int classId;
	private final int genderId;
	private final int level;

	public SM_LEGION_APPLICANT_UPDATE(int playerObjId, String name, int classId, int genderId, int level) {
		this.playerObjId = playerObjId;
		this.name = name != null ? name : "";
		this.classId = classId;
		this.genderId = genderId;
		this.level = level;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(playerObjId);
		writeS(name);
		writeC(classId);
		writeC(genderId);
		writeH(level);
	}
}
