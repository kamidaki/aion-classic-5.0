package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * 0x14E (S_USER_STORY_BOOK_UPDATE_RESULT), resposta ao registro no Book of Legends (C 0xE4), depois dos 0x1C/0x1D dos fragmentos gastos:
 * [D jogador][D livro][C finished][H n][n x (D livro, D item, D quantidade)], só com os itens registrados agora.
 * <p>
 * Layout verificado no Game.dll (0x1808CB520, offset +8 = finished flag, 1 dispara conclusão na UI).
 *
 * @author Lost Academy Group
 */
public class SM_STORYBOOK_UPDATE extends AionServerPacket {

	public record Entry(int itemId, long count) {
	}

	private final int playerObjectId;
	private final int storybookId;
	private final boolean finished;
	private final List<Entry> entries;

	public SM_STORYBOOK_UPDATE(int playerObjectId, int storybookId, List<Entry> entries) {
		this(playerObjectId, storybookId, false, entries);
	}

	public SM_STORYBOOK_UPDATE(int playerObjectId, int storybookId, boolean finished, List<Entry> entries) {
		this.playerObjectId = playerObjectId;
		this.storybookId = storybookId;
		this.finished = finished;
		this.entries = List.copyOf(entries);
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(playerObjectId);
		writeD(storybookId);
		writeC(finished ? 1 : 0);
		writeH(entries.size());
		for (Entry entry : entries) {
			writeD(storybookId);
			writeD(entry.itemId());
			writeD((int) entry.count());
		}
	}
}
