package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * @author Lost Academy Team & Durak
 */
public class SM_SKILL_CANCEL extends AionServerPacket {

	private Creature creature;
	private int skillId;

	public SM_SKILL_CANCEL(Creature creature, int skillId) {
		this.creature = creature;
		this.skillId = skillId;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(creature.getObjectId());
		writeH(skillId);
		writeH(0); // Classic 5.0 S_SKILL_CANCELED (Game.dll 0x1808AB880): 8 bytes [D objId][H skillId][H extra]
	}
}
