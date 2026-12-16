package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.FriendList.Status;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;

/**
 * Wire 0x03DC (native 0x014E) - C_AWAY_STATE_REQUEST (Game.dll 0x18089A534).
 * Notifies the server when the client enters or leaves AFK/Away state.
 * Payload (5 bytes): [C isAway (0|1)][D idleSeconds]
 *
 * @author Lost Academy Group
 */
public class CM_AWAY_STATE extends AionClientPacket {

	private boolean away;
	private int idleSeconds;

	public CM_AWAY_STATE(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		away = getRemainingBytes() >= 1 && readUC() != 0;
		idleSeconds = getRemainingBytes() >= 4 ? readD() : 0;
		if (getRemainingBytes() > 0) {
			readB(getRemainingBytes());
		}
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player == null || player.getFriendList() == null) {
			return;
		}
		Status targetStatus = away ? Status.AWAY : Status.ONLINE;
		if (player.getFriendList().getStatus() != targetStatus) {
			player.getFriendList().setStatus(targetStatus, player.getCommonData());
		}
	}

	public boolean isAway() {
		return away;
	}

	public int getIdleSeconds() {
		return idleSeconds;
	}
}
