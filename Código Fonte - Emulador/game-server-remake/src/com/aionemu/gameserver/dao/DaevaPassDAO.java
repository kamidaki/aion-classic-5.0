package com.aionemu.gameserver.dao;

import java.sql.Connection;
import java.sql.DatabaseMetaData;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.List;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;
import com.aionemu.gameserver.model.templates.battle_pass.BattleQuestType;

/**
 * Database-backed Daeva Pass DAO (MySQL & SQLite compatible):
 * manages automatic 30-day season state, single Standard Pass definition,
 * dynamically generated missions (DAILY / WEEKLY / exclusively-PvP SEASON),
 * and mutually exclusive Kinah-only or Quna-only reward tiers.
 */
public final class DaevaPassDAO {

	private static final Logger log = LoggerFactory.getLogger(DaevaPassDAO.class);

	public record SeasonDef(int seasonId, String name, int maxLevel, int durationDays) {}

	public record SeasonState(
		long cycleIndex,
		int seasonId,
		long seed,
		long startSec,
		long endSec,
		long generatedAt
	) {}

	public record MissionDef(
		int eventId,
		int seasonId,
		BattleQuestType category,
		String missionType,
		int targetCount,
		int windowSeconds,
		int mapId,
		int targetItemId,
		int completeExp,
		String titleEn,
		String descEn,
		String titlePt,
		String descPt
	) {
		public int clientPeriod() {
			return switch (category) {
				case DAILY -> 1;
				case WEEKLY -> 7;
				case SEASON -> 0;
			};
		}

		public String titleFor(String lang) {
			return "BRA".equalsIgnoreCase(lang) ? titlePt : titleEn;
		}

		public String descFor(String lang) {
			return "BRA".equalsIgnoreCase(lang) ? descPt : descEn;
		}
	}

	public record RewardDef(
		int rewardId,
		int seasonId,
		int passLevel,
		int basicItem1,
		int basicCount1,
		int basicItem2,
		int basicCount2,
		int unlockItem1,
		int unlockCount1,
		int unlockItem2,
		int unlockCount2
	) {}

	private static final String CREATE_SEASON_STATE =
		"CREATE TABLE IF NOT EXISTS daeva_pass_season_state ("
		+ "  id INT NOT NULL PRIMARY KEY,"
		+ "  cycle_index BIGINT NOT NULL,"
		+ "  season_id INT NOT NULL,"
		+ "  seed BIGINT NOT NULL,"
		+ "  start_sec BIGINT NOT NULL,"
		+ "  end_sec BIGINT NOT NULL,"
		+ "  generated_at BIGINT NOT NULL"
		+ ")";

	private static final String CREATE_SEASONS =
		"CREATE TABLE IF NOT EXISTS daeva_pass_seasons ("
		+ "  season_id INT NOT NULL PRIMARY KEY,"
		+ "  name VARCHAR(64) NOT NULL,"
		+ "  max_level INT NOT NULL DEFAULT 40,"
		+ "  duration_days INT NOT NULL DEFAULT 30,"
		+ "  enabled TINYINT NOT NULL DEFAULT 1"
		+ ")";

	private static final String CREATE_MISSIONS =
		"CREATE TABLE IF NOT EXISTS daeva_pass_missions ("
		+ "  event_id INT NOT NULL PRIMARY KEY,"
		+ "  season_id INT NOT NULL,"
		+ "  category VARCHAR(16) NOT NULL,"
		+ "  mission_type VARCHAR(32) NOT NULL,"
		+ "  target_count INT NOT NULL DEFAULT 1,"
		+ "  window_seconds INT NOT NULL DEFAULT 0,"
		+ "  map_id INT NOT NULL DEFAULT 0,"
		+ "  target_item_id INT NOT NULL DEFAULT 0,"
		+ "  complete_exp INT NOT NULL DEFAULT 25,"
		+ "  title_en VARCHAR(120) NOT NULL,"
		+ "  desc_en VARCHAR(255) NOT NULL,"
		+ "  title_pt VARCHAR(120) NOT NULL,"
		+ "  desc_pt VARCHAR(255) NOT NULL,"
		+ "  enabled TINYINT NOT NULL DEFAULT 1"
		+ ")";

	private static final String CREATE_REWARDS =
		"CREATE TABLE IF NOT EXISTS daeva_pass_rewards ("
		+ "  reward_id INT NOT NULL PRIMARY KEY,"
		+ "  season_id INT NOT NULL,"
		+ "  pass_level INT NOT NULL,"
		+ "  basic_item1 INT NOT NULL DEFAULT 0,"
		+ "  basic_count1 INT NOT NULL DEFAULT 0,"
		+ "  basic_item2 INT NOT NULL DEFAULT 0,"
		+ "  basic_count2 INT NOT NULL DEFAULT 0,"
		+ "  unlock_item1 INT NOT NULL DEFAULT 0,"
		+ "  unlock_count1 INT NOT NULL DEFAULT 0,"
		+ "  unlock_item2 INT NOT NULL DEFAULT 0,"
		+ "  unlock_count2 INT NOT NULL DEFAULT 0,"
		+ "  UNIQUE (season_id, pass_level)"
		+ ")";

	private DaevaPassDAO() {
	}

	public static void ensureTables() {
		try (Connection con = DatabaseFactory.getConnection(); Statement st = con.createStatement()) {
			st.execute(CREATE_SEASON_STATE);
			st.execute(CREATE_SEASONS);
			st.execute(CREATE_MISSIONS);
			st.execute(CREATE_REWARDS);
			ensureColumn(con, "daeva_pass_missions", "target_item_id",
				"ALTER TABLE daeva_pass_missions ADD COLUMN target_item_id INT NOT NULL DEFAULT 0");
		} catch (Exception e) {
			log.error("DaevaPassDAO: failed to ensure tables", e);
		}
	}

	private static void ensureColumn(Connection con, String tableName, String columnName, String alterSql) {
		try {
			String catalog = con.getCatalog();
			DatabaseMetaData meta = con.getMetaData();
			boolean exists = hasColumn(meta, catalog, tableName, columnName)
				|| hasColumn(meta, catalog, tableName.toUpperCase(), columnName.toUpperCase());
			if (!exists) {
				try (Statement st = con.createStatement()) {
					st.execute(alterSql);
				}
			}
		} catch (SQLException e) {
			String msg = e.getMessage() != null ? e.getMessage().toLowerCase() : "";
			if (!msg.contains("duplicate column")) {
				log.error("DaevaPassDAO: failed to migrate column {}.{}", tableName, columnName, e);
			}
		}
	}

	private static boolean hasColumn(DatabaseMetaData meta, String catalog, String table, String col) throws SQLException {
		try (ResultSet rs = meta.getColumns(catalog, null, table, col)) {
			return rs.next();
		}
	}

	public static SeasonState loadSeasonState() {
		String sql = "SELECT cycle_index, season_id, seed, start_sec, end_sec, generated_at FROM daeva_pass_season_state WHERE id = 1";
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement ps = con.prepareStatement(sql);
		     ResultSet rs = ps.executeQuery()) {
			if (rs.next()) {
				return new SeasonState(
					rs.getLong("cycle_index"),
					rs.getInt("season_id"),
					rs.getLong("seed"),
					rs.getLong("start_sec"),
					rs.getLong("end_sec"),
					rs.getLong("generated_at")
				);
			}
		} catch (Exception e) {
			log.error("DaevaPassDAO: failed to load daeva_pass_season_state", e);
		}
		return null;
	}

	public static List<SeasonDef> loadSeasons() {
		List<SeasonDef> list = new ArrayList<>();
		String sql = "SELECT season_id, name, max_level, duration_days FROM daeva_pass_seasons WHERE enabled = 1 ORDER BY season_id ASC";
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement ps = con.prepareStatement(sql);
		     ResultSet rs = ps.executeQuery()) {
			while (rs.next()) {
				list.add(new SeasonDef(
					rs.getInt("season_id"),
					rs.getString("name"),
					Math.max(1, rs.getInt("max_level")),
					Math.max(1, rs.getInt("duration_days"))
				));
			}
		} catch (Exception e) {
			log.error("DaevaPassDAO: failed to load daeva_pass_seasons", e);
		}
		return list;
	}

	public static List<MissionDef> loadMissions() {
		List<MissionDef> list = new ArrayList<>();
		String sql = "SELECT event_id, season_id, category, mission_type, target_count, window_seconds, map_id, target_item_id, "
			+ "complete_exp, title_en, desc_en, title_pt, desc_pt "
			+ "FROM daeva_pass_missions WHERE enabled = 1 ORDER BY season_id ASC, event_id ASC";
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement ps = con.prepareStatement(sql);
		     ResultSet rs = ps.executeQuery()) {
			while (rs.next()) {
				String catStr = rs.getString("category");
				BattleQuestType cat = BattleQuestType.getAchievementTypeByString(catStr != null ? catStr.trim().toUpperCase() : "DAILY");
				if (cat == null) {
					cat = BattleQuestType.DAILY;
				}
				list.add(new MissionDef(
					rs.getInt("event_id"),
					rs.getInt("season_id"),
					cat,
					rs.getString("mission_type").trim().toUpperCase(),
					Math.max(1, rs.getInt("target_count")),
					Math.max(0, rs.getInt("window_seconds")),
					Math.max(0, rs.getInt("map_id")),
					Math.max(0, rs.getInt("target_item_id")),
					Math.max(1, rs.getInt("complete_exp")),
					rs.getString("title_en"),
					rs.getString("desc_en"),
					rs.getString("title_pt"),
					rs.getString("desc_pt")
				));
			}
		} catch (Exception e) {
			log.error("DaevaPassDAO: failed to load daeva_pass_missions", e);
		}
		return list;
	}

	public static List<RewardDef> loadRewards() {
		List<RewardDef> list = new ArrayList<>();
		String sql = "SELECT reward_id, season_id, pass_level, basic_item1, basic_count1, basic_item2, basic_count2, "
			+ "unlock_item1, unlock_count1, unlock_item2, unlock_count2 FROM daeva_pass_rewards ORDER BY season_id ASC, pass_level ASC";
		try (Connection con = DatabaseFactory.getConnection();
		     PreparedStatement ps = con.prepareStatement(sql);
		     ResultSet rs = ps.executeQuery()) {
			while (rs.next()) {
				list.add(new RewardDef(
					rs.getInt("reward_id"),
					rs.getInt("season_id"),
					rs.getInt("pass_level"),
					rs.getInt("basic_item1"),
					rs.getInt("basic_count1"),
					rs.getInt("basic_item2"),
					rs.getInt("basic_count2"),
					rs.getInt("unlock_item1"),
					rs.getInt("unlock_count1"),
					rs.getInt("unlock_item2"),
					rs.getInt("unlock_count2")
				));
			}
		} catch (Exception e) {
			log.error("DaevaPassDAO: failed to load daeva_pass_rewards", e);
		}
		return list;
	}

	/**
	 * Atomically replaces the active Daeva Pass season, its generated rewards and missions,
	 * updates the persistent cycle state, and optionally resets all player pass progress.
	 */
	public static boolean saveGeneratedSeason(
		SeasonState state,
		SeasonDef season,
		List<RewardDef> rewards,
		List<MissionDef> missions,
		boolean resetPlayerProgress
	) {
		try (Connection con = DatabaseFactory.getConnection()) {
			boolean prevAutoCommit = con.getAutoCommit();
			con.setAutoCommit(false);
			try {
				try (Statement st = con.createStatement()) {
					st.executeUpdate("DELETE FROM daeva_pass_missions");
					st.executeUpdate("DELETE FROM daeva_pass_rewards");
					st.executeUpdate("DELETE FROM daeva_pass_seasons");
					st.executeUpdate("DELETE FROM daeva_pass_season_state");
					if (resetPlayerProgress) {
						st.executeUpdate("DELETE FROM player_battle_pass_quest");
						st.executeUpdate("DELETE FROM player_battle_pass_reward");
						st.executeUpdate("DELETE FROM player_battle_pass");
					}
				}

				try (PreparedStatement ps = con.prepareStatement(
					"INSERT INTO daeva_pass_seasons (season_id, name, max_level, duration_days, enabled) VALUES (?, ?, ?, ?, 1)")) {
					ps.setInt(1, season.seasonId());
					ps.setString(2, season.name());
					ps.setInt(3, season.maxLevel());
					ps.setInt(4, season.durationDays());
					ps.executeUpdate();
				}

				try (PreparedStatement ps = con.prepareStatement(
					"INSERT INTO daeva_pass_rewards (reward_id, season_id, pass_level, basic_item1, basic_count1, basic_item2, basic_count2, "
					+ "unlock_item1, unlock_count1, unlock_item2, unlock_count2) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")) {
					for (RewardDef r : rewards) {
						ps.setInt(1, r.rewardId());
						ps.setInt(2, r.seasonId());
						ps.setInt(3, r.passLevel());
						ps.setInt(4, r.basicItem1());
						ps.setInt(5, r.basicCount1());
						ps.setInt(6, r.basicItem2());
						ps.setInt(7, r.basicCount2());
						ps.setInt(8, r.unlockItem1());
						ps.setInt(9, r.unlockCount1());
						ps.setInt(10, r.unlockItem2());
						ps.setInt(11, r.unlockCount2());
						ps.addBatch();
					}
					ps.executeBatch();
				}

				try (PreparedStatement ps = con.prepareStatement(
					"INSERT INTO daeva_pass_missions (event_id, season_id, category, mission_type, target_count, window_seconds, map_id, "
					+ "target_item_id, complete_exp, title_en, desc_en, title_pt, desc_pt, enabled) "
					+ "VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1)")) {
					for (MissionDef m : missions) {
						ps.setInt(1, m.eventId());
						ps.setInt(2, m.seasonId());
						ps.setString(3, m.category().name());
						ps.setString(4, m.missionType());
						ps.setInt(5, m.targetCount());
						ps.setInt(6, m.windowSeconds());
						ps.setInt(7, m.mapId());
						ps.setInt(8, m.targetItemId());
						ps.setInt(9, m.completeExp());
						ps.setString(10, m.titleEn());
						ps.setString(11, m.descEn());
						ps.setString(12, m.titlePt());
						ps.setString(13, m.descPt());
						ps.addBatch();
					}
					ps.executeBatch();
				}

				try (PreparedStatement ps = con.prepareStatement(
					"INSERT INTO daeva_pass_season_state (id, cycle_index, season_id, seed, start_sec, end_sec, generated_at) "
					+ "VALUES (1, ?, ?, ?, ?, ?, ?)")) {
					ps.setLong(1, state.cycleIndex());
					ps.setInt(2, state.seasonId());
					ps.setLong(3, state.seed());
					ps.setLong(4, state.startSec());
					ps.setLong(5, state.endSec());
					ps.setLong(6, state.generatedAt());
					ps.executeUpdate();
				}

				con.commit();
				return true;
			} catch (SQLException e) {
				con.rollback();
				throw e;
			} finally {
				con.setAutoCommit(prevAutoCommit);
			}
		} catch (Exception e) {
			log.error("DaevaPassDAO: failed to save generated season cycle {}", state.cycleIndex(), e);
			return false;
		}
	}
}
