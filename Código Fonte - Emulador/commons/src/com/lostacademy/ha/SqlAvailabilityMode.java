package com.lostacademy.ha;

/**
 * Operational database availability states for the Lost Academy hybrid MySQL + SQLite HA layer.
 *
 * @author Lost Academy Group
 */
public enum SqlAvailabilityMode {
	/** Booting and checking local outbox / remote MySQL connectivity before opening client ports. */
	INITIALIZING,
	/** Normal runtime: MySQL remote is authoritative and active SQLite mirror runs asynchronously. */
	ONLINE,
	/** Remote MySQL circuit is OPEN; local partitioned SQLite handles reads and queues writes to outbox. */
	DEGRADED_SQLITE,
	/** Circuit is HALF_OPEN while background health watchdog validates recovery probes. */
	PROBING,
	/** Remote MySQL probes succeeded; OutboxReconciler is draining pending operations idempotently. */
	RECONCILING
}
