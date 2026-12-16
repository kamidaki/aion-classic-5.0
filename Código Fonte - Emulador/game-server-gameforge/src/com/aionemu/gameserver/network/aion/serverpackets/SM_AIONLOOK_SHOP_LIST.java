package com.aionemu.gameserver.network.aion.serverpackets;

import java.nio.charset.StandardCharsets;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.services.shop.AionLookGoods;

/**
 * Unified server packet (opcode 0x1E2, wire 0x272) intercepted by version.dll
 * to populate the native Classic 5.0 AION Look (SHIFT+R -> SHOP) catalog from static_data.
 *
 * @author Lost Academy Group
 */
public class SM_AIONLOOK_SHOP_LIST extends AionServerPacket {

	private final int chunkIndex;
	private final int totalChunks;
	private final int capabilityFlags;
	private final int rotationEndEpochSec;
	private final List<AionLookGoods> items;

	public SM_AIONLOOK_SHOP_LIST(int chunkIndex, int totalChunks, int capabilityFlags,
			int rotationEndEpochSec, List<AionLookGoods> items) {
		this.chunkIndex = chunkIndex;
		this.totalChunks = totalChunks;
		this.capabilityFlags = capabilityFlags;
		this.rotationEndEpochSec = rotationEndEpochSec;
		this.items = items;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		boolean english = con == null || con.isEnglishClient();
		writeC(chunkIndex);
		writeC(totalChunks);
		writeC(capabilityFlags);
		writeD(rotationEndEpochSec);
		writeH(items.size());
		for (AionLookGoods g : items) {
			writeD(g.getId());
			writeD(g.getItemId());
			writeD(g.getItemCount());
			writeD(g.getPrice());
			writeC(g.getCategory());
			writeC(g.getLabel());
			String localizedName = g.resolveLocalizedName(english);
			byte[] nameBytes = localizedName.getBytes(StandardCharsets.UTF_8);
			int len = Math.min(nameBytes.length, 120);
			writeH(len);
			if (len > 0) {
				if (len == nameBytes.length) {
					writeB(nameBytes);
				} else {
					byte[] truncated = new byte[len];
					System.arraycopy(nameBytes, 0, truncated, 0, len);
					writeB(truncated);
				}
			}
		}
	}
}
