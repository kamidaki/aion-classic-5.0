package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.world.World;

/**
 * Wire 0x0160 (native 0x0092) - C_REJECT_RESURRECT_BY_OTHER (Game.dll 0x1809F5160, 0 bytes).
 * Sent when a dead player declines a resurrection offer from another player (SM_RESURRECT).
 *
 * @author Lost Academy Team & Durak
 */
public class CM_REJECT_REVIVE extends AionClientPacket {

	public CM_REJECT_REVIVE(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		if (getRemainingBytes() > 0) {
			readB(getRemainingBytes());
		}
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player == null || !player.getResStatus()) {
			return;
		}
		int resurrectorId = player.getResurrectorObjectId();
		player.setPlayerResActivate(false);
		player.setResurrectionSkill(0);
		player.setResurrectorObjectId(0);
		player.unsetResPosState();
		if (resurrectorId != 0 && resurrectorId != player.getObjectId()) {
			Player resurrector = World.getInstance().getPlayer(resurrectorId);
			if (resurrector != null && resurrector.isOnline()) {
				PacketSendUtility.sendMessage(resurrector, player.getName() + " declined your resurrection offer.");
			}
		}
	}
}
