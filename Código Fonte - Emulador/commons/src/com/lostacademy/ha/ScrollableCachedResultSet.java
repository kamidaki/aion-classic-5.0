package com.lostacademy.ha;

import java.lang.reflect.InvocationHandler;
import java.lang.reflect.Method;
import java.lang.reflect.Proxy;
import java.math.BigDecimal;
import java.sql.Date;
import java.sql.ResultSet;
import java.sql.ResultSetMetaData;
import java.sql.SQLException;
import java.sql.Timestamp;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/**
 * Lightweight ResultSet wrapper materializing a TYPE_FORWARD_ONLY cursor into memory so DAOs
 * requesting TYPE_SCROLL_INSENSITIVE (such as IDFactory getUsedIDs queries calling rs.last()
 * and rs.beforeFirst()) run without SQLFeatureNotSupportedException on sqlite-jdbc.
 *
 * @author Lost Academy Group
 */
public final class ScrollableCachedResultSet implements InvocationHandler {

	private final List<Object[]> rows = new ArrayList<>();
	private final List<String> columnNames = new ArrayList<>();
	private final Map<String, Integer> columnIndexByName = new LinkedHashMap<>();
	private final ResultSetMetaData metaData;
	private int cursor = -1; // -1 = beforeFirst, rows.size() = afterLast
	private boolean lastWasNull = false;
	private boolean closed = false;

	private ScrollableCachedResultSet(ResultSet source) throws SQLException {
		this.metaData = source.getMetaData();
		int colCount = metaData.getColumnCount();
		for (int c = 1; c <= colCount; c++) {
			String label = metaData.getColumnLabel(c);
			if (label == null || label.isEmpty()) {
				label = metaData.getColumnName(c);
			}
			columnNames.add(label);
			columnIndexByName.putIfAbsent(label.toLowerCase(Locale.ROOT), c);
			String colName = metaData.getColumnName(c);
			if (colName != null && !colName.isEmpty()) {
				columnIndexByName.putIfAbsent(colName.toLowerCase(Locale.ROOT), c);
			}
		}
		while (source.next()) {
			Object[] row = new Object[colCount];
			for (int c = 1; c <= colCount; c++) {
				row[c - 1] = source.getObject(c);
			}
			rows.add(row);
		}
	}

	/** Materializes a forward-only ResultSet into a scrollable ResultSet proxy and closes the source. */
	public static ResultSet wrapAndClose(ResultSet source) throws SQLException {
		try {
			ScrollableCachedResultSet handler = new ScrollableCachedResultSet(source);
			return (ResultSet) Proxy.newProxyInstance(
				ResultSet.class.getClassLoader(),
				new Class<?>[] { ResultSet.class },
				handler
			);
		} finally {
			source.close();
		}
	}

	private Object rawValue(int colIndex) throws SQLException {
		if (closed) {
			throw new SQLException("ResultSet already closed");
		}
		if (cursor < 0 || cursor >= rows.size()) {
			throw new SQLException("Invalid cursor position: " + cursor + " (rows=" + rows.size() + ")");
		}
		if (colIndex < 1 || colIndex > columnNames.size()) {
			throw new SQLException("Column index out of range: " + colIndex);
		}
		Object v = rows.get(cursor)[colIndex - 1];
		lastWasNull = (v == null);
		return v;
	}

	private int findCol(String columnLabel) throws SQLException {
		if (columnLabel == null) {
			throw new SQLException("Null column label");
		}
		Integer idx = columnIndexByName.get(columnLabel.toLowerCase(Locale.ROOT));
		if (idx == null) {
			throw new SQLException("Unknown column: " + columnLabel);
		}
		return idx;
	}

	@Override
	public Object invoke(Object proxy, Method method, Object[] args) throws Throwable {
		String name = method.getName();
		switch (name) {
			case "next":
				if (cursor < rows.size()) cursor++;
				return cursor >= 0 && cursor < rows.size();
			case "previous":
				if (cursor >= 0) cursor--;
				return cursor >= 0 && cursor < rows.size();
			case "beforeFirst":
				cursor = -1;
				return null;
			case "afterLast":
				cursor = rows.size();
				return null;
			case "first":
				if (rows.isEmpty()) { cursor = -1; return false; }
				cursor = 0;
				return true;
			case "last":
				if (rows.isEmpty()) { cursor = -1; return false; }
				cursor = rows.size() - 1;
				return true;
			case "absolute": {
				int target = ((Number) args[0]).intValue();
				if (target == 0) {
					cursor = -1;
					return false;
				}
				cursor = target > 0 ? Math.min(rows.size(), target - 1) : Math.max(-1, rows.size() + target);
				return cursor >= 0 && cursor < rows.size();
			}
			case "relative": {
				int delta = ((Number) args[0]).intValue();
				cursor = Math.max(-1, Math.min(rows.size(), cursor + delta));
				return cursor >= 0 && cursor < rows.size();
			}
			case "isBeforeFirst":
				return !rows.isEmpty() && cursor == -1;
			case "isAfterLast":
				return !rows.isEmpty() && cursor >= rows.size();
			case "isFirst":
				return !rows.isEmpty() && cursor == 0;
			case "isLast":
				return !rows.isEmpty() && cursor == rows.size() - 1;
			case "getRow":
				return (cursor >= 0 && cursor < rows.size()) ? cursor + 1 : 0;
			case "getType":
				return ResultSet.TYPE_SCROLL_INSENSITIVE;
			case "getConcurrency":
				return ResultSet.CONCUR_READ_ONLY;
			case "wasNull":
				return lastWasNull;
			case "findColumn":
				return findCol((String) args[0]);
			case "getMetaData":
				return metaData;
			case "close":
				closed = true;
				return null;
			case "isClosed":
				return closed;
			case "getObject":
				return rawValue(colIndex(args[0]));
			case "getString": {
				Object v = rawValue(colIndex(args[0]));
				return v == null ? null : String.valueOf(v);
			}
			case "getInt": {
				Object v = rawValue(colIndex(args[0]));
				if (v == null) return 0;
				if (v instanceof Number n) return n.intValue();
				if (v instanceof Boolean b) return b ? 1 : 0;
				return Integer.parseInt(String.valueOf(v).trim());
			}
			case "getLong": {
				Object v = rawValue(colIndex(args[0]));
				if (v == null) return 0L;
				if (v instanceof Number n) return n.longValue();
				return Long.parseLong(String.valueOf(v).trim());
			}
			case "getDouble": {
				Object v = rawValue(colIndex(args[0]));
				if (v == null) return 0.0d;
				if (v instanceof Number n) return n.doubleValue();
				return Double.parseDouble(String.valueOf(v).trim());
			}
			case "getFloat": {
				Object v = rawValue(colIndex(args[0]));
				if (v == null) return 0.0f;
				if (v instanceof Number n) return n.floatValue();
				return Float.parseFloat(String.valueOf(v).trim());
			}
			case "getBoolean": {
				Object v = rawValue(colIndex(args[0]));
				if (v == null) return false;
				if (v instanceof Boolean b) return b;
				if (v instanceof Number n) return n.intValue() != 0;
				String s = String.valueOf(v).trim();
				return "1".equals(s) || "true".equalsIgnoreCase(s);
			}
			case "getByte": {
				Object v = rawValue(colIndex(args[0]));
				if (v == null) return (byte) 0;
				return (v instanceof Number n) ? n.byteValue() : Byte.parseByte(String.valueOf(v).trim());
			}
			case "getShort": {
				Object v = rawValue(colIndex(args[0]));
				if (v == null) return (short) 0;
				return (v instanceof Number n) ? n.shortValue() : Short.parseShort(String.valueOf(v).trim());
			}
			case "getBytes": {
				Object v = rawValue(colIndex(args[0]));
				return (v instanceof byte[] b) ? b : null;
			}
			case "getBigDecimal": {
				Object v = rawValue(colIndex(args[0]));
				if (v == null) return null;
				return (v instanceof BigDecimal bd) ? bd : new BigDecimal(String.valueOf(v).trim());
			}
			case "getTimestamp": {
				return SqliteResultSetSupport.parseFlexibleTimestamp(rawValue(colIndex(args[0])));
			}
			case "getDate": {
				return SqliteResultSetSupport.parseFlexibleDate(rawValue(colIndex(args[0])));
			}
			case "unwrap":
				return method.getReturnType().isInstance(proxy) ? proxy : null;
			case "isWrapperFor":
				return args[0] == ResultSet.class;
			case "toString":
				return "ScrollableCachedResultSet(rows=" + rows.size() + ", cursor=" + cursor + ")";
			case "hashCode":
				return System.identityHashCode(this);
			case "equals":
				return proxy == args[0];
			default:
				throw new UnsupportedOperationException("Unsupported ResultSet method: " + name);
		}
	}

	private int colIndex(Object arg) throws SQLException {
		if (arg instanceof Integer i) {
			return i;
		}
		return findCol(String.valueOf(arg));
	}
}
