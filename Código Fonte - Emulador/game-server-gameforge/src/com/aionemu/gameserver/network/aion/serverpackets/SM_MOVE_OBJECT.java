package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.model.gameobjects.VisibleObject;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x0038 (56) - S_MOVE_OBJECT (Game.dll 0x1808A0174).
 * Relocates a visible world object to target coordinates and heading.
 * Wire (17 bytes): [D objectId][F x][F y][F z][C (heading & 0x7F) | (instant ? 0x80 : 0)]
 *
 * @author Lost Academy Group
 */
public class SM_MOVE_OBJECT extends AionServerPacket {

	private final int objectId;
	private final float x;
	private final float y;
	private final float z;
	private final byte heading;
	private final boolean instant;

	public SM_MOVE_OBJECT(VisibleObject object, boolean instant) {
		this(object.getObjectId(), object.getX(), object.getY(), object.getZ(), object.getHeading(), instant);
	}

	public SM_MOVE_OBJECT(int objectId, float x, float y, float z, byte heading, boolean instant) {
		this.objectId = objectId;
		this.x = x;
		this.y = y;
		this.z = z;
		this.heading = heading;
		this.instant = instant;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(objectId);
		writeF(x);
		writeF(y);
		writeF(z);
		writeC((heading & 0x7F) | (instant ? 0x80 : 0));
	}
}
