package com.aionemu.loginserver.service;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetSocketAddress;
import java.nio.charset.StandardCharsets;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.Executors;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.loginserver.configs.Config;
import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpServer;

/**
 * Lightweight HWID / Machine-ID Telemetry Receiver for LoginServer.
 * <p>
 * Receives comprehensive hardware fingerprints sent by {@code version.dll} ({@code hwid_collector.h})
 * immediately before a client opens port 2106:
 * {@code machine_id} (SHA-256 composite), {@code mac}, {@code hdd_serial},
 * {@code machine_guid}, {@code smbios_uuid}, {@code cpu_sig}, {@code product_id}.
 *
 * @author Lost Academy Group
 */
public final class HardwareTelemetryServer {

	private static final Logger log = LoggerFactory.getLogger(HardwareTelemetryServer.class);
	private static final HardwareTelemetryServer INSTANCE = new HardwareTelemetryServer();
	private static final long FINGERPRINT_TTL_MS = 10L * 60L * 1000L; // 10 minutes
	private static final int MAX_BODY_BYTES = 4096;

	public record ClientFingerprint(
		String ip,
		String machineId,
		String mac,
		String hddSerial,
		String machineGuid,
		String smbiosUuid,
		String cpuSig,
		String productId,
		long receivedAtMs
	) {
		public boolean isExpired(long nowMs) {
			return (nowMs - receivedAtMs) > FINGERPRINT_TTL_MS;
		}
	}

	private final Map<String, ClientFingerprint> byIp = new ConcurrentHashMap<>();
	private HttpServer server;

	private HardwareTelemetryServer() {
	}

	public static HardwareTelemetryServer getInstance() {
		return INSTANCE;
	}

	public synchronized void start() {
		if (!Config.HWID_TELEMETRY_ENABLE || server != null) {
			return;
		}
		int port = Config.HWID_TELEMETRY_PORT;
		try {
			server = HttpServer.create(new InetSocketAddress("0.0.0.0", port), 0);
			server.setExecutor(Executors.newFixedThreadPool(2));
			server.createContext("/hwid/report", this::handleReport);
			server.start();
			log.info("[HWID-Telemetry] Listening on 0.0.0.0:{} (auto-create limit: {}/day per IP/MAC/HDD/MachineID)",
				port, Config.AUTO_CREATE_MAX_PER_DAY);
		} catch (IOException e) {
			log.error("[HWID-Telemetry] Failed to bind port {}: {}", port, e.getMessage());
		}
	}

	public synchronized void stop() {
		if (server != null) {
			server.stop(0);
			server = null;
			log.info("[HWID-Telemetry] Stopped.");
		}
	}

	public ClientFingerprint getLatestForIp(String ip) {
		if (ip == null || ip.isEmpty()) {
			return null;
		}
		long now = System.currentTimeMillis();
		ClientFingerprint fp = byIp.get(ip);
		if (fp != null && !fp.isExpired(now)) {
			return fp;
		}
		if (fp != null) {
			byIp.remove(ip, fp);
		}
		return null;
	}

	public void registerForTest(ClientFingerprint fp) {
		if (fp != null && fp.ip() != null) {
			byIp.put(fp.ip(), fp);
		}
	}

	private void handleReport(HttpExchange exchange) throws IOException {
		try {
			if (!"POST".equalsIgnoreCase(exchange.getRequestMethod())) {
				sendReply(exchange, 405, "{\"ok\":false}");
				return;
			}
			String token = exchange.getRequestHeaders().getFirst("X-Token");
			if (token == null || !token.equals(Config.CLIENT_SECURITY_TOKEN)) {
				sendReply(exchange, 403, "{\"ok\":false}");
				return;
			}
			byte[] raw;
			try (InputStream is = exchange.getRequestBody()) {
				raw = is.readNBytes(MAX_BODY_BYTES);
			}
			String json = new String(raw, StandardCharsets.UTF_8);
			String ip = exchange.getRemoteAddress() != null && exchange.getRemoteAddress().getAddress() != null
				? exchange.getRemoteAddress().getAddress().getHostAddress()
				: "";

			String machineId = extractJsonString(json, "machine_id", 128);
			String mac = normalizeMac(extractJsonString(json, "mac", 64));
			String hddSerial = extractJsonString(json, "hdd_serial", 128);
			String machineGuid = extractJsonString(json, "machine_guid", 128);
			String smbiosUuid = extractJsonString(json, "smbios_uuid", 128);
			String cpuSig = extractJsonString(json, "cpu_sig", 128);
			String productId = extractJsonString(json, "product_id", 128);

			ClientFingerprint fp = new ClientFingerprint(
				ip, machineId, mac, hddSerial, machineGuid, smbiosUuid, cpuSig, productId, System.currentTimeMillis()
			);
			byIp.put(ip, fp);
			// Cleanup stale entries opportunistically
			if (byIp.size() > 2048) {
				long now = System.currentTimeMillis();
				byIp.entrySet().removeIf(e -> e.getValue().isExpired(now));
			}
			sendReply(exchange, 200, "{\"ok\":true}");
		} catch (Exception e) {
			log.warn("[HWID-Telemetry] Failed processing client report: {}", e.getMessage());
			sendReply(exchange, 400, "{\"ok\":false}");
		}
	}

	private static void sendReply(HttpExchange exchange, int code, String body) throws IOException {
		byte[] bytes = body.getBytes(StandardCharsets.UTF_8);
		exchange.getResponseHeaders().set("Content-Type", "application/json");
		exchange.sendResponseHeaders(code, bytes.length);
		try (OutputStream os = exchange.getResponseBody()) {
			os.write(bytes);
		}
	}

	private static String extractJsonString(String json, String key, int maxLen) {
		Pattern p = Pattern.compile("\"" + Pattern.quote(key) + "\"\\s*:\\s*\"([^\"]*)\"");
		Matcher m = p.matcher(json);
		if (!m.find()) {
			return "";
		}
		String val = m.group(1).trim();
		return val.length() > maxLen ? val.substring(0, maxLen) : val;
	}

	public static String normalizeMac(String mac) {
		if (mac == null) {
			return "";
		}
		return mac.trim().toUpperCase().replace(':', '-');
	}
}
