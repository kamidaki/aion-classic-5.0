package com.lostacademy.ha;

import com.alibaba.fastjson2.JSON;
import com.alibaba.fastjson2.JSONArray;
import com.alibaba.fastjson2.JSONObject;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Deterministic MySQL-to-SQLite dialect translator backed by the PK manifest generated from
 * live production schemas. Handles INSERT IGNORE, REPLACE INTO, ON DUPLICATE KEY UPDATE,
 * LIMIT offset,count, MySQL date/math functions, backticks, and external web-schema filtering.
 *
 * @author Lost Academy Group
 */
public final class SqlDialectTranslator {

	private static final Logger log = LoggerFactory.getLogger(SqlDialectTranslator.class);

	private static final Pattern SCHEMA_PREFIX_PATTERN = Pattern.compile(
		"(?:\\b|[`\"])(aionclassic_ls|aionclassic_cs|aionclassic_gs3|aionclassic_gs2|aionclassic_gs|aionbrasil_ls|aionbrasil_cs|aionbrasil_gs2|aionbrasil_gs)[`\"]?\\s*\\.\\s*",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern EXTERNAL_WEB_SCHEMA_PATTERN = Pattern.compile(
		"\\baionlostacademy_com\\s*\\.",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern INSERT_IGNORE_PATTERN = Pattern.compile(
		"\\bINSERT\\s+IGNORE\\s+INTO\\b",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern REPLACE_INTO_PATTERN = Pattern.compile(
		"\\bREPLACE\\s+INTO\\b",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern INSERT_TARGET_PATTERN = Pattern.compile(
		"^INSERT\\s+(?:OR\\s+(?:IGNORE|REPLACE)\\s+)?INTO\\s+\"?(\\w+)\"?\\s*(?:\\(([^)]*)\\))?\\s*(?:VALUES|SELECT|WITH)\\b",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern CREATE_TABLE_BLOCK_PATTERN = Pattern.compile(
		"CREATE\\s+TABLE\\s+(?:IF\\s+NOT\\s+EXISTS\\s+)?\"?(\\w+)\"?\\s*\\(([\\s\\S]*?)\\)\\s*;",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern TABLE_PRIMARY_KEY_PATTERN = Pattern.compile(
		"\\bPRIMARY\\s+KEY\\s*\\(([^)]+)\\)",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern INLINE_PRIMARY_KEY_PATTERN = Pattern.compile(
		"\"(\\w+)\"\\s+[\\w()]+\\s+PRIMARY\\s+KEY\\b",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern UNIQUE_INDEX_DDL_PATTERN = Pattern.compile(
		"CREATE\\s+UNIQUE\\s+INDEX\\s+(?:IF\\s+NOT\\s+EXISTS\\s+)?\"?\\w+\"?\\s+ON\\s+\"?(\\w+)\"?\\s*\\(([^)]+)\\)",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern DATE_ADD_SUB_NOW_PATTERN = Pattern.compile(
		"\\b(DATE_ADD|DATE_SUB)\\s*\\(\\s*(?:NOW\\s*\\(\\s*\\)|CURRENT_TIMESTAMP(?:\\s*\\(\\s*\\))?)\\s*,\\s*INTERVAL\\s+(\\?|\\d+)\\s+(SECOND|MINUTE|HOUR|DAY|WEEK|MONTH|YEAR)S?\\s*\\)",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern NOW_ARITH_INTERVAL_PATTERN = Pattern.compile(
		"\\b(?:NOW\\s*\\(\\s*\\)|CURRENT_TIMESTAMP(?:\\s*\\(\\s*\\))?)\\s*([+-])\\s*INTERVAL\\s+(\\?|\\d+)\\s+(SECOND|MINUTE|HOUR|DAY|WEEK|MONTH|YEAR)S?\\b",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern CURDATE_ARITH_INTERVAL_PATTERN = Pattern.compile(
		"\\b(?:CURDATE\\s*\\(\\s*\\)|CURRENT_DATE(?:\\s*\\(\\s*\\))?)\\s*([+-])\\s*INTERVAL\\s+(\\?|\\d+)\\s+(DAY|WEEK|MONTH|YEAR)S?\\b",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern NOW_LOCAL_PATTERN = Pattern.compile(
		"\\b(?:NOW\\s*\\(\\s*\\)|CURRENT_TIMESTAMP\\b(?:\\s*\\(\\s*\\))?)",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern CURDATE_LOCAL_PATTERN = Pattern.compile(
		"\\b(?:CURDATE\\s*\\(\\s*\\)|CURRENT_DATE\\b(?:\\s*\\(\\s*\\))?)",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern CAST_SIGNED_PATTERN = Pattern.compile(
		"\\bCAST\\s*\\(([^()]+?)\\s+AS\\s+(?:SIGNED|UNSIGNED)(?:\\s+INTEGER)?\\s*\\)",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern IF_FUNC_PATTERN = Pattern.compile(
		"\\bIF\\s*\\(",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern TRAILING_LOCK_CLAUSE_PATTERN = Pattern.compile(
		"\\s+(?:FOR\\s+(?:UPDATE|SHARE)|LOCK\\s+IN\\s+SHARE\\s+MODE)(?:\\s+(?:NOWAIT|SKIP\\s+LOCKED))?\\s*$",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern ON_DUP_KEY_PATTERN = Pattern.compile(
		"\\bON\\s+DUPLICATE\\s+KEY\\s+UPDATE\\b([\\s\\S]+)$",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern VALUES_REF_PATTERN = Pattern.compile(
		"\\bVALUES\\s*\\(\\s*\"?(\\w+)\"?\\s*\\)",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern FROM_UNIXTIME_PATTERN = Pattern.compile(
		"\\bFROM_UNIXTIME\\s*\\(([^)]+)\\)",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern UNIX_TS_EMPTY_PATTERN = Pattern.compile(
		"\\bUNIX_TIMESTAMP\\s*\\(\\s*\\)",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern UNIX_TS_ARG_PATTERN = Pattern.compile(
		"\\bUNIX_TIMESTAMP\\s*\\(([^)]+)\\)",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern TIMESTAMPDIFF_SEC_PATTERN = Pattern.compile(
		"\\bTIMESTAMPDIFF\\s*\\(\\s*SECOND\\s*,\\s*([^,]+?)\\s*,\\s*([^)]+?)\\s*\\)",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern LIMIT_TWO_ARGS_PATTERN = Pattern.compile(
		"\\bLIMIT\\s+(\\d+|\\?)\\s*,\\s*(\\d+|\\?)\\b",
		Pattern.CASE_INSENSITIVE
	);
	private static final Pattern DML_LIMIT_PATTERN = Pattern.compile(
		"^((?:UPDATE|DELETE\\s+FROM)\\s+\"?(\\w+)\"?[\\s\\S]+?)\\s+LIMIT\\s+(\\d+|\\?)\\s*$",
		Pattern.CASE_INSENSITIVE
	);

	private static final String[] SCHEMA_RESOURCES = {
		"/sqlite/schema_ls.sql",
		"/sqlite/schema_cs.sql",
		"/sqlite/schema_gs.sql"
	};

	private static final Map<String, List<String>> PK_MANIFEST = loadPkManifest();
	private static final Map<String, List<List<String>>> CONFLICT_CANDIDATES = loadConflictCandidates();

	private SqlDialectTranslator() {
	}

	public record TranslatedSql(String sqliteSql, boolean externalWebOnly, boolean isDml) {
	}

	private static Map<String, List<String>> loadPkManifest() {
		Map<String, List<String>> map = new LinkedHashMap<>();
		try (InputStream is = SqlDialectTranslator.class.getResourceAsStream("/sqlite/pk_manifest.json")) {
			if (is == null) {
				log.warn("Missing classpath resource /sqlite/pk_manifest.json");
				return Collections.emptyMap();
			}
			String raw = new String(is.readAllBytes(), StandardCharsets.UTF_8);
			JSONObject obj = JSON.parseObject(raw);
			if (obj != null) {
				for (String key : obj.keySet()) {
					JSONArray arr = obj.getJSONArray(key);
					if (arr != null && !arr.isEmpty()) {
						map.put(key.toLowerCase(Locale.ROOT), arr.toJavaList(String.class));
					}
				}
			}
		} catch (Exception e) {
			log.error("Failed to load /sqlite/pk_manifest.json: {}", e.getMessage(), e);
		}
		return Collections.unmodifiableMap(map);
	}

	public static Map<String, List<String>> getPkManifest() {
		return PK_MANIFEST;
	}

	private static Map<String, List<List<String>>> loadConflictCandidates() {
		Map<String, List<List<String>>> map = new LinkedHashMap<>();
		for (Map.Entry<String, List<String>> entry : PK_MANIFEST.entrySet()) {
			addConflictCandidate(map, entry.getKey(), entry.getValue());
		}
		for (String resource : SCHEMA_RESOURCES) {
			try (InputStream is = SqlDialectTranslator.class.getResourceAsStream(resource)) {
				if (is == null) {
					log.warn("Missing classpath schema resource {} for conflict index loading", resource);
					continue;
				}
				String ddl = new String(is.readAllBytes(), StandardCharsets.UTF_8);
				Matcher tblMatcher = CREATE_TABLE_BLOCK_PATTERN.matcher(ddl);
				while (tblMatcher.find()) {
					String table = tblMatcher.group(1).toLowerCase(Locale.ROOT);
					String body = tblMatcher.group(2);
					Matcher pkMatcher = TABLE_PRIMARY_KEY_PATTERN.matcher(body);
					if (pkMatcher.find()) {
						addConflictCandidate(map, table, parseColumnList(pkMatcher.group(1), false));
					} else {
						Matcher inlineMatcher = INLINE_PRIMARY_KEY_PATTERN.matcher(body);
						if (inlineMatcher.find()) {
							addConflictCandidate(map, table, List.of(inlineMatcher.group(1)));
						}
					}
				}
				Matcher ukMatcher = UNIQUE_INDEX_DDL_PATTERN.matcher(ddl);
				while (ukMatcher.find()) {
					String table = ukMatcher.group(1).toLowerCase(Locale.ROOT);
					addConflictCandidate(map, table, parseColumnList(ukMatcher.group(2), false));
				}
			} catch (Exception e) {
				log.error("Failed parsing conflict keys from {}: {}", resource, e.getMessage(), e);
			}
		}
		Map<String, List<List<String>>> frozen = new LinkedHashMap<>();
		for (Map.Entry<String, List<List<String>>> e : map.entrySet()) {
			frozen.put(e.getKey(), Collections.unmodifiableList(e.getValue()));
		}
		return Collections.unmodifiableMap(frozen);
	}

	private static void addConflictCandidate(
		Map<String, List<List<String>>> map,
		String tableLower,
		List<String> cols
	) {
		if (cols == null || cols.isEmpty()) {
			return;
		}
		List<List<String>> existing = map.computeIfAbsent(tableLower, k -> new ArrayList<>());
		List<String> normalized = new ArrayList<>(cols.size());
		for (String c : cols) {
			normalized.add(c.toLowerCase(Locale.ROOT));
		}
		for (List<String> prev : existing) {
			if (prev.size() == normalized.size()) {
				boolean same = true;
				for (int i = 0; i < prev.size(); i++) {
					if (!prev.get(i).equalsIgnoreCase(normalized.get(i))) {
						same = false;
						break;
					}
				}
				if (same) {
					return;
				}
			}
		}
		existing.add(Collections.unmodifiableList(new ArrayList<>(cols)));
	}

	private static List<String> parseColumnList(String rawCols, boolean lowercase) {
		if (rawCols == null || rawCols.isBlank()) {
			return List.of();
		}
		String[] parts = rawCols.split(",");
		List<String> cols = new ArrayList<>(parts.length);
		for (String part : parts) {
			String col = part.trim();
			if (col.startsWith("\"") && col.endsWith("\"") && col.length() >= 2) {
				col = col.substring(1, col.length() - 1).trim();
			}
			if (!col.isEmpty()) {
				cols.add(lowercase ? col.toLowerCase(Locale.ROOT) : col);
			}
		}
		return cols;
	}

	private static List<String> resolveConflictColumns(String tableLower, Set<String> insertedColsLower) {
		List<List<String>> candidates = CONFLICT_CANDIDATES.get(tableLower);
		if (candidates == null || candidates.isEmpty()) {
			return List.of();
		}
		if (insertedColsLower == null) {
			return candidates.get(0);
		}
		for (List<String> candidate : candidates) {
			boolean allPresent = true;
			for (String col : candidate) {
				if (!insertedColsLower.contains(col.toLowerCase(Locale.ROOT))) {
					allPresent = false;
					break;
				}
			}
			if (allPresent) {
				return candidate;
			}
		}
		return List.of();
	}

	public static TranslatedSql translate(String mysqlSql) {
		if (mysqlSql == null) {
			return new TranslatedSql("", false, false);
		}
		String s = mysqlSql.trim();
		if (s.endsWith(";")) {
			s = s.substring(0, s.length() - 1).trim();
		}

		boolean externalWebOnly = EXTERNAL_WEB_SCHEMA_PATTERN.matcher(s).find();
		if (externalWebOnly) {
			// External web DB queries (e.g. aionlostacademy_com.emulator_status) must not mutate or read SQLite game DBs
			return new TranslatedSql("", true, isWriteStatement(s));
		}

		// Normalize backticks and strip domain schema prefixes
		s = SCHEMA_PREFIX_PATTERN.matcher(s).replaceAll("");
		s = s.replace('`', '"');
		boolean ddl = isDdlStatement(s);
		if (ddl) {
			s = translateMysqlDdlToSqlite(s);
		}

		// Basic MySQL function normalization
		s = INSERT_IGNORE_PATTERN.matcher(s).replaceAll("INSERT OR IGNORE INTO");
		s = REPLACE_INTO_PATTERN.matcher(s).replaceAll("INSERT OR REPLACE INTO");
		s = TIMESTAMPDIFF_SEC_PATTERN.matcher(s).replaceAll("CAST((julianday($2) - julianday($1)) * 86400 AS INTEGER)");
		s = UNIX_TS_EMPTY_PATTERN.matcher(s).replaceAll("CAST(strftime('%s','now') AS INTEGER)");
		s = UNIX_TS_ARG_PATTERN.matcher(s).replaceAll("CAST(strftime('%s', $1) AS INTEGER)");
		s = FROM_UNIXTIME_PATTERN.matcher(s).replaceAll("datetime($1, 'unixepoch', 'localtime')");
		s = rewriteIntervalExpressions(s);
		if (!ddl) {
			s = NOW_LOCAL_PATTERN.matcher(s).replaceAll("datetime('now', 'localtime')");
			s = CURDATE_LOCAL_PATTERN.matcher(s).replaceAll("date('now', 'localtime')");
		}
		s = CAST_SIGNED_PATTERN.matcher(s).replaceAll("CAST($1 AS INTEGER)");
		s = IF_FUNC_PATTERN.matcher(s).replaceAll("IIF(");
		s = s.replaceAll("(?i)\\bGREATEST\\s*\\(", "MAX(");
		s = s.replaceAll("(?i)\\bLEAST\\s*\\(", "MIN(");
		s = LIMIT_TWO_ARGS_PATTERN.matcher(s).replaceAll("LIMIT $2 OFFSET $1");
		s = TRAILING_LOCK_CLAUSE_PATTERN.matcher(s).replaceAll("");

		// Translate ON DUPLICATE KEY UPDATE -> ON CONFLICT(...) DO UPDATE SET
		Matcher dup = ON_DUP_KEY_PATTERN.matcher(s);
		if (dup.find()) {
			String before = s.substring(0, dup.start()).trim();
			String updateBody = dup.group(1).trim();
			String rewrittenSet = VALUES_REF_PATTERN.matcher(updateBody).replaceAll("excluded.\"$1\"");
			String table = "";
			Set<String> insertedColsLower = null;
			Matcher tm = INSERT_TARGET_PATTERN.matcher(before);
			if (tm.find()) {
				table = tm.group(1).toLowerCase(Locale.ROOT);
				if (tm.group(2) != null) {
					insertedColsLower = new HashSet<>(parseColumnList(tm.group(2), true));
				}
			}
			List<String> conflictColsList = resolveConflictColumns(table, insertedColsLower);
			if (!conflictColsList.isEmpty()) {
				StringBuilder conflictCols = new StringBuilder();
				for (int i = 0; i < conflictColsList.size(); i++) {
					if (i > 0) conflictCols.append(", ");
					conflictCols.append('"').append(conflictColsList.get(i)).append('"');
				}
				s = before + " ON CONFLICT(" + conflictCols + ") DO UPDATE SET " + rewrittenSet;
			} else {
				// Fallback when neither PK nor unique constraint matches inserted columns
				s = before.replaceFirst("(?i)^INSERT\\s+INTO\\b", "INSERT OR REPLACE INTO");
			}
		}

		// Handle UPDATE ... LIMIT N or DELETE ... LIMIT N (SQLite requires rowid subquery unless compiled with SQLITE_ENABLE_UPDATE_DELETE_LIMIT)
		Matcher dmlLimit = DML_LIMIT_PATTERN.matcher(s);
		if (dmlLimit.matches()) {
			String base = dmlLimit.group(1);
			String tbl = dmlLimit.group(2);
			String lim = dmlLimit.group(3);
			int whereIdx = indexOfKeyword(base, " WHERE ");
			if (whereIdx > 0) {
				String head = base.substring(0, whereIdx);
				String cond = base.substring(whereIdx + 7);
				s = head + " WHERE rowid IN (SELECT rowid FROM \"" + tbl + "\" WHERE " + cond + " LIMIT " + lim + ")";
			} else {
				s = base + " WHERE rowid IN (SELECT rowid FROM \"" + tbl + "\" LIMIT " + lim + ")";
			}
		}

		return new TranslatedSql(s, false, isWriteStatement(s));
	}

	private static String rewriteIntervalExpressions(String sql) {
		String s = rewriteIntervalPattern(sql, DATE_ADD_SUB_NOW_PATTERN, "datetime", true);
		s = rewriteIntervalPattern(s, NOW_ARITH_INTERVAL_PATTERN, "datetime", false);
		return rewriteIntervalPattern(s, CURDATE_ARITH_INTERVAL_PATTERN, "date", false);
	}

	private static String rewriteIntervalPattern(
		String sql,
		Pattern pattern,
		String sqliteFn,
		boolean isAddSubFunc
	) {
		Matcher m = pattern.matcher(sql);
		if (!m.find()) {
			return sql;
		}
		StringBuilder sb = new StringBuilder();
		do {
			boolean subtract = isAddSubFunc
				? "DATE_SUB".equalsIgnoreCase(m.group(1))
				: "-".equals(m.group(1));
			String qty = m.group(2);
			String unitUpper = m.group(3).toUpperCase(Locale.ROOT);
			String sqliteUnit;
			String scaledExpr = qty;
			if ("WEEK".equals(unitUpper)) {
				sqliteUnit = "days";
				scaledExpr = "((" + qty + ") * 7)";
			} else {
				sqliteUnit = unitUpper.toLowerCase(Locale.ROOT) + "s";
			}
			String finalExpr = subtract ? "-(" + scaledExpr + ")" : scaledExpr;
			String replacement = sqliteFn + "('now', 'localtime', printf('%+d " + sqliteUnit + "', " + finalExpr + "))";
			m.appendReplacement(sb, Matcher.quoteReplacement(replacement));
		} while (m.find());
		m.appendTail(sb);
		return sb.toString();
	}

	private static String translateMysqlDdlToSqlite(String sql) {
		String s = sql;
		if (s.toUpperCase(Locale.ROOT).startsWith("CREATE TABLE")) {
			// Strip trailing MySQL table options after the final ')'
			int lastParen = s.lastIndexOf(')');
			if (lastParen > 0 && lastParen < s.length() - 1) {
				s = s.substring(0, lastParen + 1);
			}
			// Strip MySQL column/table attributes unsupported by SQLite
			s = s.replaceAll("(?i)\\bENUM\\s*\\([^)]*\\)", "TEXT");
			s = s.replaceAll("(?i)\\bAUTO_INCREMENT\\b", "");
			s = s.replaceAll("(?i)\\bUNSIGNED\\b", "");
			s = s.replaceAll("(?i)\\bON\\s+UPDATE\\s+CURRENT_TIMESTAMP(?:\\s*\\(\\s*\\))?", "");
			s = s.replaceAll("(?i)\\bCHARACTER\\s+SET\\s+\\w+", "");
			s = s.replaceAll("(?i)\\bCOLLATE\\s+\\w+", "");
			s = s.replaceAll("(?i)\\bCOMMENT\\s+'[^']*'", "");
			// Normalize UNIQUE KEY/INDEX inside CREATE TABLE and drop plain KEY/INDEX declarations
			s = s.replaceAll("(?i),\\s*UNIQUE\\s+(?:KEY|INDEX)\\s+(?:\"[^\"]+\"|\\w+)?\\s*\\(([^)]+)\\)", ", UNIQUE ($1)");
			s = s.replaceAll("(?i),\\s*(?:KEY|INDEX)\\s+(?:\"[^\"]+\"|\\w+)?\\s*\\([^)]+\\)", "");
		}
		return s;
	}

	private static boolean isDdlStatement(String sql) {
		String up = sql.trim().toUpperCase(Locale.ROOT);
		return up.startsWith("CREATE ")
			|| up.startsWith("ALTER ")
			|| up.startsWith("DROP ")
			|| up.startsWith("TRUNCATE ");
	}

	private static int indexOfKeyword(String sql, String kwUpper) {
		return sql.toUpperCase(Locale.ROOT).indexOf(kwUpper);
	}

	public static boolean isWriteStatement(String sql) {
		if (sql == null) {
			return false;
		}
		String up = sql.trim().toUpperCase(Locale.ROOT);
		return up.startsWith("INSERT")
			|| up.startsWith("UPDATE")
			|| up.startsWith("DELETE")
			|| up.startsWith("REPLACE")
			|| up.startsWith("ALTER")
			|| up.startsWith("CREATE")
			|| up.startsWith("DROP")
			|| up.startsWith("TRUNCATE");
	}
}
