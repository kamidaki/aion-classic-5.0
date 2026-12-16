package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collection;
import java.util.Collections;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.services.LegionBuffService.BuffNode;

/**
 * Opcode 0x015E (350) - S_GUILD_OPENED_BUFF_TREE_INFO (legacy name SM_LEGION_TERRITORY_INFO).
 * Game.dll 0x1808B52A0 / helper 0x1808D9040: [D activeTreeId][H count] + count * ([D treeId][D buffId][D state][D param]).
 *
 * @author Lost Academy Group
 */
public class SM_LEGION_TERRITORY_INFO extends AionServerPacket {

	private final int activeTreeId;
	private final Collection<BuffNode> openedNodes;

	public SM_LEGION_TERRITORY_INFO() {
		this(0, Collections.emptyList());
	}

	public SM_LEGION_TERRITORY_INFO(int activeTreeId, Collection<BuffNode> openedNodes) {
		this.activeTreeId = activeTreeId;
		this.openedNodes = openedNodes != null ? openedNodes : Collections.emptyList();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(activeTreeId);
		writeH(openedNodes.size());
		for (BuffNode node : openedNodes) {
			writeD(node.treeId());
			writeD(node.buffId());
			writeD(node.state());
			writeD(node.param());
		}
	}
}
