package com.aionemu.commons.database;

import java.util.ArrayList;
import java.util.List;
import java.util.regex.Pattern;

/**
 * Representa um conjunto completo e isolado de credenciais de conexão JDBC oriundo
 * de uma única fonte (ex.: {@code database.properties} ou {@code Config/config.json}).
 * Garante que credenciais de fontes diferentes nunca sejam combinadas e que senhas
 * nunca sejam expostas em logs ou mensagens de erro.
 *
 * @author Lost Academy Group
 */
public record DatabaseConnectionProfile(
	String sourceLabel,
	String sectionKey,
	String url,
	String user,
	String password
) {

	private static final Pattern PASSWORD_PARAM_PATTERN = Pattern.compile("(?i)([?&;]password=)[^&;]*");

	/**
	 * Verifica se todos os parâmetros obrigatórios de conexão estão preenchidos.
	 * Nota: {@code password} pode ser string vazia quando explicitamente definido como vazio,
	 * mas não pode ser {@code null} (propriedade ausente).
	 */
	public boolean isComplete() {
		return url != null && !url.isBlank()
			&& user != null && !user.isBlank()
			&& password != null;
	}

	/**
	 * Retorna a lista descritiva de propriedades obrigatórias ausentes ou vazias.
	 */
	public String missingFieldsDescription() {
		List<String> missing = new ArrayList<>(3);
		if (url == null || url.isBlank()) {
			missing.add("database.url");
		}
		if (user == null || user.isBlank()) {
			missing.add("database.user");
		}
		if (password == null) {
			missing.add("database.password");
		}
		return String.join(", ", missing);
	}

	/**
	 * Descrição segura para logs e mensagens de diagnóstico (nunca revela senha).
	 */
	public String describeSanitized() {
		String safeUrl = sanitizeJdbcUrl(url);
		String safeUser = (user == null || user.isBlank()) ? "<vazio>" : user;
		if (sectionKey != null && !sectionKey.isBlank()) {
			return sourceLabel + " [seção=" + sectionKey + ", url=" + safeUrl + ", usuário=" + safeUser + "]";
		}
		return sourceLabel + " [url=" + safeUrl + ", usuário=" + safeUser + "]";
	}

	/**
	 * Remove/mascara qualquer parâmetro sensível de senha eventualmente embutido na URL JDBC.
	 */
	public static String sanitizeJdbcUrl(String rawUrl) {
		if (rawUrl == null || rawUrl.isBlank()) {
			return "<vazio>";
		}
		String masked = PASSWORD_PARAM_PATTERN.matcher(rawUrl).replaceAll("$1***");
		// Mascara também credenciais inline no formato scheme://user:pass@host
		int schemeIdx = masked.indexOf("://");
		if (schemeIdx > 0) {
			int atIdx = masked.indexOf('@', schemeIdx + 3);
			int slashIdx = masked.indexOf('/', schemeIdx + 3);
			if (atIdx > 0 && (slashIdx < 0 || atIdx < slashIdx)) {
				masked = masked.substring(0, schemeIdx + 3) + "***@" + masked.substring(atIdx + 1);
			}
		}
		return masked;
	}

	/**
	 * Mascara qualquer ocorrência acidental da senha real dentro de mensagens de exceção.
	 */
	public static String sanitizeMessage(String message, String secretPassword) {
		if (message == null || message.isBlank()) {
			return "sem detalhes adicionais";
		}
		String sanitized = sanitizeJdbcUrl(message);
		if (secretPassword != null && !secretPassword.isEmpty()) {
			sanitized = sanitized.replace(secretPassword, "***");
		}
		return sanitized;
	}
}
