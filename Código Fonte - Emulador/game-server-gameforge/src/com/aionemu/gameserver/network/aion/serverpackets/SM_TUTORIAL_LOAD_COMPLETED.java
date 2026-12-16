package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x01C0 (448) - S_DISASSEMBLY_RETRY_INFO_LIST (legacy name SM_TUTORIAL_LOAD_COMPLETED).
 * Game.dll 0x1808D1330: [H count] + count * ([Q uniqueId][D param1][D param2][Q param3] + 19 * ([D itemId][Q itemCount])).
 * Default constructor writes [H 0] (2 bytes) matching Classic 5.0 enter-world warmup.
 *
 * @author Lost Academy Group
 */
public class SM_TUTORIAL_LOAD_COMPLETED extends AionServerPacket {

	public static final int SLOT_COUNT = 19;

	public record RetrySlot(int itemId, long count) {
	}

	public record RetryEntry(long uniqueId, int param1, int param2, long param3, List<RetrySlot> slots) {
	}

	private final List<RetryEntry> entries;

	public SM_TUTORIAL_LOAD_COMPLETED() {
		this(Collections.emptyList());
	}

	public SM_TUTORIAL_LOAD_COMPLETED(List<RetryEntry> entries) {
		this.entries = entries != null ? entries : Collections.emptyList();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(entries.size());
		for (RetryEntry entry : entries) {
			writeQ(entry.uniqueId());
			writeD(entry.param1());
			writeD(entry.param2());
			writeQ(entry.param3());
			List<RetrySlot> slots = entry.slots() != null ? entry.slots() : Collections.emptyList();
			for (int i = 0; i < SLOT_COUNT; i++) {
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
}
