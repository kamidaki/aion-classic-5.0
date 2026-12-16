package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.network.aion.serverpackets.SM_TUTORIAL_LOAD_COMPLETED.RetrySlot;

/**
 * Opcode 0x01C1 (449) - S_DISASSEMBLY_RETRY_RESULT (252 bytes).
 * Game.dll 0x1808D1610 / helper 0x18089F1E0:
 * [Q uniqueId][D param1][D param2][Q param3] + 19 * ([D itemId][Q itemCount]).
 *
 * @author Lost Academy Group
 */
public class SM_DISASSEMBLY_RETRY_RESULT extends AionServerPacket {

	private final long uniqueId;
	private final int param1;
	private final int param2;
	private final long param3;
	private final List<RetrySlot> slots;

	public SM_DISASSEMBLY_RETRY_RESULT(long uniqueId, int param1, int param2, long param3, List<RetrySlot> slots) {
		this.uniqueId = uniqueId;
		this.param1 = param1;
		this.param2 = param2;
		this.param3 = param3;
		this.slots = slots != null ? slots : Collections.emptyList();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeQ(uniqueId);
		writeD(param1);
		writeD(param2);
		writeQ(param3);
		for (int i = 0; i < SM_TUTORIAL_LOAD_COMPLETED.SLOT_COUNT; i++) {
			if (i < slots.size()) {
				writeD(slots.get(i).itemId());
				writeQ(slots.get(i).count());
			} else {
				writeD(0);
				writeQ(0L);
			}
		}
	}
}
