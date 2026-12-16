package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x00BC (188) - S_LOAD_PVP_ENV (Game.dll 0x1808BE8E0).
 * Loads dynamic PvP environment rules on map entry.
 * Wire (2 + 9*n bytes): [H count] + count * ([C ruleType (0..2)][D targetA][D targetB]).
 *
 * @author Lost Academy Group
 */
public class SM_DEFAULT_EMOTION_LIST extends AionServerPacket {

	public record PvpEnvEntry(int ruleType, int targetA, int targetB) {
	}

	private final List<PvpEnvEntry> entries;

	public SM_DEFAULT_EMOTION_LIST() {
		this(Collections.emptyList());
	}

	public SM_DEFAULT_EMOTION_LIST(List<PvpEnvEntry> entries) {
		this.entries = entries != null ? entries : Collections.emptyList();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(entries.size());
		for (PvpEnvEntry entry : entries) {
			writeC(entry.ruleType());
			writeD(entry.targetA());
			writeD(entry.targetB());
		}
	}
}
