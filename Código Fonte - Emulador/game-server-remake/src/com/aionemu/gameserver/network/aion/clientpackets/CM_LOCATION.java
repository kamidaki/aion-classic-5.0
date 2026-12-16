package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.templates.world.WorldMapTemplate;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * Wire 0x011C (native 0x008E) - C_LOCATION (Game.dll 0x1804C5795, 0 bytes).
 * Handles /loc in-game, reporting the player's current map, coordinates, and heading.
 *
 * @author Lost Academy Group
 */
public class CM_LOCATION extends AionClientPacket {

	public CM_LOCATION(int opcode, Set<State> validStates) {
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
		if (player == null || player.getPosition() == null) {
			return;
		}
		WorldMapTemplate map = DataManager.WORLD_MAPS_DATA.getTemplate(player.getWorldId());
		String mapName = map != null && map.getName() != null ? map.getName() : String.valueOf(player.getWorldId());
		PacketSendUtility.sendMessage(player,
			String.format("Location: %s (%d) X=%.2f Y=%.2f Z=%.2f H=%d",
				mapName, player.getWorldId(), player.getX(), player.getY(), player.getZ(), player.getHeading() & 0xFF));
	}
}
