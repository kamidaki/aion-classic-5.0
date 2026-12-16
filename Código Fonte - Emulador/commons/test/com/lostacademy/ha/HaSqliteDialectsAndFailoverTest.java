package com.lostacademy.ha;

import static org.junit.jupiter.api.Assertions.*;

import java.nio.file.Path;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.util.List;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import com.lostacademy.ha.OutboxJournalDao.TypedParam;
import com.lostacademy.ha.SqlDialectTranslator.TranslatedSql;
import com.lostacademy.ha.SqliteSchemaBootstrap.Domain;

/**
 * Verifies MySQL->SQLite DDL/DML dialect translation, PK manifest coverage,
 * SQLite schema bootstrap integrity, additive Quna upserts, and outbox journaling.
 *
 * @author Lost Academy Group
 */
class HaSqliteDialectsAndFailoverTest {

	@TempDir
	Path tempDir;

	@Test
	void translatesAdditiveQunaUpsertWithoutDestructiveReplace() {
		String mysql = "INSERT INTO `account_quna` (`account_id`, `quna`) VALUES (?, ?) "
			+ "ON DUPLICATE KEY UPDATE `quna` = `quna` + VALUES(`quna`)";
		TranslatedSql tr = SqlDialectTranslator.translate(mysql);
		assertFalse(tr.externalWebOnly());
		assertTrue(tr.isDml());
		assertTrue(tr.sqliteSql().contains("ON CONFLICT(\"account_id\") DO UPDATE SET"),
			"Expected ON CONFLICT(\"account_id\") DO UPDATE SET, got: " + tr.sqliteSql());
		assertTrue(tr.sqliteSql().contains("excluded.\"quna\""),
			"Expected excluded.\"quna\", got: " + tr.sqliteSql());
		assertFalse(tr.sqliteSql().toUpperCase().contains("INSERT OR REPLACE"),
			"Additive Quna upsert must NOT degrade into INSERT OR REPLACE");
	}

	@Test
	void translatesMysqlCreateTableDdlToSqliteCleanly() {
		String mysqlDdl = "CREATE TABLE IF NOT EXISTS `sample_ha_table` ("
			+ "`id` INT UNSIGNED NOT NULL AUTO_INCREMENT, "
			+ "`name` VARCHAR(64) NOT NULL, "
			+ "`flags` TINYINT(1) DEFAULT 0, "
			+ "PRIMARY KEY (`id`), "
			+ "KEY `idx_name` (`name`)"
			+ ") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;";
		TranslatedSql tr = SqlDialectTranslator.translate(mysqlDdl);
		assertFalse(tr.sqliteSql().contains("ENGINE="));
		assertFalse(tr.sqliteSql().contains("CHARSET"));
		assertFalse(tr.sqliteSql().contains("UNSIGNED"));
		assertFalse(tr.sqliteSql().contains("AUTO_INCREMENT"));
	}

	@Test
	void pkManifestCoversAllClassic50Tables() {
		assertTrue(SqlDialectTranslator.getPkManifest().containsKey("account_quna"));
		assertTrue(SqlDialectTranslator.getPkManifest().containsKey("player_appearance_cooldown"));
		assertTrue(SqlDialectTranslator.getPkManifest().containsKey("br_appearance_cooldown"));
		assertTrue(SqlDialectTranslator.getPkManifest().containsKey("player_battle_pass"));
		assertTrue(SqlDialectTranslator.getPkManifest().containsKey("player_battle_pass_reward"));
		assertTrue(SqlDialectTranslator.getPkManifest().containsKey("player_battle_pass_quest"));
		assertEquals(java.util.List.of("id", "player_id", "season_cycle"),
			SqlDialectTranslator.getPkManifest().get("player_battle_pass"));
		assertEquals(java.util.List.of("id", "player_id", "season_id", "season_cycle"),
			SqlDialectTranslator.getPkManifest().get("player_battle_pass_reward"));
		// Retired static-content tables moved strictly to /data/static_data/ must NOT exist in pk_manifest
		assertFalse(SqlDialectTranslator.getPkManifest().containsKey("daeva_pass_seasons"));
		assertFalse(SqlDialectTranslator.getPkManifest().containsKey("daeva_pass_missions"));
		assertFalse(SqlDialectTranslator.getPkManifest().containsKey("daeva_pass_rewards"));
		assertFalse(SqlDialectTranslator.getPkManifest().containsKey("daeva_pass_season_state"));
		assertFalse(SqlDialectTranslator.getPkManifest().containsKey("aionlook_shop"));
		assertFalse(SqlDialectTranslator.getPkManifest().containsKey("aionlook_shop_rotation"));
	}

	@Test
	void sqliteBootstrapSupportsQunaAdditiveUpsertSeparateCooldownsAndOutbox() throws Exception {
		SqliteSchemaBootstrap gsBoot = new SqliteSchemaBootstrap(Domain.GS1_GAMEFORGE, tempDir);
		try {
			assertEquals("ok", gsBoot.getLastIntegrityResult().toLowerCase());
			try (Connection con = gsBoot.getConnection()) {
				String qunaUpsert = SqlDialectTranslator.translate(
					"INSERT INTO `account_quna` (`account_id`, `quna`) VALUES (?, ?) "
						+ "ON DUPLICATE KEY UPDATE `quna` = `quna` + VALUES(`quna`)"
				).sqliteSql();

				try (PreparedStatement ps = con.prepareStatement(qunaUpsert)) {
					ps.setInt(1, 42);
					ps.setLong(2, 100L);
					ps.executeUpdate();
					ps.setInt(1, 42);
					ps.setLong(2, 50L);
					ps.executeUpdate();
				}
				try (PreparedStatement ps = con.prepareStatement("SELECT quna FROM account_quna WHERE account_id = ?")) {
					ps.setInt(1, 42);
					try (ResultSet rs = ps.executeQuery()) {
						assertTrue(rs.next());
						assertEquals(150L, rs.getLong(1), "Additive Quna upsert must sum 100 + 50 = 150");
					}
				}

				// Separate appearance and gender cooldowns persisted cleanly in SQLite
				try (PreparedStatement ps = con.prepareStatement(
					"INSERT INTO player_appearance_cooldown(player_id, last_appearance_ms, last_gender_ms) VALUES (?, ?, ?)")) {
					ps.setInt(1, 777);
					ps.setLong(2, 1_000_000L);
					ps.setLong(3, 0L);
					ps.executeUpdate();
				}
				try (PreparedStatement ps = con.prepareStatement(
					"SELECT last_appearance_ms, last_gender_ms FROM player_appearance_cooldown WHERE player_id = 777");
					 ResultSet rs = ps.executeQuery()) {
					assertTrue(rs.next());
					assertEquals(1_000_000L, rs.getLong(1));
					assertEquals(0L, rs.getLong(2));
				}

				// Outbox journal roundtrip
				OutboxJournalDao outbox = new OutboxJournalDao();
				outbox.enqueueSingle(con, "aionclassic_gs", "account:42",
					"UPDATE account_quna SET quna = quna - ? WHERE account_id = ? AND quna >= ?",
					List.of(TypedParam.fromValue(25L), TypedParam.fromValue(42), TypedParam.fromValue(25L)));
				List<OutboxEntry> pending = outbox.findNextPendingBatch(con, 10);
				assertEquals(1, pending.size());
				assertEquals("account:42", pending.get(0).entityScope());
				assertEquals("PENDING", pending.get(0).status());
			}
		} finally {
			gsBoot.shutdown();
		}
	}
}
