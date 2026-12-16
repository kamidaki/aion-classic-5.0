package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.PetitionService;

/**
 * Wire 0x0098 (native 0x001A) - C_PETITION (Game.dll 0x180784970).
 * Submits, queries, or cancels a GM support petition.
 * Payload: [C action][C subType][S title][S content]
 *
 * @author Lost Academy Group
 */
public class CM_PETITION extends AionClientPacket {

	private boolean hasPayload;
	private int action;
	private int subType;
	private String title;
	private String content;

	public CM_PETITION(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		hasPayload = getRemainingBytes() >= 1;
		if (!hasPayload) {
			action = -1;
			subType = 0;
			title = "";
			content = "";
			return;
		}
		action = readUC();
		subType = getRemainingBytes() >= 1 ? readUC() : 0;
		title = getRemainingBytes() >= 2 ? readS() : "";
		content = getRemainingBytes() >= 2 ? readS() : "";
		if (getRemainingBytes() > 0) {
			readB(getRemainingBytes());
		}
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player == null || !hasPayload) {
			return;
		}
		PetitionService.getInstance().handlePetition(player, action, subType, title, content);
	}
}
