package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * @author Lost Academy Team & Durak
 */
public class SM_RENAME extends AionServerPacket {

	private final int playerId;
	private final String oldName;
	private final String newName;

	public SM_RENAME(Player player, String oldName) {
		this.playerId = player.getObjectId();
		this.oldName = oldName;
		this.newName = player.getName();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(0);
		writeD(0);
		writeD(playerId);
		writeS(oldName);
		writeS(newName);
	}
}
