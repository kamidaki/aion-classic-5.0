package com.lostacademy.ha;

import java.lang.reflect.InvocationHandler;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Proxy;
import java.sql.CallableStatement;
import java.sql.Connection;
import java.sql.DatabaseMetaData;
import java.sql.Date;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.ResultSetMetaData;
import java.sql.SQLException;
import java.sql.SQLFeatureNotSupportedException;
import java.sql.Statement;
import java.sql.Time;
import java.sql.Timestamp;
import java.sql.Types;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.TreeMap;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;
import com.lostacademy.ha.OutboxJournalDao.TypedParam;
import com.lostacademy.ha.SqlDialectTranslator.TranslatedSql;

/**
 * Dynamic JDBC proxy wrapping Connection, Statement/PreparedStatement, and DatabaseMetaData.
 * In ONLINE mode: mirrors committed MySQL writes asynchronously to SQLite and fails over reads
 * transparently when MySQL disconnects mid-query.
 * In DEGRADED_SQLITE / RECONCILING mode: rewrites MySQL SQL to SQLite, materializes scrollable
 * cursors, and records original MySQL DML + typed params atomically in local_outbox.
 *
 * @author Lost Academy Group
 */
public final class FailoverConnectionProxy implements InvocationHandler {

	private static final Logger log = LoggerFactory.getLogger(FailoverConnectionProxy.class);

	private record BufferedMirrorOp(String mysqlSql, String opType, List<TypedParam> singleParams, List<List<TypedParam>> batchRows) {
	}

	private final DbFailoverCoordinator coordinator;
	private final boolean sqliteMode;
	private final Connection delegate;
	private final OutboxJournalDao outboxDao = new OutboxJournalDao();
	private final List<BufferedMirrorOp> txMirrorBuffer = new ArrayList<>();
	private Connection proxyInstance;
	private boolean holdsSqliteWriteLock = false;

	private FailoverConnectionProxy(DbFailoverCoordinator coordinator, boolean sqliteMode, Connection delegate) {
		this.coordinator = coordinator;
		this.sqliteMode = sqliteMode;
		this.delegate = delegate;
	}

	public static Connection wrap(DbFailoverCoordinator coordinator, boolean sqliteMode, Connection delegate) {
		FailoverConnectionProxy handler = new FailoverConnectionProxy(coordinator, sqliteMode, delegate);
		Connection proxy = (Connection) Proxy.newProxyInstance(
			Connection.class.getClassLoader(),
			new Class<?>[] { Connection.class },
			handler
		);
		handler.proxyInstance = proxy;
		return proxy;
	}

	@Override
	public Object invoke(Object proxy, Method method, Object[] args) throws Throwable {
		String name = method.getName();
		if ("equals".equals(name)) {
			return proxy == args[0];
		}
		if ("hashCode".equals(name)) {
			return System.identityHashCode(proxy);
		}
		if ("toString".equals(name)) {
			return "FailoverConnectionProxy[" + (sqliteMode ? "SQLITE" : "MYSQL") + "]";
		}

		try {
			switch (name) {
				case "prepareStatement" -> {
					return handlePrepareStatement(args);
				}
				case "prepareCall" -> {
					return handlePrepareCall(args);
				}
				case "createStatement" -> {
					return handleCreateStatement(args);
				}
				case "getMetaData" -> {
					DatabaseMetaData meta = (DatabaseMetaData) invokeDelegate(method, args);
					return sqliteMode ? wrapMetaData(meta) : meta;
				}
				case "setAutoCommit" -> {
					boolean autoCommit = (Boolean) args[0];
					if (sqliteMode && !autoCommit) {
						acquireSqliteLockIfNeeded();
					}
					Object res = invokeDelegate(method, args);
					if (sqliteMode && autoCommit) {
						releaseSqliteLockIfHeld();
					}
					return res;
				}
				case "commit" -> {
					Object res = invokeDelegate(method, args);
					if (sqliteMode) {
						releaseSqliteLockIfHeld();
					} else {
						coordinator.recordMysqlSuccess();
						flushMirrorBuffer();
					}
					return res;
				}
				case "rollback" -> {
					try {
						return invokeDelegate(method, args);
					} finally {
						if (args == null || args.length == 0) {
							txMirrorBuffer.clear();
							if (sqliteMode) {
								releaseSqliteLockIfHeld();
							}
						}
					}
				}
				case "close" -> {
					txMirrorBuffer.clear();
					try {
						return invokeDelegate(method, args);
					} finally {
						if (sqliteMode) {
							releaseSqliteLockIfHeld();
						}
					}
				}
				case "isValid" -> {
					if (sqliteMode) {
						return !delegate.isClosed();
					}
					boolean valid = Boolean.TRUE.equals(invokeDelegate(method, args));
					if (valid) {
						coordinator.recordMysqlSuccess();
					}
					return valid;
				}
				default -> {
					return invokeDelegate(method, args);
				}
			}
		} catch (SQLException e) {
			if (!sqliteMode && DatabaseFactory.isConnectivityIssue(e)) {
				coordinator.recordMysqlFailure(e);
			}
			throw e;
		}
	}

	private Object handlePrepareStatement(Object[] args) throws Throwable {
		String rawSql = (String) args[0];
		int argCount = args.length;
		if (!sqliteMode) {
			PreparedStatement rawPs = (PreparedStatement) invokeDelegate(
				Connection.class.getMethod("prepareStatement", parameterTypesForPrepare(argCount, args)),
				args
			);
			return wrapStatement(rawPs, rawSql, false, false, false, false);
		}

		TranslatedSql translated = SqlDialectTranslator.translate(rawSql);
		if (translated.externalWebOnly()) {
			return createNoOpPreparedStatement(false);
		}

		boolean materializeScrollable = false;
		boolean returnGeneratedKeys = false;
		PreparedStatement ps;

		if (argCount == 1) {
			ps = delegate.prepareStatement(translated.sqliteSql());
		} else if (argCount == 2 && args[1] instanceof Integer autoGen) {
			returnGeneratedKeys = (autoGen == Statement.RETURN_GENERATED_KEYS);
			ps = prepareWithGeneratedKeysFallback(translated.sqliteSql(), returnGeneratedKeys);
		} else if (argCount == 2) {
			// int[] columnIndexes or String[] columnNames
			returnGeneratedKeys = true;
			ps = prepareWithGeneratedKeysFallback(translated.sqliteSql(), true);
		} else {
			int rsType = (Integer) args[1];
			materializeScrollable = (rsType == ResultSet.TYPE_SCROLL_INSENSITIVE || rsType == ResultSet.TYPE_SCROLL_SENSITIVE);
			ps = delegate.prepareStatement(translated.sqliteSql());
		}
		return wrapStatement(ps, rawSql, true, translated.isDml(), materializeScrollable, returnGeneratedKeys);
	}

	private Object handlePrepareCall(Object[] args) throws Throwable {
		String rawSql = (String) args[0];
		if (!sqliteMode) {
			CallableStatement rawCs = (CallableStatement) invokeDelegate(
				Connection.class.getMethod("prepareCall", parameterTypesForPrepare(args.length, args)),
				args
			);
			return wrapStatement(rawCs, rawSql, false, false, false, true);
		}
		TranslatedSql translated = SqlDialectTranslator.translate(rawSql);
		if (translated.externalWebOnly()) {
			return createNoOpPreparedStatement(true);
		}
		boolean materializeScrollable = args.length >= 3
			&& ((Integer) args[1] == ResultSet.TYPE_SCROLL_INSENSITIVE || (Integer) args[1] == ResultSet.TYPE_SCROLL_SENSITIVE);
		PreparedStatement ps = delegate.prepareStatement(translated.sqliteSql());
		return wrapStatement(ps, rawSql, true, translated.isDml(), materializeScrollable, true);
	}

	private Object handleCreateStatement(Object[] args) throws Throwable {
		if (!sqliteMode) {
			Statement st = (Statement) invokeDelegate(
				Connection.class.getMethod("createStatement", parameterTypesForCreateStmt(args)),
				args
			);
			return wrapPlainStatement(st, false);
		}
		boolean scrollable = args != null && args.length >= 2
			&& ((Integer) args[0] == ResultSet.TYPE_SCROLL_INSENSITIVE || (Integer) args[0] == ResultSet.TYPE_SCROLL_SENSITIVE);
		Statement st = delegate.createStatement();
		return wrapPlainStatement(st, scrollable);
	}

	private PreparedStatement prepareWithGeneratedKeysFallback(String sqliteSql, boolean generatedKeys) throws SQLException {
		if (!generatedKeys) {
			return delegate.prepareStatement(sqliteSql);
		}
		try {
			return delegate.prepareStatement(sqliteSql, Statement.RETURN_GENERATED_KEYS);
		} catch (SQLException ignored) {
			return delegate.prepareStatement(sqliteSql);
		}
	}

	private Object invokeDelegate(Method method, Object[] args) throws Throwable {
		try {
			return method.invoke(delegate, args);
		} catch (InvocationTargetException ite) {
			throw ite.getTargetException();
		}
	}

	private void acquireSqliteLockIfNeeded() {
		if (!holdsSqliteWriteLock) {
			coordinator.getSqliteBootstrap().acquireWriteLock();
			holdsSqliteWriteLock = true;
		}
	}

	private void releaseSqliteLockIfHeld() {
		if (holdsSqliteWriteLock) {
			holdsSqliteWriteLock = false;
			coordinator.getSqliteBootstrap().releaseWriteLockIfHeld();
		}
	}

	private void flushMirrorBuffer() {
		if (txMirrorBuffer.isEmpty()) {
			return;
		}
		List<BufferedMirrorOp> snapshot = new ArrayList<>(txMirrorBuffer);
		txMirrorBuffer.clear();
		for (BufferedMirrorOp op : snapshot) {
			if ("BATCH_DML".equals(op.opType())) {
				coordinator.mirrorBatchAsync(op.mysqlSql(), op.batchRows());
			} else {
				coordinator.mirrorSingleAsync(op.mysqlSql(), op.singleParams());
			}
		}
	}

	private void onMysqlDmlCommittedOrExecuted(String rawSql, String opType, List<TypedParam> single, List<List<TypedParam>> batch)
		throws SQLException {
		coordinator.recordMysqlSuccess();
		if (!SqlDialectTranslator.isWriteStatement(rawSql)) {
			return;
		}
		if (delegate.getAutoCommit()) {
			if ("BATCH_DML".equals(opType)) {
				coordinator.mirrorBatchAsync(rawSql, batch);
			} else {
				coordinator.mirrorSingleAsync(rawSql, single);
			}
		} else {
			txMirrorBuffer.add(new BufferedMirrorOp(
				rawSql,
				opType,
				single != null ? new ArrayList<>(single) : null,
				batch != null ? new ArrayList<>(batch) : null
			));
		}
	}

	private Statement wrapPlainStatement(Statement rawStmt, boolean scrollable) {
		InvocationHandler handler = (proxy, method, args) -> {
			String name = method.getName();
			if ("getConnection".equals(name)) {
				return proxyInstance;
			}
			try {
				if (!sqliteMode) {
					Object res = invokeStmt(rawStmt, method, args);
					if ("executeUpdate".equals(name) && args != null && args.length > 0 && args[0] instanceof String sql) {
						onMysqlDmlCommittedOrExecuted(sql, "DML", List.of(), null);
					} else if ("execute".equals(name) && args != null && args.length > 0 && args[0] instanceof String sql) {
						if (SqlDialectTranslator.isWriteStatement(sql)) {
							onMysqlDmlCommittedOrExecuted(sql, "DML", List.of(), null);
						} else {
							coordinator.recordMysqlSuccess();
						}
					} else if ("executeQuery".equals(name)) {
						coordinator.recordMysqlSuccess();
					}
					return res;
				}

				if ("executeQuery".equals(name) && args != null && args.length >= 1 && args[0] instanceof String sql) {
					TranslatedSql tr = SqlDialectTranslator.translate(sql);
					if (tr.externalWebOnly()) {
						return createEmptyResultSet();
					}
					ResultSet rs = rawStmt.executeQuery(tr.sqliteSql());
					return SqliteResultSetSupport.wrapSqliteResultSet(rs, scrollable);
				}
				if ("executeUpdate".equals(name) && args != null && args.length >= 1 && args[0] instanceof String sql) {
					TranslatedSql tr = SqlDialectTranslator.translate(sql);
					if (tr.externalWebOnly()) {
						return 0;
					}
					return executeSqliteDmlAtomically(sql, () -> rawStmt.executeUpdate(tr.sqliteSql()), List.of(), null);
				}
				if ("execute".equals(name) && args != null && args.length >= 1 && args[0] instanceof String sql) {
					TranslatedSql tr = SqlDialectTranslator.translate(sql);
					if (tr.externalWebOnly()) {
						return false;
					}
					if (tr.isDml()) {
						return executeSqliteDmlAtomically(sql, () -> rawStmt.execute(tr.sqliteSql()), List.of(), null);
					}
					return rawStmt.execute(tr.sqliteSql());
				}
				if ("getResultSet".equals(name)) {
					ResultSet rs = rawStmt.getResultSet();
					return rs != null ? SqliteResultSetSupport.wrapSqliteResultSet(rs, scrollable) : null;
				}
				return invokeStmt(rawStmt, method, args);
			} catch (SQLException e) {
				if (!sqliteMode && DatabaseFactory.isConnectivityIssue(e)) {
					coordinator.recordMysqlFailure(e);
					if ("executeQuery".equals(name) && args != null && args.length >= 1 && args[0] instanceof String sql) {
						return fallbackReadQueryToSqlite(sql, List.of());
					}
				}
				throw e;
			}
		};
		return (Statement) Proxy.newProxyInstance(
			Statement.class.getClassLoader(),
			new Class<?>[] { Statement.class },
			handler
		);
	}

	private PreparedStatement wrapStatement(
		PreparedStatement rawPs,
		String rawMysqlSql,
		boolean stmtSqliteMode,
		boolean isDml,
		boolean materializeScrollable,
		boolean isCallable
	) {
		Class<?>[] interfaces = isCallable
			? new Class<?>[] { CallableStatement.class }
			: new Class<?>[] { PreparedStatement.class };

		StatementHandler handler = new StatementHandler(rawPs, rawMysqlSql, stmtSqliteMode, isDml, materializeScrollable);
		return (PreparedStatement) Proxy.newProxyInstance(
			PreparedStatement.class.getClassLoader(),
			interfaces,
			handler
		);
	}

	private final class StatementHandler implements InvocationHandler {

		private final PreparedStatement rawPs;
		private final String rawMysqlSql;
		private final boolean stmtSqliteMode;
		private final boolean isDml;
		private final boolean materializeScrollable;
		private final Map<Integer, TypedParam> currentParams = new TreeMap<>();
		private final List<List<TypedParam>> batchRows = new ArrayList<>();

		StatementHandler(
			PreparedStatement rawPs,
			String rawMysqlSql,
			boolean stmtSqliteMode,
			boolean isDml,
			boolean materializeScrollable
		) {
			this.rawPs = rawPs;
			this.rawMysqlSql = rawMysqlSql;
			this.stmtSqliteMode = stmtSqliteMode;
			this.isDml = isDml;
			this.materializeScrollable = materializeScrollable;
		}

		@Override
		public Object invoke(Object proxy, Method method, Object[] args) throws Throwable {
			String name = method.getName();
			if ("getConnection".equals(name)) {
				return proxyInstance;
			}
			if ("clearParameters".equals(name)) {
				currentParams.clear();
				return invokeStmt(rawPs, method, args);
			}
			if ("clearBatch".equals(name)) {
				batchRows.clear();
				return invokeStmt(rawPs, method, args);
			}
			if ("addBatch".equals(name) && (args == null || args.length == 0)) {
				batchRows.add(snapshotParams());
				return invokeStmt(rawPs, method, args);
			}
			captureSetterIfApplicable(name, args);

			try {
				if (!stmtSqliteMode) {
					Object res = invokeStmt(rawPs, method, args);
					if ("executeQuery".equals(name)) {
						coordinator.recordMysqlSuccess();
					} else if ("executeUpdate".equals(name) || ("execute".equals(name) && Boolean.FALSE.equals(res))) {
						onMysqlDmlCommittedOrExecuted(rawMysqlSql, "DML", snapshotParams(), null);
					} else if ("executeBatch".equals(name)) {
						onMysqlDmlCommittedOrExecuted(rawMysqlSql, "BATCH_DML", null, snapshotBatch());
						batchRows.clear();
					} else if ("executeLargeBatch".equals(name)) {
						onMysqlDmlCommittedOrExecuted(rawMysqlSql, "BATCH_DML", null, snapshotBatch());
						batchRows.clear();
					}
					return res;
				}

				if ("executeQuery".equals(name) && (args == null || args.length == 0)) {
					ResultSet rs = rawPs.executeQuery();
					return SqliteResultSetSupport.wrapSqliteResultSet(rs, materializeScrollable);
				}
				if ("executeUpdate".equals(name) && (args == null || args.length == 0)) {
					if (!isDml) {
						return rawPs.executeUpdate();
					}
					List<TypedParam> params = snapshotParams();
					return executeSqliteDmlAtomically(rawMysqlSql, rawPs::executeUpdate, params, null);
				}
				if ("execute".equals(name) && (args == null || args.length == 0)) {
					if (!isDml) {
						return rawPs.execute();
					}
					List<TypedParam> params = snapshotParams();
					return executeSqliteDmlAtomically(rawMysqlSql, rawPs::execute, params, null);
				}
				if ("executeBatch".equals(name)) {
					List<List<TypedParam>> batch = snapshotBatch();
					batchRows.clear();
					if (batch.isEmpty()) {
						return new int[0];
					}
					if (!isDml) {
						return rawPs.executeBatch();
					}
					return executeSqliteDmlAtomically(rawMysqlSql, rawPs::executeBatch, null, batch);
				}
				if ("getGeneratedKeys".equals(name)) {
					try {
						ResultSet gk = rawPs.getGeneratedKeys();
						if (gk != null) {
							return gk;
						}
					} catch (SQLException ignored) {
					}
					try (Statement st = delegate.createStatement();
						 ResultSet rs = st.executeQuery("SELECT last_insert_rowid()")) {
						return ScrollableCachedResultSet.wrapAndClose(rs);
					}
				}
				if ("getResultSet".equals(name)) {
					ResultSet rs = rawPs.getResultSet();
					return rs != null ? SqliteResultSetSupport.wrapSqliteResultSet(rs, materializeScrollable) : null;
				}
				return invokeStmt(rawPs, method, args);
			} catch (SQLException e) {
				if (!stmtSqliteMode && DatabaseFactory.isConnectivityIssue(e)) {
					coordinator.recordMysqlFailure(e);
					if ("executeQuery".equals(name) && (args == null || args.length == 0)) {
						return fallbackReadQueryToSqlite(rawMysqlSql, snapshotParams());
					}
				}
				throw e;
			}
		}

		private void captureSetterIfApplicable(String name, Object[] args) {
			if (args == null || args.length < 2 || !(args[0] instanceof Integer idx) || !name.startsWith("set")) {
				return;
			}
			switch (name) {
				case "setNull" -> {
					int sqlType = args[1] instanceof Integer s ? s : Types.NULL;
					currentParams.put(idx, TypedParam.ofNull(sqlType));
				}
				case "setBoolean" -> currentParams.put(idx, TypedParam.fromValue(args[1]));
				case "setByte" -> currentParams.put(idx, TypedParam.fromValue(args[1]));
				case "setShort" -> currentParams.put(idx, TypedParam.fromValue(args[1]));
				case "setInt" -> currentParams.put(idx, TypedParam.fromValue(args[1]));
				case "setLong" -> currentParams.put(idx, TypedParam.fromValue(args[1]));
				case "setFloat" -> currentParams.put(idx, TypedParam.fromValue(args[1]));
				case "setDouble" -> currentParams.put(idx, TypedParam.fromValue(args[1]));
				case "setBigDecimal" -> currentParams.put(idx, TypedParam.fromValue(args[1]));
				case "setString", "setNString" -> currentParams.put(idx, TypedParam.fromValue(args[1]));
				case "setBytes" -> currentParams.put(idx, TypedParam.fromValue(args[1]));
				case "setDate" -> currentParams.put(idx, args[1] instanceof Date d ? TypedParam.fromValue(d) : TypedParam.ofNull(Types.DATE));
				case "setTime" -> currentParams.put(idx, args[1] instanceof Time t ? TypedParam.fromValue(t) : TypedParam.ofNull(Types.TIME));
				case "setTimestamp" -> currentParams.put(idx, args[1] instanceof Timestamp ts ? TypedParam.fromValue(ts) : TypedParam.ofNull(Types.TIMESTAMP));
				case "setObject" -> currentParams.put(idx, TypedParam.fromValue(args[1]));
				default -> {
					// Fallback capture for other typed setters
					currentParams.put(idx, TypedParam.fromValue(args[1]));
				}
			}
		}

		private List<TypedParam> snapshotParams() {
			if (currentParams.isEmpty()) {
				return List.of();
			}
			int maxIdx = 0;
			for (Integer k : currentParams.keySet()) {
				if (k > maxIdx) {
					maxIdx = k;
				}
			}
			List<TypedParam> list = new ArrayList<>(maxIdx);
			for (int i = 1; i <= maxIdx; i++) {
				TypedParam tp = currentParams.get(i);
				list.add(tp != null ? tp : TypedParam.ofNull(Types.NULL));
			}
			return list;
		}

		private List<List<TypedParam>> snapshotBatch() {
			List<List<TypedParam>> copy = new ArrayList<>(batchRows.size());
			for (List<TypedParam> row : batchRows) {
				copy.add(new ArrayList<>(row));
			}
			return copy;
		}
	}

	private static final java.util.regex.Pattern IDEMPOTENT_SCHEMA_DDL_PATTERN = java.util.regex.Pattern.compile(
		"^\\s*CREATE\\s+(?:(?:TEMPORARY|UNIQUE)\\s+)*(?:TABLE|INDEX)\\b",
		java.util.regex.Pattern.CASE_INSENSITIVE
	);

	private static boolean isIdempotentSchemaDdl(String rawMysqlSql) {
		return rawMysqlSql == null || IDEMPOTENT_SCHEMA_DDL_PATTERN.matcher(rawMysqlSql).find();
	}

	@FunctionalInterface
	private interface SqlCallable<T> {
		T call() throws SQLException;
	}

	private <T> T executeSqliteDmlAtomically(
		String rawMysqlSql,
		SqlCallable<T> dmlExec,
		List<TypedParam> singleParams,
		List<List<TypedParam>> batchRows
	) throws SQLException {
		SqliteSchemaBootstrap sqlite = coordinator.getSqliteBootstrap();
		String targetSchema = sqlite.getDomain().defaultSchemaName();
		Object scopeKey = extractScopeKeyParam(
			rawMysqlSql,
			batchRows != null && !batchRows.isEmpty() ? batchRows.get(0) : singleParams
		);
		String entityScope = FailoverEntityContext.resolveScope(rawMysqlSql, scopeKey);

		acquireSqliteLockIfNeeded();
		boolean wasAutoCommit = delegate.getAutoCommit();
		if (wasAutoCommit) {
			delegate.setAutoCommit(false);
		}
		try {
			T result = dmlExec.call();
			if (sqlite.getDomain().hasOutbox() && !isIdempotentSchemaDdl(rawMysqlSql)) {
				if (batchRows != null) {
					outboxDao.enqueueBatch(delegate, targetSchema, entityScope, rawMysqlSql, batchRows);
				} else {
					outboxDao.enqueueSingle(delegate, targetSchema, entityScope, rawMysqlSql, singleParams);
				}
			}
			if (wasAutoCommit) {
				delegate.commit();
			}
			return result;
		} catch (SQLException e) {
			if (wasAutoCommit) {
				try {
					delegate.rollback();
				} catch (SQLException ignored) {
				}
			}
			throw e;
		} finally {
			if (wasAutoCommit) {
				try {
					delegate.setAutoCommit(true);
				} catch (SQLException ignored) {
				}
				releaseSqliteLockIfHeld();
			}
		}
	}

	private ResultSet fallbackReadQueryToSqlite(String rawMysqlSql, List<TypedParam> params) throws SQLException {
		TranslatedSql tr = SqlDialectTranslator.translate(rawMysqlSql);
		if (tr.externalWebOnly() || tr.sqliteSql().isBlank()) {
			return createEmptyResultSet();
		}
		SqliteSchemaBootstrap sqlite = coordinator.getSqliteBootstrap();
		if (sqlite == null) {
			throw new SQLException("MySQL unavailable and SQLite bootstrap not initialized");
		}
		try (Connection sqliteConn = sqlite.getConnection();
			 PreparedStatement ps = sqliteConn.prepareStatement(tr.sqliteSql())) {
			bindTypedParams(ps, params);
			ResultSet rs = ps.executeQuery();
			return ScrollableCachedResultSet.wrapAndClose(rs);
		}
	}

	public static void bindTypedParams(PreparedStatement ps, List<TypedParam> params) throws SQLException {
		if (params == null || params.isEmpty()) {
			return;
		}
		for (int i = 0; i < params.size(); i++) {
			int idx = i + 1;
			TypedParam tp = params.get(i);
			if (tp == null || "NULL".equals(tp.type())) {
				ps.setNull(idx, tp != null && tp.sqlType() != null ? tp.sqlType() : Types.NULL);
				continue;
			}
			switch (tp.type()) {
				case "BOOL" -> ps.setBoolean(idx, (Boolean) tp.value());
				case "BYTE" -> ps.setByte(idx, ((Number) tp.value()).byteValue());
				case "SHORT" -> ps.setShort(idx, ((Number) tp.value()).shortValue());
				case "INT" -> ps.setInt(idx, ((Number) tp.value()).intValue());
				case "LONG" -> ps.setLong(idx, ((Number) tp.value()).longValue());
				case "FLOAT" -> ps.setFloat(idx, ((Number) tp.value()).floatValue());
				case "DOUBLE" -> ps.setDouble(idx, ((Number) tp.value()).doubleValue());
				case "DECIMAL" -> ps.setBigDecimal(idx, new java.math.BigDecimal(String.valueOf(tp.value())));
				case "BYTES" -> ps.setBytes(idx, java.util.Base64.getDecoder().decode(String.valueOf(tp.value())));
				case "TIMESTAMP" -> ps.setTimestamp(idx, new Timestamp(((Number) tp.value()).longValue()));
				case "DATE" -> ps.setDate(idx, new Date(((Number) tp.value()).longValue()));
				case "TIME" -> ps.setTime(idx, new Time(((Number) tp.value()).longValue()));
				default -> ps.setString(idx, String.valueOf(tp.value()));
			}
		}
	}

	private static Object extractScopeKeyParam(String rawSql, List<TypedParam> params) {
		if (params == null || params.isEmpty()) {
			return null;
		}
		if (rawSql != null) {
			String upper = rawSql.toUpperCase(Locale.ROOT);
			int whereIdx = upper.indexOf(" WHERE ");
			if (whereIdx > 0 && (upper.trim().startsWith("UPDATE") || upper.trim().startsWith("DELETE"))) {
				int qBeforeWhere = 0;
				for (int i = 0; i < whereIdx; i++) {
					if (rawSql.charAt(i) == '?') {
						qBeforeWhere++;
					}
				}
				if (qBeforeWhere < params.size()) {
					TypedParam tp = params.get(qBeforeWhere);
					if (tp != null && tp.value() != null) {
						return tp.value();
					}
				}
			}
		}
		for (TypedParam tp : params) {
			if (tp != null && tp.value() != null) {
				return tp.value();
			}
		}
		return null;
	}

	private static Object invokeStmt(Statement target, Method method, Object[] args) throws Throwable {
		try {
			return method.invoke(target, args);
		} catch (InvocationTargetException ite) {
			throw ite.getTargetException();
		}
	}

	private static DatabaseMetaData wrapMetaData(DatabaseMetaData raw) {
		return (DatabaseMetaData) Proxy.newProxyInstance(
			DatabaseMetaData.class.getClassLoader(),
			new Class<?>[] { DatabaseMetaData.class },
			(proxy, method, args) -> {
				String mName = method.getName();
				if (("getTables".equals(mName) || "getColumns".equals(mName) || "getPrimaryKeys".equals(mName))
					&& args != null && args.length >= 1 && args[0] instanceof String cat && (cat.startsWith("aionclassic_") || cat.startsWith("aionbrasil_"))) {
					Object[] patched = args.clone();
					patched[0] = null;
					if (patched.length >= 2 && patched[1] instanceof String sch && (sch.startsWith("aionclassic_") || sch.startsWith("aionbrasil_"))) {
						patched[1] = null;
					}
					return method.invoke(raw, patched);
				}
				return method.invoke(raw, args);
			}
		);
	}

	private PreparedStatement createNoOpPreparedStatement(boolean callable) {
		Class<?>[] ifaces = callable
			? new Class<?>[] { CallableStatement.class }
			: new Class<?>[] { PreparedStatement.class };
		return (PreparedStatement) Proxy.newProxyInstance(
			PreparedStatement.class.getClassLoader(),
			ifaces,
			(proxy, method, args) -> switch (method.getName()) {
				case "executeQuery" -> createEmptyResultSet();
				case "executeUpdate", "getUpdateCount" -> 0;
				case "execute", "isClosed", "getMoreResults" -> false;
				case "executeBatch" -> new int[0];
				case "executeLargeBatch" -> new long[0];
				case "getConnection" -> proxyInstance;
				case "getGeneratedKeys", "getResultSet" -> createEmptyResultSet();
				default -> defaultReturnValue(method.getReturnType());
			}
		);
	}

	private static ResultSet createEmptyResultSet() {
		ResultSetMetaData emptyMeta = (ResultSetMetaData) Proxy.newProxyInstance(
			ResultSetMetaData.class.getClassLoader(),
			new Class<?>[] { ResultSetMetaData.class },
			(proxy, method, args) -> switch (method.getName()) {
				case "getColumnCount" -> 0;
				default -> defaultReturnValue(method.getReturnType());
			}
		);
		return (ResultSet) Proxy.newProxyInstance(
			ResultSet.class.getClassLoader(),
			new Class<?>[] { ResultSet.class },
			(proxy, method, args) -> switch (method.getName()) {
				case "next", "first", "last", "previous", "relative", "absolute", "wasNull", "isClosed" -> false;
				case "getRow", "findColumn" -> 0;
				case "getMetaData" -> emptyMeta;
				default -> defaultReturnValue(method.getReturnType());
			}
		);
	}

	private static Object defaultReturnValue(Class<?> type) {
		if (type == null || !type.isPrimitive() || type == void.class) {
			return null;
		}
		if (type == boolean.class) return false;
		if (type == byte.class) return (byte) 0;
		if (type == short.class) return (short) 0;
		if (type == int.class) return 0;
		if (type == long.class) return 0L;
		if (type == float.class) return 0f;
		if (type == double.class) return 0d;
		if (type == char.class) return '\0';
		return null;
	}

	private static Class<?>[] parameterTypesForPrepare(int argCount, Object[] args) {
		if (argCount == 1) {
			return new Class<?>[] { String.class };
		}
		if (argCount == 2) {
			if (args[1] instanceof int[]) return new Class<?>[] { String.class, int[].class };
			if (args[1] instanceof String[]) return new Class<?>[] { String.class, String[].class };
			return new Class<?>[] { String.class, int.class };
		}
		if (argCount == 3) {
			return new Class<?>[] { String.class, int.class, int.class };
		}
		return new Class<?>[] { String.class, int.class, int.class, int.class };
	}

	private static Class<?>[] parameterTypesForCreateStmt(Object[] args) {
		if (args == null || args.length == 0) return new Class<?>[0];
		if (args.length == 2) return new Class<?>[] { int.class, int.class };
		return new Class<?>[] { int.class, int.class, int.class };
	}
}
