package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collection;
import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * 0x14C (S_USER_STORY_BOOK_FINISHED_LIST_LOAD), livros completos do Book of Legends, no login antes do 0x14D.
 * <p>
 * Layout verificado no Game.dll (0x1808CB1B0..0x1808CB21E, REA ev_e62f8d76):
 * [D playerObjectId][H count] + count * 9 bytes ([D playerObjectId][D storybookId][C 1]).
 *
 * @author Lost Academy Group
 */
public class SM_STORYBOOK_FINISHED_LIST extends AionServerPacket {

	private final int playerObjectId;
	private final List<Integer> finishedStorybookIds;

	public SM_STORYBOOK_FINISHED_LIST(int playerObjectId) {
		this(playerObjectId, Collections.emptyList());
	}

	public SM_STORYBOOK_FINISHED_LIST(int playerObjectId, Collection<Integer> finishedStorybookIds) {
		this.playerObjectId = playerObjectId;
		this.finishedStorybookIds = finishedStorybookIds == null ? Collections.emptyList() : List.copyOf(finishedStorybookIds);
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(playerObjectId);
		writeH(finishedStorybookIds.size());
		for (int storybookId : finishedStorybookIds) {
			writeD(playerObjectId);
			writeD(storybookId);
			writeC(1);
		}
	}
}
