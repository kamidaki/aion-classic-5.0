package com.lostacademy.ha;

import java.util.Locale;
import java.util.function.Supplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Propagates logical entity ownership scope across threads for per-entity SQLite outbox ordering
 * and conflict isolation, with deterministic inference fallback from SQL DML and parameters.
 *
 * @author Lost Academy Group
 */
public final class FailoverEntityContext {

	private static final ThreadLocal<String> CURRENT_SCOPE = new ThreadLocal<>();
	private static final Pattern TBL_PATTERN = Pattern.compile(
		"^(?:INSERT(?:\\s+IGNORE)?\\s+INTO|REPLACE\\s+INTO|UPDATE|DELETE\\s+FROM)\\s+(?:[`\"\\w]+\\.)?[`\"]?(\\w+)[`\"]?",
		Pattern.CASE_INSENSITIVE
	);

	private FailoverEntityContext() {
	}

	public static String current() {
		return CURRENT_SCOPE.get();
	}

	public static String set(String scope) {
		String prev = CURRENT_SCOPE.get();
		if (scope == null || scope.isBlank()) {
			CURRENT_SCOPE.remove();
		} else {
			CURRENT_SCOPE.set(scope);
		}
		return prev;
	}

	public static void restore(String previousScope) {
		if (previousScope == null) {
			CURRENT_SCOPE.remove();
		} else {
			CURRENT_SCOPE.set(previousScope);
		}
	}

	public static void runWithScope(String scope, Runnable task) {
		String prev = set(scope);
		try {
			task.run();
		} finally {
			restore(prev);
		}
	}

	public static <T> T callWithScope(String scope, Supplier<T> task) {
		String prev = set(scope);
		try {
			return task.get();
		} finally {
			restore(prev);
		}
	}

	/**
	 * Resolves the entity isolation scope from thread context or infers one from table and key params.
	 */
	public static String resolveScope(String sql, Object firstKeyParam) {
		String explicit = CURRENT_SCOPE.get();
		if (explicit != null && !explicit.isBlank()) {
			return explicit;
		}
		String table = extractTargetTable(sql);
		if (firstKeyParam != null) {
			String keyStr = String.valueOf(firstKeyParam);
			if (table.startsWith("account_")) {
				return "account:" + keyStr;
			}
			if (table.equals("players") || table.startsWith("player_") || table.equals("abyss_rank")
				|| table.equals("item_cooldowns") || table.equals("inventory") || table.equals("item_stones")
				|| table.equals("command_summon_attributes") || table.equals("command_summon_skill_order")) {
				return "player:" + keyStr;
			}
			return "tbl:" + table + ":" + keyStr;
		}
		return "tbl:" + table;
	}

	public static String extractTargetTable(String sql) {
		if (sql == null) {
			return "unknown";
		}
		Matcher m = TBL_PATTERN.matcher(sql.trim());
		if (m.find()) {
			return m.group(1).toLowerCase(Locale.ROOT);
		}
		return "global";
	}
}
