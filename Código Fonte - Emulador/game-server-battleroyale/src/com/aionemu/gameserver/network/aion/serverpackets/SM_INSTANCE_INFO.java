package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Arrays;
import java.util.Collection;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Conventional instance cooltime data is removed in Battle Royale GameServer;
 * emits a valid empty Classic 5.0 instance-info packet for client login/team compatibility.
 *
 * @author Lost Academy Team & Durak
 */
public class SM_INSTANCE_INFO extends AionServerPacket {

	private final byte updateType;
	private final Collection<Player> players;

	public SM_INSTANCE_INFO(byte updateType, Player player, Integer... instanceId) {
		this(updateType, Arrays.asList(player), instanceId);
	}

	public SM_INSTANCE_INFO(byte updateType, Collection<Player> players, Integer... instanceId) {
		this.updateType = updateType;
		this.players = players;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		// 5.0 Classic header: 9 bytes (wire verified against packet [098])
		writeC(updateType);
		writeC(0);
		writeD(0);
		writeC(1);
		writeH(players.size());

		for (Player player : players) {
			writeD(player.getObjectId());
			writeH(0); // 0 conventional instance cooltimes
			writeS(player.getName());
		}
	}
}
