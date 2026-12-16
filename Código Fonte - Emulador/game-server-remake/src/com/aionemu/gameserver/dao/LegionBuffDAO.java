package com.aionemu.gameserver.dao;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;
import com.aionemu.gameserver.services.LegionBuffService.BuffNode;
import com.aionemu.gameserver.services.LegionBuffService.UserLegionBuff;

/**
 * MySQL + SQLite HA persistence for Classic 5.0 Legion Buff Trees and active player Legion buffs.
 *
 * @author Lost Academy Group
 */
public final class LegionBuffDAO {

	private static final Logger log = LoggerFactory.getLogger(LegionBuffDAO.class);
	private static volatile boolean tablesChecked = false;

	private static final String CREATE_TREES_MYSQL = "CREATE TABLE IF NOT EXISTS `legion_buff_trees` (" +
		"  `legion_id` INT NOT NULL," +
		"  `tree_id` INT NOT NULL," +
		"  `step_id` INT NOT NULL," +
		"  `choice_id` INT NOT NULL DEFAULT 1," +
		"  `enchant_level` INT NOT NULL DEFAULT 1," +
		"  `is_active_tree` TINYINT(1) NOT NULL DEFAULT 0," +
		"  PRIMARY KEY (`legion_id`, `tree_id`, `step_id`)," +
		"  CONSTRAINT `legion_buff_trees_legion_fk` FOREIGN KEY (`legion_id`) REFERENCES `legions` (`id`) ON DELETE CASCADE ON UPDATE CASCADE" +
		") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";

	private static final String CREATE_TREES_SQLITE = "CREATE TABLE IF NOT EXISTS legion_buff_trees (" +
		"  legion_id INTEGER NOT NULL," +
		"  tree_id INTEGER NOT NULL," +
		"  step_id INTEGER NOT NULL," +
		"  choice_id INTEGER NOT NULL DEFAULT 1," +
		"  enchant_level INTEGER NOT NULL DEFAULT 1," +
		"  is_active_tree INTEGER NOT NULL DEFAULT 0," +
		"  PRIMARY KEY (legion_id, tree_id, step_id)" +
		")";

	private static final String CREATE_PLAYER_MYSQL = "CREATE TABLE IF NOT EXISTS `player_legion_buffs` (" +
		"  `player_id` INT NOT NULL," +
		"  `tree_id` INT NOT NULL," +
		"  `step_id` INT NOT NULL," +
		"  `choice_id` INT NOT NULL DEFAULT 1," +
		"  `enchant_level` INT NOT NULL DEFAULT 1," +
		"  `expire_time` BIGINT NOT NULL," +
		"  PRIMARY KEY (`player_id`, `tree_id`, `step_id`)," +
		"  CONSTRAINT `player_legion_buffs_player_fk` FOREIGN KEY (`player_id`) REFERENCES `players` (`id`) ON DELETE CASCADE ON UPDATE CASCADE" +
		") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";

	private static final String CREATE_PLAYER_SQLITE = "CREATE TABLE IF NOT EXISTS player_legion_buffs (" +
		"  player_id INTEGER NOT NULL," +
		"  tree_id INTEGER NOT NULL," +
		"  step_id INTEGER NOT NULL," +
		"  choice_id INTEGER NOT NULL DEFAULT 1," +
		"  enchant_level INTEGER NOT NULL DEFAULT 1," +
		"  expire_time INTEGER NOT NULL," +
		"  PRIMARY KEY (player_id, tree_id, step_id)" +
		")";

	public record LoadedLegionTree(int activeTreeId, List<BuffNode> nodes) {
	}

	private LegionBuffDAO() {
	}

	private static void ensureTables(Connection con) {
		if (!tablesChecked) {
			try (Statement s = con.createStatement()) {
				boolean isSqlite = con.getMetaData().getDatabaseProductName().toLowerCase(Locale.ROOT).contains("sqlite");
				s.executeUpdate(isSqlite ? CREATE_TREES_SQLITE : CREATE_TREES_MYSQL);
				s.executeUpdate(isSqlite ? CREATE_PLAYER_SQLITE : CREATE_PLAYER_MYSQL);
				tablesChecked = true;
			} catch (Exception e) {
				log.warn("Could not ensure legion buff tables: " + e.getMessage());
			}
		}
	}

	public static LoadedLegionTree loadLegionTree(int legionId) {
		List<BuffNode> nodes = new ArrayList<>();
		int activeTreeId = 0;
		try (Connection con = DatabaseFactory.getConnection()) {
			ensureTables(con);
			try (PreparedStatement stmt = con.prepareStatement(
				"SELECT tree_id, step_id, choice_id, enchant_level, is_active_tree FROM legion_buff_trees WHERE legion_id = ?")) {
				stmt.setInt(1, legionId);
				try (ResultSet rs = stmt.executeQuery()) {
					while (rs.next()) {
						int treeId = rs.getInt("tree_id");
						int stepId = rs.getInt("step_id");
						int choiceId = rs.getInt("choice_id");
						int enchantLevel = rs.getInt("enchant_level");
						boolean isActive = rs.getInt("is_active_tree") != 0;
						if (isActive) {
							activeTreeId = treeId;
						}
						nodes.add(new BuffNode(treeId, stepId, choiceId, enchantLevel));
					}
				}
			}
		} catch (Exception e) {
			log.warn("Could not load legion buff tree for legion {}: {}", legionId, e.getMessage());
		}
		return new LoadedLegionTree(activeTreeId, nodes);
	}

	public static void storeNode(int legionId, BuffNode node, boolean isActiveTree) {
		try (Connection con = DatabaseFactory.getConnection()) {
			ensureTables(con);
			try (PreparedStatement stmt = con.prepareStatement(
				"REPLACE INTO legion_buff_trees (legion_id, tree_id, step_id, choice_id, enchant_level, is_active_tree) VALUES (?, ?, ?, ?, ?, ?)")) {
				stmt.setInt(1, legionId);
				stmt.setInt(2, node.treeId());
				stmt.setInt(3, node.buffId());
				stmt.setInt(4, node.state());
				stmt.setInt(5, node.param());
				stmt.setInt(6, isActiveTree ? 1 : 0);
				stmt.executeUpdate();
			}
		} catch (SQLException e) {
			log.error("Could not store legion buff node for legion " + legionId, e);
		}
	}

	public static void updateActiveTree(int legionId, int activeTreeId) {
		try (Connection con = DatabaseFactory.getConnection()) {
			ensureTables(con);
			try (PreparedStatement reset = con.prepareStatement("UPDATE legion_buff_trees SET is_active_tree = 0 WHERE legion_id = ?")) {
				reset.setInt(1, legionId);
				reset.executeUpdate();
			}
			if (activeTreeId > 0) {
				int updated;
				try (PreparedStatement set = con.prepareStatement(
					"UPDATE legion_buff_trees SET is_active_tree = 1 WHERE legion_id = ? AND tree_id = ?")) {
					set.setInt(1, legionId);
					set.setInt(2, activeTreeId);
					updated = set.executeUpdate();
				}
				if (updated == 0) {
					try (PreparedStatement ins = con.prepareStatement(
						"REPLACE INTO legion_buff_trees (legion_id, tree_id, step_id, choice_id, enchant_level, is_active_tree) VALUES (?, ?, 0, 1, 0, 1)")) {
						ins.setInt(1, legionId);
						ins.setInt(2, activeTreeId);
						ins.executeUpdate();
					}
				}
			}
		} catch (SQLException e) {
			log.error("Could not update active legion buff tree for legion " + legionId, e);
		}
	}

	public static void deleteLegion(int legionId) {
		try (Connection con = DatabaseFactory.getConnection()) {
			ensureTables(con);
			try (PreparedStatement stmt = con.prepareStatement("DELETE FROM legion_buff_trees WHERE legion_id = ?")) {
				stmt.setInt(1, legionId);
				stmt.executeUpdate();
			}
		} catch (SQLException e) {
			log.error("Could not delete legion buff trees for legion " + legionId, e);
		}
	}

	public static List<UserLegionBuff> loadPlayerBuffs(int playerId, long nowSec) {
		List<UserLegionBuff> result = new ArrayList<>();
		try (Connection con = DatabaseFactory.getConnection()) {
			ensureTables(con);
			try (PreparedStatement stmt = con.prepareStatement(
				"SELECT tree_id, step_id, choice_id, enchant_level, expire_time FROM player_legion_buffs WHERE player_id = ? AND expire_time > ?")) {
				stmt.setInt(1, playerId);
				stmt.setLong(2, nowSec);
				try (ResultSet rs = stmt.executeQuery()) {
					while (rs.next()) {
						result.add(new UserLegionBuff(
							rs.getInt("tree_id"),
							rs.getInt("step_id"),
							rs.getInt("choice_id"),
							rs.getInt("enchant_level"),
							rs.getLong("expire_time"),
							0,
							0,
							false
						));
					}
				}
			}
		} catch (Exception e) {
			log.warn("Could not load player legion buffs for {}: {}", playerId, e.getMessage());
		}
		return result;
	}

	public static void storePlayerBuff(int playerId, UserLegionBuff buff) {
		try (Connection con = DatabaseFactory.getConnection()) {
			ensureTables(con);
			try (PreparedStatement stmt = con.prepareStatement(
				"REPLACE INTO player_legion_buffs (player_id, tree_id, step_id, choice_id, enchant_level, expire_time) VALUES (?, ?, ?, ?, ?, ?)")) {
				stmt.setInt(1, playerId);
				stmt.setInt(2, buff.treeId());
				stmt.setInt(3, buff.buffId());
				stmt.setInt(4, buff.level());
				stmt.setInt(5, buff.param4());
				stmt.setLong(6, buff.expireTime());
				stmt.executeUpdate();
			}
		} catch (SQLException e) {
			log.error("Could not store player legion buff for player " + playerId, e);
		}
	}

	public static void deletePlayerBuffs(int playerId) {
		try (Connection con = DatabaseFactory.getConnection()) {
			ensureTables(con);
			try (PreparedStatement stmt = con.prepareStatement("DELETE FROM player_legion_buffs WHERE player_id = ?")) {
				stmt.setInt(1, playerId);
				stmt.executeUpdate();
			}
		} catch (SQLException e) {
			log.error("Could not delete player legion buffs for player " + playerId, e);
		}
	}
}
