package com.aionemu.gameserver.dao;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.List;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;
import com.aionemu.gameserver.model.templates.battle_pass.BattleQuestType;

/**
 * Database-backed Daeva Pass configuration DAO:
 * loads active seasons, categorized missions (DAILY / WEEKLY / SEASON),
 * and escalating Kinah + Quna reward tiers directly from MySQL.
 */
public final class DaevaPassDAO {

	private static final Logger log = LoggerFactory.getLogger(DaevaPassDAO.class);

	public record SeasonDef(int seasonId, String name, int maxLevel, int durationDays) {}

	public record MissionDef(
		int eventId,
		int seasonId,
		BattleQuestType category,
		String missionType,
		int targetCount,
		int windowSeconds,
		int mapId,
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

	private static final String CREATE_SEASONS =
		"CREATE TABLE IF NOT EXISTS `daeva_pass_seasons` (" +
		"  `season_id` INT NOT NULL," +
		"  `name` VARCHAR(64) NOT NULL," +
		"  `max_level` INT NOT NULL DEFAULT 40," +
		"  `duration_days` INT NOT NULL DEFAULT 30," +
		"  `enabled` TINYINT(1) NOT NULL DEFAULT 1," +
		"  PRIMARY KEY (`season_id`)" +
		") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";

	private static final String CREATE_MISSIONS =
		"CREATE TABLE IF NOT EXISTS `daeva_pass_missions` (" +
		"  `event_id` INT NOT NULL," +
		"  `season_id` INT NOT NULL," +
		"  `category` ENUM('DAILY','WEEKLY','SEASON') NOT NULL," +
		"  `mission_type` VARCHAR(32) NOT NULL," +
		"  `target_count` INT NOT NULL DEFAULT 1," +
		"  `window_seconds` INT NOT NULL DEFAULT 0," +
		"  `map_id` INT NOT NULL DEFAULT 0," +
		"  `complete_exp` INT NOT NULL DEFAULT 25," +
		"  `title_en` VARCHAR(120) NOT NULL," +
		"  `desc_en` VARCHAR(255) NOT NULL," +
		"  `title_pt` VARCHAR(120) NOT NULL," +
		"  `desc_pt` VARCHAR(255) NOT NULL," +
		"  `enabled` TINYINT(1) NOT NULL DEFAULT 1," +
		"  PRIMARY KEY (`event_id`)," +
		"  KEY `idx_dp_missions_season` (`season_id`, `category`, `enabled`)" +
		") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";

	private static final String CREATE_REWARDS =
		"CREATE TABLE IF NOT EXISTS `daeva_pass_rewards` (" +
		"  `reward_id` INT NOT NULL," +
		"  `season_id` INT NOT NULL," +
		"  `pass_level` INT NOT NULL," +
		"  `basic_item1` INT NOT NULL DEFAULT 182400001," +
		"  `basic_count1` INT NOT NULL DEFAULT 25000," +
		"  `basic_item2` INT NOT NULL DEFAULT 182499000," +
		"  `basic_count2` INT NOT NULL DEFAULT 10," +
		"  `unlock_item1` INT NOT NULL DEFAULT 182400001," +
		"  `unlock_count1` INT NOT NULL DEFAULT 35000," +
		"  `unlock_item2` INT NOT NULL DEFAULT 182499000," +
		"  `unlock_count2` INT NOT NULL DEFAULT 15," +
		"  PRIMARY KEY (`reward_id`)," +
		"  UNIQUE KEY `uk_dp_rewards_season_lvl` (`season_id`, `pass_level`)" +
		") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";

	private DaevaPassDAO() {
	}

	public static void ensureTables() {
		try (Connection con = DatabaseFactory.getConnection(); Statement st = con.createStatement()) {
			st.execute(CREATE_SEASONS);
			st.execute(CREATE_MISSIONS);
			st.execute(CREATE_REWARDS);
		} catch (Exception e) {
			log.error("DaevaPassDAO: failed to ensure tables", e);
		}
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
		String sql = "SELECT event_id, season_id, category, mission_type, target_count, window_seconds, map_id, complete_exp, "
			+ "title_en, desc_en, title_pt, desc_pt FROM daeva_pass_missions WHERE enabled = 1 ORDER BY season_id ASC, event_id ASC";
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
}
