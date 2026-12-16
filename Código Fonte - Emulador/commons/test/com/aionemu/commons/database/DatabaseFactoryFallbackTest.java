package com.aionemu.commons.database;

import static org.junit.jupiter.api.Assertions.*;

import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.sql.Connection;
import java.sql.SQLException;
import java.sql.SQLFeatureNotSupportedException;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.logging.Logger;

import javax.sql.DataSource;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import com.aionemu.commons.configs.DatabaseConfig;

/**
 * Testes automatizados da arquitetura centralizada de fallback de banco de dados
 * ({@code database.properties} -> {@code Config/config.json}).
 * Utiliza exclusivamente credenciais sintéticas de teste.
 *
 * @author Lost Academy Group
 */
class DatabaseFactoryFallbackTest {

	@TempDir
	Path tempDir;

	@AfterEach
	void cleanup() {
		DatabaseFactory.shutdown();
		DatabaseConfig.resetCredentials();
	}

	private static final class StubDataSource implements DataSource, AutoCloseable {

		private final String tag;
		private boolean closed;

		StubDataSource(String tag) {
			this.tag = tag;
		}

		@Override
		public void close() {
			this.closed = true;
		}

		boolean isClosed() {
			return closed;
		}

		String tag() {
			return tag;
		}

		@Override
		public Connection getConnection() throws SQLException {
			throw new SQLException("Stub");
		}

		@Override
		public Connection getConnection(String username, String password) throws SQLException {
			throw new SQLException("Stub");
		}

		@Override
		public PrintWriter getLogWriter() {
			return null;
		}

		@Override
		public void setLogWriter(PrintWriter out) {
		}

		@Override
		public void setLoginTimeout(int seconds) {
		}

		@Override
		public int getLoginTimeout() {
			return 0;
		}

		@Override
		public Logger getParentLogger() throws SQLFeatureNotSupportedException {
			throw new SQLFeatureNotSupportedException();
		}

		@Override
		public <T> T unwrap(Class<T> iface) throws SQLException {
			throw new SQLException("Not a wrapper");
		}

		@Override
		public boolean isWrapperFor(Class<?> iface) {
			return false;
		}
	}

	private Path writeMultiServerConfigJson(String host, int port, String user, String pass) throws Exception {
		Path cfg = tempDir.resolve("config.json");
		String json = """
			{
			  "database": {
			    "url": "jdbc:mysql://%s:%d/aionclassic_cs?serverTimezone=&characterEncoding=UTF-8",
			    "host": "%s",
			    "port": %d,
			    "database": "aionclassic_cs",
			    "user": "%s",
			    "password": "%s"
			  },
			  "databases": {
			    "cs": {
			      "url": "jdbc:mysql://%s:%d/aionclassic_cs?serverTimezone=&characterEncoding=UTF-8",
			      "host": "%s",
			      "port": %d,
			      "database": "aionclassic_cs",
			      "user": "%s",
			      "password": "%s"
			    },
			    "ls": {
			      "url": "jdbc:mysql://%s:%d/aionclassic_ls?serverTimezone=&characterEncoding=UTF-8",
			      "host": "%s",
			      "port": %d,
			      "database": "aionclassic_ls",
			      "user": "%s",
			      "password": "%s"
			    },
			    "gameforge": {
			      "url": "jdbc:mysql://%s:%d/aionclassic_gs?serverTimezone=&characterEncoding=UTF-8",
			      "host": "%s",
			      "port": %d,
			      "database": "aionclassic_gs",
			      "user": "%s",
			      "password": "%s"
			    },
			    "remake": {
			      "host": "%s",
			      "port": %d,
			      "database": "aionclassic_gs2",
			      "user": "%s",
			      "password": "%s"
			    },
			    "battleroyale": {
			      "host": "%s",
			      "port": %d,
			      "database": "aionclassic_gs3",
			      "user": "%s",
			      "password": "%s"
			    }
			  }
			}
			""".formatted(
			host, port, host, port, user, pass,
			host, port, host, port, user, pass,
			host, port, host, port, user, pass,
			host, port, host, port, user, pass,
			host, port, user, pass,
			host, port, user, pass
		);
		Files.writeString(cfg, json, StandardCharsets.UTF_8);
		return cfg;
	}

	@Test
	void scenario1_validDatabasePropertiesConnectsWithoutFallback() throws Exception {
		DatabaseConfig.DATABASE_URL = "jdbc:mysql://127.0.0.1:3306/aionclassic_cs?serverTimezone=&characterEncoding=UTF-8";
		DatabaseConfig.DATABASE_USER = "test_primary_user";
		DatabaseConfig.DATABASE_PASSWORD = "test_primary_pass";
		Path cfg = writeMultiServerConfigJson("127.0.0.1", 3307, "test_fallback_user", "test_fallback_pass");

		List<DatabaseConnectionProfile> attempts = new ArrayList<>();
		DatabaseFactory.initWithConnector("cs", cfg, profile -> {
			attempts.add(profile);
			return new StubDataSource("primary");
		});

		assertEquals(1, attempts.size());
		assertEquals(DatabaseFactory.SOURCE_PROPERTIES, DatabaseFactory.getActiveSource());
		assertEquals("test_primary_user", attempts.get(0).user());
	}

	@Test
	void scenario2_invalidPasswordInPropertiesFallsBackToConfigJsonAtomically() throws Exception {
		DatabaseConfig.DATABASE_URL = "jdbc:mysql://127.0.0.1:3306/aionclassic_gs?serverTimezone=&characterEncoding=UTF-8";
		DatabaseConfig.DATABASE_USER = "LostAcademyGroup";
		DatabaseConfig.DATABASE_PASSWORD = "wrong_primary_password_XYZ";
		Path cfg = writeMultiServerConfigJson("127.0.0.1", 3399, "fallback_valid_user", "fallback_valid_pass_ABC");

		List<DatabaseConnectionProfile> attempts = new ArrayList<>();
		DatabaseFactory.initWithConnector("gameforge", cfg, profile -> {
			attempts.add(profile);
			if (attempts.size() == 1) {
				throw new SQLException("Access denied for user 'LostAcademyGroup'@'localhost' (using password: YES)");
			}
			return new StubDataSource("fallback");
		});

		assertEquals(2, attempts.size());
		assertEquals(DatabaseFactory.SOURCE_CONFIG_JSON, DatabaseFactory.getActiveSource());
		// Garante zero mistura de credenciais entre fontes
		assertEquals("LostAcademyGroup", attempts.get(0).user());
		assertEquals("wrong_primary_password_XYZ", attempts.get(0).password());
		assertEquals("fallback_valid_user", attempts.get(1).user());
		assertEquals("fallback_valid_pass_ABC", attempts.get(1).password());
		assertTrue(attempts.get(1).url().contains("127.0.0.1:3399/aionclassic_gs"));
	}

	@Test
	void scenario3_invalidUserInPropertiesFallsBackToConfigJson() throws Exception {
		DatabaseConfig.DATABASE_URL = "jdbc:mysql://127.0.0.1:3306/aionclassic_ls?serverTimezone=&characterEncoding=UTF-8";
		DatabaseConfig.DATABASE_USER = "invalid_user";
		DatabaseConfig.DATABASE_PASSWORD = "some_password";
		Path cfg = writeMultiServerConfigJson("127.0.0.1", 3399, "valid_ls_user", "valid_ls_pass");

		AtomicInteger calls = new AtomicInteger();
		DatabaseFactory.initWithConnector("ls", cfg, profile -> {
			if (calls.incrementAndGet() == 1) {
				throw new SQLException("Access denied for user 'invalid_user'@'localhost'");
			}
			assertEquals("valid_ls_user", profile.user());
			assertTrue(profile.url().contains("aionclassic_ls"));
			return new StubDataSource("fallback-ls");
		});

		assertEquals(2, calls.get());
		assertEquals(DatabaseFactory.SOURCE_CONFIG_JSON, DatabaseFactory.getActiveSource());
	}

	@Test
	void scenario4_missingDatabasePropertiesFallsBackDirectlyToConfigJson() throws Exception {
		DatabaseConfig.resetCredentials(); // Simula database.properties inexistente
		Path cfg = writeMultiServerConfigJson("127.0.0.1", 3399, "fallback_user", "fallback_pass");

		List<DatabaseConnectionProfile> attempts = new ArrayList<>();
		DatabaseFactory.initWithConnector("cs", cfg, profile -> {
			attempts.add(profile);
			return new StubDataSource("fallback-cs");
		});

		assertEquals(1, attempts.size());
		assertEquals(DatabaseFactory.SOURCE_CONFIG_JSON, DatabaseFactory.getActiveSource());
		assertEquals("fallback_user", attempts.get(0).user());
		assertTrue(attempts.get(0).url().contains("aionclassic_cs"));
	}

	@Test
	void scenario5_emptyDatabasePropertiesFallsBackToConfigJson() throws Exception {
		DatabaseConfig.DATABASE_URL = "   ";
		DatabaseConfig.DATABASE_USER = "";
		DatabaseConfig.DATABASE_PASSWORD = "";
		Path cfg = writeMultiServerConfigJson("127.0.0.1", 3399, "remake_user", "remake_pass");

		List<DatabaseConnectionProfile> attempts = new ArrayList<>();
		DatabaseFactory.initWithConnector("remake", cfg, profile -> {
			attempts.add(profile);
			return new StubDataSource("fallback-remake");
		});

		assertEquals(1, attempts.size());
		assertEquals(DatabaseFactory.SOURCE_CONFIG_JSON, DatabaseFactory.getActiveSource());
		assertEquals("remake_user", attempts.get(0).user());
		assertTrue(attempts.get(0).url().contains("aionclassic_gs2"));
	}

	@Test
	void scenario6_minimalConfigJsonFormatWithSingleDatabaseBlockWorks() throws Exception {
		DatabaseConfig.resetCredentials();
		Path cfg = tempDir.resolve("minimal-config.json");
		Files.writeString(cfg, """
			{
			  "database": {
			    "url": "jdbc:mysql://127.0.0.1:3398/aionclassic_gs3?serverTimezone=&characterEncoding=UTF-8",
			    "user": "minimal_user",
			    "password": "minimal_password"
			  }
			}
			""", StandardCharsets.UTF_8);

		List<DatabaseConnectionProfile> attempts = new ArrayList<>();
		DatabaseFactory.initWithConnector("battleroyale", cfg, profile -> {
			attempts.add(profile);
			return new StubDataSource("minimal");
		});

		assertEquals(1, attempts.size());
		assertEquals(DatabaseFactory.SOURCE_CONFIG_JSON, DatabaseFactory.getActiveSource());
		assertEquals("jdbc:mysql://127.0.0.1:3398/aionclassic_gs3?serverTimezone=&characterEncoding=UTF-8", attempts.get(0).url());
		assertEquals("minimal_user", attempts.get(0).user());
		assertEquals("minimal_password", attempts.get(0).password());
	}

	@Test
	void scenario7_missingConfigJsonProducesClearDiagnosticError() {
		DatabaseConfig.DATABASE_URL = "jdbc:mysql://127.0.0.1:3306/aionclassic_cs?serverTimezone=&characterEncoding=UTF-8";
		DatabaseConfig.DATABASE_USER = "LostAcademyGroup";
		DatabaseConfig.DATABASE_PASSWORD = "secret_primary_value_999";
		Path missingCfg = tempDir.resolve("does-not-exist.json");

		IllegalStateException ex = assertThrows(IllegalStateException.class, () ->
			DatabaseFactory.initWithConnector("cs", missingCfg, profile -> {
				throw new SQLException("Communications link failure with password secret_primary_value_999");
			})
		);

		String msg = ex.getMessage();
		assertTrue(msg.contains("Tentativa 1"), "Deve identificar Tentativa 1");
		assertTrue(msg.contains("Tentativa 2"), "Deve identificar Tentativa 2");
		assertTrue(msg.contains("config-example.json"), "Deve orientar o usuário sobre config-example.json");
		assertFalse(msg.contains("secret_primary_value_999"), "Nunca deve expor a senha na mensagem de erro");
	}

	@Test
	void scenario8_bothSourcesInvalidReportsBothCausesWithoutLeakingPasswords() throws Exception {
		DatabaseConfig.DATABASE_URL = "jdbc:mysql://127.0.0.1:3306/aionclassic_gs?serverTimezone=&characterEncoding=UTF-8";
		DatabaseConfig.DATABASE_USER = "LostAcademyGroup";
		DatabaseConfig.DATABASE_PASSWORD = "SUPER_SECRET_PRIMARY_123";
		Path cfg = writeMultiServerConfigJson("127.0.0.1", 3399, "fallback_user", "SUPER_SECRET_FALLBACK_456");

		AtomicInteger attemptCount = new AtomicInteger();
		IllegalStateException ex = assertThrows(IllegalStateException.class, () ->
			DatabaseFactory.initWithConnector("gameforge", cfg, profile -> {
				if (attemptCount.incrementAndGet() == 1) {
					throw new SQLException("Primary error leaking SUPER_SECRET_PRIMARY_123");
				}
				throw new SQLException("Secondary error leaking SUPER_SECRET_FALLBACK_456");
			})
		);

		assertEquals(2, attemptCount.get());
		String msg = ex.getMessage();
		assertTrue(msg.contains("Tentativa 1"));
		assertTrue(msg.contains("Tentativa 2"));
		assertTrue(msg.contains("Primary error"));
		assertTrue(msg.contains("Secondary error"));
		assertFalse(msg.contains("SUPER_SECRET_PRIMARY_123"), "Nunca deve vazar senha primária");
		assertFalse(msg.contains("SUPER_SECRET_FALLBACK_456"), "Nunca deve vazar senha de fallback");
	}

	@Test
	void scenario9_allFiveServersResolveDistinctSchemasFromMultiServerConfigJson() throws Exception {
		Path cfg = writeMultiServerConfigJson("127.0.0.1", 3399, "multi_user", "multi_pass");
		String[][] expected = {
			{"cs", "aionclassic_cs"},
			{"ls", "aionclassic_ls"},
			{"gameforge", "aionclassic_gs"},
			{"remake", "aionclassic_gs2"},
			{"battleroyale", "aionclassic_gs3"}
		};

		for (String[] pair : expected) {
			DatabaseFactory.shutdown();
			DatabaseConfig.resetCredentials();
			List<DatabaseConnectionProfile> seen = new ArrayList<>();
			DatabaseFactory.initWithConnector(pair[0], cfg, profile -> {
				seen.add(profile);
				return new StubDataSource(pair[0]);
			});
			assertEquals(1, seen.size());
			assertTrue(seen.get(0).url().contains("/" + pair[1] + "?"),
				"Servidor " + pair[0] + " deve resolver schema " + pair[1] + " (obtido: " + seen.get(0).url() + ")");
		}
	}

	@Test
	void scenario10_realHikariFailureOnUnreachablePortTriggersFallbackWithoutDualPools() throws Exception {
		// Usa porta local inativa (1) com timeout curto para testar o caminho real do HikariCP
		DatabaseConfig.DATABASE_URL = "jdbc:mysql://127.0.0.1:1/aionclassic_cs?connectTimeout=300&socketTimeout=300";
		DatabaseConfig.DATABASE_USER = "LostAcademyGroup";
		DatabaseConfig.DATABASE_PASSWORD = "LostAcademyGroup";
		DatabaseConfig.DATABASE_TIMEOUT = 500;
		DatabaseConfig.DATABASE_CONNECTIONS_MAX = 2;

		Path missingCfg = tempDir.resolve("missing-config.json");
		IllegalStateException ex = assertThrows(IllegalStateException.class, () ->
			DatabaseFactory.initWithConnector("cs", missingCfg, profile -> {
				// Usa o método real buildHikariConfig + HikariDataSource na tentativa 1
				var hikariCfg = DatabaseFactory.buildHikariConfig(profile);
				assertEquals(500, hikariCfg.getConnectionTimeout());
				try (var ds = new com.zaxxer.hikari.HikariDataSource(hikariCfg)) {
					return ds;
				}
			})
		);

		assertTrue(ex.getMessage().contains("Tentativa 1"));
		assertTrue(ex.getMessage().contains("Tentativa 2"));
		assertNull(DatabaseFactory.getActiveSource());
	}

	@Test
	void scenario11_expectedFallbackEmitsInfoAndZeroErrorsOrWarnsEvenOnRealPoolProbe() throws Exception {
		ch.qos.logback.classic.Logger dbLogger = (ch.qos.logback.classic.Logger) org.slf4j.LoggerFactory.getLogger(DatabaseFactory.class);
		ch.qos.logback.classic.Logger hikariLogger = (ch.qos.logback.classic.Logger) org.slf4j.LoggerFactory.getLogger("com.zaxxer.hikari");
		ch.qos.logback.core.read.ListAppender<ch.qos.logback.classic.spi.ILoggingEvent> appender = new ch.qos.logback.core.read.ListAppender<>();
		appender.start();
		dbLogger.addAppender(appender);
		hikariLogger.addAppender(appender);
		try {
			DatabaseConfig.DATABASE_URL = "jdbc:mysql://127.0.0.1:1/aionclassic_gs3?connectTimeout=300&socketTimeout=300";
			DatabaseConfig.DATABASE_USER = "LostAcademyGroup";
			DatabaseConfig.DATABASE_PASSWORD = "wrong_primary_password";
			DatabaseConfig.DATABASE_TIMEOUT = 500;
			Path cfg = writeMultiServerConfigJson("127.0.0.1", 3399, "fallback_ok_user", "fallback_ok_pass");

			AtomicInteger calls = new AtomicInteger();
			DatabaseFactory.initWithConnector("battleroyale", cfg, profile -> {
				if (calls.incrementAndGet() == 1) {
					return DatabaseFactory.createAndVerifyHikariPool(profile);
				}
				return new StubDataSource("fallback-ok");
			});

			assertEquals(2, calls.get());
			assertEquals(DatabaseFactory.SOURCE_CONFIG_JSON, DatabaseFactory.getActiveSource());

			long errorCount = appender.list.stream()
				.filter(e -> e.getLevel() == ch.qos.logback.classic.Level.ERROR)
				.count();
			long warnCount = appender.list.stream()
				.filter(e -> e.getLevel() == ch.qos.logback.classic.Level.WARN)
				.count();
			long fallbackInfoCount = appender.list.stream()
				.filter(e -> e.getLevel() == ch.qos.logback.classic.Level.INFO
					&& e.getFormattedMessage().contains("Config/config.json"))
				.count();
			assertEquals(0, errorCount, "Fallback bem-sucedido não deve emitir nenhum log ERROR (inclusive do HikariPool)");
			assertEquals(0, warnCount, "Fallback esperado bem-sucedido não deve emitir log WARN");
			assertTrue(fallbackInfoCount >= 1, "Fallback acionado deve registrar log INFO claro");
			assertTrue(appender.list.stream().noneMatch(e -> e.getFormattedMessage().contains("wrong_primary_password")),
				"Senha não pode vazar nos logs");
		} finally {
			dbLogger.detachAppender(appender);
			hikariLogger.detachAppender(appender);
			appender.stop();
		}
	}

	@Test
	void scenario12_definitiveDualFailureEmitsErrorLevelLog() throws Exception {
		ch.qos.logback.classic.Logger dbLogger = (ch.qos.logback.classic.Logger) org.slf4j.LoggerFactory.getLogger(DatabaseFactory.class);
		ch.qos.logback.core.read.ListAppender<ch.qos.logback.classic.spi.ILoggingEvent> appender = new ch.qos.logback.core.read.ListAppender<>();
		appender.start();
		dbLogger.addAppender(appender);
		try {
			DatabaseConfig.DATABASE_URL = "jdbc:mysql://127.0.0.1:3306/aionclassic_gs3";
			DatabaseConfig.DATABASE_USER = "primary_user";
			DatabaseConfig.DATABASE_PASSWORD = "primary_pass";
			Path cfg = writeMultiServerConfigJson("127.0.0.1", 3399, "fallback_user", "fallback_pass");

			assertThrows(IllegalStateException.class, () ->
				DatabaseFactory.initWithConnector("battleroyale", cfg, profile -> {
					throw new SQLException("Simulated total MySQL outage");
				})
			);

			long errorCount = appender.list.stream()
				.filter(e -> e.getLevel() == ch.qos.logback.classic.Level.ERROR)
				.count();
			assertTrue(errorCount >= 1, "Falha definitiva em ambas as fontes deve continuar emitindo ERROR");
		} finally {
			dbLogger.detachAppender(appender);
			appender.stop();
		}
	}
}
