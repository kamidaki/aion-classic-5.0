package com.aionemu.commons.database;

import java.nio.file.Path;
import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.SQLException;
import java.util.Properties;

import javax.sql.DataSource;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.configs.DatabaseConfig;
import com.zaxxer.hikari.HikariConfig;
import com.zaxxer.hikari.HikariDataSource;
import com.zaxxer.hikari.pool.HikariPool;

/**
 * Gerenciador centralizado do pool de conexões JDBC (HikariCP) compartilhado por todos os servidores
 * (ChatServer, LoginServer e GameServers).
 * <p>
 * Ordem de prioridade obrigatória na inicialização:
 * <ol>
 * <li><b>Tentativa 1 (Primária):</b> {@code database.properties} carregado em {@link DatabaseConfig}.</li>
 * <li><b>Tentativa 2 (Fallback):</b> {@code Emulador - Produto Final/Config/config.json}.</li>
 * </ol>
 * As fontes nunca são mescladas e jamais há dois pools ativos simultaneamente.
 *
 * @author Lost Academy Team & Durak
 */
public class DatabaseFactory {

	private static final Logger log = LoggerFactory.getLogger(DatabaseFactory.class);

	public static final String SOURCE_PROPERTIES = "database.properties";
	public static final String SOURCE_CONFIG_JSON = "Config/config.json";

	@FunctionalInterface
	interface PoolConnector {

		DataSource connect(DatabaseConnectionProfile profile) throws Exception;
	}

	/**
	 * Connection Pool holds all connections - Idle or Active
	 */
	private static volatile DataSource dataSource;
	private static volatile String activeSource;
	private static volatile String activeTargetDescription;

	public synchronized static void init() {
		init(null);
	}

	/**
	 * Inicializa o pool de conexões utilizando a ordem de prioridade:
	 * {@code database.properties} -> fallback {@code Config/config.json}.
	 *
	 * @param serverKey identificador da instância ({@code cs}, {@code ls}, {@code gameforge}, {@code remake}, {@code battleroyale})
	 */
	public synchronized static void init(String serverKey) {
		initWithConnector(serverKey, null, DatabaseFactory::createAndVerifyHikariPool);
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
		if (!primaryProfile.isComplete()) {
			primaryFailure = "arquivo ausente, vazio ou propriedades obrigatórias faltando (" + primaryProfile.missingFieldsDescription() + ")";
			primaryFriendlyReason = primaryFailure;
		} else {
			log.info("[Database] Tentativa 1 (primária): conectando via {}...", primaryProfile.describeSanitized());
			try {
				DataSource pool = connector.connect(primaryProfile);
				dataSource = pool;
				activeSource = SOURCE_PROPERTIES;
				activeTargetDescription = primaryProfile.describeSanitized();
				log.info("[Database] Conexão estabelecida com sucesso usando a fonte primária: {}.", activeTargetDescription);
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

		if (!fallbackLoad.success()) {
			String secondaryFailure = fallbackLoad.errorMessage();
			String fullDiag = buildDualFailureMessage(primaryProfile, primaryFailure, null, secondaryFailure);
			log.error("[Database] {}", fullDiag);
			throw new IllegalStateException(fullDiag);
		}

		if (!primaryProfile.isComplete()) {
			log.warn("[Database] Aviso: Tentativa 1 ({}) ignorada ({}). Acionando fallback para {}...",
				SOURCE_PROPERTIES, primaryFriendlyReason, SOURCE_CONFIG_JSON);
		} else {
			log.warn("[Database] Aviso: Tentativa 1 ({}) indisponível ({}). Acionando fallback para {}...",
				primaryProfile.describeSanitized(), primaryFriendlyReason, SOURCE_CONFIG_JSON);
		}

		DatabaseConnectionProfile fallbackProfile = fallbackLoad.profile();
		log.info("[Database] Tentativa 2 (fallback): conectando via {}...", fallbackProfile.describeSanitized());
		try {
			DataSource pool = connector.connect(fallbackProfile);
			dataSource = pool;
			activeSource = SOURCE_CONFIG_JSON;
			activeTargetDescription = fallbackProfile.describeSanitized();
			log.info("[Database] Conexão estabelecida com sucesso usando a fonte de fallback: {}.", activeTargetDescription);
		} catch (Throwable t) {
			String secondaryFailure = formatRootCause(t, fallbackProfile.password());
			String fullDiag = buildDualFailureMessage(primaryProfile, primaryFailure, fallbackProfile, secondaryFailure);
			log.error("[Database] {}", fullDiag);
			throw new IllegalStateException(fullDiag, t);
		}
	}

	static DataSource createAndVerifyHikariPool(DatabaseConnectionProfile profile) throws SQLException {
		// Valida a conexão JDBC diretamente antes de instanciar o HikariDataSource para evitar
		// que o HikariPool registre falso ERROR durante uma transição esperada de fallback.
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
				// Ignora falha ao encerrar pool parcialmente inicializado
			}
		}
	}

	/**
	 * Encerra o pool ativo com segurança (útil em shutdown e testes automatizados).
	 */
	public synchronized static void shutdown() {
		closeQuietly(dataSource);
		dataSource = null;
		activeSource = null;
		activeTargetDescription = null;
	}

	/**
	 * @return nome da fonte de configuração ativa ({@code database.properties} ou {@code Config/config.json}), ou {@code null} se não inicializado
	 */
	public static String getActiveSource() {
		return activeSource;
	}

	/**
	 * @return descrição sanitizada da conexão ativa (sem senha)
	 */
	public static String getActiveTargetDescription() {
		return activeTargetDescription;
	}

	/**
	 * @return An active connection from the {@link HikariPool connection pool}
	 * @see HikariDataSource#getConnection()
	 */
	public static Connection getConnection() throws SQLException {
		DataSource current = dataSource;
		if (current == null) {
			throw new SQLException("DatabaseFactory não foi inicializado.");
		}
		Connection con = current.getConnection();

		if (!con.getAutoCommit()) {
			log.error("Connection was not in auto-commit mode.", new IllegalStateException());
			con.setAutoCommit(true);
		}

		return con;
	}

	private DatabaseFactory() {
	}
}
