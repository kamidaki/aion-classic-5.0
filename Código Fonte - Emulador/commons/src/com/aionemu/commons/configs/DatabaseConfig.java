package com.aionemu.commons.configs;

import com.aionemu.commons.configuration.Property;

/**
 * @author Lost Academy Team & Durak
 */
public class DatabaseConfig {

	@Property(key = "database.url")
	public static String DATABASE_URL;

	@Property(key = "database.user")
	public static String DATABASE_USER;

	@Property(key = "database.password")
	public static String DATABASE_PASSWORD;

	/**
	 * Maximum amount of connections kept in connection pool
	 */
	@Property(key = "database.connectionpool.connections.max", defaultValue = "5")
	public static int DATABASE_CONNECTIONS_MAX = 5;

	/**
	 * Minimum amount of connections kept in connection pool
	 */
	@Property(key = "database.connectionpool.connections.min", defaultValue = "2")
	public static int DATABASE_CONNECTIONS_MIN = 2;

	/**
	 * Maximum wait time when getting a DB connection, before throwing a timeout error
	 */
	@Property(key = "database.connectionpool.timeout", defaultValue = "30000")
	public static int DATABASE_TIMEOUT = 30000;

	/**
	 * Maximum lifetime of a connection in milliseconds before it is retired (must be shorter than MySQL wait_timeout)
	 */
	@Property(key = "database.connectionpool.maxlifetime", defaultValue = "300000")
	public static long DATABASE_MAX_LIFETIME = 300000L;

	/**
	 * Maximum idle time for connection in milliseconds
	 */
	@Property(key = "database.connectionpool.idletimeout", defaultValue = "120000")
	public static long DATABASE_IDLE_TIMEOUT = 120000L;

	/**
	 * Keepalive ping time for idle connections in milliseconds
	 */
	@Property(key = "database.connectionpool.keepalive", defaultValue = "30000")
	public static long DATABASE_KEEPALIVE = 30000L;

	// ==================== Automatic SQLite HA Failover Settings ====================

	@Property(key = "database.failover.enabled", defaultValue = "true")
	public static boolean DATABASE_FAILOVER_ENABLED = true;

	@Property(key = "database.sqlite.dir", defaultValue = "")
	public static String DATABASE_SQLITE_DIR = "";

	@Property(key = "database.sqlite.domain", defaultValue = "auto")
	public static String DATABASE_SQLITE_DOMAIN = "auto";

	@Property(key = "database.cb.failure_threshold", defaultValue = "3")
	public static int DATABASE_CB_FAILURE_THRESHOLD = 3;

	@Property(key = "database.cb.initial_backoff_ms", defaultValue = "2000")
	public static long DATABASE_CB_INITIAL_BACKOFF_MS = 2000L;

	@Property(key = "database.cb.max_backoff_ms", defaultValue = "60000")
	public static long DATABASE_CB_MAX_BACKOFF_MS = 60000L;

	@Property(key = "database.cb.backoff_multiplier", defaultValue = "2.0")
	public static double DATABASE_CB_BACKOFF_MULTIPLIER = 2.0;

	@Property(key = "database.cb.jitter_ratio", defaultValue = "0.25")
	public static double DATABASE_CB_JITTER_RATIO = 0.25;

	@Property(key = "database.cb.probe_success_threshold", defaultValue = "2")
	public static int DATABASE_CB_PROBE_SUCCESS_THRESHOLD = 2;

	@Property(key = "database.cb.health_query_timeout_ms", defaultValue = "1500")
	public static int DATABASE_CB_HEALTH_QUERY_TIMEOUT_MS = 1500;

	@Property(key = "database.outbox.batch_size", defaultValue = "100")
	public static int DATABASE_OUTBOX_BATCH_SIZE = 100;

	@Property(key = "database.sync.warm_interval_seconds", defaultValue = "300")
	public static int DATABASE_SYNC_WARM_INTERVAL_SECONDS = 300;

	/**
	 * Limpa as credenciais estáticas antes de recarregar os arquivos {@code .properties},
	 * evitando reutilizar valores residuais quando {@code database.properties} estiver ausente ou vazio.
	 */
	public static void resetCredentials() {
		DATABASE_URL = null;
		DATABASE_USER = null;
		DATABASE_PASSWORD = null;
	}
}
