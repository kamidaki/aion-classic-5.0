package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.templates.spawns.SpawnSearchResult;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SHOW_NPC_ON_MAP;

/**
 * Wire 0x00E9 (native 0x000B) - C_FIND_NPC_POS (Game.dll 0x1808DCE80).
 * Handles client /where NPC lookup and quest NPC map-pin requests, replying with S_FIND_NPC_POS_RESULT (0x0058).
 * Payload (4 bytes): [D npcTemplateId]
 *
 * @author Lost Academy Group
 */
public class CM_FIND_NPC_POS extends AionClientPacket {

	private int npcId;

	public CM_FIND_NPC_POS(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		npcId = getRemainingBytes() >= 4 ? readD() : 0;
	}

	@Override
	protected void runImpl() {
		Player player = getConnection().getActivePlayer();
		if (player == null || npcId <= 0) {
			return;
		}
		SpawnSearchResult result = DataManager.SPAWNS_DATA.getFirstSpawnByNpcId(player.getWorldId(), npcId);
		if (result == null) {
			result = DataManager.SPAWNS_DATA.getFirstSpawnByNpcId(0, npcId);
		}
		if (result != null && result.getSpot() != null) {
			sendPacket(new SM_SHOW_NPC_ON_MAP(player, npcId, result.getWorldId(),
				result.getSpot().getX(), result.getSpot().getY(), result.getSpot().getZ()));
		}
	}
}
