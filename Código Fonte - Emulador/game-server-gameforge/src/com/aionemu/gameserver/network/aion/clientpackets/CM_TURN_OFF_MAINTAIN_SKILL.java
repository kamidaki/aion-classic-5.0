package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;

/**
 * Wire 0x00C6 (native 0x0024) - C_TURN_OFF_MAINTAIN_SKILL (Game.dll 0x18081C5BA..0x18081C64F).
 * Sent when the player cancels an active maintain skill from their skill bar.
 * Payload (1 byte): [C listIndex] (0-based index matching S_ADD_MAINTAIN_SKILL insertion order).
 *
 * @author Lost Academy Group
 */
public class CM_TURN_OFF_MAINTAIN_SKILL extends AionClientPacket {

	private int index;

	public CM_TURN_OFF_MAINTAIN_SKILL(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		if (getRemainingBytes() >= 1) {
			index = readUC();
		} else {
			index = -1;
		}
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player == null || index < 0) {
			return;
		}
		player.getEffectController().cancelMaintainEffectByIndex(index);
	}
}
