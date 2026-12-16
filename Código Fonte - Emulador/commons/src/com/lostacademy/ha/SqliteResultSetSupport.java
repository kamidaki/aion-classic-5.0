package com.lostacademy.ha;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Proxy;
import java.sql.Connection;
import java.sql.DatabaseMetaData;
import java.sql.Date;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.sql.Timestamp;
import java.time.Instant;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.OffsetDateTime;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.regex.Pattern;

/**
 * Helpers de compatibilidade JDBC/SQLite partilhados entre {@link ScrollableCachedResultSet},
 * {@link FailoverConnectionProxy} e os DAOs dos GameServers.
 *
 * @author Lost Academy Group
 */
public final class SqliteResultSetSupport {

	private static final Pattern INTEGER_PATTERN = Pattern.compile("^-?\\d+$");

	private SqliteResultSetSupport() {
	}

	/** Retorna {@code true} quando a conexão JDBC ativa aponta para SQLite local de failover. */
	public static boolean isSqlite(Connection con) {
		if (con == null) {
			return false;
		}
		try {
			DatabaseMetaData meta = con.getMetaData();
			String url = meta != null ? meta.getURL() : null;
			if (url != null && url.startsWith("jdbc:sqlite:")) {
				return true;
			}
			String product = meta != null ? meta.getDatabaseProductName() : null;
			return product != null && product.toLowerCase(Locale.ROOT).contains("sqlite");
		} catch (SQLException e) {
			return false;
		}
	}

	/**
	 * Verifica existência de coluna usando {@link DatabaseMetaData#getColumns} sem catálogo rígido
	 * e com fallback em {@code PRAGMA table_info} para SQLite ou {@code SHOW COLUMNS} para MySQL.
	 */
	public static boolean hasColumn(Connection con, String tableName, String columnName) throws SQLException {
		if (con == null || tableName == null || tableName.isBlank() || columnName == null || columnName.isBlank()) {
			return false;
		}
		if (!isSqlite(con)) {
			DatabaseMetaData meta = con.getMetaData();
			String catalog = safeCatalog(con);
			try (ResultSet rs = meta.getColumns(catalog, null, tableName, columnName)) {
				if (rs.next()) {
					return true;
				}
			}
			try (ResultSet rs = meta.getColumns(null, null, tableName, columnName)) {
				if (rs.next()) {
					return true;
				}
			}
			if (isSafeIdentifier(tableName)) {
				try (PreparedStatement ps = con.prepareStatement("SHOW COLUMNS FROM `" + tableName + "` LIKE ?")) {
					ps.setString(1, columnName);
					try (ResultSet rs = ps.executeQuery()) {
						return rs.next();
					}
				} catch (SQLException ignored) {
				}
			}
			return false;
		}
		return loadColumns(con, tableName).contains(columnName.toLowerCase(Locale.ROOT));
	}

	/** Carrega nomes de colunas em lowercase via {@code PRAGMA table_info} (SQLite) ou {@code information_schema}/{@link DatabaseMetaData}. */
	public static Set<String> loadColumns(Connection con, String tableName) {
		Set<String> cols = new HashSet<>();
		if (con == null || tableName == null || !isSafeIdentifier(tableName)) {
			return cols;
		}
		if (isSqlite(con)) {
			try (Statement st = con.createStatement();
				 ResultSet rs = st.executeQuery("PRAGMA table_info(`" + tableName + "`)")) {
				while (rs.next()) {
					String name = rs.getString("name");
					if (name != null && !name.isBlank()) {
						cols.add(name.toLowerCase(Locale.ROOT));
					}
				}
			} catch (SQLException ignored) {
			}
			return cols;
		}
		try (PreparedStatement ps = con.prepareStatement(
			"SELECT column_name FROM information_schema.columns WHERE table_schema = DATABASE() AND table_name = ?")) {
			ps.setString(1, tableName);
			try (ResultSet rs = ps.executeQuery()) {
				while (rs.next()) {
					String name = rs.getString(1);
					if (name != null && !name.isBlank()) {
						cols.add(name.toLowerCase(Locale.ROOT));
					}
				}
			}
		} catch (SQLException ignored) {
		}
		return cols;
	}

	/** Lista nomes de tabelas que casam o padrão SQL {@code LIKE} (suporta {@code information_schema} no MySQL e {@code sqlite_master} no SQLite). */
	public static List<String> listTablesMatching(Connection con, String likePattern, String notLikePattern) {
		List<String> tables = new ArrayList<>();
		if (con == null || likePattern == null) {
			return tables;
		}
		if (isSqlite(con)) {
			String sql = notLikePattern == null
				? "SELECT name FROM sqlite_master WHERE type='table' AND LOWER(name) LIKE LOWER(?) ESCAPE '\\'"
				: "SELECT name FROM sqlite_master WHERE type='table' AND LOWER(name) LIKE LOWER(?) ESCAPE '\\' AND LOWER(name) NOT LIKE LOWER(?) ESCAPE '\\'";
			try (PreparedStatement ps = con.prepareStatement(sql)) {
				ps.setString(1, likePattern);
				if (notLikePattern != null) {
					ps.setString(2, notLikePattern);
				}
				try (ResultSet rs = ps.executeQuery()) {
					while (rs.next()) {
						tables.add(rs.getString(1));
					}
				}
			} catch (SQLException ignored) {
			}
			return tables;
		}
		String sql = notLikePattern == null
			? "SELECT table_name FROM information_schema.tables WHERE table_schema = DATABASE() AND table_type = 'BASE TABLE' AND table_name LIKE ?"
			: "SELECT table_name FROM information_schema.tables WHERE table_schema = DATABASE() AND table_type = 'BASE TABLE' AND LOWER(table_name) LIKE LOWER(?) AND LOWER(table_name) NOT LIKE LOWER(?)";
		try (PreparedStatement ps = con.prepareStatement(sql)) {
			ps.setString(1, likePattern);
			if (notLikePattern != null) {
				ps.setString(2, notLikePattern);
			}
			try (ResultSet rs = ps.executeQuery()) {
				while (rs.next()) {
					tables.add(rs.getString(1));
				}
			}
		} catch (SQLException ignored) {
		}
		return tables;
	}

	/** Envolve ResultSet SQLite preservando cursors roláveis quando requisitado e tolerando timestamps/datas textuais ou epoch-ms. */
	public static ResultSet wrapSqliteResultSet(ResultSet rs, boolean materializeScrollable) throws SQLException {
		if (rs == null) {
			return null;
		}
		if (materializeScrollable) {
			return ScrollableCachedResultSet.wrapAndClose(rs);
		}
		return (ResultSet) Proxy.newProxyInstance(
			ResultSet.class.getClassLoader(),
			new Class<?>[] { ResultSet.class },
			(proxy, method, args) -> {
				String name = method.getName();
				if ("getTimestamp".equals(name) && args != null && args.length >= 1) {
					Object raw = readColumnObject(rs, args[0]);
					return parseFlexibleTimestamp(raw);
				}
				if ("getDate".equals(name) && args != null && args.length >= 1) {
					Object raw = readColumnObject(rs, args[0]);
					return parseFlexibleDate(raw);
				}
				try {
					return method.invoke(rs, args);
				} catch (InvocationTargetException ite) {
					throw ite.getCause();
				}
			}
		);
	}

	private static Object readColumnObject(ResultSet rs, Object colArg) throws SQLException {
		if (colArg instanceof Integer idx) {
			return rs.getObject(idx);
		}
		return rs.getObject(String.valueOf(colArg));
	}

	/** Converte valores textuais, numéricos (epoch ms) ou ISO-8601 do SQLite em {@link Timestamp} sem lançar exceções para zeros/epoch. */
	public static Timestamp parseFlexibleTimestamp(Object v) {
		if (v == null) {
			return null;
		}
		if (v instanceof Timestamp ts) {
			return ts;
		}
		if (v instanceof Number n) {
			return new Timestamp(n.longValue());
		}
		if (v instanceof java.util.Date d) {
			return new Timestamp(d.getTime());
		}
		String s = String.valueOf(v).trim();
		if (s.isEmpty() || s.startsWith("0000-00-00")) {
			return null;
		}
		if (INTEGER_PATTERN.matcher(s).matches()) {
			return new Timestamp(Long.parseLong(s));
		}
		try {
			return Timestamp.valueOf(s);
		} catch (IllegalArgumentException ignored) {
		}
		if (s.indexOf('T') >= 0) {
			try {
				return Timestamp.from(Instant.parse(s));
			} catch (Exception ignored) {
			}
			try {
				return Timestamp.from(OffsetDateTime.parse(s).toInstant());
			} catch (Exception ignored) {
			}
			try {
				return Timestamp.valueOf(LocalDateTime.parse(s));
			} catch (Exception ignored) {
			}
		}
		if (s.length() == 10) {
			try {
				return Timestamp.valueOf(LocalDate.parse(s).atStartOfDay());
			} catch (Exception ignored) {
			}
		}
		throw new IllegalArgumentException("Timestamp format must be yyyy-mm-dd hh:mm:ss[.fffffffff] (got '" + s + "')");
	}

	/** Converte valores textuais ({@code yyyy-MM-dd}), numéricos (epoch ms) ou timestamps do SQLite em {@link Date}. */
	public static Date parseFlexibleDate(Object v) {
		if (v == null) {
			return null;
		}
		if (v instanceof Date d) {
			return d;
		}
		if (v instanceof Timestamp ts) {
			return new Date(ts.getTime());
		}
		if (v instanceof Number n) {
			return new Date(n.longValue());
		}
		if (v instanceof java.util.Date d) {
			return new Date(d.getTime());
		}
		String s = String.valueOf(v).trim();
		if (s.isEmpty() || s.startsWith("0000-00-00")) {
			return null;
		}
		if (INTEGER_PATTERN.matcher(s).matches()) {
			return new Date(Long.parseLong(s));
		}
		if (s.length() >= 10) {
			return Date.valueOf(s.substring(0, 10));
		}
		return Date.valueOf(s);
	}

	private static String safeCatalog(Connection con) {
		try {
			return con.getCatalog();
		} catch (SQLException e) {
			return null;
		}
	}

	private static boolean isSafeIdentifier(String ident) {
		return ident.matches("[A-Za-z0-9_]+");
	}
}
