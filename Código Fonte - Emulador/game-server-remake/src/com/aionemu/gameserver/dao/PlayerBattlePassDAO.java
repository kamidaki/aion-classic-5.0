package com.aionemu.gameserver.dao;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.util.Collection;
import java.util.Locale;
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
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassMissionTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassRewardTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassSeasonTemplate;
import com.aionemu.gameserver.model.templates.battle_pass.BattleQuestType;

/**
 * High-performance batched DAO strictly for individual player Daeva Pass state
 * (progress, missions, claimed rewards), strictly isolated per calendar {@code season_cycle}
 * ({@code year * 100 + month}, e.g. {@code 202612 -> 202701}).
 * <p>
 * Static season/mission/reward definitions NEVER reside in the database — they come
 * exclusively from {@code /data/static_data/battle_pass/}.
 *
 * @author Lost Academy Group
 */
public final class PlayerBattlePassDAO {

	private static final Logger log = LoggerFactory.getLogger(PlayerBattlePassDAO.class);

	public static final String UPSERT_SEASON =
		"INSERT INTO player_battle_pass (id, player_id, season_cycle, level, exp) VALUES (?, ?, ?, ?, ?) "
		+ "ON DUPLICATE KEY UPDATE level = VALUES(level), exp = VALUES(exp)";
	public static final String LOAD_SEASON =
		"SELECT id, level, exp FROM player_battle_pass WHERE player_id = ? AND season_cycle = ?";
	public static final String UPDATE_SEASON =
		"UPDATE player_battle_pass SET level = ?, exp = ? WHERE player_id = ? AND id = ? AND season_cycle = ?";

	public static final String UPSERT_REWARD =
		"INSERT INTO player_battle_pass_reward (id, player_id, rewarded, unlockReward, season_id, season_cycle) VALUES (?, ?, ?, ?, ?, ?) "
		+ "ON DUPLICATE KEY UPDATE rewarded = VALUES(rewarded), unlockReward = VALUES(unlockReward)";
	public static final String LOAD_ALL_REWARDS =
		"SELECT id, rewarded, unlockReward, season_id FROM player_battle_pass_reward WHERE player_id = ? AND season_cycle = ?";
	public static final String UPDATE_REWARD =
		"UPDATE player_battle_pass_reward SET rewarded = ?, unlockReward = ? WHERE player_id = ? AND id = ? AND season_cycle = ?";

	public static final String UPSERT_QUEST =
		"INSERT INTO player_battle_pass_quest (object_id, id, player_id, season_cycle, state, step, meta, start_date, end_date, type) "
		+ "VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?) "
		+ "ON DUPLICATE KEY UPDATE state = VALUES(state), step = VALUES(step), meta = VALUES(meta), "
		+ "start_date = VALUES(start_date), end_date = VALUES(end_date), type = VALUES(type)";
	public static final String LOAD_QUEST =
		"SELECT object_id, id, state, step, meta, start_date, end_date, type "
		+ "FROM player_battle_pass_quest WHERE player_id = ? AND season_cycle = ?";
	public static final String UPDATE_QUEST =
		"UPDATE player_battle_pass_quest SET state = ?, step = ?, meta = ? WHERE player_id = ? AND object_id = ?";

	public static final String DELETE_QUEST_BY_TYPE_AND_CYCLE =
		"DELETE FROM player_battle_pass_quest WHERE type = ? AND season_cycle = ?";
	public static final String DELETE_PLAYER_QUESTS_BY_IDS =
		"DELETE FROM player_battle_pass_quest WHERE player_id = ? AND object_id = ?";
	public static final String SELECT_USED_IDS =
		"SELECT object_id FROM player_battle_pass_quest";

	private PlayerBattlePassDAO() {
	}

	/**
	 * Ensures player progress tables exist and idempotently migrates legacy tables to include
	 * {@code season_cycle} isolation and {@code meta} persistence without deleting historical rows.
	 */
	public static void ensurePlayerTables() {
		try (Connection con = DatabaseFactory.getConnection()) {
			String product = con.getMetaData().getDatabaseProductName();
			boolean isSqlite = product != null && product.toLowerCase(Locale.ROOT).contains("sqlite");
			if (isSqlite) {
				ensureSqliteTables(con);
			} else {
				ensureMysqlTables(con);
			}
		} catch (SQLException e) {
			log.error("PlayerBattlePassDAO: failed to ensure/migrate player tables: {}", e.getMessage(), e);
		}
	}

	private static void ensureMysqlTables(Connection con) throws SQLException {
		try (Statement st = con.createStatement()) {
			st.execute("""
				CREATE TABLE IF NOT EXISTS player_battle_pass (
				  id INT NOT NULL,
				  player_id INT NOT NULL,
				  season_cycle INT NOT NULL DEFAULT 0,
				  level INT NOT NULL DEFAULT 1,
				  exp BIGINT NOT NULL DEFAULT 0,
				  PRIMARY KEY (id, player_id, season_cycle),
				  KEY idx_pbp_player_cycle (player_id, season_cycle)
				) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
				""");
			st.execute("""
				CREATE TABLE IF NOT EXISTS player_battle_pass_reward (
				  id INT NOT NULL,
				  player_id INT NOT NULL,
				  rewarded TINYINT(1) NOT NULL DEFAULT 0,
				  unlockReward TINYINT(1) NOT NULL DEFAULT 0,
				  season_id INT NOT NULL,
				  season_cycle INT NOT NULL DEFAULT 0,
				  PRIMARY KEY (id, player_id, season_id, season_cycle),
				  KEY idx_pbpr_player_cycle (player_id, season_cycle)
				) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
				""");
			st.execute("""
				CREATE TABLE IF NOT EXISTS player_battle_pass_quest (
				  object_id INT NOT NULL,
				  id INT NOT NULL,
				  player_id INT NOT NULL,
				  season_cycle INT NOT NULL DEFAULT 0,
				  state INT NOT NULL DEFAULT 0,
				  step INT NOT NULL DEFAULT 0,
				  meta VARCHAR(512) NOT NULL DEFAULT '',
				  start_date TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
				  end_date TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
				  type INT NOT NULL DEFAULT 0,
				  PRIMARY KEY (object_id),
				  KEY idx_pbpq_player_cycle (player_id, season_cycle)
				) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
				""");
		}

		// Idempotent column + PK upgrades for pre-existing tables
		if (!mysqlColumnExists(con, "player_battle_pass", "season_cycle")) {
			try (Statement st = con.createStatement()) {
				st.execute("ALTER TABLE player_battle_pass ADD COLUMN season_cycle INT NOT NULL DEFAULT 0 AFTER player_id");
				st.execute("ALTER TABLE player_battle_pass DROP PRIMARY KEY, ADD PRIMARY KEY (id, player_id, season_cycle)");
			}
			log.info("PlayerBattlePassDAO: migrated player_battle_pass with season_cycle isolation.");
		}
		if (!mysqlColumnExists(con, "player_battle_pass_reward", "season_cycle")) {
			try (Statement st = con.createStatement()) {
				st.execute("ALTER TABLE player_battle_pass_reward ADD COLUMN season_cycle INT NOT NULL DEFAULT 0 AFTER season_id");
				st.execute("ALTER TABLE player_battle_pass_reward DROP PRIMARY KEY, ADD PRIMARY KEY (id, player_id, season_id, season_cycle)");
			}
			log.info("PlayerBattlePassDAO: migrated player_battle_pass_reward with season_cycle isolation.");
		}
		if (!mysqlColumnExists(con, "player_battle_pass_quest", "season_cycle")) {
			try (Statement st = con.createStatement()) {
				st.execute("ALTER TABLE player_battle_pass_quest ADD COLUMN season_cycle INT NOT NULL DEFAULT 0 AFTER player_id");
			}
			log.info("PlayerBattlePassDAO: migrated player_battle_pass_quest with season_cycle column.");
		}
		if (!mysqlColumnExists(con, "player_battle_pass_quest", "meta")) {
			try (Statement st = con.createStatement()) {
				st.execute("ALTER TABLE player_battle_pass_quest ADD COLUMN meta VARCHAR(512) NOT NULL DEFAULT '' AFTER step");
			}
			log.info("PlayerBattlePassDAO: migrated player_battle_pass_quest with meta column.");
		}
	}

	private static boolean mysqlColumnExists(Connection con, String table, String column) throws SQLException {
		String sql = "SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? AND COLUMN_NAME = ?";
		try (PreparedStatement ps = con.prepareStatement(sql)) {
			ps.setString(1, table);
			ps.setString(2, column);
			try (ResultSet rs = ps.executeQuery()) {
				return rs.next();
			}
		}
	}

	private static void ensureSqliteTables(Connection con) throws SQLException {
		try (Statement st = con.createStatement()) {
			st.execute("""
				CREATE TABLE IF NOT EXISTS "player_battle_pass" (
				  "id" INTEGER NOT NULL,
				  "player_id" INTEGER NOT NULL,
				  "season_cycle" INTEGER NOT NULL DEFAULT 0,
				  "level" INTEGER NOT NULL DEFAULT 1,
				  "exp" INTEGER NOT NULL DEFAULT 0,
				  PRIMARY KEY ("id", "player_id", "season_cycle")
				)
				""");
			st.execute("""
				CREATE TABLE IF NOT EXISTS "player_battle_pass_reward" (
				  "id" INTEGER NOT NULL,
				  "player_id" INTEGER NOT NULL,
				  "rewarded" INTEGER NOT NULL DEFAULT 0,
				  "unlockReward" INTEGER NOT NULL DEFAULT 0,
				  "season_id" INTEGER NOT NULL,
				  "season_cycle" INTEGER NOT NULL DEFAULT 0,
				  PRIMARY KEY ("id", "player_id", "season_id", "season_cycle")
				)
				""");
			st.execute("""
				CREATE TABLE IF NOT EXISTS "player_battle_pass_quest" (
				  "object_id" INTEGER NOT NULL,
				  "id" INTEGER NOT NULL,
				  "player_id" INTEGER NOT NULL,
				  "season_cycle" INTEGER NOT NULL DEFAULT 0,
				  "state" INTEGER NOT NULL DEFAULT 0,
				  "step" INTEGER NOT NULL DEFAULT 0,
				  "meta" TEXT NOT NULL DEFAULT '',
				  "start_date" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
				  "end_date" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
				  "type" INTEGER NOT NULL DEFAULT 0,
				  PRIMARY KEY ("object_id")
				)
				""");
		}
	}

	public static void storeSeasonsBatch(Player player, int seasonCycle, Collection<BattlePassSeason> seasons) {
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
					stmt.setInt(3, seasonCycle);
					stmt.setInt(4, s.getLevel());
					stmt.setLong(5, s.getExp());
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
			log.error("storeSeasonsBatch failed for player {}: {}", player.getName(), e.getMessage(), e);
		}
	}

	public static boolean updateSeason(Player player, int seasonCycle, BattlePassSeason season) {
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(UPDATE_SEASON)) {
			stmt.setInt(1, season.getLevel());
			stmt.setLong(2, season.getExp());
			stmt.setInt(3, player.getObjectId());
			stmt.setInt(4, season.getId());
			stmt.setInt(5, seasonCycle);
			stmt.executeUpdate();
			return true;
		} catch (SQLException e) {
			log.error("updateSeason failed for player {}: {}", player.getName(), e.getMessage(), e);
			return false;
		}
	}

	public static void storeRewardsBatch(Player player, int seasonCycle, Map<Integer, Collection<BattlePassReward>> rewardsBySeason) {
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
						stmt.setInt(6, seasonCycle);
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
			log.error("storeRewardsBatch failed for player {}: {}", player.getName(), e.getMessage(), e);
		}
	}

	public static void updateRewardsBatch(Player player, int seasonCycle, Collection<BattlePassReward> rewards) {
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
					stmt.setInt(5, seasonCycle);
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
			log.error("updateRewardsBatch failed for player {}: {}", player.getName(), e.getMessage(), e);
		}
	}

	public static void storeQuestsBatch(Player player, int seasonCycle, Collection<BattlePassQuest> quests) {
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
					stmt.setInt(4, seasonCycle);
					stmt.setInt(5, q.getState().getValue());
					stmt.setInt(6, q.getStep());
					stmt.setString(7, q.getMeta());
					stmt.setTimestamp(8, q.getStartDate());
					stmt.setTimestamp(9, q.getEndateDate());
					stmt.setInt(10, q.getType().getValue());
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
			log.error("storeQuestsBatch failed for player {}: {}", player.getName(), e.getMessage(), e);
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
					stmt.setString(3, q.getMeta());
					stmt.setInt(4, pid);
					stmt.setInt(5, q.getObjectId());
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
			log.error("updateQuestsBatch failed for player {}: {}", player.getName(), e.getMessage(), e);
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
			log.error("deletePlayerQuestsBatch failed for player {}: {}", player.getName(), e.getMessage(), e);
		}
	}

	public static Map<Integer, BattlePassSeason> loadPlayerBattlePass(
		Player player,
		int seasonCycle,
		BattlePassSeasonTemplate activeSeason,
		Map<Integer, BattlePassRewardTemplate> rewardDefsById
	) {
		Map<Integer, BattlePassSeason> seasonMap = new ConcurrentHashMap<>();
		if (activeSeason == null) {
			return seasonMap;
		}
		try (Connection con = DatabaseFactory.getConnection()) {
			try (PreparedStatement stmt = con.prepareStatement(LOAD_SEASON)) {
				stmt.setInt(1, player.getObjectId());
				stmt.setInt(2, seasonCycle);
				try (ResultSet rs = stmt.executeQuery()) {
					while (rs.next()) {
						int sid = rs.getInt("id");
						if (sid != activeSeason.getClientSeasonId()) {
							continue;
						}
						BattlePassSeason s = new BattlePassSeason(sid, seasonCycle, rs.getInt("level"), rs.getLong("exp"), activeSeason.getMaxLevel());
						seasonMap.put(sid, s);
					}
				}
			}
			if (!seasonMap.isEmpty()) {
				try (PreparedStatement stmt = con.prepareStatement(LOAD_ALL_REWARDS)) {
					stmt.setInt(1, player.getObjectId());
					stmt.setInt(2, seasonCycle);
					try (ResultSet rs = stmt.executeQuery()) {
						while (rs.next()) {
							int rid = rs.getInt("id");
							int sid = rs.getInt("season_id");
							BattlePassSeason s = seasonMap.get(sid);
							BattlePassRewardTemplate rdef = rewardDefsById.get(rid);
							if (s == null || rdef == null) {
								continue;
							}
							BattlePassReward r = new BattlePassReward(rid, rdef.getLevel(), rs.getBoolean("rewarded"), false);
							s.getRewards().put(rdef.getLevel(), r);
						}
					}
				}
			}
		} catch (SQLException e) {
			log.error("loadPlayerBattlePass failed for player {}: {}", player.getName(), e.getMessage(), e);
		}
		return seasonMap;
	}

	public static Map<Integer, BattlePassQuest> loadPlayerBattleQuest(
		Player player,
		int seasonCycle,
		Map<Integer, BattlePassMissionTemplate> activeMissionsByEventId
	) {
		Map<Integer, BattlePassQuest> questMap = new ConcurrentHashMap<>();
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(LOAD_QUEST)) {
			stmt.setInt(1, player.getObjectId());
			stmt.setInt(2, seasonCycle);
			try (ResultSet rset = stmt.executeQuery()) {
				while (rset.next()) {
					int eventId = rset.getInt("id");
					BattlePassMissionTemplate def = activeMissionsByEventId.get(eventId);
					if (def == null) {
						continue;
					}
					BattlePassQuest quest = new BattlePassQuest(
						rset.getInt("object_id"),
						eventId,
						def.getClientSeasonId(),
						seasonCycle,
						def.getCategory(),
						BattleQuestState.getPlayerClassById(rset.getInt("state")),
						rset.getInt("step"),
						rset.getString("meta"),
						rset.getTimestamp("start_date"),
						rset.getTimestamp("end_date")
					);
					questMap.put(quest.getObjectId(), quest);
				}
			}
		} catch (SQLException e) {
			log.error("loadPlayerBattleQuest failed for player {}: {}", player.getName(), e.getMessage(), e);
		}
		return questMap;
	}

	public static void deleteQuestForCycle(BattleQuestType type, int seasonCycle) {
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement stmt = con.prepareStatement(DELETE_QUEST_BY_TYPE_AND_CYCLE)) {
			stmt.setInt(1, type.getValue());
			stmt.setInt(2, seasonCycle);
			stmt.executeUpdate();
		} catch (SQLException e) {
			log.error("deleteQuestForCycle failed for type={} cycle={}: {}", type, seasonCycle, e.getMessage(), e);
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
