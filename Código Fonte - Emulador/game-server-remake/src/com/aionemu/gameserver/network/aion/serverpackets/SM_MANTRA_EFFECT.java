package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * @author Lost Academy Team & Durak
 */
public class SM_MANTRA_EFFECT extends AionServerPacket {

	private final int type;
	private final Creature effector;
	private final int subEffectId;
	private final int extra;

	public SM_MANTRA_EFFECT(Creature effector, int subEffectId) {
		this(0, effector, subEffectId, 0);
	}

	public SM_MANTRA_EFFECT(int type, Creature effector, int subEffectId, int extra) {
		this.type = type;
		this.effector = effector;
		this.subEffectId = subEffectId;
		this.extra = extra;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		// Classic 5.0 S_SKILL_ACTIVATED (Game.dll 0x1808ADD10): 12 bytes [D type(0|1)][D effectorId][H subEffectId][H extra]
		writeD(type);
		writeD(effector.getObjectId());
		writeH(subEffectId);
		writeH(extra);
	}
}
