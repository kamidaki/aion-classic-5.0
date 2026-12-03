package com.aionemu.gameserver.model.team.league.events;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.team.alliance.PlayerAlliance;
import com.aionemu.gameserver.model.team.common.events.ChangeLeaderEvent;
import com.aionemu.gameserver.model.team.league.League;
import com.aionemu.gameserver.model.team.league.LeagueMember;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ALLIANCE_INFO;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * @author Lost Academy Team & Durak
 */
public class LeagueChangeLeaderEvent extends ChangeLeaderEvent<PlayerAlliance> {

	private League league;

	public LeagueChangeLeaderEvent(PlayerAlliance team, Player eventPlayer) {
		super(team, eventPlayer);
		league = team.getLeague();
	}

	@Override
	protected void changeLeaderTo(final Player player) {
		if (league == null || player == null || player.getPlayerAlliance() == null)
			return;
		int obj = player.getPlayerAlliance().getObjectId();
		final LeagueMember leagueMember = league.getMember(obj);
		final LeagueMember previousLeaderMember = league.getMember(team.getObjectId());
		if (leagueMember == null || previousLeaderMember == null)
			return;
		final String oldLeaderName = team.getLeaderObject() != null ? team.getLeaderObject().getName() : "";
		final int position = leagueMember.getLeaguePosition();
		leagueMember.setLeaguePosition(0);
		league.changeLeader(leagueMember);
		previousLeaderMember.setLeaguePosition(position);
		league.forEach(alliance -> alliance.forEach(member -> {
			if (member == null || member.getPlayerAlliance() == null)
				return;
			PacketSendUtility.sendPacket(member, new SM_ALLIANCE_INFO(member.getPlayerAlliance()));
			if (alliance.equals(team)) {
				PacketSendUtility.sendPacket(member, SM_SYSTEM_MESSAGE.STR_UNION_CHANGE_FORCE_NUMBER_ME(position));
			} else if (alliance.equals(leagueMember.getObject())) {
				PacketSendUtility.sendPacket(member, SM_SYSTEM_MESSAGE.STR_UNION_CHANGE_FORCE_NUMBER_ME(0));
			} else {
				PacketSendUtility.sendPacket(member, SM_SYSTEM_MESSAGE.STR_UNION_CHANGE_FORCE_NUMBER_HIM(player.getName(), 0));
			}
			PacketSendUtility.sendPacket(member, SM_SYSTEM_MESSAGE.STR_UNION_CHANGE_LEADER(oldLeaderName, player.getName()));
		}));
	}

	@Override
	public void handleEvent() {
		if (league == null || eventPlayer == null || !eventPlayer.isInLeague() || eventPlayer.getPlayerAlliance() == null
			|| eventPlayer.getPlayerAlliance().getLeaderObject() == null
			|| !eventPlayer.getPlayerAlliance().getLeaderObject().equals(eventPlayer)) {
			return;
		}

		changeLeaderTo(eventPlayer);
	}

}
