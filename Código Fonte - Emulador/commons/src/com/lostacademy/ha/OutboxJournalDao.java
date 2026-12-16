package com.lostacademy.ha;

import java.math.BigDecimal;
import java.sql.Connection;
import java.sql.Date;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Time;
import java.sql.Timestamp;
import java.sql.Types;
import java.util.ArrayList;
import java.util.Base64;
import java.util.List;
import java.util.Locale;
import java.util.UUID;

import com.alibaba.fastjson2.JSON;
import com.alibaba.fastjson2.JSONArray;
import com.alibaba.fastjson2.JSONObject;
import com.lostacademy.ha.OutboxEntry.ConflictSummary;
import com.lostacademy.ha.OutboxEntry.OutboxStats;

/**
 * ACID outbox journal persisted inside each domain's SQLite database alongside local state updates.
 * Captures original MySQL SQL plus typed JDBC parameters so reconciliation replays idempotently.
 *
 * @author Lost Academy Group
 */
public final class OutboxJournalDao {

	public record TypedParam(String type, Integer sqlType, Object value) {
		public static TypedParam ofNull(int sqlType) {
			return new TypedParam("NULL", sqlType, null);
		}

		public static TypedParam fromValue(Object val) {
			if (val == null) {
				return ofNull(Types.NULL);
			}
			if (val instanceof Boolean b) {
				return new TypedParam("BOOL", null, b);
			}
			if (val instanceof Byte b) {
				return new TypedParam("BYTE", null, b.intValue());
			}
			if (val instanceof Short s) {
				return new TypedParam("SHORT", null, s.intValue());
			}
			if (val instanceof Integer i) {
				return new TypedParam("INT", null, i);
			}
			if (val instanceof Long l) {
				return new TypedParam("LONG", null, l);
			}
			if (val instanceof Float f) {
				return new TypedParam("FLOAT", null, f);
			}
			if (val instanceof Double d) {
				return new TypedParam("DOUBLE", null, d);
			}
			if (val instanceof BigDecimal bd) {
				return new TypedParam("DECIMAL", null, bd.toPlainString());
			}
			if (val instanceof byte[] bytes) {
				return new TypedParam("BYTES", null, Base64.getEncoder().encodeToString(bytes));
			}
			if (val instanceof Timestamp ts) {
				return new TypedParam("TIMESTAMP", null, ts.getTime());
			}
			if (val instanceof Date d) {
				return new TypedParam("DATE", null, d.getTime());
			}
			if (val instanceof Time t) {
				return new TypedParam("TIME", null, t.getTime());
			}
			if (val instanceof java.util.Date ud) {
				return new TypedParam("TIMESTAMP", null, ud.getTime());
			}
			return new TypedParam("STRING", null, String.valueOf(val));
		}
	}

	private static final String INSERT_OUTBOX_SQL =
		"INSERT INTO local_outbox(op_uuid, target_schema, entity_scope, op_type, mysql_sql, params_json, created_at_ms, attempts, status) "
			+ "VALUES (?, ?, ?, ?, ?, ?, ?, 0, 'PENDING')";

	private static final String SELECT_PENDING_BATCH_SQL =
		"SELECT op_seq, op_uuid, target_schema, entity_scope, op_type, mysql_sql, params_json, created_at_ms, attempts, status "
			+ "FROM local_outbox o "
			+ "WHERE o.status = 'PENDING' "
			+ "AND NOT EXISTS ("
			+ "  SELECT 1 FROM local_outbox c "
			+ "  WHERE c.entity_scope = o.entity_scope "
			+ "  AND c.status IN ('CONFLICT', 'DEAD_LETTER') "
			+ "  AND c.op_seq < o.op_seq"
			+ ") "
			+ "ORDER BY o.op_seq ASC LIMIT ?";

	public void enqueueSingle(
		Connection sqliteConn,
		String targetSchema,
		String entityScope,
		String mysqlSql,
		List<TypedParam> params
	) throws SQLException {
		enqueue(sqliteConn, targetSchema, entityScope, "DML", mysqlSql, serializeSingle(params));
	}

	public void enqueueBatch(
		Connection sqliteConn,
		String targetSchema,
		String entityScope,
		String mysqlSql,
		List<List<TypedParam>> batchRows
	) throws SQLException {
		if (batchRows == null || batchRows.isEmpty()) {
			return;
		}
		enqueue(sqliteConn, targetSchema, entityScope, "BATCH_DML", mysqlSql, serializeBatch(batchRows));
	}

	private void enqueue(
		Connection sqliteConn,
		String targetSchema,
		String entityScope,
		String opType,
		String mysqlSql,
		String paramsJson
	) throws SQLException {
		try (PreparedStatement ps = sqliteConn.prepareStatement(INSERT_OUTBOX_SQL)) {
			ps.setString(1, UUID.randomUUID().toString());
			ps.setString(2, targetSchema != null ? targetSchema : "default");
			ps.setString(3, entityScope != null && !entityScope.isBlank() ? entityScope : "global");
			ps.setString(4, opType);
			ps.setString(5, mysqlSql);
			ps.setString(6, paramsJson);
			ps.setLong(7, System.currentTimeMillis());
			ps.executeUpdate();
		}
	}

	public List<OutboxEntry> findNextPendingBatch(Connection sqliteConn, int limit) throws SQLException {
		List<OutboxEntry> result = new ArrayList<>();
		try (PreparedStatement ps = sqliteConn.prepareStatement(SELECT_PENDING_BATCH_SQL)) {
			ps.setInt(1, Math.max(1, limit));
			try (ResultSet rs = ps.executeQuery()) {
				while (rs.next()) {
					result.add(new OutboxEntry(
						rs.getLong("op_seq"),
						rs.getString("op_uuid"),
						rs.getString("target_schema"),
						rs.getString("entity_scope"),
						rs.getString("op_type"),
						rs.getString("mysql_sql"),
						rs.getString("params_json"),
						rs.getLong("created_at_ms"),
						rs.getInt("attempts"),
						rs.getString("status")
					));
				}
			}
		}
		return result;
	}

	public void markApplied(Connection sqliteConn, long opSeq) throws SQLException {
		try (PreparedStatement ps = sqliteConn.prepareStatement(
			"UPDATE local_outbox SET status = 'APPLIED', attempts = attempts + 1 WHERE op_seq = ?")) {
			ps.setLong(1, opSeq);
			ps.executeUpdate();
		}
		try (PreparedStatement cp = sqliteConn.prepareStatement(
			"UPDATE sync_checkpoint SET last_outbox_ack_seq = MAX(last_outbox_ack_seq, ?) WHERE id = 1")) {
			cp.setLong(1, opSeq);
			cp.executeUpdate();
		}
	}

	public void incrementAttempt(Connection sqliteConn, long opSeq) throws SQLException {
		try (PreparedStatement ps = sqliteConn.prepareStatement(
			"UPDATE local_outbox SET attempts = attempts + 1 WHERE op_seq = ?")) {
			ps.setLong(1, opSeq);
			ps.executeUpdate();
		}
	}

	/**
	 * Collapses redundant parameterless expiration sweeps on bubble title tables so only the newest
	 * pending entry executes upon MySQL recovery while older duplicates are marked APPLIED.
	 */
	public int coalescePendingMaintenanceOps(Connection sqliteConn) throws SQLException {
		String findDuplicatesSql =
			"SELECT TRIM(mysql_sql) AS sql_text, MAX(op_seq) AS max_seq "
				+ "FROM local_outbox "
				+ "WHERE status = 'PENDING' AND op_type = 'DML' AND (params_json = '[]' OR params_json = '') "
				+ "GROUP BY TRIM(mysql_sql) "
				+ "HAVING COUNT(*) > 1";
		List<String> sqlTexts = new ArrayList<>();
		List<Long> maxSeqs = new ArrayList<>();
		try (PreparedStatement ps = sqliteConn.prepareStatement(findDuplicatesSql);
			 ResultSet rs = ps.executeQuery()) {
			while (rs.next()) {
				String sqlText = rs.getString("sql_text");
				if (isCoalescibleMaintenanceSql(sqlText)) {
					sqlTexts.add(sqlText);
					maxSeqs.add(rs.getLong("max_seq"));
				}
			}
		}
		if (sqlTexts.isEmpty()) {
			return 0;
		}
		int totalCoalesced = 0;
		String markOlderSql =
			"UPDATE local_outbox SET status = 'APPLIED' "
				+ "WHERE status = 'PENDING' AND op_type = 'DML' AND (params_json = '[]' OR params_json = '') "
				+ "AND TRIM(mysql_sql) = ? AND op_seq < ? "
				+ "AND NOT EXISTS ("
				+ "  SELECT 1 FROM local_outbox c "
				+ "  WHERE c.entity_scope = local_outbox.entity_scope "
				+ "  AND c.status IN ('CONFLICT', 'DEAD_LETTER') "
				+ "  AND c.op_seq < local_outbox.op_seq"
				+ ")";
		try (PreparedStatement upd = sqliteConn.prepareStatement(markOlderSql)) {
			for (int i = 0; i < sqlTexts.size(); i++) {
				upd.setString(1, sqlTexts.get(i));
				upd.setLong(2, maxSeqs.get(i));
				totalCoalesced += upd.executeUpdate();
			}
		}
		return totalCoalesced;
	}

	static boolean isCoalescibleMaintenanceSql(String sql) {
		if (sql == null) {
			return false;
		}
		String norm = sql.toLowerCase(Locale.ROOT).replaceAll("\\s+", " ").trim();
		return (norm.startsWith("update player_bubble_titles set active = 0")
			|| norm.startsWith("update npc_bubble_titles set active = 0"))
			&& norm.contains("expires_at <= now()");
	}

	static boolean isLegacySchemaDdl(String sql) {
		if (sql == null) {
			return false;
		}
		String norm = sql.toLowerCase(Locale.ROOT).replaceAll("\\s+", " ").trim();
		return norm.startsWith("create table ")
			|| norm.startsWith("create temporary table ")
			|| norm.startsWith("create index ")
			|| norm.startsWith("create unique index ");
	}

	/**
	 * Marks legacy idempotent schema DDL statements (and SQLite DDL conflicts) as resolved
	 * so outdated DDL rows never block valid DML operations or trigger boot warnings.
	 */
	public int purgeLegacySchemaDdlOutbox(Connection sqliteConn) throws SQLException {
		List<Long> ddlSeqs = new ArrayList<>();
		try (PreparedStatement ps = sqliteConn.prepareStatement(
			"SELECT op_seq, mysql_sql FROM local_outbox WHERE status IN ('PENDING', 'CONFLICT')");
			 ResultSet rs = ps.executeQuery()) {
			while (rs.next()) {
				if (isLegacySchemaDdl(rs.getString("mysql_sql"))) {
					ddlSeqs.add(rs.getLong("op_seq"));
				}
			}
		}
		if (ddlSeqs.isEmpty()) {
			return 0;
		}
		int cleaned = 0;
		boolean prevAutoCommit = sqliteConn.getAutoCommit();
		sqliteConn.setAutoCommit(false);
		try {
			try (PreparedStatement upd = sqliteConn.prepareStatement(
				"UPDATE local_outbox SET status = 'APPLIED' WHERE op_seq = ?");
				 PreparedStatement res = sqliteConn.prepareStatement(
				"UPDATE reconcile_conflicts SET resolved = 1 WHERE op_seq = ? AND resolved = 0")) {
				for (long seq : ddlSeqs) {
					upd.setLong(1, seq);
					upd.addBatch();
					res.setLong(1, seq);
					res.addBatch();
					cleaned++;
				}
				upd.executeBatch();
				res.executeBatch();
			}
			sqliteConn.commit();
		} catch (SQLException e) {
			try {
				sqliteConn.rollback();
			} catch (SQLException ignored) {
			}
			throw e;
		} finally {
			sqliteConn.setAutoCommit(prevAutoCommit);
		}
		return cleaned;
	}

	public void quarantineConflict(Connection sqliteConn, OutboxEntry entry, String reason) throws SQLException {
		String safeReason = reason != null && reason.length() > 500 ? reason.substring(0, 500) : (reason == null ? "SQL conflict" : reason);
		boolean prevAutoCommit = sqliteConn.getAutoCommit();
		sqliteConn.setAutoCommit(false);
		try {
			try (PreparedStatement upd = sqliteConn.prepareStatement(
				"UPDATE local_outbox SET status = 'CONFLICT', attempts = attempts + 1 WHERE op_seq = ?")) {
				upd.setLong(1, entry.opSeq());
				upd.executeUpdate();
			}
			try (PreparedStatement ins = sqliteConn.prepareStatement(
				"INSERT INTO reconcile_conflicts(op_uuid, op_seq, entity_scope, mysql_sql, params_json, reason, resolved, detected_at_ms) "
					+ "VALUES (?, ?, ?, ?, ?, ?, 0, ?)")) {
				ins.setString(1, entry.opUuid());
				ins.setLong(2, entry.opSeq());
				ins.setString(3, entry.entityScope());
				ins.setString(4, entry.mysqlSql());
				ins.setString(5, "[REDACTED_ON_CONFLICT]");
				ins.setString(6, safeReason);
				ins.setLong(7, System.currentTimeMillis());
				ins.executeUpdate();
			}
			try (PreparedStatement cp = sqliteConn.prepareStatement(
				"UPDATE sync_checkpoint SET last_reconcile_status = 'CONFLICT', last_error = ? WHERE id = 1")) {
				cp.setString(1, entry.entityScope() + ": " + safeReason);
				cp.executeUpdate();
			}
			sqliteConn.commit();
		} catch (SQLException e) {
			try {
				sqliteConn.rollback();
			} catch (SQLException ignored) {
			}
			throw e;
		} finally {
			sqliteConn.setAutoCommit(prevAutoCommit);
		}
	}

	public void updateCheckpointStatus(Connection sqliteConn, String status, String lastError) throws SQLException {
		try (PreparedStatement ps = sqliteConn.prepareStatement(
			"UPDATE sync_checkpoint SET last_reconcile_status = ?, last_error = ? WHERE id = 1")) {
			ps.setString(1, status);
			ps.setString(2, lastError != null ? lastError : "");
			ps.executeUpdate();
		}
	}

	public void updateCheckpointPullMs(Connection sqliteConn, long pullMs) throws SQLException {
		try (PreparedStatement ps = sqliteConn.prepareStatement(
			"UPDATE sync_checkpoint SET last_mysql_pull_ms = ? WHERE id = 1")) {
			ps.setLong(1, pullMs);
			ps.executeUpdate();
		}
	}

	public int pruneAppliedOutbox(Connection sqliteConn, long olderThanMs) throws SQLException {
		try (PreparedStatement ps = sqliteConn.prepareStatement(
			"DELETE FROM local_outbox WHERE status = 'APPLIED' AND created_at_ms < ?")) {
			ps.setLong(1, olderThanMs);
			return ps.executeUpdate();
		}
	}

	public OutboxStats getStats(Connection sqliteConn) throws SQLException {
		long pending = 0L;
		long applied = 0L;
		long conflict = 0L;
		long deadLetter = 0L;
		try (PreparedStatement ps = sqliteConn.prepareStatement(
			"SELECT status, COUNT(*) AS cnt FROM local_outbox GROUP BY status");
			 ResultSet rs = ps.executeQuery()) {
			while (rs.next()) {
				String status = rs.getString("status");
				long cnt = rs.getLong("cnt");
				switch (status) {
					case "PENDING" -> pending = cnt;
					case "APPLIED" -> applied = cnt;
					case "CONFLICT" -> conflict = cnt;
					case "DEAD_LETTER" -> deadLetter = cnt;
					default -> {
					}
				}
			}
		}
		long lastAckSeq = 0L;
		long lastPullMs = 0L;
		String lastStatus = "READY";
		String lastError = "";
		try (PreparedStatement ps = sqliteConn.prepareStatement(
			"SELECT last_mysql_pull_ms, last_outbox_ack_seq, last_reconcile_status, last_error FROM sync_checkpoint WHERE id = 1");
			 ResultSet rs = ps.executeQuery()) {
			if (rs.next()) {
				lastPullMs = rs.getLong("last_mysql_pull_ms");
				lastAckSeq = rs.getLong("last_outbox_ack_seq");
				lastStatus = rs.getString("last_reconcile_status");
				lastError = rs.getString("last_error");
			}
		}
		return new OutboxStats(pending, applied, conflict, deadLetter, lastAckSeq, lastPullMs, lastStatus, lastError);
	}

	public List<ConflictSummary> listActiveConflicts(Connection sqliteConn, int limit) throws SQLException {
		List<ConflictSummary> items = new ArrayList<>();
		try (PreparedStatement ps = sqliteConn.prepareStatement(
			"SELECT id, op_uuid, op_seq, entity_scope, mysql_sql, reason, detected_at_ms "
				+ "FROM reconcile_conflicts WHERE resolved = 0 ORDER BY id DESC LIMIT ?")) {
			ps.setInt(1, Math.max(1, limit));
			try (ResultSet rs = ps.executeQuery()) {
				while (rs.next()) {
					items.add(new ConflictSummary(
						rs.getLong("id"),
						rs.getString("op_uuid"),
						rs.getLong("op_seq"),
						rs.getString("entity_scope"),
						FailoverEntityContext.extractTargetTable(rs.getString("mysql_sql")),
						rs.getString("reason"),
						rs.getLong("detected_at_ms")
					));
				}
			}
		}
		return items;
	}

	public static String serializeSingle(List<TypedParam> params) {
		return encodeParamRow(params).toJSONString();
	}

	public static String serializeBatch(List<List<TypedParam>> batchRows) {
		JSONArray outer = new JSONArray(batchRows.size());
		for (List<TypedParam> row : batchRows) {
			outer.add(encodeParamRow(row));
		}
		return outer.toJSONString();
	}

	private static JSONArray encodeParamRow(List<TypedParam> params) {
		JSONArray arr = new JSONArray(params != null ? params.size() : 0);
		if (params == null) {
			return arr;
		}
		for (TypedParam tp : params) {
			JSONObject obj = new JSONObject();
			TypedParam p = tp != null ? tp : TypedParam.ofNull(Types.NULL);
			obj.put("t", p.type());
			if (p.sqlType() != null) {
				obj.put("s", p.sqlType());
			}
			if (p.value() != null) {
				obj.put("v", p.value());
			}
			arr.add(obj);
		}
		return arr;
	}

	public static void bindSingleRow(PreparedStatement ps, String paramsJson) throws SQLException {
		JSONArray arr = JSON.parseArray(paramsJson);
		bindRowArray(ps, arr);
	}

	public static List<JSONArray> parseBatchRows(String paramsJson) {
		JSONArray outer = JSON.parseArray(paramsJson);
		if (outer == null) {
			return List.of();
		}
		List<JSONArray> rows = new ArrayList<>(outer.size());
		for (int i = 0; i < outer.size(); i++) {
			rows.add(outer.getJSONArray(i));
		}
		return rows;
	}

	public static void bindRowArray(PreparedStatement ps, JSONArray arr) throws SQLException {
		if (arr == null) {
			return;
		}
		for (int i = 0; i < arr.size(); i++) {
			int idx = i + 1;
			JSONObject obj = arr.getJSONObject(i);
			String t = obj.getString("t");
			switch (t) {
				case "NULL" -> ps.setNull(idx, obj.containsKey("s") ? obj.getIntValue("s") : Types.NULL);
				case "BOOL" -> ps.setBoolean(idx, obj.getBooleanValue("v"));
				case "BYTE" -> ps.setByte(idx, (byte) obj.getIntValue("v"));
				case "SHORT" -> ps.setShort(idx, (short) obj.getIntValue("v"));
				case "INT" -> ps.setInt(idx, obj.getIntValue("v"));
				case "LONG" -> ps.setLong(idx, obj.getLongValue("v"));
				case "FLOAT" -> ps.setFloat(idx, obj.getFloatValue("v"));
				case "DOUBLE" -> ps.setDouble(idx, obj.getDoubleValue("v"));
				case "DECIMAL" -> ps.setBigDecimal(idx, new BigDecimal(obj.getString("v")));
				case "BYTES" -> ps.setBytes(idx, Base64.getDecoder().decode(obj.getString("v")));
				case "TIMESTAMP" -> ps.setTimestamp(idx, new Timestamp(obj.getLongValue("v")));
				case "DATE" -> ps.setDate(idx, new Date(obj.getLongValue("v")));
				case "TIME" -> ps.setTime(idx, new Time(obj.getLongValue("v")));
				default -> ps.setString(idx, obj.getString("v"));
			}
		}
	}
}
