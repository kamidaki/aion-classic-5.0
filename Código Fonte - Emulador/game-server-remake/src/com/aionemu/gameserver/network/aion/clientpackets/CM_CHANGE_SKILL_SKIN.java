package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.SkillSkinService;

/**
 * Opcode wire 0x03DD (nat 0x014D) - C_CHANGE_SKILL_SKIN (Game.dll 0x18078F440).
 * Payload: [H skillId][H skinId] (4 bytes).
 *
 * @author Lost Academy Group
 */
public class CM_CHANGE_SKILL_SKIN extends AionClientPacket {

	private int skillId;
	private int skinId;

	public CM_CHANGE_SKILL_SKIN(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		skillId = readUH();
		skinId = readUH();
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player != null) {
			SkillSkinService.getInstance().changeSkillSkin(player, skillId, skinId);
		}
	}
}
