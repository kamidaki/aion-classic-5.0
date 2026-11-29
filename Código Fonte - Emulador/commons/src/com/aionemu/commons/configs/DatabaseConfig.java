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
	public static int DATABASE_CONNECTIONS_MAX;

	/**
	 * Minimum amount of connections kept in connection pool
	 */
	@Property(key = "database.connectionpool.connections.min", defaultValue = "2")
	public static int DATABASE_CONNECTIONS_MIN;

	/**
	 * Maximum wait time when getting a DB connection, before throwing a timeout error
	 */
	@Property(key = "database.connectionpool.timeout", defaultValue = "30000")
	public static int DATABASE_TIMEOUT;

	/**
	 * Maximum lifetime of a connection in milliseconds before it is retired (must be shorter than MySQL wait_timeout)
	 */
	@Property(key = "database.connectionpool.maxlifetime", defaultValue = "300000")
	public static long DATABASE_MAX_LIFETIME;

	/**
	 * Maximum idle time for connection in milliseconds
	 */
	@Property(key = "database.connectionpool.idletimeout", defaultValue = "120000")
	public static long DATABASE_IDLE_TIMEOUT;

	/**
	 * Keepalive ping time for idle connections in milliseconds
	 */
	@Property(key = "database.connectionpool.keepalive", defaultValue = "30000")
	public static long DATABASE_KEEPALIVE;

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
