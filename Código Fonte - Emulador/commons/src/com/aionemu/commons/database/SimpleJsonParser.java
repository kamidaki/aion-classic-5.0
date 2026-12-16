package com.aionemu.commons.database;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * Lightweight, zero-dependency RFC 8259 JSON parser used by {@link DatabaseFallbackConfigLoader}.
 * Avoids third-party reflection/Unsafe-based JSON libraries during early server bootstrap on JDK 25+.
 *
 * @author Lost Academy Group
 */
final class SimpleJsonParser {

	private final String input;
	private final int length;
	private int pos;

	private SimpleJsonParser(String input) {
		this.input = input;
		this.length = input.length();
	}

	@SuppressWarnings("unchecked")
	static Map<String, Object> parseObject(String json) {
		if (json == null) {
			return null;
		}
		// Strip UTF-8 BOM if present
		String cleaned = (!json.isEmpty() && json.charAt(0) == '\uFEFF') ? json.substring(1) : json;
		SimpleJsonParser parser = new SimpleJsonParser(cleaned);
		parser.skipWhitespace();
		if (parser.pos >= parser.length) {
			return null;
		}
		Object value = parser.parseValue();
		parser.skipWhitespace();
		if (parser.pos != parser.length) {
			throw new IllegalArgumentException("Conteúdo inesperado após o término do JSON na posição " + parser.pos);
		}
		if (!(value instanceof Map<?, ?>)) {
			throw new IllegalArgumentException("O documento JSON raiz deve ser um objeto '{...}'.");
		}
		return (Map<String, Object>) value;
	}

	private Object parseValue() {
		skipWhitespace();
		if (pos >= length) {
			throw new IllegalArgumentException("Fim inesperado do JSON na posição " + pos);
		}
		char ch = input.charAt(pos);
		return switch (ch) {
			case '{' -> parseObjectInternal();
			case '[' -> parseArray();
			case '"' -> parseString();
			case 't' -> parseLiteral("true", Boolean.TRUE);
			case 'f' -> parseLiteral("false", Boolean.FALSE);
			case 'n' -> parseLiteral("null", null);
			default -> {
				if (ch == '-' || (ch >= '0' && ch <= '9')) {
					yield parseNumber();
				}
				throw new IllegalArgumentException("Caractere inesperado '" + ch + "' na posição " + pos);
			}
		};
	}

	private Map<String, Object> parseObjectInternal() {
		expect('{');
		Map<String, Object> map = new LinkedHashMap<>();
		skipWhitespace();
		if (peek('}')) {
			pos++;
			return map;
		}
		while (true) {
			skipWhitespace();
			if (pos >= length || input.charAt(pos) != '"') {
				throw new IllegalArgumentException("Esperada chave string em objeto JSON na posição " + pos);
			}
			String key = parseString();
			skipWhitespace();
			expect(':');
			Object val = parseValue();
			map.put(key, val);
			skipWhitespace();
			if (peek(',')) {
				pos++;
				continue;
			}
			if (peek('}')) {
				pos++;
				return map;
			}
			throw new IllegalArgumentException("Esperado ',' ou '}' em objeto JSON na posição " + pos);
		}
	}

	private List<Object> parseArray() {
		expect('[');
		List<Object> list = new ArrayList<>();
		skipWhitespace();
		if (peek(']')) {
			pos++;
			return list;
		}
		while (true) {
			list.add(parseValue());
			skipWhitespace();
			if (peek(',')) {
				pos++;
				continue;
			}
			if (peek(']')) {
				pos++;
				return list;
			}
			throw new IllegalArgumentException("Esperado ',' ou ']' em array JSON na posição " + pos);
		}
	}

	private String parseString() {
		expect('"');
		StringBuilder sb = new StringBuilder();
		while (pos < length) {
			char ch = input.charAt(pos++);
			if (ch == '"') {
				return sb.toString();
			}
			if (ch == '\\') {
				if (pos >= length) {
					throw new IllegalArgumentException("Escape incompleto no fim da string JSON.");
				}
				char esc = input.charAt(pos++);
				switch (esc) {
					case '"' -> sb.append('"');
					case '\\' -> sb.append('\\');
					case '/' -> sb.append('/');
					case 'b' -> sb.append('\b');
					case 'f' -> sb.append('\f');
					case 'n' -> sb.append('\n');
					case 'r' -> sb.append('\r');
					case 't' -> sb.append('\t');
					case 'u' -> {
						if (pos + 4 > length) {
							throw new IllegalArgumentException("Escape unicode incompleto na posição " + pos);
						}
						String hex = input.substring(pos, pos + 4);
						pos += 4;
						try {
							sb.append((char) Integer.parseInt(hex, 16));
						} catch (NumberFormatException e) {
							throw new IllegalArgumentException("Escape unicode inválido: \\u" + hex, e);
						}
					}
					default -> throw new IllegalArgumentException("Sequência de escape JSON inválida: \\" + esc);
				}
			} else if (ch < 0x20) {
				throw new IllegalArgumentException("Caractere de controle não escapado em string JSON na posição " + (pos - 1));
			} else {
				sb.append(ch);
			}
		}
		throw new IllegalArgumentException("String JSON não encerrada.");
	}

	private Object parseLiteral(String literal, Object value) {
		if (input.startsWith(literal, pos)) {
			pos += literal.length();
			return value;
		}
		throw new IllegalArgumentException("Token JSON inválido na posição " + pos);
	}

	private Number parseNumber() {
		int start = pos;
		if (peek('-')) {
			pos++;
		}
		int digitsStart = pos;
		while (pos < length && Character.isDigit(input.charAt(pos))) {
			pos++;
		}
		if (pos == digitsStart) {
			throw new IllegalArgumentException("Número JSON inválido na posição " + start);
		}
		boolean isDecimal = false;
		if (peek('.')) {
			isDecimal = true;
			pos++;
			int fracStart = pos;
			while (pos < length && Character.isDigit(input.charAt(pos))) {
				pos++;
			}
			if (pos == fracStart) {
				throw new IllegalArgumentException("Fração decimal inválida na posição " + start);
			}
		}
		if (peek('e') || peek('E')) {
			isDecimal = true;
			pos++;
			if (peek('+') || peek('-')) {
				pos++;
			}
			int expStart = pos;
			while (pos < length && Character.isDigit(input.charAt(pos))) {
				pos++;
			}
			if (pos == expStart) {
				throw new IllegalArgumentException("Expoente inválido na posição " + start);
			}
		}
		String numStr = input.substring(start, pos);
		try {
			return isDecimal ? Double.parseDouble(numStr) : Long.parseLong(numStr);
		} catch (NumberFormatException e) {
			throw new IllegalArgumentException("Número JSON fora do intervalo: " + numStr, e);
		}
	}

	private void skipWhitespace() {
		while (pos < length) {
			char ch = input.charAt(pos);
			if (ch == ' ' || ch == '\t' || ch == '\r' || ch == '\n') {
				pos++;
			} else {
				break;
			}
		}
	}

	private boolean peek(char expected) {
		return pos < length && input.charAt(pos) == expected;
	}

	private void expect(char expected) {
		if (pos >= length || input.charAt(pos) != expected) {
			throw new IllegalArgumentException("Esperado '" + expected + "' na posição " + pos);
		}
		pos++;
	}
}
