package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.List;

import com.aionemu.gameserver.model.templates.battle_pass.BattlePassMissionTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassRewardTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassSeasonTemplate;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Custom server packet {@code SM_DAEVAPASS_SYNC} (dec {@code 0x01E5}, wire {@code 0x027D}).
 * Intercepted by {@code Version.dll} ({@code daevapass_sync.h}) to patch live Daeva Pass
 * client tables ({@code BattlePassSeason}, {@code BattlePassReward}, {@code ScheduledMissionEvent},
 * {@code ScheduledMissionAction}) and localized ENG/BRA mission titles & descriptions directly
 * in {@code Game.dll} memory from {@code /data/static_data/battle_pass/}.
 * <p>
 * Strictly STANDARD-only: Premium/Unlock reward slots are ALWAYS zeroed.
 *
 * @author Lost Academy Group
 */
public class SM_DAEVAPASS_SYNC extends AionServerPacket {

	private final List<BattlePassSeasonTemplate> seasons;
	private final List<BattlePassRewardTemplate> rewards;
	private final List<BattlePassMissionTemplate> missions;
	private final long passStartSec;
	private final long missionEndSec;
	private final long rewardTimeSec;
	private final long passEndSec;
	private final String clientLang;

	public SM_DAEVAPASS_SYNC(
		List<BattlePassSeasonTemplate> seasons,
		List<BattlePassRewardTemplate> rewards,
		List<BattlePassMissionTemplate> missions,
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

		// 1. Active monthly Standard season (dates in Unix seconds from America/Sao_Paulo)
		writeH(seasons.size());
		for (BattlePassSeasonTemplate s : seasons) {
			writeD(s.getClientSeasonId());
			writeD(s.getMaxLevel());
			writeQ(passStartSec);
			writeQ(missionEndSec);
			writeQ(rewardTimeSec);
			writeQ(passEndSec);
		}

		// 2. Standard-only reward rows (unlock slots permanently 0 — zero Premium track)
		writeH(rewards.size());
		for (BattlePassRewardTemplate r : rewards) {
			writeD(r.getRewardId());
			writeD(r.getClientSeasonId());
			writeD(r.getLevel());
			writeD(r.getItemId());
			writeD(r.getCount());
			writeD(r.getItemId2());
			writeD(r.getCount2());
			writeD(0); // unlockItem1 = 0 (STANDARD ONLY)
			writeD(0); // unlockCount1 = 0
			writeD(0); // unlockItem2 = 0
			writeD(0); // unlockCount2 = 0
		}

		// 3. Missions (period, target, completeExp, localized ENG/BRA title & description)
		writeH(missions.size());
		for (BattlePassMissionTemplate m : missions) {
			writeD(m.getEventId());
			writeD(m.getClientSeasonId());
			writeC(m.getClientPeriod());
			writeD(m.getTarget());
			writeD(m.getExp());
			writeS(m.titleFor(clientLang));
			writeS(m.descFor(clientLang));
		}
	}
}
