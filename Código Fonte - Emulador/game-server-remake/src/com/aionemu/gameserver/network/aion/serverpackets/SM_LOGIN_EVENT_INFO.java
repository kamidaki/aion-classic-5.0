package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x01AA (426) - S_LOGIN_EVENT_INFO (previously misnamed SM_COSMETIC_TITLE_INIT).
 * <p>
 * Wire layout proven in Game.dll (0x1808D0240, 0x180245602, 0x1802B01AE, REA ev_e62f8d76):
 * [C resetFlag][H count] + count * 34 bytes (0x22):
 * <ul>
 *   <li>+0x00 D eventId</li>
 *   <li>+0x04 C attendType (1=basic_w1..4=basic_w4, 5=pcbang)</li>
 *   <li>+0x05 D claimedDays</li>
 *   <li>+0x09 C canClaimToday (1=available today, 0=already claimed today)</li>
 *   <li>+0x0A D replenishAvailable</li>
 *   <li>+0x0E D inarowClaimedCount</li>
 *   <li>+0x12 Q startEpochSec</li>
 *   <li>+0x1A Q endEpochSec</li>
 * </ul>
 *
 * @author Lost Academy Group
 */
public class SM_LOGIN_EVENT_INFO extends AionServerPacket {

	public record Entry(
		int eventId,
		int attendType,
		int claimedDays,
		boolean canClaimToday,
		int replenishAvailable,
		int inarowClaimedCount,
		long startEpochSec,
		long endEpochSec
	) {
	}

	private final boolean resetFlag;
	private final List<Entry> entries;

	public SM_LOGIN_EVENT_INFO() {
		this(true, Collections.emptyList());
	}

	public SM_LOGIN_EVENT_INFO(boolean resetFlag, List<Entry> entries) {
		this.resetFlag = resetFlag;
		this.entries = entries == null ? Collections.emptyList() : List.copyOf(entries);
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeC(resetFlag ? 1 : 0);
		writeH(entries.size());
		for (Entry entry : entries) {
			writeD(entry.eventId());
			writeC(entry.attendType());
			writeD(entry.claimedDays());
			writeC(entry.canClaimToday() ? 1 : 0);
			writeD(entry.replenishAvailable());
			writeD(entry.inarowClaimedCount());
			writeQ(entry.startEpochSec());
			writeQ(entry.endEpochSec());
		}
	}
}
