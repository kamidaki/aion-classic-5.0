package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_INSTANCE_INFO;

/**
 * Opcode wire 0x02D6 (nat 0x0054) - C_ACCOUNT_INSTANTDUNGEON (Game.dll 0x18018D854).
 * Payload: 0 bytes. Requests account-wide instance cooldown sync.
 *
 * @author Lost Academy Group
 */
public class CM_ACCOUNT_INSTANTDUNGEON extends AionClientPacket {

	public CM_ACCOUNT_INSTANTDUNGEON(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		// 0 bytes
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null) {
			sendPacket(new SM_INSTANCE_INFO((byte) 2, player));
		}
	}
}
