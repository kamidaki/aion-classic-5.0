package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x00B9 (185) - S_CLIENTSIDE_NPC_BLINK (Game.dll 0x1808BB560).
 * Teleports a client-side NPC and triggers client acknowledgment C_CLIENTSIDE_NPC_BLINK (0x015F).
 * Wire (17 bytes): [D npcObjectId][F x][F y][F z][C heading]
 *
 * @author Lost Academy Group
 */
public class SM_CLIENTSIDE_NPC_BLINK extends AionServerPacket {

	private final int npcObjectId;
	private final float x;
	private final float y;
	private final float z;
	private final byte heading;

	public SM_CLIENTSIDE_NPC_BLINK(Npc npc) {
		this(npc.getObjectId(), npc.getX(), npc.getY(), npc.getZ(), npc.getHeading());
	}

	public SM_CLIENTSIDE_NPC_BLINK(int npcObjectId, float x, float y, float z, byte heading) {
		this.npcObjectId = npcObjectId;
		this.x = x;
		this.y = y;
		this.z = z;
		this.heading = heading;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(npcObjectId);
		writeF(x);
		writeF(y);
		writeF(z);
		writeC(heading);
	}
}
