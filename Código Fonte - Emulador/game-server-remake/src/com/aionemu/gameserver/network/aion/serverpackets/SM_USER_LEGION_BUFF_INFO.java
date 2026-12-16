package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.services.LegionBuffService.UserLegionBuff;

/**
 * Opcode 0x0161 (353) - S_USER_GUILD_BUFF_INFO.
 * Game.dll 0x1808B5A10 / helper 0x1808D87F0:
 * [H count] + count * ([D treeId][D buffId][D level][D param4][Q expireTime][H param5][D param6][C active]) (2 + 31*n bytes).
 *
 * @author Lost Academy Group
 */
public class SM_USER_LEGION_BUFF_INFO extends AionServerPacket {

	private final List<UserLegionBuff> buffs;

	public SM_USER_LEGION_BUFF_INFO() {
		this(Collections.emptyList());
	}

	public SM_USER_LEGION_BUFF_INFO(List<UserLegionBuff> buffs) {
		this.buffs = buffs != null ? buffs : Collections.emptyList();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(buffs.size());
		for (UserLegionBuff buff : buffs) {
			writeD(buff.treeId());
			writeD(buff.buffId());
			writeD(buff.level());
			writeD(buff.param4());
			writeQ(buff.expireTime());
			writeH(buff.param5());
			writeD(buff.param6());
			writeC(buff.active() ? 1 : 0);
		}
	}
}
