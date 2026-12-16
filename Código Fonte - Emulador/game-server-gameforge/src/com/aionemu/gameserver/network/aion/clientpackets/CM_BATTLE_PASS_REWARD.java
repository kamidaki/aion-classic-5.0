package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.player.BattlePassService;

/**
 * CM_BATTLE_PASS_REWARD (wire 0x018F, Game.dll 0x895290):
 * [D seasonId][C getAllFlag][D level][D track]
 *
 * @author Lost Academy Group
 */
public class CM_BATTLE_PASS_REWARD extends AionClientPacket {

	private int seasonId;
	private int getAll;
	private int targetLevel;
	@SuppressWarnings("unused")
	private int track;

	public CM_BATTLE_PASS_REWARD(int opcode, State state, State... restStates) {
		super(opcode, state, restStates);
	}

	public CM_BATTLE_PASS_REWARD(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		this.seasonId = readD();
		this.getAll = readUC();
		this.targetLevel = readD();
		this.track = readD();
	}

	@Override
	protected void runImpl() {
		final Player player = getConnection().getActivePlayer();
		if (player == null || !player.isSpawned()) {
			return;
		}
		BattlePassService.getInstance().onGetReward(player, this.seasonId, this.getAll != 0, this.targetLevel);
	}
}
