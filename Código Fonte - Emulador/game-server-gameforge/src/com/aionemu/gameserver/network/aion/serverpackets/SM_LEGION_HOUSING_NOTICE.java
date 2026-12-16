package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collections;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Opcode 0x013A (314) - S_RANKING_BADGE_LIST (legacy name SM_LEGION_HOUSING_NOTICE).
 * Game.dll 0x1808CAF90: [D activeBadgeId][H count] + count * ([D badgeId][D param1][D expireTime]).
 *
 * @author Lost Academy Group
 */
public class SM_LEGION_HOUSING_NOTICE extends AionServerPacket {

	public record BadgeEntry(int badgeId, int param1, int expireTime) {
	}

	private final int activeBadgeId;
	private final List<BadgeEntry> badges;

	public SM_LEGION_HOUSING_NOTICE() {
		this(0, Collections.emptyList());
	}

	public SM_LEGION_HOUSING_NOTICE(int activeBadgeId, List<BadgeEntry> badges) {
		this.activeBadgeId = activeBadgeId;
		this.badges = badges != null ? badges : Collections.emptyList();
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(activeBadgeId);
		writeH(badges.size());
		for (BadgeEntry badge : badges) {
			writeD(badge.badgeId());
			writeD(badge.param1());
			writeD(badge.expireTime());
		}
	}
}
