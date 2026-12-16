package com.lostacademy.ha;

/**
 * Immutable data records for persistent SQLite outbox entries, aggregate stats, and conflict audit items.
 *
 * @author Lost Academy Group
 */
public record OutboxEntry(
	long opSeq,
	String opUuid,
	String targetSchema,
	String entityScope,
	String opType,
	String mysqlSql,
	String paramsJson,
	long createdAtMs,
	int attempts,
	String status
) {
	public record OutboxStats(
		long pendingCount,
		long appliedCount,
		long conflictCount,
		long deadLetterCount,
		long lastAckSeq,
		long lastMysqlPullMs,
		String lastReconcileStatus,
		String lastError
	) {
		public static final OutboxStats EMPTY = new OutboxStats(0L, 0L, 0L, 0L, 0L, 0L, "NONE", "");
	}

	public record ConflictSummary(
		long id,
		String opUuid,
		long opSeq,
		String entityScope,
		String targetTable,
		String reason,
		long detectedAtMs
	) {
	}
}
