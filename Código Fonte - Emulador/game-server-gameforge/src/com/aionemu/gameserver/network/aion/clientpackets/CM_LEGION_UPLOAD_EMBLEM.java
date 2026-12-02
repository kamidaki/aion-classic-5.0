package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.services.LegionService;

/**
 * @author Lost Academy Team & Durak
 */
public class CM_LEGION_UPLOAD_EMBLEM extends AionClientPacket {

	/** Emblem related information **/
	private int size;
	private byte[] data;

	/**
	 * @param opcode
	 */
	public CM_LEGION_UPLOAD_EMBLEM(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	private static final int MAX_CHUNK_SIZE = 65536;

	@Override
	protected void readImpl() {
		size = readD();
		if (size <= 0 || size > MAX_CHUNK_SIZE || size > getRemainingBytes()) {
			size = 0;
			data = null;
			if (getRemainingBytes() > 0) {
				readB(getRemainingBytes());
			}
			return;
		}
		data = readB(size);
	}

	@Override
	protected void runImpl() {
		Player activePlayer = getConnection().getActivePlayer();
		if (activePlayer == null || activePlayer.getLegion() == null)
			return;

		if (data != null && data.length > 0 && size == data.length) {
			LegionService.getInstance().uploadEmblemData(activePlayer, size, data);
		}
	}
}
