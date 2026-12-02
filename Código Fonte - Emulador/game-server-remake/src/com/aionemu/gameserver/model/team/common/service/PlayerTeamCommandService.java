package com.aionemu.gameserver.model.team.common.service;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.team.TeamMember;
import com.aionemu.gameserver.model.team.TemporaryPlayerTeam;
import com.aionemu.gameserver.model.team.alliance.PlayerAlliance;
import com.aionemu.gameserver.model.team.alliance.PlayerAllianceService;
import com.aionemu.gameserver.model.team.alliance.events.AssignViceCaptainEvent.AssignType;
import com.aionemu.gameserver.model.team.common.events.TeamCommand;
import com.aionemu.gameserver.model.team.group.PlayerGroup;
import com.aionemu.gameserver.model.team.group.PlayerGroupService;
import com.aionemu.gameserver.model.team.league.League;
import com.aionemu.gameserver.model.team.league.LeagueMember;
import com.aionemu.gameserver.model.team.league.LeagueService;

/**
 * @author Lost Academy Team & Durak
 */
public class PlayerTeamCommandService {

	public static void executeCommand(Player player, TeamCommand command, int memberObjId) {
		TemporaryPlayerTeam<? extends TeamMember<Player>> team = player.getCurrentTeam();
		if (team == null) // team might have been disbanded or player can have been kicked out of his team by the time the packet arrived
			return;
		switch (command) {
			case GROUP_BAN_MEMBER: {
				Player target = findMember(team, player, memberObjId);
				if (target != null)
					PlayerGroupService.banPlayer(target, player);
				break;
			}
			case GROUP_SET_LEADER: {
				if (team instanceof PlayerGroup && team.isLeader(player)) {
					Player target = findMember(team, player, memberObjId);
					if (target != null && !target.equals(player))
						PlayerGroupService.changeLeader(target);
				}
				break;
			}
			case GROUP_REMOVE_MEMBER: {
				Player target = findMember(team, player, memberObjId);
				if (target != null && (target.equals(player) || (team.isLeader(player) && !target.isOnline()))) {
					PlayerGroupService.removePlayer(target);
				}
				break;
			}
			case GROUP_START_MENTORING:
				PlayerGroupService.startMentoring(player);
				break;
			case GROUP_END_MENTORING:
				PlayerGroupService.stopMentoring(player);
				break;
			case ALLIANCE_LEAVE:
				PlayerAllianceService.removePlayer(player);
				break;
			case ALLIANCE_BAN_MEMBER: {
				Player target = findMember(team, player, memberObjId);
				if (target != null)
					PlayerAllianceService.banPlayer(target, player);
				break;
			}
			case ALLIANCE_SET_CAPTAIN: {
				if (team instanceof PlayerAlliance && team.isLeader(player)) {
					Player target = findMember(team, player, memberObjId);
					if (target != null && !target.equals(player))
						PlayerAllianceService.changeLeader(target);
				}
				break;
			}
			case ALLIANCE_CHECKREADY_CANCEL:
			case ALLIANCE_CHECKREADY_START:
			case ALLIANCE_CHECKREADY_AUTOCANCEL:
			case ALLIANCE_CHECKREADY_NOTREADY:
			case ALLIANCE_CHECKREADY_READY:
				PlayerAllianceService.checkReady(player, command);
				break;
			case ALLIANCE_SET_VICECAPTAIN: {
				if (team instanceof PlayerAlliance && team.isLeader(player)) {
					Player target = findMember(team, player, memberObjId);
					if (target != null && !target.equals(player))
						PlayerAllianceService.changeViceCaptain(target, AssignType.PROMOTE);
				}
				break;
			}
			case ALLIANCE_UNSET_VICECAPTAIN: {
				if (team instanceof PlayerAlliance && team.isLeader(player)) {
					Player target = findMember(team, player, memberObjId);
					if (target != null && !target.equals(player))
						PlayerAllianceService.changeViceCaptain(target, AssignType.DEMOTE);
				}
				break;
			}
			case LEAGUE_LEAVE: {
				PlayerAlliance pa = player.getPlayerAlliance();
				if (pa != null && pa.isInLeague() && pa.isLeader(player))
					LeagueService.removeAlliance(pa);
				break;
			}
			case LEAGUE_EXPEL: {
				LeagueMember target = findLeagueAlliance(team, memberObjId);
				if (target != null && team instanceof PlayerAlliance pa && pa.isLeader(player) && pa.getLeague() != null && pa.getLeague().isLeader(pa))
					LeagueService.expelAlliance(target, player);
				break;
			}
			case LEAGUE_SET_LEADER: {
				LeagueMember target = findLeagueAlliance(team, memberObjId);
				if (target != null && team instanceof PlayerAlliance pa && pa.isLeader(player) && pa.getLeague() != null && pa.getLeague().isLeader(pa)) {
					PlayerAlliance leagueAlliance = target.getObject();
					if (leagueAlliance != null && leagueAlliance.getLeader() != null)
						LeagueService.setLeader(player, leagueAlliance.getLeaderObject());
				}
				break;
			}
			default:
				break;
		}
	}

	private static LeagueMember findLeagueAlliance(TemporaryPlayerTeam<? extends TeamMember<Player>> team, int leagueAllianceId) {
		League league = team instanceof PlayerAlliance ? ((PlayerAlliance) team).getLeague() : null;
		return league == null ? null : league.getMember(leagueAllianceId);
	}

	private static Player findMember(TemporaryPlayerTeam<? extends TeamMember<Player>> team, Player player, int memberObjId) {
		if (memberObjId == 0)
			return player;
		TeamMember<Player> member = team.getMember(memberObjId);
		return member == null ? null : member.getObject();
	}
}
