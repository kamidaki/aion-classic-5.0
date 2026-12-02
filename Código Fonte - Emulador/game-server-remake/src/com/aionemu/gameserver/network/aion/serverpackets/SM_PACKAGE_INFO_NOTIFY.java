package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.Map;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x0101 (257) - S_BM_PACK_LIST (Game.dll 0x1808C7520).
 * Lists active subscription/BM packs with remaining duration in seconds.
 * Wire (2 + 5*n bytes): [H count] + count * ([C packId][D remainingSeconds]).
 *
 * @author Lost Academy Team & Durak
 */
public class SM_PACKAGE_INFO_NOTIFY extends AionServerPacket {

	private final Map<Integer, Integer> packs;

	public SM_PACKAGE_INFO_NOTIFY() {
		this(Collections.emptyMap());
	}

	public SM_PACKAGE_INFO_NOTIFY(Map<Integer, Integer> packs) {
		this.packs = packs != null ? packs : Collections.emptyMap();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(packs.size());
		packs.forEach((packId, remainingSeconds) -> {
			writeC(packId);
			writeD(Math.max(0, remainingSeconds));
		});
	}

}
