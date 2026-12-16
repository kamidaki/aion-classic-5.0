package com.lostacademy.ha;

import java.net.InetSocketAddress;
import java.net.Socket;
import java.nio.file.Path;
import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.ResultSetMetaData;
import java.sql.SQLException;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Properties;
import java.util.Set;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.ThreadLocalRandom;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.Consumer;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

import javax.sql.DataSource;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.configs.DatabaseConfig;
import com.aionemu.commons.database.DatabaseFactory;
import com.zaxxer.hikari.HikariDataSource;
import com.zaxxer.hikari.HikariPoolMXBean;
import com.lostacademy.ha.OutboxEntry.ConflictSummary;
import com.lostacademy.ha.OutboxEntry.OutboxStats;
import com.lostacademy.ha.OutboxJournalDao.TypedParam;
import com.lostacademy.ha.OutboxReconciler.Outcome;
import com.lostacademy.ha.OutboxReconciler.ReconcileResult;
import com.lostacademy.ha.SqlDialectTranslator.TranslatedSql;
import com.lostacademy.ha.SqliteSchemaBootstrap.Domain;

/**
 * Central HA database circuit-breaker, warm SQLite mirror, exponential backoff health probe,
 * and outbox reconciliation coordinator shared by LS, CS, GS1, GS2, and Dashboard.
 *
 * @author Lost Academy Group
 */
public final class DbFailoverCoordinator {

	private static final Logger log = LoggerFactory.getLogger(DbFailoverCoordinator.class);
	private static final DbFailoverCoordinator INSTANCE = new DbFailoverCoordinator();

	private static final Set<String> CONTROL_TABLES = Set.of(
		"schema_meta", "sync_checkpoint", "local_outbox", "reconcile_conflicts", "sqlite_sequence"
	);

	private final AtomicBoolean initialized = new AtomicBoolean(false);
	private final AtomicBoolean reconcileInFlight = new AtomicBoolean(false);
	private final AtomicBoolean warmSyncInFlight = new AtomicBoolean(false);
	private final AtomicInteger consecutiveFailures = new AtomicInteger(0);
	private final AtomicInteger consecutiveProbeSuccesses = new AtomicInteger(0);
	private final OutboxJournalDao outboxDao = new OutboxJournalDao();

	private volatile SqlAvailabilityMode mode = SqlAvailabilityMode.INITIALIZING;
	private volatile DataSource mysqlDataSource;
	private volatile SqliteSchemaBootstrap sqliteBootstrap;
	private volatile OutboxReconciler outboxReconciler;
	private volatile CountDownLatch startupBarrier = new CountDownLatch(1);
	private volatile ScheduledExecutorService scheduler;
	private volatile ExecutorService warmMirrorExecutor;

	private volatile long currentBackoffMs = 2000L;
	private volatile long nextProbeAtMs = 0L;
	private volatile long outageStartedAtMs = 0L;
	private volatile long totalDowntimeMs = 0L;
	private volatile long lastMysqlSuccessAtMs = 0L;
	private volatile long lastWarmSyncAtMs = 0L;
	private volatile long lastReconcileAtMs = 0L;
	private volatile String lastReconcileSummary = "INIT";
	private volatile String lastErrorMessage = "";
	private volatile long lastDegradedSummaryLogMs = 0L;
	private volatile int preferredMysqlMinIdle = 1;

	private static final Pattern MYSQL_URL_AUTHORITY_PATTERN = Pattern.compile(
		"^jdbc:mysql(?::[^:/]+)?://([^/?]+)",
		Pattern.CASE_INSENSITIVE
	);

	private DbFailoverCoordinator() {
	}

	public static DbFailoverCoordinator getInstance() {
		return INSTANCE;
	}

	public void setPreferredMysqlMinimumIdle(int minIdle) {
		this.preferredMysqlMinIdle = Math.max(0, minIdle);
	}

	public synchronized void init(DataSource mysqlDs) {
		init(mysqlDs, null, DatabaseConfig.DATABASE_SQLITE_DOMAIN, DatabaseConfig.DATABASE_SQLITE_DIR, DatabaseConfig.DATABASE_URL);
	}

	public synchronized void init(DataSource mysqlDs, String configuredDomain, String configuredSqliteDir) {
		init(mysqlDs, null, configuredDomain, configuredSqliteDir, DatabaseConfig.DATABASE_URL);
	}

	public synchronized void init(
		DataSource mysqlDs,
		String serverKey,
		String configuredDomain,
		String configuredSqliteDir,
		String resolvedMysqlUrl
	) {
		if (!DatabaseConfig.DATABASE_FAILOVER_ENABLED) {
			this.mysqlDataSource = mysqlDs;
			this.mode = SqlAvailabilityMode.ONLINE;
			startupBarrier.countDown();
			return;
		}
		if (initialized.get()) {
			return;
		}

		this.mysqlDataSource = mysqlDs;
		this.mode = SqlAvailabilityMode.INITIALIZING;
		this.currentBackoffMs = Math.max(500L, DatabaseConfig.DATABASE_CB_INITIAL_BACKOFF_MS);
		this.startupBarrier = new CountDownLatch(1);

		Domain domain = SqliteSchemaBootstrap.resolveDomain(serverKey, configuredDomain, resolvedMysqlUrl);
		Path sqliteDir = SqliteSchemaBootstrap.resolveSqliteDirectory(configuredSqliteDir);
		try {
			this.sqliteBootstrap = new SqliteSchemaBootstrap(domain, sqliteDir);
			this.outboxReconciler = new OutboxReconciler(domain.key());
		} catch (SQLException e) {
			log.error("Failed initializing SQLite HA store in {}: {}", sqliteDir, e.getMessage(), e);
			this.mode = SqlAvailabilityMode.ONLINE;
			startupBarrier.countDown();
			return;
		}

		this.warmMirrorExecutor = new ThreadPoolExecutor(
			1, 1, 0L, TimeUnit.MILLISECONDS,
			new LinkedBlockingQueue<>(4096),
			r -> {
				Thread t = new Thread(r, "sqlite-warm-mirror-" + domain.key());
				t.setDaemon(true);
				return t;
			},
			new ThreadPoolExecutor.DiscardOldestPolicy()
		);

		this.scheduler = Executors.newSingleThreadScheduledExecutor(r -> {
			Thread t = new Thread(r, "db-ha-watchdog-" + domain.key());
			t.setDaemon(true);
			return t;
		});

		try {
			if (mysqlDs != null && probeMysqlConnection(mysqlDs)) {
				lastMysqlSuccessAtMs = System.currentTimeMillis();
				if (domain.hasOutbox()) {
					purgeLegacyDdlBeforeBoot();
				}
				OutboxStats stats = readOutboxStatsSafe();
				if (domain.hasOutbox() && stats.pendingCount() > 0) {
					log.warn("Boot detected {} pending local_outbox op(s) in {}. Running startup reconciliation before opening ports.",
						stats.pendingCount(), domain.dbFileName());
					mode = SqlAvailabilityMode.RECONCILING;
					ReconcileResult rr = outboxReconciler.reconcileAll(
						sqliteBootstrap,
						mysqlDs,
						DatabaseConfig.DATABASE_OUTBOX_BATCH_SIZE
					);
					lastReconcileAtMs = System.currentTimeMillis();
					lastReconcileSummary = rr.summary();
					if (rr.outcome() == Outcome.CONNECTIVITY_LOST) {
						enterDegradedMode("Startup reconciliation lost MySQL connectivity");
					} else {
						mode = SqlAvailabilityMode.ONLINE;
						setHikariMinimumIdle(mysqlDs, preferredMysqlMinIdle, false);
					}
				} else {
					try {
						SqliteSchemaBootstrap.ensureRemoteMysqlOutboxTable(mysqlDs);
					} catch (SQLException ignored) {
					}
					mode = SqlAvailabilityMode.ONLINE;
					setHikariMinimumIdle(mysqlDs, preferredMysqlMinIdle, false);
				}
				if (mode == SqlAvailabilityMode.ONLINE && domain.hasOutbox()) {
					if (stats.lastMysqlPullMs() == 0L) {
						// Initial empty SQLite file: populate snapshot synchronously before opening client ports
						syncDomainTablesFromMysql();
					} else {
						scheduler.execute(this::syncDomainTablesFromMysql);
					}
				}
			} else {
				enterDegradedMode("MySQL unreachable during startup probe");
			}
		} finally {
			startupBarrier.countDown();
		}

		this.scheduler.scheduleWithFixedDelay(this::watchdogTick, 1L, 1L, TimeUnit.SECONDS);
		initialized.set(true);
		log.info("Database HA Coordinator ready: domain={} file={} mode={} integrity={}",
			domain.key(), sqliteBootstrap.getDbFile().getFileName(), mode, sqliteBootstrap.getLastIntegrityResult());
	}

	/** Blocks callers during boot until startup probe / startup outbox reconciliation completes. */
	public void awaitStartupBarrier(long timeoutMs) {
		try {
			startupBarrier.await(Math.max(1000L, timeoutMs), TimeUnit.MILLISECONDS);
		} catch (InterruptedException e) {
			Thread.currentThread().interrupt();
		}
	}

	public boolean isInitialized() {
		return initialized.get() && sqliteBootstrap != null;
	}

	public boolean isDegraded() {
		SqlAvailabilityMode m = this.mode;
		return m == SqlAvailabilityMode.DEGRADED_SQLITE || m == SqlAvailabilityMode.PROBING || m == SqlAvailabilityMode.RECONCILING;
	}

	public SqlAvailabilityMode getMode() {
		return mode;
	}

	public SqliteSchemaBootstrap getSqliteBootstrap() {
		return sqliteBootstrap;
	}

	public void setConflictScopeListener(Consumer<String> listener) {
		if (outboxReconciler != null) {
			outboxReconciler.setConflictScopeListener(listener);
		}
	}

	/**
	 * Borrows a failover-aware Connection wrapped by FailoverConnectionProxy.
	 */
	public Connection borrowConnection(DataSource mysqlDs) throws SQLException {
		if (!DatabaseConfig.DATABASE_FAILOVER_ENABLED || sqliteBootstrap == null) {
			return mysqlDs.getConnection();
		}
		if (isDegraded() || mysqlDs == null) {
			return FailoverConnectionProxy.wrap(this, true, sqliteBootstrap.getConnection());
		}
		try {
			Connection mysqlConn = mysqlDs.getConnection();
			return FailoverConnectionProxy.wrap(this, false, mysqlConn);
		} catch (SQLException e) {
			if (DatabaseFactory.isConnectivityIssue(e)) {
				recordMysqlFailure(e);
				if (isDegraded()) {
					return FailoverConnectionProxy.wrap(this, true, sqliteBootstrap.getConnection());
				}
			}
			throw e;
		}
	}

	public void recordMysqlSuccess() {
		lastMysqlSuccessAtMs = System.currentTimeMillis();
		consecutiveFailures.set(0);
	}

	public void recordMysqlFailure(Throwable cause) {
		if (!DatabaseConfig.DATABASE_FAILOVER_ENABLED || sqliteBootstrap == null) {
			return;
		}
		lastErrorMessage = sanitizeMessage(cause != null ? cause.getMessage() : "Connection failure");
		int threshold = Math.max(1, DatabaseConfig.DATABASE_CB_FAILURE_THRESHOLD);
		int count = consecutiveFailures.incrementAndGet();
		if (mode == SqlAvailabilityMode.ONLINE && count >= threshold) {
			enterDegradedMode(lastErrorMessage);
		} else if (mode == SqlAvailabilityMode.PROBING) {
			scheduleNextProbeWithBackoff(lastErrorMessage);
		}
	}

	private synchronized void enterDegradedMode(String reason) {
		long now = System.currentTimeMillis();
		if (mode != SqlAvailabilityMode.DEGRADED_SQLITE) {
			outageStartedAtMs = now;
			currentBackoffMs = Math.max(500L, DatabaseConfig.DATABASE_CB_INITIAL_BACKOFF_MS);
			log.warn("DATABASE CIRCUIT OPEN -> switching to local SQLite [{}]. Reason: {}",
				sqliteBootstrap != null ? sqliteBootstrap.getDbFile().getFileName() : "sqlite",
				sanitizeMessage(reason));
		}
		mode = SqlAvailabilityMode.DEGRADED_SQLITE;
		consecutiveProbeSuccesses.set(0);
		lastErrorMessage = sanitizeMessage(reason);
		nextProbeAtMs = now + computeJitteredDelay(currentBackoffMs);
		setHikariMinimumIdle(mysqlDataSource, 0, true);
	}

	private synchronized void scheduleNextProbeWithBackoff(String reason) {
		long maxBackoff = Math.max(2000L, DatabaseConfig.DATABASE_CB_MAX_BACKOFF_MS);
		double mult = Math.max(1.2, DatabaseConfig.DATABASE_CB_BACKOFF_MULTIPLIER);
		long next = Math.round(currentBackoffMs * mult);
		currentBackoffMs = Math.min(maxBackoff, Math.max(DatabaseConfig.DATABASE_CB_INITIAL_BACKOFF_MS, next));
		mode = SqlAvailabilityMode.DEGRADED_SQLITE;
		consecutiveProbeSuccesses.set(0);
		lastErrorMessage = sanitizeMessage(reason);
		long jittered = computeJitteredDelay(currentBackoffMs);
		nextProbeAtMs = System.currentTimeMillis() + jittered;

		long now = System.currentTimeMillis();
		if (now - lastDegradedSummaryLogMs >= 60_000L) {
			lastDegradedSummaryLogMs = now;
			OutboxStats st = readOutboxStatsSafe();
			log.info("DB still in DEGRADED_SQLITE (next MySQL probe in {} ms, pendingOutbox={}, conflicts={})",
				jittered, st.pendingCount(), st.conflictCount());
		}
	}

	private static long computeJitteredDelay(long baseMs) {
		double jr = Math.max(0.0, Math.min(0.5, DatabaseConfig.DATABASE_CB_JITTER_RATIO));
		if (jr == 0.0) {
			return baseMs;
		}
		double factor = 1.0 + ThreadLocalRandom.current().nextDouble(-jr, jr);
		return Math.max(250L, Math.round(baseMs * factor));
	}

	private void watchdogTick() {
		try {
			long now = System.currentTimeMillis();
			if (mode == SqlAvailabilityMode.ONLINE) {
				if (now - lastMysqlSuccessAtMs >= 15_000L && mysqlDataSource != null) {
					if (!probeMysqlConnection(mysqlDataSource)) {
						recordMysqlFailure(new SQLException("Periodic MySQL heartbeat probe failed"));
						return;
					}
					recordMysqlSuccess();
				}
				long warmIntervalMs = Math.max(30L, DatabaseConfig.DATABASE_SYNC_WARM_INTERVAL_SECONDS) * 1000L;
				if (sqliteBootstrap != null && sqliteBootstrap.getDomain().hasOutbox()
					&& now - lastWarmSyncAtMs >= warmIntervalMs) {
					syncDomainTablesFromMysql();
				}
				return;
			}

			if (mode == SqlAvailabilityMode.DEGRADED_SQLITE && now >= nextProbeAtMs) {
				executeHealthProbeAndRecover();
			}
		} catch (Throwable t) {
			log.warn("Watchdog tick exception: {}", sanitizeMessage(t.getMessage()));
		}
	}

	/** Triggers an immediate manual probe + reconciliation attempt (for Dashboard UI or tests). */
	public Map<String, Object> forceProbeNow() {
		if (mysqlDataSource == null) {
			return getTelemetryMap();
		}
		if (mode == SqlAvailabilityMode.ONLINE) {
			if (probeMysqlConnection(mysqlDataSource)) {
				recordMysqlSuccess();
				if (sqliteBootstrap != null && sqliteBootstrap.getDomain().hasOutbox()) {
					syncDomainTablesFromMysql();
				}
			} else {
				recordMysqlFailure(new SQLException("Manual MySQL health probe failed"));
			}
		} else {
			executeHealthProbeAndRecover();
		}
		return getTelemetryMap();
	}

	private synchronized void executeHealthProbeAndRecover() {
		if (mysqlDataSource == null) {
			return;
		}
		mode = SqlAvailabilityMode.PROBING;
		if (!probeMysqlConnection(mysqlDataSource)) {
			scheduleNextProbeWithBackoff("MySQL health probe timeout/refused");
			return;
		}
		int needed = Math.max(1, DatabaseConfig.DATABASE_CB_PROBE_SUCCESS_THRESHOLD);
		int okCount = consecutiveProbeSuccesses.incrementAndGet();
		if (okCount < needed) {
			// Probe immediately on short step to confirm stability before reconciliation
			mode = SqlAvailabilityMode.DEGRADED_SQLITE;
			nextProbeAtMs = System.currentTimeMillis() + 500L;
			return;
		}

		if (!reconcileInFlight.compareAndSet(false, true)) {
			return;
		}
		try {
			mode = SqlAvailabilityMode.RECONCILING;
			OutboxStats beforeStats = readOutboxStatsSafe();
			if (sqliteBootstrap != null && sqliteBootstrap.getDomain().hasOutbox() && beforeStats.pendingCount() > 0) {
				ReconcileResult rr = outboxReconciler.reconcileAll(
					sqliteBootstrap,
					mysqlDataSource,
					DatabaseConfig.DATABASE_OUTBOX_BATCH_SIZE
				);
				lastReconcileAtMs = System.currentTimeMillis();
				lastReconcileSummary = rr.summary();
				if (rr.outcome() == Outcome.CONNECTIVITY_LOST) {
					scheduleNextProbeWithBackoff("Lost MySQL during outbox reconciliation");
					return;
				}
				log.info("SQLite->MySQL reconciliation completed: {}", rr.summary());
			}
			long now = System.currentTimeMillis();
			if (outageStartedAtMs > 0L) {
				totalDowntimeMs += Math.max(0L, now - outageStartedAtMs);
				outageStartedAtMs = 0L;
			}
			consecutiveFailures.set(0);
			consecutiveProbeSuccesses.set(0);
			currentBackoffMs = Math.max(500L, DatabaseConfig.DATABASE_CB_INITIAL_BACKOFF_MS);
			lastErrorMessage = "";
			mode = SqlAvailabilityMode.ONLINE;
			setHikariMinimumIdle(mysqlDataSource, preferredMysqlMinIdle, false);
			recordMysqlSuccess();
			log.info("DATABASE CIRCUIT CLOSED -> MySQL restored and authoritative for [{}]",
				sqliteBootstrap != null ? sqliteBootstrap.getDomain().key() : "mysql");

			if (sqliteBootstrap != null && sqliteBootstrap.getDomain().hasOutbox()) {
				scheduler.execute(this::syncDomainTablesFromMysql);
			}
		} finally {
			reconcileInFlight.set(false);
		}
	}

	/**
	 * Performs a fast TCP socket reachability check against all host[:port] endpoints in a
	 * {@code jdbc:mysql://...} URL so offline MySQL detection avoids triggering HikariCP's
	 * noisy {@code connection-adder} warning/stack-trace loops.
	 */
	public static boolean isJdbcEndpointTcpReachable(String jdbcUrl, int timeoutMs) {
		if (jdbcUrl == null || jdbcUrl.isBlank()) {
			return false;
		}
		Matcher m = MYSQL_URL_AUTHORITY_PATTERN.matcher(jdbcUrl.trim());
		if (!m.find()) {
			return true;
		}
		String authority = m.group(1);
		int atIdx = authority.lastIndexOf('@');
		if (atIdx >= 0) {
			authority = authority.substring(atIdx + 1);
		}
		int clampTimeout = Math.max(300, Math.min(timeoutMs, 2000));
		for (String rawHostPort : authority.split(",")) {
			String hp = rawHostPort.trim();
			if (hp.isEmpty()) {
				continue;
			}
			String host = hp;
			int port = 3306;
			if (hp.startsWith("[")) {
				int close = hp.indexOf(']');
				if (close > 1) {
					host = hp.substring(1, close);
					if (close + 1 < hp.length() && hp.charAt(close + 1) == ':') {
						port = parsePortOrDefault(hp.substring(close + 2), 3306);
					}
				}
			} else {
				int colon = hp.lastIndexOf(':');
				if (colon > 0) {
					host = hp.substring(0, colon);
					port = parsePortOrDefault(hp.substring(colon + 1), 3306);
				}
			}
			if (host.isEmpty()) {
				continue;
			}
			try (Socket sock = new Socket()) {
				sock.connect(new InetSocketAddress(host, port), clampTimeout);
				return true;
			} catch (Exception ignored) {
			}
		}
		return false;
	}

	private static int parsePortOrDefault(String raw, int fallback) {
		try {
			int p = Integer.parseInt(raw.trim());
			return (p > 0 && p <= 65535) ? p : fallback;
		} catch (Exception e) {
			return fallback;
		}
	}

	private static void setHikariMinimumIdle(DataSource ds, int minIdle, boolean evictExisting) {
		if (!(ds instanceof HikariDataSource hds) || hds.isClosed()) {
			return;
		}
		try {
			int target = Math.max(0, Math.min(minIdle, hds.getMaximumPoolSize()));
			if (hds.getMinimumIdle() != target) {
				hds.setMinimumIdle(target);
			}
			if (evictExisting) {
				HikariPoolMXBean mx = hds.getHikariPoolMXBean();
				if (mx != null) {
					mx.softEvictConnections();
				}
			}
		} catch (Exception ignored) {
		}
	}

	private static boolean probeMysqlConnection(DataSource ds) {
		int timeoutMs = Math.max(300, DatabaseConfig.DATABASE_CB_HEALTH_QUERY_TIMEOUT_MS);
		int timeoutSec = Math.max(1, (timeoutMs + 999) / 1000);
		if (ds instanceof HikariDataSource hds) {
			String url = hds.getJdbcUrl();
			if (url != null && url.toLowerCase(Locale.ROOT).startsWith("jdbc:mysql:")) {
				if (!isJdbcEndpointTcpReachable(url, timeoutMs)) {
					return false;
				}
				Properties props = new Properties();
				if (hds.getUsername() != null) {
					props.setProperty("user", hds.getUsername());
				}
				if (hds.getPassword() != null) {
					props.setProperty("password", hds.getPassword());
				}
				props.setProperty("connectTimeout", String.valueOf(Math.max(500, timeoutMs)));
				props.setProperty("socketTimeout", String.valueOf(Math.max(500, timeoutMs)));
				try (Connection c = DriverManager.getConnection(url, props); Statement s = c.createStatement()) {
					s.setQueryTimeout(timeoutSec);
					try (ResultSet rs = s.executeQuery("SELECT 1")) {
						return rs.next();
					}
				} catch (SQLException e) {
					return false;
				}
			}
		}
		try (Connection c = ds.getConnection(); Statement s = c.createStatement()) {
			s.setQueryTimeout(timeoutSec);
			try (ResultSet rs = s.executeQuery("SELECT 1")) {
				return rs.next();
			}
		} catch (SQLException e) {
			return false;
		}
	}

	public void mirrorSingleAsync(String rawMysqlSql, List<TypedParam> params) {
		if (warmMirrorExecutor == null || sqliteBootstrap == null || mode != SqlAvailabilityMode.ONLINE) {
			return;
		}
		warmMirrorExecutor.execute(() -> applyMirrorOp(rawMysqlSql, false, params, null));
	}

	public void mirrorBatchAsync(String rawMysqlSql, List<List<TypedParam>> batchRows) {
		if (warmMirrorExecutor == null || sqliteBootstrap == null || mode != SqlAvailabilityMode.ONLINE || batchRows == null || batchRows.isEmpty()) {
			return;
		}
		warmMirrorExecutor.execute(() -> applyMirrorOp(rawMysqlSql, true, null, batchRows));
	}

	private void applyMirrorOp(String rawMysqlSql, boolean batch, List<TypedParam> single, List<List<TypedParam>> rows) {
		if (sqliteBootstrap == null || mode != SqlAvailabilityMode.ONLINE) {
			return;
		}
		TranslatedSql tr = SqlDialectTranslator.translate(rawMysqlSql);
		if (tr.externalWebOnly() || tr.sqliteSql().isBlank()) {
			return;
		}
		sqliteBootstrap.acquireWriteLock();
		try (Connection conn = sqliteBootstrap.getConnection()) {
			boolean prevAutoCommit = conn.getAutoCommit();
			conn.setAutoCommit(false);
			try (PreparedStatement ps = conn.prepareStatement(tr.sqliteSql())) {
				if (batch) {
					for (List<TypedParam> row : rows) {
						FailoverConnectionProxy.bindTypedParams(ps, row);
						ps.addBatch();
					}
					ps.executeBatch();
				} else {
					FailoverConnectionProxy.bindTypedParams(ps, single);
					ps.executeUpdate();
				}
				conn.commit();
			} catch (SQLException e) {
				try {
					conn.rollback();
				} catch (SQLException ignored) {
				}
				log.debug("Warm mirror async skipped for table {}: {}",
					FailoverEntityContext.extractTargetTable(rawMysqlSql), e.getMessage());
			} finally {
				conn.setAutoCommit(prevAutoCommit);
			}
		} catch (SQLException ignored) {
		} finally {
			sqliteBootstrap.releaseWriteLock();
		}
	}

	/**
	 * Performs a consistent snapshot synchronization from MySQL -> local SQLite when ONLINE and
	 * no un-reconciled local_outbox entries remain.
	 */
	public void syncDomainTablesFromMysql() {
		if (sqliteBootstrap == null || mysqlDataSource == null || mode != SqlAvailabilityMode.ONLINE) {
			return;
		}
		if (!sqliteBootstrap.getDomain().hasOutbox()) {
			return;
		}
		OutboxStats stats = readOutboxStatsSafe();
		if (stats.pendingCount() > 0) {
			return;
		}
		if (!warmSyncInFlight.compareAndSet(false, true)) {
			return;
		}
		long started = System.currentTimeMillis();
		try {
			List<String> tables = listDomainTables();
			int syncedTables = 0;
			sqliteBootstrap.acquireWriteLock();
			try (Connection sqliteConn = sqliteBootstrap.getConnection();
				 Connection mysqlConn = mysqlDataSource.getConnection()) {
				try (Statement fkOff = sqliteConn.createStatement()) {
					fkOff.execute("PRAGMA foreign_keys = OFF");
				}
				try {
					for (String tbl : tables) {
						if (mode != SqlAvailabilityMode.ONLINE) {
							break;
						}
						if (syncSingleTable(mysqlConn, sqliteConn, tbl)) {
							syncedTables++;
						}
					}
					outboxDao.updateCheckpointPullMs(sqliteConn, System.currentTimeMillis());
					int prunedOutbox = outboxDao.pruneAppliedOutbox(sqliteConn, System.currentTimeMillis() - 3_600_000L);
					if (prunedOutbox > 0) {
						log.debug("Pruned {} old APPLIED local_outbox rows", prunedOutbox);
					}
				} finally {
					try (Statement fkOn = sqliteConn.createStatement()) {
						fkOn.execute("PRAGMA foreign_keys = ON");
					} catch (SQLException ignored) {
					}
				}
			} finally {
				sqliteBootstrap.releaseWriteLock();
			}
			lastWarmSyncAtMs = System.currentTimeMillis();
			log.debug("Warm MySQL->SQLite sync completed ({} tables in {} ms)",
				syncedTables, System.currentTimeMillis() - started);
		} catch (SQLException e) {
			if (DatabaseFactory.isConnectivityIssue(e)) {
				recordMysqlFailure(e);
			} else {
				log.warn("Warm MySQL->SQLite sync failed: {}", sanitizeMessage(e.getMessage()));
			}
		} finally {
			warmSyncInFlight.set(false);
		}
	}

	private List<String> listDomainTables() throws SQLException {
		List<String> tables = new ArrayList<>();
		try (Connection c = sqliteBootstrap.getConnection();
			 Statement st = c.createStatement();
			 ResultSet rs = st.executeQuery("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")) {
			while (rs.next()) {
				String name = rs.getString(1);
				if (!CONTROL_TABLES.contains(name.toLowerCase(Locale.ROOT))) {
					tables.add(name);
				}
			}
		}
		return tables;
	}

	private boolean syncSingleTable(Connection mysqlConn, Connection sqliteConn, String table) {
		List<String> sqliteCols = new ArrayList<>();
		try (Statement st = sqliteConn.createStatement();
			 ResultSet rs = st.executeQuery("PRAGMA table_info(\"" + table + "\")")) {
			while (rs.next()) {
				sqliteCols.add(rs.getString("name"));
			}
		} catch (SQLException e) {
			return false;
		}
		if (sqliteCols.isEmpty()) {
			return false;
		}

		StringBuilder selectCols = new StringBuilder();
		StringBuilder insertCols = new StringBuilder();
		StringBuilder placeholders = new StringBuilder();
		for (int i = 0; i < sqliteCols.size(); i++) {
			String col = sqliteCols.get(i);
			if (i > 0) {
				selectCols.append(", ");
				insertCols.append(", ");
				placeholders.append(", ");
			}
			selectCols.append('`').append(col).append('`');
			insertCols.append('"').append(col).append('"');
			placeholders.append('?');
		}

		String mysqlSelect = "SELECT " + selectCols + " FROM `" + table + "`";
		String sqliteInsert = "INSERT INTO \"" + table + "\" (" + insertCols + ") VALUES (" + placeholders + ")";

		boolean prevAutoCommit = true;
		try (Statement mySt = mysqlConn.createStatement(ResultSet.TYPE_FORWARD_ONLY, ResultSet.CONCUR_READ_ONLY)) {
			mySt.setFetchSize(500);
			try (ResultSet rs = mySt.executeQuery(mysqlSelect)) {
				ResultSetMetaData meta = rs.getMetaData();
				int colCount = meta.getColumnCount();

				if (!rs.next()) {
					if (!hasAnyRowSqlite(sqliteConn, table)) {
						return false;
					}
					prevAutoCommit = sqliteConn.getAutoCommit();
					sqliteConn.setAutoCommit(false);
					try (Statement delSt = sqliteConn.createStatement()) {
						delSt.executeUpdate("DELETE FROM \"" + table + "\"");
					}
					sqliteConn.commit();
					return true;
				}

				prevAutoCommit = sqliteConn.getAutoCommit();
				sqliteConn.setAutoCommit(false);
				try (Statement delSt = sqliteConn.createStatement()) {
					delSt.executeUpdate("DELETE FROM \"" + table + "\"");
				}
				try (PreparedStatement insPs = sqliteConn.prepareStatement(sqliteInsert)) {
					int batchCount = 0;
					do {
						for (int c = 1; c <= colCount; c++) {
							Object val = rs.getObject(c);
							bindSyncValue(insPs, c, val);
						}
						insPs.addBatch();
						if (++batchCount >= 500) {
							insPs.executeBatch();
							batchCount = 0;
						}
					} while (rs.next());
					if (batchCount > 0) {
						insPs.executeBatch();
					}
				}
				sqliteConn.commit();
				return true;
			}
		} catch (SQLException e) {
			try {
				if (!sqliteConn.getAutoCommit()) {
					sqliteConn.rollback();
				}
			} catch (SQLException ignored) {
			}
			if (DatabaseFactory.isConnectivityIssue(e)) {
				recordMysqlFailure(e);
			}
			return false;
		} finally {
			try {
				sqliteConn.setAutoCommit(prevAutoCommit);
			} catch (SQLException ignored) {
			}
		}
	}

	private static boolean hasAnyRowSqlite(Connection sqliteConn, String table) throws SQLException {
		try (Statement st = sqliteConn.createStatement();
			 ResultSet rs = st.executeQuery("SELECT 1 FROM \"" + table + "\" LIMIT 1")) {
			return rs.next();
		}
	}

	private static void bindSyncValue(PreparedStatement ps, int idx, Object val) throws SQLException {
		if (val == null) {
			ps.setObject(idx, null);
		} else if (val instanceof Boolean b) {
			ps.setInt(idx, b ? 1 : 0);
		} else if (val instanceof java.sql.Timestamp ts) {
			ps.setString(idx, ts.toString());
		} else if (val instanceof java.sql.Date d) {
			ps.setString(idx, d.toString());
		} else if (val instanceof java.sql.Time t) {
			ps.setString(idx, t.toString());
		} else {
			ps.setObject(idx, val);
		}
	}

	public String runIntegrityCheck() {
		if (sqliteBootstrap == null) {
			return "DISABLED";
		}
		return sqliteBootstrap.runIntegrityCheck();
	}

	private void purgeLegacyDdlBeforeBoot() {
		if (sqliteBootstrap == null || !sqliteBootstrap.getDomain().hasOutbox()) {
			return;
		}
		sqliteBootstrap.acquireWriteLock();
		try (Connection c = sqliteBootstrap.getConnection()) {
			int cleaned = outboxDao.purgeLegacySchemaDdlOutbox(c);
			if (cleaned > 0) {
				log.info("Auto-resolved {} legacy schema DDL entry/entries in {} local_outbox.",
					cleaned, sqliteBootstrap.getDomain().dbFileName());
			}
		} catch (SQLException e) {
			log.debug("Legacy DDL cleanup skipped for {}: {}", sqliteBootstrap.getDomain().dbFileName(), e.getMessage());
		} finally {
			sqliteBootstrap.releaseWriteLock();
		}
	}

	public OutboxStats readOutboxStatsSafe() {
		if (sqliteBootstrap == null || !sqliteBootstrap.getDomain().hasOutbox()) {
			return OutboxStats.EMPTY;
		}
		try (Connection c = sqliteBootstrap.getConnection()) {
			return outboxDao.getStats(c);
		} catch (SQLException e) {
			return OutboxStats.EMPTY;
		}
	}

	public List<ConflictSummary> listActiveConflictsSafe(int limit) {
		if (sqliteBootstrap == null || !sqliteBootstrap.getDomain().hasOutbox()) {
			return List.of();
		}
		try (Connection c = sqliteBootstrap.getConnection()) {
			return outboxDao.listActiveConflicts(c, limit);
		} catch (SQLException e) {
			return List.of();
		}
	}

	public Map<String, Object> getTelemetryMap() {
		Map<String, Object> m = new LinkedHashMap<>();
		long now = System.currentTimeMillis();
		SqlAvailabilityMode currentMode = this.mode;
		OutboxStats stats = readOutboxStatsSafe();

		m.put("enabled", DatabaseConfig.DATABASE_FAILOVER_ENABLED && sqliteBootstrap != null);
		m.put("domain", sqliteBootstrap != null ? sqliteBootstrap.getDomain().key() : "disabled");
		m.put("dbFile", sqliteBootstrap != null ? sqliteBootstrap.getDbFile().getFileName().toString() : "");
		m.put("mode", currentMode.name());
		m.put("activeDb", switch (currentMode) {
			case ONLINE -> "MYSQL";
			case RECONCILING -> "RECONCILING";
			default -> "SQLITE";
		});
		m.put("mysqlState", switch (currentMode) {
			case ONLINE -> "UP";
			case PROBING -> "PROBING";
			case RECONCILING -> "RECOVERING";
			default -> "DOWN";
		});
		m.put("sqliteState", sqliteBootstrap != null
			&& "ok".equalsIgnoreCase(sqliteBootstrap.getLastIntegrityResult()) ? "HEALTHY"
			: (sqliteBootstrap != null ? "WARN" : "DISABLED"));
		m.put("sqliteIntegrity", sqliteBootstrap != null ? sqliteBootstrap.getLastIntegrityResult() : "DISABLED");
		m.put("sqliteIntegrityAtMs", sqliteBootstrap != null ? sqliteBootstrap.getLastIntegrityCheckMs() : 0L);

		m.put("pendingOutbox", stats.pendingCount());
		m.put("appliedOutbox", stats.appliedCount());
		m.put("conflictCount", stats.conflictCount());
		m.put("deadLetterCount", stats.deadLetterCount());
		m.put("lastAckSeq", stats.lastAckSeq());
		m.put("lastMysqlPullMs", stats.lastMysqlPullMs());
		m.put("lastReconcileStatus", stats.lastReconcileStatus());
		m.put("lastReconcileSummary", lastReconcileSummary);
		m.put("lastReconcileAtMs", lastReconcileAtMs);
		m.put("lastMysqlSuccessAtMs", lastMysqlSuccessAtMs);

		long currentOutage = outageStartedAtMs > 0L ? Math.max(0L, now - outageStartedAtMs) : 0L;
		m.put("currentDowntimeMs", currentOutage);
		m.put("totalDowntimeMs", totalDowntimeMs + currentOutage);
		m.put("nextProbeInMs", isDegraded() ? Math.max(0L, nextProbeAtMs - now) : 0L);
		m.put("consecutiveFailures", consecutiveFailures.get());
		m.put("lastError", sanitizeMessage(lastErrorMessage));
		m.put("conflicts", listActiveConflictsSafe(20));
		return m;
	}

	private static String sanitizeMessage(String raw) {
		if (raw == null || raw.isBlank()) {
			return "";
		}
		String sanitized = raw.replace('\r', ' ').replace('\n', ' ').replace('\t', ' ').replace("\uFFFD", "");
		sanitized = sanitized.replaceAll("[\\p{Cntrl}]", "");
		sanitized = sanitized.replaceAll("jdbc:mysql://[^\\s]+", "jdbc:mysql://[REDACTED]");
		sanitized = sanitized.replaceAll("(?i)(password|pwd|secret|token)\\s*[=:]\\s*\\S+", "$1=[REDACTED]");
		sanitized = sanitized.trim();
		return sanitized.length() > 300 ? sanitized.substring(0, 300) : sanitized;
	}

	public synchronized void shutdown() {
		if (scheduler != null) {
			scheduler.shutdownNow();
			scheduler = null;
		}
		if (warmMirrorExecutor != null) {
			warmMirrorExecutor.shutdown();
			try {
				warmMirrorExecutor.awaitTermination(3L, TimeUnit.SECONDS);
			} catch (InterruptedException ignored) {
				Thread.currentThread().interrupt();
			}
			warmMirrorExecutor = null;
		}
		if (sqliteBootstrap != null) {
			sqliteBootstrap.shutdown();
			sqliteBootstrap = null;
		}
		initialized.set(false);
	}
}
