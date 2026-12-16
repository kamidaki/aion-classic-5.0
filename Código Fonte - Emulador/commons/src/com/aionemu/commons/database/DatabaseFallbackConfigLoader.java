package com.aionemu.commons.database;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/**
 * Carregador centralizado do fallback de credenciais MySQL a partir de
 * {@code Emulador - Produto Final/Config/config.json}.
 * <p>
 * Suporta tanto o formato completo multi-servidor do launcher ({@code databases.<servidor>}
 * com {@code url} ou {@code host/port/database/user/password}) quanto o formato compacto
 * de bloco único ({@code database: { url, user, password }}).
 *
 * @author Lost Academy Group
 */
public final class DatabaseFallbackConfigLoader {

	public static final String SYSTEM_PROPERTY_CONFIG_JSON = "aion.config.json";
	public static final String ENV_CONFIG_JSON = "AION_CONFIG_JSON";
	public static final String SOURCE_NAME = "Config/config.json";

	private static final String DEFAULT_JDBC_PARAMS = "serverTimezone=&characterEncoding=UTF-8";

	private DatabaseFallbackConfigLoader() {
	}

	public record LoadResult(
		boolean success,
		Path resolvedPath,
		DatabaseConnectionProfile profile,
		String errorMessage
	) {

		public static LoadResult ok(Path path, DatabaseConnectionProfile profile) {
			return new LoadResult(true, path, profile, null);
		}

		public static LoadResult fail(Path path, String errorMessage) {
			return new LoadResult(false, path, null, errorMessage);
		}
	}

	/**
	 * Localiza e lê a configuração de fallback de banco de dados em {@code Config/config.json}.
	 *
	 * @param serverKey          chave do servidor (ex.: {@code cs}, {@code ls}, {@code gameforge}, {@code remake}, {@code battleroyale}) ou {@code null} para inferência automática
	 * @param explicitConfigPath caminho explícito opcional (prioritário sobre busca padrão; útil para testes)
	 * @param primaryUrlHint     URL opcional da tentativa primária usada apenas para inferir o perfil do servidor quando {@code serverKey} for nulo
	 * @return resultado estruturado contendo o perfil completo ou o diagnóstico detalhado da falha
	 */
	public static LoadResult load(String serverKey, Path explicitConfigPath, String primaryUrlHint) {
		Path resolved = resolveConfigPath(explicitConfigPath);
		if (resolved == null) {
			List<Path> searched = buildCandidatePaths(explicitConfigPath);
			return LoadResult.fail(null,
				"Arquivo Config/config.json não encontrado (caminhos verificados: " + searched + "). "
				+ "Renomeie 'Emulador - Produto Final/Config/config-example.json' para 'config.json' e configure suas credenciais MySQL.");
		}

		String rawContent;
		try {
			rawContent = Files.readString(resolved, StandardCharsets.UTF_8);
		} catch (IOException e) {
			return LoadResult.fail(resolved, "Não foi possível ler " + resolved + ": " + e.getMessage());
		}

		if (rawContent == null || rawContent.isBlank()) {
			return LoadResult.fail(resolved, "O arquivo " + resolved + " está vazio.");
		}

		Map<String, Object> root;
		try {
			root = SimpleJsonParser.parseObject(rawContent);
		} catch (RuntimeException e) {
			return LoadResult.fail(resolved, "JSON inválido em " + resolved + ": " + e.getMessage());
		}

		if (root == null) {
			return LoadResult.fail(resolved, "Estrutura JSON ausente ou nula em " + resolved + ".");
		}

		String inferredKey = resolveEffectiveServerKey(serverKey, primaryUrlHint);
		Selection selected = selectDatabaseNode(root, inferredKey);
		if (selected == null || selected.node == null) {
			return LoadResult.fail(resolved,
				"Nenhuma seção de banco de dados ('databases." + inferredKey + "' ou 'database') foi encontrada em " + resolved + ".");
		}

		DatabaseConnectionProfile profile = buildProfileFromNode(resolved, selected.sectionKey, selected.node);
		if (!profile.isComplete()) {
			return LoadResult.fail(resolved,
				"Configuração incompleta em " + resolved + " (seção '" + selected.sectionKey
				+ "'): campos obrigatórios ausentes ou vazios (" + profile.missingFieldsDescription() + ").");
		}

		return LoadResult.ok(resolved, profile);
	}

	/**
	 * Resolve o caminho efetivo do arquivo {@code config.json}.
	 */
	public static Path resolveConfigPath(Path explicitConfigPath) {
		for (Path candidate : buildCandidatePaths(explicitConfigPath)) {
			if (candidate != null && Files.isRegularFile(candidate)) {
				return candidate.toAbsolutePath().normalize();
			}
		}
		return null;
	}

	static List<Path> buildCandidatePaths(Path explicitConfigPath) {
		List<Path> candidates = new ArrayList<>();
		if (explicitConfigPath != null) {
			candidates.add(explicitConfigPath);
			return candidates;
		}

		String propPath = System.getProperty(SYSTEM_PROPERTY_CONFIG_JSON);
		if (propPath != null && !propPath.isBlank()) {
			candidates.add(Path.of(propPath.trim()));
			return candidates;
		}

		String envPath = System.getenv(ENV_CONFIG_JSON);
		if (envPath != null && !envPath.isBlank()) {
			candidates.add(Path.of(envPath.trim()));
		}

		candidates.add(Path.of("..", "Config", "config.json"));
		candidates.add(Path.of("Config", "config.json"));
		candidates.add(Path.of("..", "config.json"));
		candidates.add(Path.of("config.json"));
		return candidates;
	}

	private record Selection(String sectionKey, Map<String, Object> node) {
	}

	private static Selection selectDatabaseNode(Map<String, Object> root, String serverKey) {
		Map<String, Object> databases = getJsonObject(root, "databases");
		if (databases != null && !databases.isEmpty()) {
			for (String candidateKey : candidateKeysFor(serverKey)) {
				Map<String, Object> exact = getJsonObject(databases, candidateKey);
				if (exact != null) {
					return new Selection("databases." + candidateKey, exact);
				}
			}

			// Fallback por correspondência com nome da pasta de trabalho em properties_file
			String cwdName = currentWorkingDirName();
			if (cwdName != null && !cwdName.isBlank()) {
				String cwdLower = cwdName.toLowerCase(Locale.ROOT);
				for (String key : databases.keySet()) {
					Map<String, Object> entry = getJsonObject(databases, key);
					if (entry == null) {
						continue;
					}
					String propFile = getJsonString(entry, "properties_file");
					if (propFile != null && propFile.toLowerCase(Locale.ROOT).contains(cwdLower)) {
						return new Selection("databases." + key, entry);
					}
				}
			}
		}

		Map<String, Object> singleDb = getJsonObject(root, "database");
		if (singleDb != null) {
			return new Selection("database", singleDb);
		}
		return null;
	}

	private static DatabaseConnectionProfile buildProfileFromNode(Path resolvedPath, String sectionKey, Map<String, Object> node) {
		String url = trimToNull(getJsonString(node, "url"));
		if (url == null) {
			url = trimToNull(getJsonString(node, "jdbc_url"));
		}
		if (url == null) {
			String host = trimToNull(getJsonString(node, "host"));
			String dbName = trimToNull(getJsonString(node, "database"));
			if (host != null && dbName != null) {
				Integer portVal = getJsonInteger(node, "port");
				int port = (portVal != null && portVal > 0 && portVal <= 65535) ? portVal : 3306;
				url = "jdbc:mysql://" + host + ":" + port + "/" + dbName + "?" + DEFAULT_JDBC_PARAMS;
			}
		}

		String user = trimToNull(getJsonString(node, "user"));
		if (user == null) {
			user = trimToNull(getJsonString(node, "username"));
		}

		// Mantém distinção entre senha ausente (null) e senha explicitamente vazia ("")
		String password = node.containsKey("password") ? getJsonString(node, "password") : null;

		String sourceLabel = SOURCE_NAME + " (" + resolvedPath.getFileName() + ")";
		return new DatabaseConnectionProfile(sourceLabel, sectionKey, url, user, password);
	}

	@SuppressWarnings("unchecked")
	private static Map<String, Object> getJsonObject(Map<String, Object> map, String key) {
		Object val = map.get(key);
		return val instanceof Map<?, ?> obj ? (Map<String, Object>) obj : null;
	}

	private static String getJsonString(Map<String, Object> map, String key) {
		Object val = map.get(key);
		return val == null ? null : String.valueOf(val);
	}

	private static Integer getJsonInteger(Map<String, Object> map, String key) {
		Object val = map.get(key);
		if (val instanceof Number num) {
			return num.intValue();
		}
		if (val instanceof String str && !str.isBlank()) {
			try {
				return Integer.parseInt(str.trim());
			} catch (NumberFormatException ignored) {
				return null;
			}
		}
		return null;
	}

	private static String resolveEffectiveServerKey(String explicitKey, String primaryUrlHint) {
		if (explicitKey != null && !explicitKey.isBlank()) {
			return explicitKey.trim().toLowerCase(Locale.ROOT);
		}

		String cwdName = currentWorkingDirName();
		if (cwdName != null) {
			String lower = cwdName.toLowerCase(Locale.ROOT);
			if (lower.contains("chat")) {
				return "cs";
			}
			if (lower.contains("login")) {
				return "ls";
			}
			if (lower.contains("remake")) {
				return "remake";
			}
			if (lower.contains("battleroyale") || lower.contains("battle-royale")) {
				return "battleroyale";
			}
			if (lower.contains("gameforge") || lower.contains("gameserver") || lower.contains("game-server")) {
				return "gameforge";
			}
		}

		if (primaryUrlHint != null && !primaryUrlHint.isBlank()) {
			String lower = primaryUrlHint.toLowerCase(Locale.ROOT);
			if (lower.contains("aionclassic_cs") || lower.contains("aion_cs")) {
				return "cs";
			}
			if (lower.contains("aionclassic_ls") || lower.contains("aion_ls")) {
				return "ls";
			}
			if (lower.contains("aionclassic_gs2")) {
				return "remake";
			}
			if (lower.contains("aionclassic_gs3")) {
				return "battleroyale";
			}
			if (lower.contains("aionclassic_gs") || lower.contains("aion_gs")) {
				return "gameforge";
			}
		}

		return "database";
	}

	private static Set<String> candidateKeysFor(String serverKey) {
		Set<String> keys = new LinkedHashSet<>();
		if (serverKey == null || serverKey.isBlank()) {
			return keys;
		}
		String k = serverKey.trim().toLowerCase(Locale.ROOT);
		keys.add(k);
		switch (k) {
			case "cs", "chat", "chatserver", "chat-server" -> {
				keys.add("cs");
				keys.add("chat");
			}
			case "ls", "login", "loginserver", "login-server" -> {
				keys.add("ls");
				keys.add("login");
			}
			case "gameforge", "gs", "gs1", "gameserver-gameforge", "game-server-gameforge" -> {
				keys.add("gameforge");
				keys.add("gs");
			}
			case "remake", "gs2", "gameserver-remake", "game-server-remake" -> {
				keys.add("remake");
				keys.add("gs2");
			}
			case "battleroyale", "br", "gs3", "gameserver-battleroyale", "game-server-battleroyale" -> {
				keys.add("battleroyale");
				keys.add("gs3");
			}
			default -> {
			}
		}
		return keys;
	}

	private static String currentWorkingDirName() {
		Path cwd = Path.of("").toAbsolutePath().normalize().getFileName();
		return cwd != null ? cwd.toString() : null;
	}

	private static String trimToNull(String value) {
		if (value == null) {
			return null;
		}
		String trimmed = value.trim();
		return trimmed.isEmpty() ? null : trimmed;
	}
}
