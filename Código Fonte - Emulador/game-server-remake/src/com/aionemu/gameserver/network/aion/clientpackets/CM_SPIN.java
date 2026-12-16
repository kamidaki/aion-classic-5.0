package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_HEADING_UPDATE;
import com.aionemu.gameserver.skillengine.effect.AbnormalState;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.world.World;

/**
 * Wire 0x0161 (native 0x0093) - C_SPIN (Game.dll 0x18091653D..0x180916598).
 * Sent when the player rotates their facing direction in place.
 * Payload (1 byte): [C heading] (0..119).
 *
 * @author Lost Academy Group
 */
public class CM_SPIN extends AionClientPacket {

	private byte heading;

	public CM_SPIN(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		if (getRemainingBytes() >= 1) {
			heading = (byte) (readUC() % 120);
		}
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player == null || !player.isSpawned() || player.isDead()
			|| player.getEffectController().isUnderFear() || player.getEffectController().isConfused()
			|| player.getEffectController().isInAnyAbnormalState(AbnormalState.CANT_MOVE_STATE)) {
			return;
		}
		if (player.getHeading() == heading) {
			return;
		}
		World.getInstance().updatePosition(player, player.getX(), player.getY(), player.getZ(), heading);
		PacketSendUtility.broadcastToSightedPlayers(player, new SM_HEADING_UPDATE(player));
	}
}
