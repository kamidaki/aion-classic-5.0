package com.aionemu.gameserver.dao;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;

/**
 * Persistence for Rank #1 Combat Talent ranking comments (MySQL + SQLite HA compatible).
 *
 * @author Lost Academy Group
 */
public final class RankingCommentDAO {

	private static final Logger log = LoggerFactory.getLogger(RankingCommentDAO.class);
	private static volatile boolean tableChecked = false;

	private static final String CREATE_MYSQL = "CREATE TABLE IF NOT EXISTS `ranking_comments` (" +
		"  `player_id` INT NOT NULL," +
		"  `comment` VARCHAR(64) NOT NULL DEFAULT ''," +
		"  `updated_at` TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP," +
		"  PRIMARY KEY (`player_id`)," +
		"  CONSTRAINT `ranking_comments_player_fk` FOREIGN KEY (`player_id`) REFERENCES `players` (`id`) ON DELETE CASCADE ON UPDATE CASCADE" +
		") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";

	private static final String CREATE_SQLITE = "CREATE TABLE IF NOT EXISTS ranking_comments (" +
		"  player_id INTEGER NOT NULL," +
		"  comment TEXT NOT NULL DEFAULT ''," +
		"  updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP," +
		"  PRIMARY KEY (player_id)" +
		")";

	private RankingCommentDAO() {
	}

	private static void ensureTable(Connection con) {
		if (!tableChecked) {
			try (Statement s = con.createStatement()) {
				boolean isSqlite = con.getMetaData().getDatabaseProductName().toLowerCase(Locale.ROOT).contains("sqlite");
				s.executeUpdate(isSqlite ? CREATE_SQLITE : CREATE_MYSQL);
				tableChecked = true;
			} catch (Exception e) {
				log.warn("Could not ensure ranking_comments table: " + e.getMessage());
			}
		}
	}

	public static Map<Integer, String> loadAll() {
		Map<Integer, String> comments = new HashMap<>();
		try (Connection con = DatabaseFactory.getConnection()) {
			ensureTable(con);
			try (PreparedStatement stmt = con.prepareStatement("SELECT player_id, comment FROM ranking_comments");
				 ResultSet rs = stmt.executeQuery()) {
				while (rs.next()) {
					comments.put(rs.getInt("player_id"), rs.getString("comment"));
				}
			}
		} catch (Exception e) {
			log.warn("Could not load ranking comments: " + e.getMessage());
		}
		return comments;
	}

	public static boolean store(int playerId, String comment) {
		if (playerId <= 0)
			return false;
		try (Connection con = DatabaseFactory.getConnection()) {
			ensureTable(con);
			try (PreparedStatement stmt = con.prepareStatement("REPLACE INTO ranking_comments (player_id, comment) VALUES (?, ?)")) {
				stmt.setInt(1, playerId);
				stmt.setString(2, comment == null ? "" : comment);
				stmt.executeUpdate();
				return true;
			}
		} catch (SQLException e) {
			log.error("Could not store ranking comment for player " + playerId, e);
			return false;
		}
	}
}
