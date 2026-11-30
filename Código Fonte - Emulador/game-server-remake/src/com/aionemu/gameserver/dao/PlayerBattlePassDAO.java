package com.aionemu.gameserver.dao;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.util.Collection;
import java.util.HashMap;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassQuest;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassReward;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattlePassSeason;
import com.aionemu.gameserver.model.gameobjects.player.battlePass.BattleQuestState;
import com.aionemu.gameserver.model.templates.battle_pass.BattleQuestType;

/**
 * High-performance batched DAO for player Daeva Pass progress (seasons, rewards, quests).
 * Eliminates the legacy ~168 sequential per-row INSERTs on first login (~24s -> <15ms).
 */
public class PlayerBattlePassDAO {

	private static final Logger log = LoggerFactory.getLogger(PlayerBattlePassDAO.class);

	public static final String UPSERT_SEASON =
		"INSERT INTO player_battle_pass (id, player_id, level, exp) VALUES (?, ?, ?, ?) "
		+ "ON DUPLICATE KEY UPDATE level = VALUES(level), exp = VALUES(exp)";
	public static final String LOAD_SEASON = "SELECT id, level, exp FROM player_battle_pass WHERE player_id = ?";
	public static final String UPDATE_SEASON = "UPDATE player_battle_pass SET level = ?, exp = ? WHERE player_id = ? AND id = ?";

	public static final String UPSERT_REWARD =
		"INSERT INTO player_battle_pass_reward (id, player_id, rewarded, unlockReward, season_id) VALUES (?, ?, ?, ?, ?) "
		+ "ON DUPLICATE KEY UPDATE rewarded = VALUES(rewarded), unlockReward = VALUES(unlockReward)";
	public static final String LOAD_ALL_REWARDS =
		"SELECT id, rewarded, unlockReward, season_id FROM player_battle_pass_reward WHERE player_id = ?";
	public static final String UPDATE_REWARD =
		"UPDATE player_battle_pass_reward SET rewarded = ?, unlockReward = ? WHERE player_id = ? AND id = ?";

	public static final String UPSERT_QUEST =
		"INSERT INTO player_battle_pass_quest (object_id, id, player_id, state, step, start_date, end_date, type) VALUES (?, ?, ?, ?, ?, ?, ?, ?) "
		+ "ON DUPLICATE KEY UPDATE state = VALUES(state), step = VALUES(step), start_date = VALUES(start_date), end_date = VALUES(end_date), type = VALUES(type)";
	public static final String LOAD_QUEST =
		"SELECT object_id, id, state, step, start_date, end_date, type FROM player_battle_pass_quest WHERE player_id = ?";
	public static final String UPDATE_QUEST =
		"UPDATE player_battle_pass_quest SET state = ?, step = ? WHERE player_id = ? AND object_id = ?";

	public static final String DELETE_QUEST_BY_TYPE = "DELETE FROM player_battle_pass_quest WHERE type = ?";
	public static final String DELETE_PLAYER_QUESTS_BY_IDS = "DELETE FROM player_battle_pass_quest WHERE player_id = ? AND object_id = ?";
	public static final String DELETE_ALL_SEASON = "DELETE FROM player_battle_pass";
	public static final String DELETE_ALL_REWARD = "DELETE FROM player_battle_pass_reward";
	public static final String SELECT_USED_IDS = "SELECT object_id FROM player_battle_pass_quest";

	public static boolean storeSeason(Player player, BattlePassSeason season) {
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(UPSERT_SEASON)) {
			stmt.setInt(1, season.getId());
			stmt.setInt(2, player.getObjectId());
			stmt.setInt(3, season.getLevel());
			stmt.setLong(4, season.getExp());
			stmt.executeUpdate();
			return true;
		} catch (SQLException e) {
			log.error("storeSeason failed for player " + player.getName() + ": " + e.getMessage(), e);
			return false;
		}
	}

	public static void storeSeasonsBatch(Player player, Collection<BattlePassSeason> seasons) {
		if (seasons == null || seasons.isEmpty()) {
			return;
		}
		try (Connection con = DatabaseFactory.getConnection()) {
			con.setAutoCommit(false);
			try (PreparedStatement stmt = con.prepareStatement(UPSERT_SEASON)) {
				int pid = player.getObjectId();
				for (BattlePassSeason s : seasons) {
					stmt.setInt(1, s.getId());
					stmt.setInt(2, pid);
					stmt.setInt(3, s.getLevel());
					stmt.setLong(4, s.getExp());
					stmt.addBatch();
				}
				stmt.executeBatch();
				con.commit();
			} catch (SQLException e) {
				con.rollback();
				throw e;
			} finally {
				con.setAutoCommit(true);
			}
		} catch (SQLException e) {
			log.error("storeSeasonsBatch failed for player " + player.getName() + ": " + e.getMessage(), e);
		}
	}

	public static boolean updateSeason(Player player, BattlePassSeason season) {
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(UPDATE_SEASON)) {
			stmt.setInt(1, season.getLevel());
			stmt.setLong(2, season.getExp());
			stmt.setInt(3, player.getObjectId());
			stmt.setInt(4, season.getId());
			stmt.executeUpdate();
			return true;
		} catch (SQLException e) {
			log.error("updateSeason failed for player " + player.getName() + ": " + e.getMessage(), e);
			return false;
		}
	}

	public static boolean storeReward(Player player, BattlePassReward reward, int seasonId) {
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(UPSERT_REWARD)) {
			stmt.setInt(1, reward.getId());
			stmt.setInt(2, player.getObjectId());
			stmt.setBoolean(3, reward.isRewarded());
			stmt.setBoolean(4, reward.isUnlockReward());
			stmt.setInt(5, seasonId);
			stmt.executeUpdate();
			return true;
		} catch (SQLException e) {
			log.error("storeReward failed for player " + player.getName() + ": " + e.getMessage(), e);
			return false;
		}
	}

	public static void storeRewardsBatch(Player player, Map<Integer, Collection<BattlePassReward>> rewardsBySeason) {
		if (rewardsBySeason == null || rewardsBySeason.isEmpty()) {
			return;
		}
		try (Connection con = DatabaseFactory.getConnection()) {
			con.setAutoCommit(false);
			try (PreparedStatement stmt = con.prepareStatement(UPSERT_REWARD)) {
				int pid = player.getObjectId();
				int count = 0;
				for (Map.Entry<Integer, Collection<BattlePassReward>> entry : rewardsBySeason.entrySet()) {
					int sid = entry.getKey();
					for (BattlePassReward r : entry.getValue()) {
						stmt.setInt(1, r.getId());
						stmt.setInt(2, pid);
						stmt.setBoolean(3, r.isRewarded());
						stmt.setBoolean(4, r.isUnlockReward());
						stmt.setInt(5, sid);
						stmt.addBatch();
						count++;
					}
				}
				if (count > 0) {
					stmt.executeBatch();
				}
				con.commit();
			} catch (SQLException e) {
				con.rollback();
				throw e;
			} finally {
				con.setAutoCommit(true);
			}
		} catch (SQLException e) {
			log.error("storeRewardsBatch failed for player " + player.getName() + ": " + e.getMessage(), e);
		}
	}

	public static void updateRewardsBatch(Player player, Collection<BattlePassReward> rewards) {
		if (rewards == null || rewards.isEmpty()) {
			return;
		}
		try (Connection con = DatabaseFactory.getConnection()) {
			con.setAutoCommit(false);
			try (PreparedStatement stmt = con.prepareStatement(UPDATE_REWARD)) {
				int pid = player.getObjectId();
				for (BattlePassReward r : rewards) {
					stmt.setBoolean(1, r.isRewarded());
					stmt.setBoolean(2, r.isUnlockReward());
					stmt.setInt(3, pid);
					stmt.setInt(4, r.getId());
					stmt.addBatch();
				}
				stmt.executeBatch();
				con.commit();
			} catch (SQLException e) {
				con.rollback();
				throw e;
			} finally {
				con.setAutoCommit(true);
			}
		} catch (SQLException e) {
			log.error("updateRewardsBatch failed for player " + player.getName() + ": " + e.getMessage(), e);
		}
	}

	public static boolean updateReward(Player player, BattlePassReward reward) {
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(UPDATE_REWARD)) {
			stmt.setBoolean(1, reward.isRewarded());
			stmt.setBoolean(2, reward.isUnlockReward());
			stmt.setInt(3, player.getObjectId());
			stmt.setInt(4, reward.getId());
			stmt.executeUpdate();
			return true;
		} catch (SQLException e) {
			log.error("updateReward failed for player " + player.getName() + ": " + e.getMessage(), e);
			return false;
		}
	}

	public static boolean storeQuest(Player player, BattlePassQuest quest) {
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(UPSERT_QUEST)) {
			stmt.setInt(1, quest.getObjectId());
			stmt.setInt(2, quest.getId());
			stmt.setInt(3, player.getObjectId());
			stmt.setInt(4, quest.getState().getValue());
			stmt.setInt(5, quest.getStep());
			stmt.setTimestamp(6, quest.getStartDate());
			stmt.setTimestamp(7, quest.getEndateDate());
			stmt.setInt(8, quest.getType().getValue());
			stmt.executeUpdate();
			return true;
		} catch (SQLException e) {
			log.error("storeQuest failed for player " + player.getName() + ": " + e.getMessage(), e);
			return false;
		}
	}

	public static void storeQuestsBatch(Player player, Collection<BattlePassQuest> quests) {
		if (quests == null || quests.isEmpty()) {
			return;
		}
		try (Connection con = DatabaseFactory.getConnection()) {
			con.setAutoCommit(false);
			try (PreparedStatement stmt = con.prepareStatement(UPSERT_QUEST)) {
				int pid = player.getObjectId();
				for (BattlePassQuest q : quests) {
					stmt.setInt(1, q.getObjectId());
					stmt.setInt(2, q.getId());
					stmt.setInt(3, pid);
					stmt.setInt(4, q.getState().getValue());
					stmt.setInt(5, q.getStep());
					stmt.setTimestamp(6, q.getStartDate());
					stmt.setTimestamp(7, q.getEndateDate());
					stmt.setInt(8, q.getType().getValue());
					stmt.addBatch();
				}
				stmt.executeBatch();
				con.commit();
			} catch (SQLException e) {
				con.rollback();
				throw e;
			} finally {
				con.setAutoCommit(true);
			}
		} catch (SQLException e) {
			log.error("storeQuestsBatch failed for player " + player.getName() + ": " + e.getMessage(), e);
		}
	}

	public static void updateQuestsBatch(Player player, Collection<BattlePassQuest> quests) {
		if (quests == null || quests.isEmpty()) {
			return;
		}
		try (Connection con = DatabaseFactory.getConnection()) {
			con.setAutoCommit(false);
			try (PreparedStatement stmt = con.prepareStatement(UPDATE_QUEST)) {
				int pid = player.getObjectId();
				for (BattlePassQuest q : quests) {
					stmt.setInt(1, q.getState().getValue());
					stmt.setInt(2, q.getStep());
					stmt.setInt(3, pid);
					stmt.setInt(4, q.getObjectId());
					stmt.addBatch();
				}
				stmt.executeBatch();
				con.commit();
			} catch (SQLException e) {
				con.rollback();
				throw e;
			} finally {
				con.setAutoCommit(true);
			}
		} catch (SQLException e) {
			log.error("updateQuestsBatch failed for player " + player.getName() + ": " + e.getMessage(), e);
		}
	}

	public static boolean updateQuest(Player player, BattlePassQuest quest) {
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(UPDATE_QUEST)) {
			stmt.setInt(1, quest.getState().getValue());
			stmt.setInt(2, quest.getStep());
			stmt.setInt(3, player.getObjectId());
			stmt.setInt(4, quest.getObjectId());
			stmt.executeUpdate();
			return true;
		} catch (SQLException e) {
			log.error("updateQuest failed for player " + player.getName() + ": " + e.getMessage(), e);
			return false;
		}
	}

	public static void deletePlayerQuestsBatch(Player player, Collection<Integer> questObjectIds) {
		if (questObjectIds == null || questObjectIds.isEmpty()) {
			return;
		}
		try (Connection con = DatabaseFactory.getConnection()) {
			con.setAutoCommit(false);
			try (PreparedStatement stmt = con.prepareStatement(DELETE_PLAYER_QUESTS_BY_IDS)) {
				int pid = player.getObjectId();
				for (int oid : questObjectIds) {
					stmt.setInt(1, pid);
					stmt.setInt(2, oid);
					stmt.addBatch();
				}
				stmt.executeBatch();
				con.commit();
			} catch (SQLException e) {
				con.rollback();
				throw e;
			} finally {
				con.setAutoCommit(true);
			}
		} catch (SQLException e) {
			log.error("deletePlayerQuestsBatch failed for player " + player.getName() + ": " + e.getMessage(), e);
		}
	}

	/**
	 * Loads all Daeva Pass seasons AND all reward rows for a player in just 2 SQL queries on 1 connection.
	 */
	public static Map<Integer, BattlePassSeason> loadPlayerBattlePass(
		Player player,
		Map<Integer, DaevaPassDAO.SeasonDef> seasonDefs,
		Map<Integer, DaevaPassDAO.RewardDef> rewardDefsById
	) {
		Map<Integer, BattlePassSeason> seasonMap = new ConcurrentHashMap<>();
		try (Connection con = DatabaseFactory.getConnection()) {
			try (PreparedStatement stmt = con.prepareStatement(LOAD_SEASON)) {
				stmt.setInt(1, player.getObjectId());
				try (ResultSet rs = stmt.executeQuery()) {
					while (rs.next()) {
						int sid = rs.getInt("id");
						DaevaPassDAO.SeasonDef def = seasonDefs.get(sid);
						if (def == null) {
							continue;
						}
						BattlePassSeason s = new BattlePassSeason(sid, rs.getInt("level"), rs.getLong("exp"), def.maxLevel());
						seasonMap.put(sid, s);
					}
				}
			}
			if (!seasonMap.isEmpty()) {
				try (PreparedStatement stmt = con.prepareStatement(LOAD_ALL_REWARDS)) {
					stmt.setInt(1, player.getObjectId());
					try (ResultSet rs = stmt.executeQuery()) {
						while (rs.next()) {
							int rid = rs.getInt("id");
							int sid = rs.getInt("season_id");
							BattlePassSeason s = seasonMap.get(sid);
							DaevaPassDAO.RewardDef rdef = rewardDefsById.get(rid);
							if (s == null || rdef == null) {
								continue;
							}
							BattlePassReward r = new BattlePassReward(rid, rdef.passLevel(), rs.getBoolean("rewarded"), rs.getBoolean("unlockReward"));
							s.getRewards().put(rdef.passLevel(), r);
						}
					}
				}
			}
		} catch (SQLException e) {
			log.error("loadPlayerBattlePass failed for player " + player.getName() + ": " + e.getMessage(), e);
		}
		return seasonMap;
	}

	public static Map<Integer, BattlePassQuest> loadPlayerBattleQuest(Player player, Map<Integer, DaevaPassDAO.MissionDef> missionDefsById) {
		Map<Integer, BattlePassQuest> questMap = new ConcurrentHashMap<>();
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(LOAD_QUEST)) {
			stmt.setInt(1, player.getObjectId());
			try (ResultSet rset = stmt.executeQuery()) {
				while (rset.next()) {
					int eventId = rset.getInt("id");
					DaevaPassDAO.MissionDef def = missionDefsById.get(eventId);
					if (def == null) {
						continue;
					}
					BattlePassQuest quest = new BattlePassQuest(
						rset.getInt("object_id"),
						eventId,
						def.seasonId(),
						def.category(),
						BattleQuestState.getPlayerClassById(rset.getInt("state")),
						rset.getInt("step"),
						rset.getTimestamp("start_date"),
						rset.getTimestamp("end_date")
					);
					questMap.put(quest.getObjectId(), quest);
				}
			}
		} catch (SQLException e) {
			log.error("loadPlayerBattleQuest failed for player " + player.getName() + ": " + e.getMessage(), e);
		}
		return questMap;
	}

	public static void deleteQuest(BattleQuestType type) {
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(DELETE_QUEST_BY_TYPE)) {
			stmt.setInt(1, type.getValue());
			stmt.executeUpdate();
		} catch (SQLException e) {
			log.error("deleteQuest failed for type " + type + ": " + e.getMessage(), e);
		}
	}

	public static void deleteSeason() {
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(DELETE_ALL_SEASON)) {
			stmt.executeUpdate();
		} catch (SQLException e) {
			log.error("deleteSeason failed: " + e.getMessage(), e);
		}
	}

	public static void deleteReward() {
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(DELETE_ALL_REWARD)) {
			stmt.executeUpdate();
		} catch (SQLException e) {
			log.error("deleteReward failed: " + e.getMessage(), e);
		}
	}

	public static int[] getUsedIDs() {
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(SELECT_USED_IDS, ResultSet.TYPE_SCROLL_INSENSITIVE, ResultSet.CONCUR_READ_ONLY)) {
			try (ResultSet rs = stmt.executeQuery()) {
				rs.last();
				int count = rs.getRow();
				rs.beforeFirst();
				int[] ids = new int[count];
				for (int i = 0; rs.next(); i++) {
					ids[i] = rs.getInt("object_id");
				}
				return ids;
			}
		} catch (SQLException e) {
			log.error("Can't get list of id's from player_battle_pass_quest table", e);
			return new int[0];
		}
	}
}
