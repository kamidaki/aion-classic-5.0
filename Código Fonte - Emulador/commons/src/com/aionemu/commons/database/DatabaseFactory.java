package com.aionemu.commons.database;

import java.nio.file.Path;
import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.SQLException;
import java.sql.SQLNonTransientConnectionException;
import java.sql.SQLRecoverableException;
import java.sql.SQLTransientConnectionException;
import java.util.Properties;

import javax.sql.DataSource;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.configs.DatabaseConfig;
import com.lostacademy.ha.DbFailoverCoordinator;
import com.lostacademy.ha.SqlAvailabilityMode;
import com.zaxxer.hikari.HikariConfig;
import com.zaxxer.hikari.HikariDataSource;
import com.zaxxer.hikari.pool.HikariPool;

/**
 * Gerenciador centralizado do pool de conexões JDBC (HikariCP) com failover automático para SQLite HA
 * (arquitetura Lost Academy) compartilhado por ChatServer, LoginServer e os 3 GameServers.
 * <p>
 * Ordem de prioridade obrigatória na inicialização:
 * <ol>
 * <li><b>Tentativa 1 (Primária MySQL):</b> {@code database.properties} carregado em {@link DatabaseConfig}.</li>
 * <li><b>Tentativa 2 (Fallback MySQL):</b> {@code Emulador - Produto Final/Config/config.json}.</li>
 * <li><b>Tentativa 3 (Failover Automático SQLite HA):</b> se o banco MySQL remoto/LAN estiver inacessível,
 * ativa automaticamente o banco SQLite local (WAL + outbox transacional) e monitora o MySQL em segundo plano
 * para reconciliar dados e retornar automaticamente assim que o MySQL se restabelecer.</li>
 * </ol>
 *
 * @author Lost Academy Team & Durak
 */
public class DatabaseFactory {

	private static final Logger log = LoggerFactory.getLogger(DatabaseFactory.class);

	public static final String SOURCE_PROPERTIES = "database.properties";
	public static final String SOURCE_CONFIG_JSON = "Config/config.json";
	public static final String SOURCE_SQLITE_HA = "SQLite HA (Fallback)";

	@FunctionalInterface
	interface PoolConnector {

		DataSource connect(DatabaseConnectionProfile profile) throws Exception;
	}

	private static final PoolConnector HIKARI_CONNECTOR = DatabaseFactory::createAndVerifyHikariPool;

	private static volatile DataSource dataSource;
	private static volatile String activeSource;
	private static volatile String activeTargetDescription;

	public synchronized static void init() {
		init(null);
	}

	/**
	 * Inicializa o pool de conexões utilizando a ordem de prioridade:
	 * {@code database.properties} -> fallback {@code Config/config.json} -> failover automático SQLite HA.
	 *
	 * @param serverKey identificador da instância ({@code cs}, {@code ls}, {@code gameforge}, {@code remake}, {@code battleroyale})
	 */
	public synchronized static void init(String serverKey) {
		initWithConnector(serverKey, null, HIKARI_CONNECTOR);
	}

	static synchronized void initWithConnector(String serverKey, Path explicitConfigJsonPath, PoolConnector connector) {
		if (dataSource != null) {
			return;
		}

		DatabaseConnectionProfile primaryProfile = new DatabaseConnectionProfile(
			SOURCE_PROPERTIES,
			serverKey,
			DatabaseConfig.DATABASE_URL,
			DatabaseConfig.DATABASE_USER,
			DatabaseConfig.DATABASE_PASSWORD
		);

		String primaryFailure;
		String primaryFriendlyReason;
		DatabaseConnectionProfile preferredOfflineProfile = null;
		boolean isRealHikariConnector = (connector == HIKARI_CONNECTOR);

		if (!primaryProfile.isComplete()) {
			primaryFailure = "arquivo ausente, vazio ou propriedades obrigatórias faltando (" + primaryProfile.missingFieldsDescription() + ")";
			primaryFriendlyReason = primaryFailure;
		} else {
			preferredOfflineProfile = primaryProfile;
			log.info("[Database] Tentativa 1 (primária): conectando via {}...", primaryProfile.describeSanitized());
			try {
				DataSource pool = connector.connect(primaryProfile);
				dataSource = pool;
				activeSource = SOURCE_PROPERTIES;
				activeTargetDescription = primaryProfile.describeSanitized();
				log.info("[Database] Conexão estabelecida com sucesso usando a fonte primária: {}.", activeTargetDescription);
				initFailoverCoordinatorIfEnabled(pool, serverKey, primaryProfile.url(), isRealHikariConnector);
				return;
			} catch (Throwable t) {
				primaryFailure = formatRootCause(t, primaryProfile.password());
				primaryFriendlyReason = formatSanitizedReason(t, primaryProfile.password());
			}
		}

		// Tentativa 2 (Fallback completo e isolado): Emulador - Produto Final/Config/config.json
		DatabaseFallbackConfigLoader.LoadResult fallbackLoad = DatabaseFallbackConfigLoader.load(
			serverKey,
			explicitConfigJsonPath,
			DatabaseConfig.DATABASE_URL
		);

		DatabaseConnectionProfile fallbackProfile = null;
		String secondaryFailure;
		if (!fallbackLoad.success()) {
			secondaryFailure = fallbackLoad.errorMessage();
		} else {
			fallbackProfile = fallbackLoad.profile();
			if (preferredOfflineProfile == null) {
				preferredOfflineProfile = fallbackProfile;
			}
			if (!primaryProfile.isComplete()) {
				log.info("[Database] Tentativa 1 ({}) ignorada ({}). Acionando fallback para {}...",
					SOURCE_PROPERTIES, primaryFriendlyReason, SOURCE_CONFIG_JSON);
			} else {
				log.info("[Database] Tentativa 1 ({}) indisponível ({}). Acionando fallback para {}...",
					primaryProfile.describeSanitized(), primaryFriendlyReason, SOURCE_CONFIG_JSON);
			}

			log.info("[Database] Tentativa 2 (fallback): conectando via {}...", fallbackProfile.describeSanitized());
			try {
				DataSource pool = connector.connect(fallbackProfile);
				dataSource = pool;
				activeSource = SOURCE_CONFIG_JSON;
				activeTargetDescription = fallbackProfile.describeSanitized();
				log.info("[Database] Conexão estabelecida com sucesso usando a fonte de fallback: {}.", activeTargetDescription);
				initFailoverCoordinatorIfEnabled(pool, serverKey, fallbackProfile.url(), isRealHikariConnector);
				return;
			} catch (Throwable t) {
				secondaryFailure = formatRootCause(t, fallbackProfile.password());
			}
		}

		// Tentativa 3 (Failover Automático SQLite HA): MySQL inacessível no boot -> iniciar em SQLite WAL + Outbox
		if (isRealHikariConnector && DatabaseConfig.DATABASE_FAILOVER_ENABLED) {
			DataSource lazyMysqlPool = preferredOfflineProfile != null
				? createDeferredHikariPool(preferredOfflineProfile)
				: null;
			dataSource = lazyMysqlPool;
			activeSource = SOURCE_SQLITE_HA;
			activeTargetDescription = preferredOfflineProfile != null
				? "SQLite HA (aguardando reconexão automática com " + preferredOfflineProfile.describeSanitized() + ")"
				: "SQLite HA (local)";
			String resolvedUrl = preferredOfflineProfile != null ? preferredOfflineProfile.url() : DatabaseConfig.DATABASE_URL;
			log.info("[Database] Banco MySQL remoto/LAN indisponível ({}). Ativando automaticamente failover SQLite local com reconciliação automática...",
				secondaryFailure);
			initFailoverCoordinatorIfEnabled(lazyMysqlPool, serverKey, resolvedUrl, true);
			if (DbFailoverCoordinator.getInstance().isInitialized()) {
				return;
			}
		}

		String fullDiag = buildDualFailureMessage(primaryProfile, primaryFailure, fallbackProfile, secondaryFailure);
		log.error("[Database] {}", fullDiag);
		throw new IllegalStateException(fullDiag);
	}

	private static void initFailoverCoordinatorIfEnabled(
		DataSource mysqlPool,
		String serverKey,
		String resolvedMysqlUrl,
		boolean allowFailover
	) {
		if (!allowFailover || !DatabaseConfig.DATABASE_FAILOVER_ENABLED) {
			return;
		}
		int maxPoolSize = DatabaseConfig.DATABASE_CONNECTIONS_MAX > 0 ? DatabaseConfig.DATABASE_CONNECTIONS_MAX : 5;
		int preferredMinIdle = DatabaseConfig.DATABASE_CONNECTIONS_MIN > 0
			? Math.min(DatabaseConfig.DATABASE_CONNECTIONS_MIN, maxPoolSize)
			: 1;
		DbFailoverCoordinator coordinator = DbFailoverCoordinator.getInstance();
		coordinator.setPreferredMysqlMinimumIdle(preferredMinIdle);
		coordinator.init(
			mysqlPool,
			serverKey,
			DatabaseConfig.DATABASE_SQLITE_DOMAIN,
			DatabaseConfig.DATABASE_SQLITE_DIR,
			resolvedMysqlUrl
		);
	}

	static DataSource createAndVerifyHikariPool(DatabaseConnectionProfile profile) throws SQLException {
		// Fast TCP reachability probe before Hikari/JDBC to avoid slow hangs and noisy Hikari ERROR logs
		if (!DbFailoverCoordinator.isJdbcEndpointTcpReachable(profile.url(), 1500)) {
			throw new SQLTransientConnectionException("Endpoint MySQL inacessível via TCP (" + profile.describeSanitized() + ")");
		}
		probeDirectConnection(profile);

		HikariConfig config = buildHikariConfig(profile);
		HikariDataSource ds = null;
		try {
			ds = new HikariDataSource(config);
			try (Connection con = ds.getConnection()) {
				if (!con.isValid(3)) {
					throw new SQLException("Conexão obtida do pool não passou na validação isValid(3).");
				}
			}
			return ds;
		} catch (Throwable t) {
			closeQuietly(ds);
			if (t instanceof SQLException sqlEx) {
				throw sqlEx;
			}
			throw new SQLException(formatRootCause(t, profile.password()), t);
		}
	}

	/**
	 * Creates a non-blocking deferred HikariDataSource (minimumIdle=0, initializationFailTimeout=-1)
	 * so when MySQL recovers later, DbFailoverCoordinator probes it, reconciles SQLite outbox rows,
	 * and seamlessly restores the MySQL pool without requiring a server restart.
	 */
	private static DataSource createDeferredHikariPool(DatabaseConnectionProfile profile) {
		try {
			HikariConfig config = buildHikariConfig(profile);
			config.setMinimumIdle(0);
			config.setInitializationFailTimeout(-1L);
			config.setConnectionTimeout(Math.min(Math.max(1000, DatabaseConfig.DATABASE_TIMEOUT), 5000));
			return new HikariDataSource(config);
		} catch (Throwable t) {
			log.debug("[Database] Could not pre-allocate deferred Hikari pool: {}", formatRootCause(t, profile.password()));
			return null;
		}
	}

	private static void probeDirectConnection(DatabaseConnectionProfile profile) throws SQLException {
		Properties props = new Properties();
		props.setProperty("user", profile.user());
		props.setProperty("password", profile.password());
		int timeoutMs = DatabaseConfig.DATABASE_TIMEOUT >= 250 ? Math.min(DatabaseConfig.DATABASE_TIMEOUT, 5000) : 5000;
		props.setProperty("connectTimeout", String.valueOf(timeoutMs));
		props.setProperty("socketTimeout", String.valueOf(timeoutMs));
		try (Connection con = DriverManager.getConnection(profile.url(), props)) {
			if (!con.isValid(3)) {
				throw new SQLException("Conexão JDBC de validação não respondeu ao isValid(3).");
			}
		}
	}

	static HikariConfig buildHikariConfig(DatabaseConnectionProfile profile) {
		HikariConfig config = new HikariConfig();
		config.setJdbcUrl(profile.url());
		config.setUsername(profile.user());
		config.setPassword(profile.password());

		int maxPoolSize = DatabaseConfig.DATABASE_CONNECTIONS_MAX > 0 ? DatabaseConfig.DATABASE_CONNECTIONS_MAX : 5;
		config.setMaximumPoolSize(maxPoolSize);

		int minIdle = DatabaseConfig.DATABASE_CONNECTIONS_MIN;
		if (minIdle > 0 && minIdle <= maxPoolSize) {
			config.setMinimumIdle(minIdle);
		}

		int connectionTimeout = DatabaseConfig.DATABASE_TIMEOUT >= 250 ? DatabaseConfig.DATABASE_TIMEOUT : 30000;
		config.setConnectionTimeout(connectionTimeout);

		if (DatabaseConfig.DATABASE_MAX_LIFETIME >= 30000) {
			config.setMaxLifetime(DatabaseConfig.DATABASE_MAX_LIFETIME);
		}
		if (DatabaseConfig.DATABASE_IDLE_TIMEOUT >= 10000) {
			config.setIdleTimeout(DatabaseConfig.DATABASE_IDLE_TIMEOUT);
		}
		if (DatabaseConfig.DATABASE_KEEPALIVE >= 10000) {
			config.setKeepaliveTime(DatabaseConfig.DATABASE_KEEPALIVE);
		}
		config.setValidationTimeout(Math.min(3000, connectionTimeout));

		// Performance optimizations for MySQL / MariaDB over network
		config.addDataSourceProperty("cachePrepStmts", "true");
		config.addDataSourceProperty("prepStmtCacheSize", "500");
		config.addDataSourceProperty("prepStmtCacheSqlLimit", "2048");
		config.addDataSourceProperty("useServerPrepStmts", "true");
		config.addDataSourceProperty("useLocalSessionState", "true");
		config.addDataSourceProperty("rewriteBatchedStatements", "true");
		config.addDataSourceProperty("cacheResultSetMetadata", "true");
		config.addDataSourceProperty("cacheServerConfiguration", "true");
		config.addDataSourceProperty("elideSetAutoCommits", "true");
		config.addDataSourceProperty("maintainTimeStats", "false");
		config.addDataSourceProperty("tcpKeepAlive", "true");
		config.addDataSourceProperty("tcpNoDelay", "true");
		return config;
	}

	public static boolean isConnectivityIssue(Throwable throwable) {
		for (Throwable current = throwable; current != null; current = current.getCause()) {
			if (current instanceof SQLTransientConnectionException
				|| current instanceof SQLNonTransientConnectionException
				|| current instanceof SQLRecoverableException
				|| current instanceof java.net.NoRouteToHostException
				|| current instanceof java.net.ConnectException) {
				return true;
			}
			if (current instanceof SQLException sqlException) {
				String sqlState = sqlException.getSQLState();
				if (sqlState != null && sqlState.startsWith("08")) {
					return true;
				}
			}
			String message = current.getMessage();
			if (message == null) {
				continue;
			}
			String lower = message.toLowerCase();
			if (lower.contains("communications link failure")
				|| lower.contains("connection is not available")
				|| lower.contains("no operations allowed after connection closed")
				|| lower.contains("connect timed out")
				|| lower.contains("connection refused")
				|| lower.contains("no route to host")
				|| lower.contains("não há rota para o host")
				|| lower.contains("network is unreachable")
				|| lower.contains("socketexception")
				|| lower.contains("temporarily unavailable")) {
				return true;
			}
		}
		return false;
	}

	public static boolean isDegraded() {
		DbFailoverCoordinator coordinator = DbFailoverCoordinator.getInstance();
		return coordinator.isInitialized() && coordinator.isDegraded();
	}

	public static SqlAvailabilityMode getAvailabilityMode() {
		DbFailoverCoordinator coordinator = DbFailoverCoordinator.getInstance();
		return coordinator.isInitialized() ? coordinator.getMode() : SqlAvailabilityMode.ONLINE;
	}

	private static String buildDualFailureMessage(
		DatabaseConnectionProfile primaryProfile,
		String primaryFailure,
		DatabaseConnectionProfile fallbackProfile,
		String secondaryFailure
	) {
		String primaryDesc = primaryProfile.isComplete() ? primaryProfile.describeSanitized() : SOURCE_PROPERTIES;
		String fallbackDesc = fallbackProfile != null ? fallbackProfile.describeSanitized() : SOURCE_CONFIG_JSON;
		return "Falha ao inicializar conexão com o banco de dados MySQL em todas as fontes configuradas. "
			+ "Tentativa 1 (" + primaryDesc + "): " + primaryFailure + " | "
			+ "Tentativa 2 (" + fallbackDesc + "): " + secondaryFailure + ". "
			+ "Verifique o serviço MySQL e as credenciais em database.properties ou Emulador - Produto Final/Config/config.json.";
	}

	private static String formatRootCause(Throwable t, String secretPassword) {
		Throwable root = unwrapRootCause(t);
		String type = root.getClass().getSimpleName();
		String msg = DatabaseConnectionProfile.sanitizeMessage(root.getMessage(), secretPassword);
		return type + ": " + msg;
	}

	private static String formatSanitizedReason(Throwable t, String secretPassword) {
		Throwable root = unwrapRootCause(t);
		return DatabaseConnectionProfile.sanitizeMessage(root.getMessage(), secretPassword);
	}

	private static Throwable unwrapRootCause(Throwable t) {
		Throwable root = t;
		while (root.getCause() != null && root.getCause() != root) {
			root = root.getCause();
		}
		return root;
	}

	private static void closeQuietly(DataSource ds) {
		if (ds instanceof AutoCloseable closeable) {
			try {
				closeable.close();
			} catch (Exception ignored) {
			}
		}
	}

	/**
	 * Encerra o coordenador HA SQLite e o pool MySQL ativo com segurança.
	 */
	public synchronized static void shutdown() {
		DbFailoverCoordinator.getInstance().shutdown();
		closeQuietly(dataSource);
		dataSource = null;
		activeSource = null;
		activeTargetDescription = null;
	}

	public static String getActiveSource() {
		if (isDegraded()) {
			return SOURCE_SQLITE_HA;
		}
		return activeSource;
	}

	public static String getActiveTargetDescription() {
		return activeTargetDescription;
	}

	/**
	 * @return An active failover-aware connection (MySQL when ONLINE, local SQLite WAL + Outbox when DEGRADED)
	 * @see HikariDataSource#getConnection()
	 */
	public static Connection getConnection() throws SQLException {
		DbFailoverCoordinator coordinator = DbFailoverCoordinator.getInstance();
		Connection con;
		if (DatabaseConfig.DATABASE_FAILOVER_ENABLED && coordinator.isInitialized()) {
			con = coordinator.borrowConnection(dataSource);
		} else {
			DataSource current = dataSource;
			if (current == null) {
				throw new SQLException("DatabaseFactory não foi inicializado.");
			}
			con = current.getConnection();
		}

		if (!con.getAutoCommit()) {
			log.error("Connection was not in auto-commit mode.", new IllegalStateException());
			con.setAutoCommit(true);
		}

		return con;
	}

	private DatabaseFactory() {
	}
}
