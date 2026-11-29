package com.aionemu.gameserver.services.abyss;

import java.util.*;
import java.util.stream.Collectors;

import com.aionemu.gameserver.dao.AbyssRankDAO;
import com.aionemu.gameserver.dao.AbyssRankDAO.RankingListPlayer;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.network.aion.serverpackets.SM_ABYSS_RANKING_PLAYERS;
import com.aionemu.gameserver.world.World;

/**
 * @author Lost Academy Team & Durak
 */
public class AbyssRankingCache {

	private Map<Integer, RankingListPlayer> rankingListPlayers;
	private Map<Race, List<SM_ABYSS_RANKING_PLAYERS>> playerRankListPackets;
	private int lastUpdate;

	private AbyssRankingCache() {
		refreshCache();
	}

	public static AbyssRankingCache getInstance() {
		return SingletonHolder.INSTANCE;
	}

	/**
	 * Loads ranking data from DB
	 */
	private void refreshCache() {
		List<Race> races = Arrays.asList(Race.ASMODIANS, Race.ELYOS);
		List<RankingListPlayer> rankingListPlayers = AbyssRankDAO.loadRankingListPlayers();
		Map<Race, List<SM_ABYSS_RANKING_PLAYERS>> newPlayerRankListPackets = new HashMap<>();

		int updateTime = (int) (System.currentTimeMillis() / 1000);

		for (Race race : races) {
			List<RankingListPlayer> players = rankingListPlayers.stream().filter(p -> p.race() == race).collect(Collectors.toList());
			newPlayerRankListPackets.put(race, getPlayerRankListPackets(updateTime, race, players));
		}

		this.rankingListPlayers = rankingListPlayers.stream().collect(Collectors.toMap(RankingListPlayer::id, p -> p));
		this.playerRankListPackets = newPlayerRankListPackets;
		this.lastUpdate = updateTime;
	}

	/**
	 * Reloads player rank data from DB and refreshes the in-game views
	 */
	public void reloadRankings() {
		refreshCache();
		World.getInstance().forEachPlayer(Player::resetAbyssRankListUpdated);
	}

	private List<SM_ABYSS_RANKING_PLAYERS> getPlayerRankListPackets(int updateTime, Race race, List<RankingListPlayer> list) {
		List<SM_ABYSS_RANKING_PLAYERS> playerPackets = new ArrayList<>();
		int page = 1;

		if (list.isEmpty()) {
			playerPackets.add(new SM_ABYSS_RANKING_PLAYERS(updateTime, Collections.emptyList(), race, 1, true));
			return playerPackets;
		}

		for (int i = 0; i < list.size(); i += 45) {
			if (list.size() > i + 45) {
				playerPackets.add(new SM_ABYSS_RANKING_PLAYERS(updateTime, list.subList(i, i + 45), race, page, false));
			} else {
				playerPackets.add(new SM_ABYSS_RANKING_PLAYERS(updateTime, list.subList(i, list.size()), race, page, true));
			}
			page++;
		}

		return playerPackets;
	}

	public List<SM_ABYSS_RANKING_PLAYERS> getPlayers(Race race) {
		return playerRankListPackets.get(race);
	}

	public int getRankingListPosition(Player player) {
		RankingListPlayer rank = rankingListPlayers.get(player.getObjectId());
		return rank == null ? 0 : rank.position();
	}

	public int getLastUpdate() {
		return lastUpdate;
	}

	private static class SingletonHolder {

		protected static final AbyssRankingCache INSTANCE = new AbyssRankingCache();
	}
}
