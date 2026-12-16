package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x01B6 (438) - S_CHARACTER_CHANGE_RESULT (37 bytes).
 * Game.dll 0x1808CCE50 / helper 0x1808D3EF0: [Q p1][Q p2][D resultCode][C f1][Q p3][D p4][C f2][C f3][C f4][C f5].
 *
 * @author Lost Academy Group
 */
public class SM_CHARACTER_CHANGE_RESULT extends AionServerPacket {

	private final long param1;
	private final long param2;
	private final int resultCode;
	private final int flag1;
	private final long param3;
	private final int param4;
	private final int flag2;
	private final int flag3;
	private final int flag4;
	private final int flag5;

	public SM_CHARACTER_CHANGE_RESULT(int resultCode) {
		this(0L, 0L, resultCode, 0, 0L, 0, 0, 0, 0, 0);
	}

	public SM_CHARACTER_CHANGE_RESULT(long param1, long param2, int resultCode, int flag1, long param3, int param4, int flag2, int flag3, int flag4,
		int flag5) {
		this.param1 = param1;
		this.param2 = param2;
		this.resultCode = resultCode;
		this.flag1 = flag1;
		this.param3 = param3;
		this.param4 = param4;
		this.flag2 = flag2;
		this.flag3 = flag3;
		this.flag4 = flag4;
		this.flag5 = flag5;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeQ(param1);
		writeQ(param2);
		writeD(resultCode);
		writeC(flag1);
		writeQ(param3);
		writeD(param4);
		writeC(flag2);
		writeC(flag3);
		writeC(flag4);
		writeC(flag5);
	}
}
