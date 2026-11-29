package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.Set;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Minimal empty recipe list packet preserved for Classic 5.0 client login handshake compatibility.
 */
public class SM_RECIPE_LIST extends AionServerPacket {

	private final Set<Integer> recipeIds;

	public SM_RECIPE_LIST() {
		this(Collections.emptySet());
	}

	public SM_RECIPE_LIST(Set<Integer> recipeIds) {
		this.recipeIds = recipeIds == null ? Collections.emptySet() : recipeIds;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeH(recipeIds.size());
		for (int id : recipeIds) {
			writeD(id);
			writeC(0);
		}
	}
}
