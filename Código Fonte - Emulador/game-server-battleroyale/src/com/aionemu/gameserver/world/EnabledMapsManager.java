package com.aionemu.gameserver.world;

import java.io.BufferedInputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.file.DirectoryStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.text.Normalizer;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Collectors;

import javax.xml.stream.XMLInputFactory;
import javax.xml.stream.XMLStreamConstants;
import javax.xml.stream.XMLStreamReader;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.GameServerError;
import com.aionemu.gameserver.configs.main.GeoDataConfig;
import com.aionemu.gameserver.configs.main.WorldConfig;
import com.lostacademy.nativepath.NativePathConfig;

/**
 * Centralized manager for active maps configured via {@code gameserver.world.enabled_maps} in {@code config/main/world.properties}.
 * <p>
 * Responsibilities:
 * <ul>
 *   <li>Reads the full map catalog from {@code data/static_data/world_maps.xml} without modifying or deleting disabled map definitions.</li>
 *   <li>Validates configured map identifiers (map ID, normalized English/Portuguese name, client {@code cName}, or {@link WorldMapType} name).</li>
 *   <li>Validates that all required physical map files ({@code models.mesh}, {@code .geo}, terrain {@code .png}, {@code .nav}, {@code .dat}) exist for every enabled map.</li>
 *   <li>Provides pre-read XML filename filtering so {@code XmlMerger} never opens, reads, hashes, or validates XML files belonging to disabled maps.</li>
 * </ul>
 *
 * @author Lost Academy Team
 */
public final class EnabledMapsManager {

	private static final Logger log = LoggerFactory.getLogger(EnabledMapsManager.class);

	private static final Path DEFAULT_WORLD_MAPS_XML = Path.of("data/static_data/world_maps.xml");
	private static final Path DEFAULT_GEO_DIR = Path.of("data/geo");
	private static final Path DEFAULT_NAV_DIR = Path.of("data/nav");
	private static final Path DEFAULT_NATIVE_PATH_DIR = Path.of("data/native-path");

	private static final Pattern LEADING_MAP_ID_PATTERN = Pattern.compile("^(\\d{9})(?:[_\\-.\\s].*|\\.xml)$", Pattern.CASE_INSENSITIVE);
	private static final Pattern ZONES_MAP_ID_PATTERN = Pattern.compile("^zones_(\\d{9})\\.xml$", Pattern.CASE_INSENSITIVE);
	private static final Pattern NON_ALNUM_PATTERN = Pattern.compile("[^a-z0-9]+");

	public record MapCatalogEntry(int mapId, String nameEn, String namePt, String cName, boolean instance) {

		public String displayName() {
			String primary = (nameEn != null && !nameEn.isEmpty()) ? nameEn : (namePt != null ? namePt : String.valueOf(mapId));
			if (cName != null && !cName.isEmpty()) {
				return mapId + " - " + primary + " (cName=" + cName + ")";
			}
			return mapId + " - " + primary;
		}
	}

	private volatile boolean initialized;
	private Map<Integer, MapCatalogEntry> catalog = Collections.emptyMap();
	private Set<Integer> enabledMapIds = Collections.emptySet();
	private Set<Integer> disabledMapIds = Collections.emptySet();
	private String enabledMapsSignature = "";

	private EnabledMapsManager() {
	}

	public static EnabledMapsManager getInstance() {
		return SingletonHolder.INSTANCE;
	}

	/**
	 * Initializes enabled maps from {@link WorldConfig#ENABLED_MAPS} using the server's relative data paths
	 * and validates physical assets according to {@link GeoDataConfig} and {@link NativePathConfig}.
	 */
	public synchronized void init() {
		Path navDir = (GeoDataConfig.GEO_NAV_DIR != null && !GeoDataConfig.GEO_NAV_DIR.isBlank())
			? Path.of(GeoDataConfig.GEO_NAV_DIR)
			: DEFAULT_NAV_DIR;
		Path pathDatDir = (GeoDataConfig.PATHDAT_DIR != null && !GeoDataConfig.PATHDAT_DIR.isBlank())
			? Path.of(GeoDataConfig.PATHDAT_DIR)
			: DEFAULT_NATIVE_PATH_DIR;
		boolean requirePathDat = GeoDataConfig.PATHDAT_ENABLE || NativePathConfig.NATIVE_PATH_ENABLE;

		initialize(
			WorldConfig.ENABLED_MAPS,
			DEFAULT_WORLD_MAPS_XML,
			DEFAULT_GEO_DIR,
			navDir,
			pathDatDir,
			GeoDataConfig.GEO_ENABLE,
			GeoDataConfig.GEO_NAV_ENABLE,
			requirePathDat
		);
	}

	/**
	 * Initializes and validates enabled maps against the specified catalog and physical asset directories.
	 * Package/public overload designed for both runtime boot and deterministic unit tests.
	 */
	public synchronized void initialize(
		String enabledMapsConfig,
		Path worldMapsXml,
		Path geoDir,
		Path navDir,
		Path nativePathDir,
		boolean requireGeoAssets,
		boolean requireNavAssets,
		boolean requirePathDatAssets
	) {
		Map<Integer, MapCatalogEntry> loadedCatalog = loadCatalog(worldMapsXml);
		if (loadedCatalog.isEmpty()) {
			throw new GameServerError("No maps found in world maps catalog: " + worldMapsXml);
		}

		Map<String, Integer> lookupIndex = buildLookupIndex(loadedCatalog);

		if (enabledMapsConfig == null || enabledMapsConfig.isBlank()) {
			throw new GameServerError(
				"Invalid world configuration: 'gameserver.world.enabled_maps' in config/main/world.properties is empty. "
					+ "Specify one or more valid maps (comma-separated), e.g.: gameserver.world.enabled_maps = tiamaranta_mesa");
		}

		Set<Integer> resolvedEnabled = new LinkedHashSet<>();
		List<String> invalidTokens = new ArrayList<>();

		for (String rawToken : enabledMapsConfig.split(",")) {
			String token = rawToken.trim();
			if (token.isEmpty()) {
				continue;
			}
			Integer mapId = resolveMapIdentifier(token, loadedCatalog, lookupIndex);
			if (mapId == null) {
				invalidTokens.add(token);
			} else {
				resolvedEnabled.add(mapId);
			}
		}

		if (!invalidTokens.isEmpty()) {
			throw new GameServerError(
				"Invalid map identifier(s) in config/main/world.properties (gameserver.world.enabled_maps): "
					+ String.join(", ", invalidTokens)
					+ ". Every identifier must match a map ID, name_en, name_pt, or cName defined in "
					+ worldMapsXml
					+ " (example: tiamaranta_mesa, 800040000, or ldf4b).");
		}

		if (resolvedEnabled.isEmpty()) {
			throw new GameServerError(
				"Invalid world configuration: 'gameserver.world.enabled_maps' in config/main/world.properties resolved to zero maps.");
		}

		if (requireGeoAssets || requireNavAssets || requirePathDatAssets) {
			validatePhysicalAssets(resolvedEnabled, loadedCatalog, geoDir, navDir, nativePathDir,
				requireGeoAssets, requireNavAssets, requirePathDatAssets);
		}

		Set<Integer> resolvedDisabled = new LinkedHashSet<>();
		for (Integer mapId : loadedCatalog.keySet()) {
			if (!resolvedEnabled.contains(mapId)) {
				resolvedDisabled.add(mapId);
			}
		}

		this.catalog = Collections.unmodifiableMap(loadedCatalog);
		this.enabledMapIds = Collections.unmodifiableSet(resolvedEnabled);
		this.disabledMapIds = Collections.unmodifiableSet(resolvedDisabled);
		this.enabledMapsSignature = resolvedEnabled.stream()
			.sorted()
			.map(String::valueOf)
			.collect(Collectors.joining(","));
		this.initialized = true;

		logActivationSummary();
	}

	/**
	 * Resets manager state (for isolated JUnit tests).
	 */
	public synchronized void resetForTests() {
		this.initialized = false;
		this.catalog = Collections.emptyMap();
		this.enabledMapIds = Collections.emptySet();
		this.disabledMapIds = Collections.emptySet();
		this.enabledMapsSignature = "";
	}

	public boolean isInitialized() {
		return initialized;
	}

	public boolean isMapEnabled(int worldId) {
		return !initialized || enabledMapIds.contains(worldId);
	}

	public Set<Integer> getEnabledMapIds() {
		return enabledMapIds;
	}

	public Set<Integer> getDisabledMapIds() {
		return disabledMapIds;
	}

	public int getCatalogMapCount() {
		return catalog.size();
	}

	public String getEnabledMapsSignature() {
		return enabledMapsSignature;
	}

	public MapCatalogEntry getCatalogEntry(int worldId) {
		return catalog.get(worldId);
	}

	/**
	 * Extracts the 9-digit map ID encoded in a per-map XML filename, or {@code null} if the file is global/non-map-specific.
	 * <p>
	 * Supported patterns:
	 * <ul>
	 *   <li>{@code 800040000_Tiamaranta_Mesa.xml}, {@code 800040000_Tiamaranta_Mesa_Baus.xml}, {@code 700010000.xml}</li>
	 *   <li>{@code zones_110010000.xml}</li>
	 * </ul>
	 */
	public static Integer extractMapIdFromXmlFile(File file) {
		if (file == null) {
			return null;
		}
		String fileName = file.getName();
		Matcher leading = LEADING_MAP_ID_PATTERN.matcher(fileName);
		if (leading.matches()) {
			return Integer.parseInt(leading.group(1));
		}
		Matcher zones = ZONES_MAP_ID_PATTERN.matcher(fileName);
		if (zones.matches()) {
			return Integer.parseInt(zones.group(1));
		}
		return null;
	}

	/**
	 * Pre-read filter for {@code XmlMerger}: returns {@code false} if the file belongs to a disabled map,
	 * ensuring disabled-map XMLs are never opened, read, hashed, or validated.
	 */
	public boolean shouldLoadXmlFile(File file) {
		if (!initialized) {
			return true;
		}
		Integer mapId = extractMapIdFromXmlFile(file);
		return mapId == null || enabledMapIds.contains(mapId);
	}

	private static Map<Integer, MapCatalogEntry> loadCatalog(Path worldMapsXml) {
		if (!Files.isRegularFile(worldMapsXml)) {
			throw new GameServerError("World maps catalog file not found: " + worldMapsXml);
		}
		Map<Integer, MapCatalogEntry> entries = new LinkedHashMap<>();
		XMLInputFactory factory = XMLInputFactory.newInstance();
		factory.setProperty(XMLInputFactory.SUPPORT_DTD, false);
		try (InputStream in = new BufferedInputStream(new FileInputStream(worldMapsXml.toFile()))) {
			XMLStreamReader reader = factory.createXMLStreamReader(in);
			try {
				while (reader.hasNext()) {
					if (reader.next() == XMLStreamConstants.START_ELEMENT && "map".equals(reader.getLocalName())) {
						String idAttr = reader.getAttributeValue(null, "id");
						if (idAttr == null || idAttr.isBlank()) {
							continue;
						}
						int id = Integer.parseInt(idAttr.trim());
						String nameEn = reader.getAttributeValue(null, "name_en");
						String namePt = reader.getAttributeValue(null, "name_pt");
						if ((nameEn == null || nameEn.isBlank()) && reader.getAttributeValue(null, "name") != null) {
							nameEn = reader.getAttributeValue(null, "name");
						}
						String cName = reader.getAttributeValue(null, "cName");
						boolean instance = Boolean.parseBoolean(reader.getAttributeValue(null, "instance"));
						entries.put(id, new MapCatalogEntry(id, nameEn == null ? "" : nameEn, namePt == null ? "" : namePt,
							cName == null ? "" : cName, instance));
					}
				}
			} finally {
				reader.close();
			}
		} catch (Exception e) {
			throw new GameServerError("Failed to read world maps catalog from " + worldMapsXml, e);
		}
		return entries;
	}

	private static Map<String, Integer> buildLookupIndex(Map<Integer, MapCatalogEntry> catalog) {
		Map<String, Integer> index = new LinkedHashMap<>();
		for (MapCatalogEntry entry : catalog.values()) {
			index.putIfAbsent(String.valueOf(entry.mapId()), entry.mapId());
			registerKey(index, entry.nameEn(), entry.mapId());
			registerKey(index, entry.cName(), entry.mapId());
			WorldMapType enumType = WorldMapType.getWorld(entry.mapId());
			if (enumType != null) {
				registerKey(index, enumType.name(), entry.mapId());
			}
			registerKey(index, entry.namePt(), entry.mapId());
		}
		return index;
	}

	private static void registerKey(Map<String, Integer> index, String raw, int mapId) {
		String normalized = normalizeIdentifier(raw);
		if (!normalized.isEmpty()) {
			index.putIfAbsent(normalized, mapId);
		}
	}

	private static Integer resolveMapIdentifier(String token, Map<Integer, MapCatalogEntry> catalog, Map<String, Integer> lookupIndex) {
		try {
			int numericId = Integer.parseInt(token);
			return catalog.containsKey(numericId) ? numericId : null;
		} catch (NumberFormatException ignored) {
			// Fall through to normalized name/cName lookup
		}
		String normalized = normalizeIdentifier(token);
		return normalized.isEmpty() ? null : lookupIndex.get(normalized);
	}

	public static String normalizeIdentifier(String raw) {
		if (raw == null || raw.isBlank()) {
			return "";
		}
		String stripped = Normalizer.normalize(raw, Normalizer.Form.NFD).replaceAll("\\p{M}+", "");
		String lower = stripped.toLowerCase(Locale.ROOT).trim();
		String underscored = NON_ALNUM_PATTERN.matcher(lower).replaceAll("_");
		return underscored.replaceAll("^_+|_+$", "");
	}

	private static void validatePhysicalAssets(
		Set<Integer> enabledIds,
		Map<Integer, MapCatalogEntry> catalog,
		Path geoDir,
		Path navDir,
		Path nativePathDir,
		boolean requireGeo,
		boolean requireNav,
		boolean requirePathDat
	) {
		List<String> missingAssets = new ArrayList<>();

		if (requireGeo) {
			Path sharedMeshes = geoDir.resolve("models.mesh");
			if (!Files.isRegularFile(sharedMeshes)) {
				missingAssets.add("Shared geo meshes file missing: " + sharedMeshes);
			}
		}

		for (int mapId : enabledIds) {
			MapCatalogEntry entry = catalog.get(mapId);
			String label = entry != null ? entry.displayName() : String.valueOf(mapId);

			if (requireGeo) {
				Path geoFile = geoDir.resolve(mapId + ".geo");
				if (!Files.isRegularFile(geoFile)) {
					missingAssets.add("[" + label + "] Missing required .geo file: " + geoFile);
				}
				if (entry != null && !entry.instance() && !hasTerrainHeightmapPng(geoDir, mapId)) {
					missingAssets.add("[" + label + "] Missing required terrain heightmap .png in " + geoDir + " (expected " + mapId + ".png)");
				}
			}

			if (requireNav) {
				Path navFile = navDir.resolve(mapId + ".nav");
				if (!Files.isRegularFile(navFile)) {
					missingAssets.add("[" + label + "] Missing required .nav file: " + navFile);
				}
			}

			if (requirePathDat) {
				if (!hasNativePathDat(nativePathDir, mapId)) {
					missingAssets.add("[" + label + "] Missing required native-path .dat file under "
						+ nativePathDir + File.separator + mapId + "_*/*.dat");
				}
			}
		}

		if (!missingAssets.isEmpty()) {
			throw new GameServerError(
				"Cannot initialize GameServer Battle Royale because enabled map(s) are missing required physical files:\n - "
					+ String.join("\n - ", missingAssets)
					+ "\nAdd the missing .geo/.png/.nav/.dat files for the enabled map(s) or update gameserver.world.enabled_maps in config/main/world.properties.");
		}
	}

	private static boolean hasTerrainHeightmapPng(Path geoDir, int mapId) {
		if (!Files.isDirectory(geoDir)) {
			return false;
		}
		String idStr = String.valueOf(mapId);
		try (DirectoryStream<Path> stream = Files.newDirectoryStream(geoDir, "*.png")) {
			for (Path path : stream) {
				if (!Files.isRegularFile(path)) {
					continue;
				}
				String fileName = path.getFileName().toString();
				String lower = fileName.toLowerCase(Locale.ROOT);
				if (lower.endsWith("_materials.png")) {
					continue;
				}
				String base = fileName.substring(0, fileName.length() - 4);
				for (String token : base.split(",")) {
					if (token.trim().equals(idStr)) {
						return true;
					}
				}
			}
		} catch (IOException e) {
			return false;
		}
		return false;
	}

	private static boolean hasNativePathDat(Path nativePathDir, int mapId) {
		if (!Files.isDirectory(nativePathDir)) {
			return false;
		}
		String prefix = mapId + "_";
		String exact = String.valueOf(mapId);
		try (DirectoryStream<Path> dirs = Files.newDirectoryStream(nativePathDir)) {
			for (Path subDir : dirs) {
				if (!Files.isDirectory(subDir)) {
					continue;
				}
				String name = subDir.getFileName().toString();
				if (!name.startsWith(prefix) && !name.equals(exact)) {
					continue;
				}
				try (DirectoryStream<Path> dats = Files.newDirectoryStream(subDir, "*.dat")) {
					for (Path dat : dats) {
						if (Files.isRegularFile(dat)) {
							return true;
						}
					}
				}
			}
		} catch (IOException e) {
			return false;
		}
		return false;
	}

	private void logActivationSummary() {
		String enabledSummary = enabledMapIds.stream()
			.map(id -> catalog.get(id).displayName())
			.collect(Collectors.joining(", "));
		log.info("Centralized map activation (gameserver.world.enabled_maps): {} enabled, {} disabled/ignored.",
			enabledMapIds.size(), disabledMapIds.size());
		log.info("Enabled map(s): {}", enabledSummary);

		if (!disabledMapIds.isEmpty()) {
			int previewLimit = 10;
			String preview = disabledMapIds.stream()
				.limit(previewLimit)
				.map(id -> {
					MapCatalogEntry e = catalog.get(id);
					return e.mapId() + " (" + (e.nameEn().isEmpty() ? e.namePt() : e.nameEn()) + ")";
				})
				.collect(Collectors.joining(", "));
			String suffix = disabledMapIds.size() > previewLimit
				? ", ... (+" + (disabledMapIds.size() - previewLimit) + " more)"
				: "";
			log.info("Ignored/disabled map(s) [{} total, not loaded]: {}{}", disabledMapIds.size(), preview, suffix);
			if (log.isDebugEnabled()) {
				String allDisabled = disabledMapIds.stream()
					.map(id -> catalog.get(id).displayName())
					.collect(Collectors.joining(", "));
				log.debug("Full disabled map list: {}", allDisabled);
			}
		}
	}

	private static final class SingletonHolder {
		static final EnabledMapsManager INSTANCE = new EnabledMapsManager();
	}
}
