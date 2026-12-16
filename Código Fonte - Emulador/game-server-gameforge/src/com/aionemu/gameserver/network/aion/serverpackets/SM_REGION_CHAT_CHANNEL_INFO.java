package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.services.SkillSkinService.SkillSkinEntry;

/**
 * Opcode 0x01BA (442) - S_ADD_SKILL_SKIN (legacy name SM_REGION_CHAT_CHANNEL_INFO).
 * Game.dll 0x1808D0CC0: [C clearFlag][H count] + count * ([H skinId][D remainingSeconds][C isEquipped]).
 * Default constructor writes [C 1][H 0] (3 bytes: 01 00 00) matching Classic 5.0 enter-world warmup.
 *
 * @author Lost Academy Group
 */
public class SM_REGION_CHAT_CHANNEL_INFO extends AionServerPacket {

	private final boolean clearFlag;
	private final List<SkillSkinEntry> skins;

	public SM_REGION_CHAT_CHANNEL_INFO() {
		this(true, Collections.emptyList());
	}

	public SM_REGION_CHAT_CHANNEL_INFO(boolean clearFlag, List<SkillSkinEntry> skins) {
		this.clearFlag = clearFlag;
		this.skins = skins != null ? skins : Collections.emptyList();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeC(clearFlag ? 1 : 0);
		writeH(skins.size());
		for (SkillSkinEntry skin : skins) {
			writeH(skin.skinId());
			writeD(skin.remainingSeconds());
			writeC(skin.equipped() ? 1 : 0);
		}
	}
}
