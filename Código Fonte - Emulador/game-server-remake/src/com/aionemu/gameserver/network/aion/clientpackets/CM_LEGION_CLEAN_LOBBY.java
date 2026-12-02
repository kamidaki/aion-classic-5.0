package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LEGION_CLEAN_LOBBY;

/**
 * Opcode wire 0x01E9 (nat 0x010B) - C_CLEAN_GUILD_IN_LOBBY (Game.dll 0x180895BC0).
 * Payload: [D legionId][D unk][C mode][D targetId][S text].
 */
public class CM_LEGION_CLEAN_LOBBY extends AionClientPacket {

	private int legionId;
	@SuppressWarnings("unused")
	private int unk;
	private int mode;
	@SuppressWarnings("unused")
	private int targetId;
	@SuppressWarnings("unused")
	private String text;

	public CM_LEGION_CLEAN_LOBBY(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		legionId = readD();
		unk = readD();
		mode = readUC();
		targetId = readD();
		text = getRemainingBytes() >= 2 ? readS() : "";
	}

	@Override
	protected void runImpl() {
		sendPacket(new SM_LEGION_CLEAN_LOBBY(mode, 1, legionId));
	}
}
