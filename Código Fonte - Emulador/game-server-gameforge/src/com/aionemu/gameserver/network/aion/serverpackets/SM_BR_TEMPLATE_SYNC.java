package com.aionemu.gameserver.network.aion.serverpackets;

import java.nio.charset.StandardCharsets;
import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.services.sync.ClientTemplateSyncService.BonusAttrEntry;
import com.aionemu.gameserver.services.sync.ClientTemplateSyncService.ItemSyncEntry;
import com.aionemu.gameserver.services.sync.ClientTemplateSyncService.StringOverrideEntry;

/**
 * Unified server packet (dec 0x1E3, wire 0x273) intercepted by version.dll to sync
 * localized ENG/BRA item & NPC names and authoritative server XML stats into client memory.
 *
 * @author Lost Academy Group
 */
public class SM_BR_TEMPLATE_SYNC extends AionServerPacket {

	private final int flags;
	private final List<ItemSyncEntry> items;
	private final List<StringOverrideEntry> stringOverrides;

	public SM_BR_TEMPLATE_SYNC(int flags, List<ItemSyncEntry> items, List<StringOverrideEntry> stringOverrides) {
		this.flags = flags;
		this.items = items == null ? Collections.emptyList() : items;
		this.stringOverrides = stringOverrides == null ? Collections.emptyList() : stringOverrides;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeC(flags);
		writeH(items.size());
		for (ItemSyncEntry it : items) {
			writeD(it.itemId());
			writeD(it.nameId());
			writeC(it.level());
			writeH(it.minDamage());
			writeH(it.maxDamage());
			writeH(it.attackRange());
			writeH(it.attackDelay());
			writeH(it.hitAccuracy());
			writeH(it.critical());
			writeH(it.parry());
			writeH(it.dodge());
			writeH(it.magicalSkillBoost());
			writeH(it.magicalSkillBoostResist());
			writeH(it.magicalHitAccuracy());
			writeH(it.criticalDamageBoost());
			writeH(it.magicalCritical());
			writeH(it.physicalCritical());
			writeH(it.block());
			writeH(it.physicalDefend());
			writeH(it.magicalResist());
			writeC(it.damageReduce());

			List<BonusAttrEntry> bonuses = it.bonusAttrs();
			int bCount = bonuses == null ? 0 : Math.min(12, bonuses.size());
			writeC(bCount);
			for (int i = 0; i < bCount; i++) {
				BonusAttrEntry b = bonuses.get(i);
				writeC(b.clientStatId());
				writeH(b.encodedValue());
			}

			writeUtf8Short(it.localizedName(), 160);
		}

		writeH(stringOverrides.size());
		for (StringOverrideEntry s : stringOverrides) {
			writeD(s.stringId());
			writeUtf8Short(s.text(), 200);
		}
	}

	private void writeUtf8Short(String text, int maxBytes) {
		if (text == null || text.isEmpty()) {
			writeH(0);
			return;
		}
		byte[] bytes = text.getBytes(StandardCharsets.UTF_8);
		int len = Math.min(bytes.length, maxBytes);
		writeH(len);
		if (len == bytes.length) {
			writeB(bytes);
		} else {
			byte[] copy = new byte[len];
			System.arraycopy(bytes, 0, copy, 0, len);
			writeB(copy);
		}
	}
}
