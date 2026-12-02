package com.aionemu.gameserver.model.team.league.events;

import java.util.function.Consumer;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.team.TeamEvent;
import com.aionemu.gameserver.model.team.alliance.PlayerAlliance;
import com.aionemu.gameserver.model.team.league.League;
import com.aionemu.gameserver.model.team.league.LeagueService;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ALLIANCE_INFO;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.utils.PacketSendUtility;

/**
 * @author Lost Academy Team & Durak
 */
public class LeagueLeftEvent implements TeamEvent, Consumer<PlayerAlliance> {

	private final League league;
	private final PlayerAlliance alliance;
	private final LeaveReson reason;

	public static enum LeaveReson {
		LEAVE,
		EXPEL,
		DISBAND;
	}

	public LeagueLeftEvent(League league, PlayerAlliance alliance) {
		this(league, alliance, LeaveReson.LEAVE);
	}

	public LeagueLeftEvent(League league, PlayerAlliance alliance, LeaveReson reason) {
		this.league = league;
		this.alliance = alliance;
		this.reason = reason;
	}

	@Override
	public boolean checkCondition() {
		return league.hasMember(alliance.getTeamId());
	}

	@Override
	public void handleEvent() {
		league.removeMember(alliance.getTeamId());
		Player newLeader = league.reorganize();
		league.forEach(this);

		if (newLeader != null) {
			league.sendPackets(SM_SYSTEM_MESSAGE.STR_UNION_CHANGE_LEADER_TIMEOUT(newLeader.getName()));
		}

		String allianceLeaderName = alliance.getLeader() != null && alliance.getLeaderObject() != null ? alliance.getLeaderObject().getName() : "";
		switch (reason) {
			case LEAVE:
				alliance.sendPackets(new SM_ALLIANCE_INFO(alliance, SM_ALLIANCE_INFO.LEAGUE_LEFT_ME, allianceLeaderName));
				checkDisband();
				break;
			case EXPEL: {
				String leagueLeaderName = league.getLeader() != null && league.getLeaderObject() != null && league.getLeaderObject().getLeader() != null
					? league.getLeaderObject().getLeader().getName() : "";
				alliance.sendPackets(new SM_ALLIANCE_INFO(alliance, SM_ALLIANCE_INFO.LEAGUE_EXPELLED, leagueLeaderName));
				checkDisband();
				break;
			}
			case DISBAND:
				alliance.sendPackets(new SM_ALLIANCE_INFO(alliance, SM_ALLIANCE_INFO.LEAGUE_DISPERSED, ""));
				break;
		}
	}

	private void checkDisband() {
		if (league.shouldDisband()) {
			LeagueService.disband(league);
		}
	}

	@Override
	public void accept(PlayerAlliance leagueAlliance) {
		String allianceLeaderName = alliance.getLeader() != null ? alliance.getLeader().getName() : "";
		leagueAlliance.forEach(member -> {
			switch (reason) {
				case LEAVE:
					PacketSendUtility.sendPacket(member,
						new SM_ALLIANCE_INFO(leagueAlliance, SM_ALLIANCE_INFO.LEAGUE_LEFT_HIM, allianceLeaderName));
					break;
				case EXPEL:
					PacketSendUtility.sendPacket(member, new SM_ALLIANCE_INFO(leagueAlliance, SM_ALLIANCE_INFO.LEAGUE_EXPEL, allianceLeaderName));
					break;
				default:
					break;
			}
		});
	}

}
