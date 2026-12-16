package com.lostacademy.ha;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.function.Consumer;

import javax.sql.DataSource;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;
import com.alibaba.fastjson2.JSONArray;

/**
 * Replays pending SQLite local_outbox DML operations back into MySQL idempotently per entity_scope
 * using sync_applied_ops(op_uuid). Conflicting entity chains are quarantined without blocking others.
 *
 * @author Lost Academy Group
 */
public final class OutboxReconciler {

	private static final Logger log = LoggerFactory.getLogger(OutboxReconciler.class);

	public enum Outcome {
		NOTHING_PENDING,
		RECONCILED_CLEAN,
		PARTIAL_CONFLICTS,
		CONNECTIVITY_LOST
	}

	public record ReconcileResult(Outcome outcome, int appliedCount, int conflictCount, String summary) {
	}

	private final OutboxJournalDao outboxDao = new OutboxJournalDao();
	private final String serverId;
	private volatile Consumer<String> conflictScopeListener;

	public OutboxReconciler(String serverId) {
		this.serverId = serverId;
	}

	public void setConflictScopeListener(Consumer<String> listener) {
		this.conflictScopeListener = listener;
	}

	public ReconcileResult reconcileAll(
		SqliteSchemaBootstrap sqlite,
		DataSource mysqlDs,
		int batchSize
	) {
		if (!sqlite.getDomain().hasOutbox()) {
			return new ReconcileResult(Outcome.NOTHING_PENDING, 0, 0, "No outbox for domain " + sqlite.getDomain().key());
		}

		try {
			SqliteSchemaBootstrap.ensureRemoteMysqlOutboxTable(mysqlDs);
		} catch (SQLException e) {
			if (DatabaseFactory.isConnectivityIssue(e)) {
				return new ReconcileResult(Outcome.CONNECTIVITY_LOST, 0, 0, "MySQL unreachable before reconciliation");
			}
			log.error("Failed to verify sync_applied_ops on MySQL: {}", e.getMessage());
			return new ReconcileResult(Outcome.PARTIAL_CONFLICTS, 0, 0, "Failed to verify sync_applied_ops: " + e.getMessage());
		}

		int applied = 0;
		int conflicts = 0;
		int effectiveBatch = Math.max(10, batchSize);
		Set<String> conflictedScopes = new HashSet<>();

		coalescePendingMaintenance(sqlite);

		while (true) {
			List<OutboxEntry> pending;
			try (Connection sqliteConn = sqlite.getConnection()) {
				pending = outboxDao.findNextPendingBatch(sqliteConn, effectiveBatch);
			} catch (SQLException e) {
				log.error("Failed reading local_outbox batch: {}", e.getMessage(), e);
				return new ReconcileResult(Outcome.PARTIAL_CONFLICTS, applied, conflicts, "SQLite read error: " + e.getMessage());
			}

			if (pending.isEmpty()) {
				break;
			}

			boolean abortedByConnectivity = false;
			int progressedInBatch = 0;
			for (OutboxEntry entry : pending) {
				if (conflictedScopes.contains(entry.entityScope())) {
					continue;
				}
				SingleApplyOutcome step = applySingleEntry(sqlite, mysqlDs, entry);
				switch (step) {
					case APPLIED -> {
						applied++;
						progressedInBatch++;
					}
					case CONFLICT -> {
						conflicts++;
						progressedInBatch++;
						conflictedScopes.add(entry.entityScope());
					}
					case CONNECTIVITY_LOST -> {
						return new ReconcileResult(
							Outcome.CONNECTIVITY_LOST,
							applied,
							conflicts,
							"MySQL connection lost after applying " + applied + " ops"
						);
					}
				}
			}
			if (abortedByConnectivity || progressedInBatch == 0) {
				break;
			}
		}

		try (Connection sqliteConn = sqlite.getConnection()) {
			sqlite.acquireWriteLock();
			try {
				String st = conflicts > 0 ? "RECONCILED_WITH_CONFLICTS" : "CLEAN";
				String err = conflicts > 0 ? conflicts + " conflicted scope(s) quarantined" : "";
				outboxDao.updateCheckpointStatus(sqliteConn, st, err);
			} finally {
				sqlite.releaseWriteLock();
			}
		} catch (SQLException ignored) {
		}

		if (applied == 0 && conflicts == 0) {
			return new ReconcileResult(Outcome.NOTHING_PENDING, 0, 0, "Outbox empty");
		}
		if (conflicts > 0) {
			return new ReconcileResult(Outcome.PARTIAL_CONFLICTS, applied, conflicts,
				"Applied " + applied + " ops; quarantined " + conflicts + " conflict(s)");
		}
		return new ReconcileResult(Outcome.RECONCILED_CLEAN, applied, 0, "Applied " + applied + " pending ops cleanly");
	}

	private enum SingleApplyOutcome {
		APPLIED,
		CONFLICT,
		CONNECTIVITY_LOST
	}

	private SingleApplyOutcome applySingleEntry(SqliteSchemaBootstrap sqlite, DataSource mysqlDs, OutboxEntry entry) {
		try (Connection mysqlConn = mysqlDs.getConnection()) {
			boolean prevAutoCommit = mysqlConn.getAutoCommit();
			mysqlConn.setAutoCommit(false);
			try {
				if (alreadyAppliedOnMysql(mysqlConn, entry.opUuid())) {
					mysqlConn.commit();
					markAppliedOnSqlite(sqlite, entry);
					return SingleApplyOutcome.APPLIED;
				}

				executeOnMysql(mysqlConn, entry);
				recordAppliedOnMysql(mysqlConn, entry);
				mysqlConn.commit();
				markAppliedOnSqlite(sqlite, entry);
				return SingleApplyOutcome.APPLIED;
			} catch (SQLException e) {
				try {
					mysqlConn.rollback();
				} catch (SQLException ignored) {
				}
				if (DatabaseFactory.isConnectivityIssue(e)) {
					incrementAttemptOnSqlite(sqlite, entry);
					return SingleApplyOutcome.CONNECTIVITY_LOST;
				}
				log.warn("Reconciliation conflict on op_seq={} scope={} uuid={}: {}",
					entry.opSeq(), entry.entityScope(), entry.opUuid(), e.getMessage());
				quarantineOnSqlite(sqlite, entry, e.getMessage());
				notifyConflictListener(entry.entityScope());
				return SingleApplyOutcome.CONFLICT;
			} finally {
				try {
					mysqlConn.setAutoCommit(prevAutoCommit);
				} catch (SQLException ignored) {
				}
			}
		} catch (SQLException e) {
			if (DatabaseFactory.isConnectivityIssue(e)) {
				return SingleApplyOutcome.CONNECTIVITY_LOST;
			}
			log.warn("MySQL failure applying op_seq={} scope={}: {}", entry.opSeq(), entry.entityScope(), e.getMessage());
			quarantineOnSqlite(sqlite, entry, e.getMessage());
			notifyConflictListener(entry.entityScope());
			return SingleApplyOutcome.CONFLICT;
		}
	}

	private static boolean alreadyAppliedOnMysql(Connection mysqlConn, String opUuid) throws SQLException {
		try (PreparedStatement ps = mysqlConn.prepareStatement(
			"SELECT 1 FROM sync_applied_ops WHERE op_uuid = ? LIMIT 1")) {
			ps.setString(1, opUuid);
			try (ResultSet rs = ps.executeQuery()) {
				return rs.next();
			}
		}
	}

	private static void executeOnMysql(Connection mysqlConn, OutboxEntry entry) throws SQLException {
		try (PreparedStatement ps = mysqlConn.prepareStatement(entry.mysqlSql())) {
			if ("BATCH_DML".equals(entry.opType())) {
				List<JSONArray> rows = OutboxJournalDao.parseBatchRows(entry.paramsJson());
				if (rows.isEmpty()) {
					return;
				}
				for (JSONArray row : rows) {
					OutboxJournalDao.bindRowArray(ps, row);
					ps.addBatch();
				}
				ps.executeBatch();
			} else {
				OutboxJournalDao.bindSingleRow(ps, entry.paramsJson());
				ps.executeUpdate();
			}
		}
	}

	private void recordAppliedOnMysql(Connection mysqlConn, OutboxEntry entry) throws SQLException {
		try (PreparedStatement ps = mysqlConn.prepareStatement(
			"INSERT INTO sync_applied_ops(op_uuid, server_id, entity_scope) VALUES (?, ?, ?)")) {
			ps.setString(1, entry.opUuid());
			ps.setString(2, serverId);
			ps.setString(3, entry.entityScope());
			ps.executeUpdate();
		}
	}

	private void coalescePendingMaintenance(SqliteSchemaBootstrap sqlite) {
		sqlite.acquireWriteLock();
		try (Connection sqliteConn = sqlite.getConnection()) {
			int purgedDdl = outboxDao.purgeLegacySchemaDdlOutbox(sqliteConn);
			if (purgedDdl > 0) {
				log.info("Resolved {} legacy DDL outbox row(s) for {}", purgedDdl, sqlite.getDomain().key());
			}
			int coalesced = outboxDao.coalescePendingMaintenanceOps(sqliteConn);
			if (coalesced > 0) {
				log.info("Coalesced {} redundant pending maintenance outbox rows for {}", coalesced, sqlite.getDomain().key());
			}
		} catch (SQLException e) {
			log.warn("Failed coalescing pending maintenance outbox rows for {}: {}", sqlite.getDomain().key(), e.getMessage());
		} finally {
			sqlite.releaseWriteLock();
		}
	}

	private void markAppliedOnSqlite(SqliteSchemaBootstrap sqlite, OutboxEntry entry) {
		sqlite.acquireWriteLock();
		try (Connection sqliteConn = sqlite.getConnection()) {
			outboxDao.markApplied(sqliteConn, entry.opSeq());
		} catch (SQLException e) {
			log.error("Failed marking op_seq={} APPLIED in local_outbox: {}", entry.opSeq(), e.getMessage());
		} finally {
			sqlite.releaseWriteLock();
		}
	}

	private void incrementAttemptOnSqlite(SqliteSchemaBootstrap sqlite, OutboxEntry entry) {
		sqlite.acquireWriteLock();
		try (Connection sqliteConn = sqlite.getConnection()) {
			outboxDao.incrementAttempt(sqliteConn, entry.opSeq());
		} catch (SQLException ignored) {
		} finally {
			sqlite.releaseWriteLock();
		}
	}

	private void quarantineOnSqlite(SqliteSchemaBootstrap sqlite, OutboxEntry entry, String reason) {
		sqlite.acquireWriteLock();
		try (Connection sqliteConn = sqlite.getConnection()) {
			outboxDao.quarantineConflict(sqliteConn, entry, reason);
		} catch (SQLException e) {
			log.error("Failed quarantining op_seq={} scope={}: {}", entry.opSeq(), entry.entityScope(), e.getMessage());
		} finally {
			sqlite.releaseWriteLock();
		}
	}

	private void notifyConflictListener(String entityScope) {
		Consumer<String> listener = conflictScopeListener;
		if (listener != null) {
			try {
				listener.accept(entityScope);
			} catch (Exception e) {
				log.warn("Conflict scope listener error for {}: {}", entityScope, e.getMessage());
			}
		}
	}
}
