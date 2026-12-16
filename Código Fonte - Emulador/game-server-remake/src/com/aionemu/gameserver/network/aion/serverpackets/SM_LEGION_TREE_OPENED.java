package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x015F (351) - S_GUILD_TREE_OPENED (17 bytes).
 * Game.dll 0x1808D2C40: [D treeId][D buffId][D state][D param][C success].
 *
 * @author Lost Academy Group
 */
public class SM_LEGION_TREE_OPENED extends AionServerPacket {

	private final int treeId;
	private final int buffId;
	private final int state;
	private final int param;
	private final boolean success;

	public SM_LEGION_TREE_OPENED(int treeId, int buffId, int state, int param, boolean success) {
		this.treeId = treeId;
		this.buffId = buffId;
		this.state = state;
		this.param = param;
		this.success = success;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(treeId);
		writeD(buffId);
		writeD(state);
		writeD(param);
		writeC(success ? 1 : 0);
	}
}
