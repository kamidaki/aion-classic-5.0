package com.lostacademy.ha;

import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.PosixFilePermission;
import java.sql.Connection;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.EnumSet;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.concurrent.locks.ReentrantLock;

import javax.sql.DataSource;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.zaxxer.hikari.HikariConfig;
import com.zaxxer.hikari.HikariDataSource;

/**
 * Resolves the partitioned SQLite database file for the running Aion Classic 5.0 server domain
 * (LoginServer, ChatServer, GameForge, Remake, BattleRoyale), initializes WAL journaling and
 * schema DDL from embedded {@code /sqlite/schema_*.sql} resources, and validates DB integrity.
 *
 * @author Lost Academy Group
 */
public final class SqliteSchemaBootstrap {

	private static final Logger log = LoggerFactory.getLogger(SqliteSchemaBootstrap.class);
	private static final int SCHEMA_VERSION = 1;

	public enum Domain {
		AUTH_SECURITY("auth_security", "auth_security.db", "/sqlite/schema_ls.sql", "aionclassic_ls", true),
		CHAT_MESSAGING("chat_messaging", "chat_messaging.db", "/sqlite/schema_cs.sql", "aionclassic_cs", true),
		GS1_GAMEFORGE("gs1_gameforge", "gs1_gameforge.db", "/sqlite/schema_gs.sql", "aionclassic_gs", true),
		GS2_REMAKE("gs2_remake", "gs2_remake.db", "/sqlite/schema_gs.sql", "aionclassic_gs2", true),
		GS3_BATTLEROYALE("gs3_battleroyale", "gs3_battleroyale.db", "/sqlite/schema_gs.sql", "aionclassic_gs3", true);

		private final String key;
		private final String dbFileName;
		private final String schemaResource;
		private final String defaultSchemaName;
		private final boolean hasOutbox;

		Domain(String key, String dbFileName, String schemaResource, String defaultSchemaName, boolean hasOutbox) {
			this.key = key;
			this.dbFileName = dbFileName;
			this.schemaResource = schemaResource;
			this.defaultSchemaName = defaultSchemaName;
			this.hasOutbox = hasOutbox;
		}

		public String key() {
			return key;
		}

		public String dbFileName() {
			return dbFileName;
		}

		public String schemaResource() {
			return schemaResource;
		}

		public String defaultSchemaName() {
			return defaultSchemaName;
		}

		public boolean hasOutbox() {
			return hasOutbox;
		}
	}

	private final Domain domain;
	private final Path sqliteDir;
	private final Path dbFile;
	private final HikariDataSource sqliteDataSource;
	private final ReentrantLock writeLock = new ReentrantLock(true);
	private volatile String lastIntegrityResult = "NOT_CHECKED";
	private volatile long lastIntegrityCheckMs = 0L;

	public SqliteSchemaBootstrap(Domain domain, Path sqliteDir) throws SQLException {
		this.domain = domain;
		this.sqliteDir = sqliteDir.toAbsolutePath().normalize();
		this.dbFile = this.sqliteDir.resolve(domain.dbFileName());

		ensureDirectoryPermissions(this.sqliteDir);
		this.sqliteDataSource = createSqlitePool(this.dbFile);
		initializeSchema();
		ensureFilePermissions(this.dbFile);
		runIntegrityCheck();
	}

	public static Domain resolveDomain(String configuredDomain, String jdbcUrl) {
		return resolveDomain(null, configuredDomain, jdbcUrl);
	}

	public static Domain resolveDomain(String serverKey, String configuredDomain, String jdbcUrl) {
		if (configuredDomain != null && !configuredDomain.isBlank() && !"auto".equalsIgnoreCase(configuredDomain.trim())) {
			Domain parsed = matchDomainToken(configuredDomain.trim());
			if (parsed != null) {
				return parsed;
			}
		}
		if (serverKey != null && !serverKey.isBlank()) {
			Domain parsed = matchDomainToken(serverKey.trim());
			if (parsed != null) {
				return parsed;
			}
		}
		return inferFromUrl(jdbcUrl);
	}

	private static Domain matchDomainToken(String token) {
		return switch (token.toLowerCase(Locale.ROOT)) {
			case "auth_security", "ls", "login", "loginserver" -> Domain.AUTH_SECURITY;
			case "chat_messaging", "cs", "chat", "chatserver" -> Domain.CHAT_MESSAGING;
			case "gs1_gameforge", "gameforge", "gf", "gs1", "gs", "gameserver", "gameserver1" -> Domain.GS1_GAMEFORGE;
			case "gs2_remake", "remake", "rm", "gs2", "gameserver2" -> Domain.GS2_REMAKE;
			case "gs3_battleroyale", "battleroyale", "br", "gs3", "gameserver3" -> Domain.GS3_BATTLEROYALE;
			default -> null;
		};
	}

	private static Domain inferFromUrl(String jdbcUrl) {
		if (jdbcUrl != null) {
			String lower = jdbcUrl.toLowerCase(Locale.ROOT);
			if (lower.contains("aionclassic_gs3") || lower.contains("battleroyale")) {
				return Domain.GS3_BATTLEROYALE;
			}
			if (lower.contains("aionclassic_gs2") || lower.contains("remake")) {
				return Domain.GS2_REMAKE;
			}
			if (lower.contains("aionclassic_gs") || lower.contains("gameforge")) {
				return Domain.GS1_GAMEFORGE;
			}
			if (lower.contains("aionclassic_cs") || lower.contains("aionbrasil_cs")) {
				return Domain.CHAT_MESSAGING;
			}
			if (lower.contains("aionclassic_ls") || lower.contains("aionbrasil_ls")) {
				return Domain.AUTH_SECURITY;
			}
		}
		// Infer from current working directory name as last resort
		String dirName = Path.of("").toAbsolutePath().getFileName() != null
			? Path.of("").toAbsolutePath().getFileName().toString().toLowerCase(Locale.ROOT)
			: "";
		if (dirName.contains("login")) return Domain.AUTH_SECURITY;
		if (dirName.contains("chat")) return Domain.CHAT_MESSAGING;
		if (dirName.contains("battleroyale")) return Domain.GS3_BATTLEROYALE;
		if (dirName.contains("remake")) return Domain.GS2_REMAKE;
		return Domain.GS1_GAMEFORGE;
	}

	public static Path resolveSqliteDirectory(String configuredDir) {
		if (configuredDir != null && !configuredDir.isBlank()) {
			return Path.of(configuredDir.trim()).toAbsolutePath().normalize();
		}
		Path cwd = Path.of("").toAbsolutePath().normalize();
		Path[] existingCandidates = {
			cwd.resolve("Config/sqlite_ha"),
			cwd.resolve("../Config/sqlite_ha"),
			cwd.resolve("../../Config/sqlite_ha"),
			cwd.resolve("../Emulador - Produto Final/Config/sqlite_ha"),
			cwd.resolve("../../Emulador - Produto Final/Config/sqlite_ha")
		};
		for (Path candidate : existingCandidates) {
			Path norm = candidate.normalize();
			if (Files.isDirectory(norm)) {
				return norm;
			}
		}
		// Prefer sibling Config/sqlite_ha when running inside a server subdirectory (e.g., LoginServer/, GameServer-GameForge/)
		if (Files.isDirectory(cwd.resolve("../Config"))) {
			return cwd.resolve("../Config/sqlite_ha").normalize();
		}
		if (Files.isDirectory(cwd.resolve("Config"))) {
			return cwd.resolve("Config/sqlite_ha").normalize();
		}
		if (Files.isDirectory(cwd.resolve("config"))) {
			return cwd.resolve("../Config/sqlite_ha").normalize();
		}
		return cwd.resolve("Config/sqlite_ha").normalize();
	}

	private HikariDataSource createSqlitePool(Path targetDb) {
		String jdbcUrl = "jdbc:sqlite:" + targetDb.toAbsolutePath();
		HikariConfig hc = new HikariConfig();
		hc.setDriverClassName("org.sqlite.JDBC");
		hc.setJdbcUrl(jdbcUrl);
		hc.setPoolName("sqlite-" + domain.key());
		hc.setMaximumPoolSize(4);
		hc.setMinimumIdle(1);
		hc.setConnectionTimeout(15_000L);
		hc.addDataSourceProperty("date_class", "TEXT");
		hc.addDataSourceProperty("date_string_format", "yyyy-MM-dd HH:mm:ss");
		hc.setConnectionInitSql("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = OFF; PRAGMA busy_timeout = 10000;");
		return new HikariDataSource(hc);
	}

	private void initializeSchema() throws SQLException {
		List<String> statements = loadSchemaStatements(domain.schemaResource());
		acquireWriteLock();
		try (Connection conn = sqliteDataSource.getConnection()) {
			try (Statement pragmaStmt = conn.createStatement()) {
				pragmaStmt.execute("PRAGMA journal_mode=WAL");
				pragmaStmt.execute("PRAGMA synchronous=NORMAL");
				pragmaStmt.execute("PRAGMA foreign_keys=OFF");
				pragmaStmt.execute("PRAGMA busy_timeout=10000");
			}
			boolean prevAutoCommit = conn.getAutoCommit();
			conn.setAutoCommit(false);
			try (Statement stmt = conn.createStatement()) {
				for (String sql : statements) {
					stmt.execute(sql);
				}
				ensureDomainCompatMigrations(conn, domain);
				stmt.execute("INSERT OR IGNORE INTO schema_meta(version, applied_at_ms, domain) VALUES ("
					+ SCHEMA_VERSION + ", " + System.currentTimeMillis() + ", '" + domain.key() + "')");
				if (domain.hasOutbox()) {
					stmt.execute("INSERT OR IGNORE INTO sync_checkpoint(id, server_id, last_mysql_pull_ms, last_outbox_ack_seq, last_reconcile_status, last_error) "
						+ "VALUES (1, '" + domain.key() + "', 0, 0, 'READY', '')");
				}
				conn.commit();
			} catch (SQLException e) {
				try {
					conn.rollback();
				} catch (SQLException ignored) {
				}
				throw e;
			} finally {
				conn.setAutoCommit(prevAutoCommit);
			}
		} finally {
			releaseWriteLock();
		}
		log.info("Initialized local SQLite HA database {} (domain={}, stmts={})", dbFile, domain.key(), statements.size());
	}

	private static void ensureDomainCompatMigrations(Connection conn, Domain domain) throws SQLException {
		if (domain == Domain.GS1_GAMEFORGE || domain == Domain.GS2_REMAKE || domain == Domain.GS3_BATTLEROYALE) {
			ensureColumns(conn, "appearance_cooldown", List.of(
				new String[]{"last_appearance_ms", "\"last_appearance_ms\" INTEGER NOT NULL DEFAULT 0"},
				new String[]{"last_gender_ms", "\"last_gender_ms\" INTEGER NOT NULL DEFAULT 0"}
			));
			migratePlayerBattlePassTables(conn);
			ensureColumns(conn, "player_life_stats", List.of(
				new String[]{"sp", "\"sp\" INTEGER NOT NULL DEFAULT 0"},
				new String[]{"ep", "\"ep\" INTEGER NOT NULL DEFAULT 0"}
			));
			ensureColumns(conn, "players", List.of(
				new String[]{"wardrobe_size", "\"wardrobe_size\" INTEGER NOT NULL DEFAULT 1"},
				new String[]{"hairstyle_size", "\"hairstyle_size\" INTEGER NOT NULL DEFAULT 1"}
			));
			ensureColumns(conn, "inventory", List.<String[]>of(
				new String[]{"wardrobe_skin", "\"wardrobe_skin\" INTEGER NOT NULL DEFAULT 0"}
			));
		}
	}

	private static void migratePlayerBattlePassTables(Connection conn) throws SQLException {
		Set<String> bpCols = getTableColumns(conn, "player_battle_pass");
		if (!bpCols.isEmpty() && !bpCols.contains("season_cycle")) {
			try (Statement st = conn.createStatement()) {
				st.execute("ALTER TABLE \"player_battle_pass\" RENAME TO \"player_battle_pass_legacy\"");
				st.execute("""
					CREATE TABLE "player_battle_pass" (
					  "id" INTEGER NOT NULL,
					  "player_id" INTEGER NOT NULL,
					  "season_cycle" INTEGER NOT NULL DEFAULT 0,
					  "level" INTEGER NOT NULL DEFAULT 1,
					  "exp" INTEGER NOT NULL DEFAULT 0,
					  PRIMARY KEY ("id", "player_id", "season_cycle")
					)""");
				st.execute("INSERT INTO \"player_battle_pass\" (\"id\", \"player_id\", \"season_cycle\", \"level\", \"exp\") "
					+ "SELECT \"id\", \"player_id\", 0, \"level\", \"exp\" FROM \"player_battle_pass_legacy\"");
				st.execute("DROP TABLE \"player_battle_pass_legacy\"");
				st.execute("CREATE INDEX IF NOT EXISTS \"idx_player_battle_pass_player_id_1\" ON \"player_battle_pass\" (\"player_id\", \"season_cycle\")");
			}
		}
		Set<String> rewardCols = getTableColumns(conn, "player_battle_pass_reward");
		if (!rewardCols.isEmpty() && !rewardCols.contains("season_cycle")) {
			try (Statement st = conn.createStatement()) {
				st.execute("ALTER TABLE \"player_battle_pass_reward\" RENAME TO \"player_battle_pass_reward_legacy\"");
				st.execute("""
					CREATE TABLE "player_battle_pass_reward" (
					  "id" INTEGER NOT NULL,
					  "player_id" INTEGER NOT NULL,
					  "rewarded" INTEGER NOT NULL DEFAULT 0,
					  "unlockReward" INTEGER NOT NULL DEFAULT 0,
					  "season_id" INTEGER NOT NULL,
					  "season_cycle" INTEGER NOT NULL DEFAULT 0,
					  PRIMARY KEY ("id", "player_id", "season_id", "season_cycle")
					)""");
				st.execute("INSERT INTO \"player_battle_pass_reward\" (\"id\", \"player_id\", \"rewarded\", \"unlockReward\", \"season_id\", \"season_cycle\") "
					+ "SELECT \"id\", \"player_id\", \"rewarded\", \"unlockReward\", \"season_id\", 0 FROM \"player_battle_pass_reward_legacy\"");
				st.execute("DROP TABLE \"player_battle_pass_reward_legacy\"");
				st.execute("CREATE INDEX IF NOT EXISTS \"idx_player_battle_pass_reward_player_id_1\" ON \"player_battle_pass_reward\" (\"player_id\", \"season_cycle\")");
			}
		}
		ensureColumns(conn, "player_battle_pass_quest", List.of(
			new String[]{"season_cycle", "\"season_cycle\" INTEGER NOT NULL DEFAULT 0"},
			new String[]{"meta", "\"meta\" TEXT NOT NULL DEFAULT ''"}
		));
		// Drop retired static-content config tables (migrated to /data/static_data/)
		try (Statement st = conn.createStatement()) {
			st.execute("DROP TABLE IF EXISTS \"daeva_pass_season_state\"");
			st.execute("DROP TABLE IF EXISTS \"daeva_pass_seasons\"");
			st.execute("DROP TABLE IF EXISTS \"daeva_pass_missions\"");
			st.execute("DROP TABLE IF EXISTS \"daeva_pass_rewards\"");
			st.execute("DROP TABLE IF EXISTS \"aionlook_shop\"");
			st.execute("DROP TABLE IF EXISTS \"aionlook_shop_rotation\"");
		}
	}

	private static Set<String> getTableColumns(Connection conn, String table) throws SQLException {
		Set<String> existing = new HashSet<>();
		try (Statement check = conn.createStatement();
			 ResultSet rs = check.executeQuery("PRAGMA table_info('" + table + "')")) {
			while (rs.next()) {
				String colName = rs.getString("name");
				if (colName != null) {
					existing.add(colName.toLowerCase(Locale.ROOT));
				}
			}
		}
		return existing;
	}

	private static void ensureColumns(Connection conn, String table, List<String[]> columns) throws SQLException {
		Set<String> existing = getTableColumns(conn, table);
		if (existing.isEmpty()) {
			return;
		}
		for (String[] spec : columns) {
			if (!existing.contains(spec[0].toLowerCase(Locale.ROOT))) {
				try (Statement alter = conn.createStatement()) {
					alter.execute("ALTER TABLE \"" + table + "\" ADD COLUMN " + spec[1]);
				}
			}
		}
	}

	private static List<String> loadSchemaStatements(String resourcePath) throws SQLException {
		try (InputStream is = SqliteSchemaBootstrap.class.getResourceAsStream(resourcePath)) {
			if (is == null) {
				throw new SQLException("Missing classpath SQLite DDL resource: " + resourcePath);
			}
			String raw = new String(is.readAllBytes(), StandardCharsets.UTF_8);
			List<String> out = new ArrayList<>();
			StringBuilder current = new StringBuilder();
			for (String line : raw.split("\\r?\\n")) {
				String trimmed = line.trim();
				if (trimmed.isEmpty() || trimmed.startsWith("--")) {
					continue;
				}
				current.append(line).append('\n');
				if (trimmed.endsWith(";")) {
					String sql = current.toString().trim();
					sql = sql.substring(0, sql.length() - 1).trim();
					if (!sql.isEmpty()) {
						out.add(sql);
					}
					current.setLength(0);
				}
			}
			String rem = current.toString().trim();
			if (!rem.isEmpty()) {
				out.add(rem);
			}
			return out;
		} catch (IOException e) {
			throw new SQLException("Failed to read SQLite DDL resource " + resourcePath, e);
		}
	}

	public static void ensureRemoteMysqlOutboxTable(DataSource mysqlDs) throws SQLException {
		try (Connection conn = mysqlDs.getConnection(); Statement stmt = conn.createStatement()) {
			String product = conn.getMetaData().getDatabaseProductName();
			String suffix = (product != null && product.toLowerCase(Locale.ROOT).contains("sqlite"))
				? ""
				: " ENGINE=InnoDB DEFAULT CHARSET=utf8mb4";
			stmt.execute(
				"CREATE TABLE IF NOT EXISTS sync_applied_ops ("
					+ "op_uuid CHAR(36) NOT NULL PRIMARY KEY, "
					+ "server_id VARCHAR(64) NOT NULL, "
					+ "entity_scope VARCHAR(128) NOT NULL, "
					+ "applied_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP"
					+ ")" + suffix
			);
		}
	}

	public String runIntegrityCheck() {
		try (Connection conn = sqliteDataSource.getConnection();
			 Statement stmt = conn.createStatement();
			 ResultSet rs = stmt.executeQuery("PRAGMA integrity_check")) {
			String res = rs.next() ? rs.getString(1) : "unknown";
			lastIntegrityResult = res != null ? res : "unknown";
			lastIntegrityCheckMs = System.currentTimeMillis();
			return lastIntegrityResult;
		} catch (SQLException e) {
			lastIntegrityResult = "ERROR: " + e.getMessage();
			lastIntegrityCheckMs = System.currentTimeMillis();
			log.error("SQLite integrity_check failed for {}: {}", dbFile, e.getMessage());
			return lastIntegrityResult;
		}
	}

	public Domain getDomain() {
		return domain;
	}

	public Path getSqliteDir() {
		return sqliteDir;
	}

	public Path getDbFile() {
		return dbFile;
	}

	public DataSource getDataSource() {
		return sqliteDataSource;
	}

	public Connection getConnection() throws SQLException {
		return sqliteDataSource.getConnection();
	}

	public void acquireWriteLock() {
		writeLock.lock();
	}

	public void releaseWriteLockIfHeld() {
		if (writeLock.isHeldByCurrentThread()) {
			writeLock.unlock();
		}
	}

	public void releaseWriteLock() {
		writeLock.unlock();
	}

	public String getLastIntegrityResult() {
		return lastIntegrityResult;
	}

	public long getLastIntegrityCheckMs() {
		return lastIntegrityCheckMs;
	}

	public void shutdown() {
		if (sqliteDataSource != null && !sqliteDataSource.isClosed()) {
			sqliteDataSource.close();
		}
	}

	private static void ensureDirectoryPermissions(Path dir) {
		try {
			Files.createDirectories(dir);
			if (Files.getFileStore(dir).supportsFileAttributeView("posix")) {
				Set<PosixFilePermission> perms = EnumSet.of(
					PosixFilePermission.OWNER_READ,
					PosixFilePermission.OWNER_WRITE,
					PosixFilePermission.OWNER_EXECUTE
				);
				Files.setPosixFilePermissions(dir, perms);
			}
		} catch (Exception ignored) {
		}
	}

	private static void ensureFilePermissions(Path file) {
		try {
			if (Files.exists(file) && Files.getFileStore(file).supportsFileAttributeView("posix")) {
				Set<PosixFilePermission> perms = EnumSet.of(
					PosixFilePermission.OWNER_READ,
					PosixFilePermission.OWNER_WRITE
				);
				Files.setPosixFilePermissions(file, perms);
			}
		} catch (Exception ignored) {
		}
	}
}
