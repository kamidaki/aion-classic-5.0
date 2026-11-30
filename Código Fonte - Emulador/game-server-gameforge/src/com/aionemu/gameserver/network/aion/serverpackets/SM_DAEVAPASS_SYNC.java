package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.List;

import com.aionemu.gameserver.dao.DaevaPassDAO.MissionDef;
import com.aionemu.gameserver.dao.DaevaPassDAO.RewardDef;
import com.aionemu.gameserver.dao.DaevaPassDAO.SeasonDef;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Custom server packet {@code SM_DAEVAPASS_SYNC} (dec {@code 0x01E5}, wire {@code 0x027D}).
 * Intercepted by {@code version.dll} ({@code daevapass_sync.h}) to patch live Daeva Pass
 * client tables ({@code BattlePassSeason}, {@code BattlePassReward}, {@code ScheduledMissionEvent},
 * {@code ScheduledMissionAction}) and localized ENG/BRA mission titles & descriptions directly
 * in {@code Game.dll} memory.
 */
public class SM_DAEVAPASS_SYNC extends AionServerPacket {

	private final List<SeasonDef> seasons;
	private final List<RewardDef> rewards;
	private final List<MissionDef> missions;
	private final long passStartSec;
	private final long missionEndSec;
	private final long rewardTimeSec;
	private final long passEndSec;
	private final String clientLang;

	public SM_DAEVAPASS_SYNC(
		List<SeasonDef> seasons,
		List<RewardDef> rewards,
		List<MissionDef> missions,
		long passStartSec,
		long missionEndSec,
		long rewardTimeSec,
		long passEndSec,
		String clientLang
	) {
		this.seasons = seasons;
		this.rewards = rewards;
		this.missions = missions;
		this.passStartSec = passStartSec;
		this.missionEndSec = missionEndSec;
		this.rewardTimeSec = rewardTimeSec;
		this.passEndSec = passEndSec;
		this.clientLang = clientLang != null ? clientLang : "ENG";
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeC(1); // protocol version

		// 1. Active seasons (dates in Unix seconds, matching Game.dll _mktime64)
		writeH(seasons.size());
		for (SeasonDef s : seasons) {
			writeD(s.seasonId());
			writeD(s.maxLevel());
			writeQ(passStartSec);
			writeQ(missionEndSec);
			writeQ(rewardTimeSec);
			writeQ(passEndSec);
		}

		// 2. Reward rows (Kinah + Quna for BOTH Basic and Unlocked tracks, both races)
		writeH(rewards.size());
		for (RewardDef r : rewards) {
			writeD(r.rewardId());
			writeD(r.seasonId());
			writeD(r.passLevel());
			writeD(r.basicItem1());
			writeD(r.basicCount1());
			writeD(r.basicItem2());
			writeD(r.basicCount2());
			writeD(r.unlockItem1());
			writeD(r.unlockCount1());
			writeD(r.unlockItem2());
			writeD(r.unlockCount2());
		}

		// 3. Missions (period, targetCount/maxprogress, completeExp, localized title & description)
		writeH(missions.size());
		for (MissionDef m : missions) {
			writeD(m.eventId());
			writeD(m.seasonId());
			writeC(m.clientPeriod());
			writeD(m.targetCount());
			writeD(m.completeExp());
			writeS(m.titleFor(clientLang));
			writeS(m.descFor(clientLang));
		}
	}
}
