package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x01AC (428) - S_COMBAT_POWER_TOP_USER_LIST (legacy name SM_MAP_ZONE_BOUNDS).
 * Game.dll 0x1808D5FE0 / helper 0x1808DA120:
 * [Q groupCount] + groupCount * ([D groupId][H userCount] + userCount * [D playerObjId]).
 *
 * @author Lost Academy Group
 */
public class SM_MAP_ZONE_BOUNDS extends AionServerPacket {

	public record TopUserGroup(int groupId, List<Integer> playerObjectIds) {
	}

	private final List<TopUserGroup> groups;

	public SM_MAP_ZONE_BOUNDS() {
		this(Collections.emptyList());
	}

	public SM_MAP_ZONE_BOUNDS(List<TopUserGroup> groups) {
		this.groups = groups != null ? groups : Collections.emptyList();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeQ(groups.size());
		for (TopUserGroup group : groups) {
			List<Integer> ids = group.playerObjectIds() != null ? group.playerObjectIds() : Collections.emptyList();
			writeD(group.groupId());
			writeH(ids.size());
			for (int objId : ids) {
				writeD(objId);
			}
		}
	}
}
