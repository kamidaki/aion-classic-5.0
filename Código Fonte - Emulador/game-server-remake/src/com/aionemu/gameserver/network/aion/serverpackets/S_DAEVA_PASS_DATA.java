package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x019F (415) - S_COMBAT_POWER_BUFF_LIST (legacy name S_DAEVA_PASS_DATA).
 * Game.dll 0x1808CECC0 / helper 0x1808D9910:
 * [C resetFlag][H count] + count * ([D rankId][D rank][D classId][D buffId][S ownerNameOrComment][C flag]).
 *
 * @author Lost Academy Group
 */
public class S_DAEVA_PASS_DATA extends AionServerPacket {

	public record CombatPowerBuffEntry(int rankId, int rank, int classId, int buffId, String ownerName, boolean claimed) {
	}

	private final byte[] rawPayload;
	private final boolean resetFlag;
	private final List<CombatPowerBuffEntry> entries;

	public S_DAEVA_PASS_DATA() {
		this(true, Collections.emptyList());
	}

	public S_DAEVA_PASS_DATA(boolean resetFlag, List<CombatPowerBuffEntry> entries) {
		this.rawPayload = null;
		this.resetFlag = resetFlag;
		this.entries = entries != null ? entries : Collections.emptyList();
	}

	public S_DAEVA_PASS_DATA(byte[] rawPayload) {
		this.rawPayload = rawPayload;
		this.resetFlag = true;
		this.entries = Collections.emptyList();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		if (rawPayload != null) {
			writeB(rawPayload);
			return;
		}
		writeC(resetFlag ? 1 : 0);
		writeH(entries.size());
		for (CombatPowerBuffEntry entry : entries) {
			writeD(entry.rankId());
			writeD(entry.rank());
			writeD(entry.classId());
			writeD(entry.buffId());
			String text = entry.ownerName() != null ? entry.ownerName() : "";
			if (text.length() > 25) {
				text = text.substring(0, 25);
			}
			writeS(text);
			writeC(entry.claimed() ? 1 : 0);
		}
	}
}
