package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x0053 (83) - S_SERIAL_KILLER_LIST (Game.dll 0x1808C1810).
 * Sends Conqueror/Protector / Serial Killer rank or active list.
 * Wire for actionType=0 (self rank, official PCAP 18 bytes):
 *   [D actionType=0][D flag1=1][D flag2=0][H count=0][D rank]
 * Wire for actionType=4 (empty list, 14 bytes):
 *   [D actionType=4][D flag1=1][D flag2=0][H count=0]
 *
 * @author Lost Academy Group
 */
public class SM_CONQUEROR_PROTECTOR extends AionServerPacket {

	private final int actionType;
	private final int flag1;
	private final int flag2;
	private final int rank;

	public SM_CONQUEROR_PROTECTOR(int rank) {
		this(0, 1, 0, rank);
	}

	public SM_CONQUEROR_PROTECTOR(int actionType, int flag1, int flag2, int rank) {
		this.actionType = actionType;
		this.flag1 = flag1;
		this.flag2 = flag2;
		this.rank = rank;
	}

	public static SM_CONQUEROR_PROTECTOR emptyList() {
		return new SM_CONQUEROR_PROTECTOR(4, 1, 0, 0);
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(actionType);
		writeD(flag1);
		writeD(flag2);
		writeH(0);
		if (actionType == 0) {
			writeD(rank);
		}
	}
}
