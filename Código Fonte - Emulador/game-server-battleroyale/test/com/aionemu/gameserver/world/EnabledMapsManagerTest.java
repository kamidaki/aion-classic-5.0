package com.aionemu.gameserver.world;

import static org.junit.jupiter.api.Assertions.*;

import java.io.File;
import java.io.Reader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Set;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import com.aionemu.gameserver.GameServerError;
import com.aionemu.gameserver.dataholders.loadingutils.XmlMerger;

/**
 * Unit tests for centralized map activation ({@link EnabledMapsManager}) and pre-read XML filtering ({@link XmlMerger}).
 */
class EnabledMapsManagerTest {

	private static final Path REAL_WORLD_MAPS_XML = Path.of("data/static_data/world_maps.xml");
	private static final Path REAL_GEO_DIR = Path.of("data/geo");
	private static final Path REAL_NAV_DIR = Path.of("data/nav");
	private static final Path REAL_NATIVE_PATH_DIR = Path.of("data/native-path");

	@AfterEach
	void tearDown() {
		EnabledMapsManager.getInstance().resetForTests();
	}

	@Test
	void enablesTiamarantaMesaByNameIdOrCNameAgainstRealAssets() {
		EnabledMapsManager mgr = EnabledMapsManager.getInstance();

		for (String token : new String[] { "tiamaranta_mesa", "800040000", "LDF4b", "Tiamaranta Mesa" }) {
			mgr.resetForTests();
			mgr.initialize(token, REAL_WORLD_MAPS_XML, REAL_GEO_DIR, REAL_NAV_DIR, REAL_NATIVE_PATH_DIR, true, true, true);
			assertTrue(mgr.isInitialized());
			assertEquals(Set.of(800040000), mgr.getEnabledMapIds());
			assertTrue(mgr.isMapEnabled(800040000));
			assertFalse(mgr.isMapEnabled(110010000));
			assertEquals(151, mgr.getCatalogMapCount());
			assertEquals(150, mgr.getDisabledMapIds().size());
		}
	}

	@Test
	void supportsMultipleMapsInSingleProperty(@TempDir Path tempDir) throws Exception {
		Path geoDir = Files.createDirectories(tempDir.resolve("geo"));
		Path navDir = Files.createDirectories(tempDir.resolve("nav"));
		Path nativeDir = Files.createDirectories(tempDir.resolve("native-path"));
		createDummyAssets(geoDir, navDir, nativeDir, 800040000, "ldf4b");
		createDummyAssets(geoDir, navDir, nativeDir, 110010000, "lc1");

		EnabledMapsManager mgr = EnabledMapsManager.getInstance();
		mgr.initialize("tiamaranta_mesa, sanctum", REAL_WORLD_MAPS_XML, geoDir, navDir, nativeDir, true, true, true);

		assertEquals(Set.of(800040000, 110010000), mgr.getEnabledMapIds());
		assertTrue(mgr.isMapEnabled(800040000));
		assertTrue(mgr.isMapEnabled(110010000));
		assertFalse(mgr.isMapEnabled(120010000));
	}

	@Test
	void rejectsInvalidMapIdentifierWithClearError(@TempDir Path tempDir) {
		EnabledMapsManager mgr = EnabledMapsManager.getInstance();
		GameServerError err = assertThrows(GameServerError.class, () ->
			mgr.initialize("tiamaranta_mesa, invalid_nonexistent_map_xyz", REAL_WORLD_MAPS_XML,
				tempDir, tempDir, tempDir, false, false, false));
		assertTrue(err.getMessage().contains("invalid_nonexistent_map_xyz"));
	}

	@Test
	void rejectsEmptyConfigurationWithClearError(@TempDir Path tempDir) {
		EnabledMapsManager mgr = EnabledMapsManager.getInstance();
		GameServerError err = assertThrows(GameServerError.class, () ->
			mgr.initialize("   ", REAL_WORLD_MAPS_XML, tempDir, tempDir, tempDir, false, false, false));
		assertTrue(err.getMessage().contains("gameserver.world.enabled_maps"));
	}

	@Test
	void rejectsEnabledMapWithMissingPhysicalFiles(@TempDir Path tempDir) throws Exception {
		Path geoDir = Files.createDirectories(tempDir.resolve("geo"));
		Path navDir = Files.createDirectories(tempDir.resolve("nav"));
		Path nativeDir = Files.createDirectories(tempDir.resolve("native-path"));
		Files.writeString(geoDir.resolve("models.mesh"), "mesh");
		// Intentionally omit 110010000.geo, 110010000.png, 110010000.nav, and 110010000_*/*.dat

		EnabledMapsManager mgr = EnabledMapsManager.getInstance();
		GameServerError err = assertThrows(GameServerError.class, () ->
			mgr.initialize("sanctum", REAL_WORLD_MAPS_XML, geoDir, navDir, nativeDir, true, true, true));
		String msg = err.getMessage();
		assertTrue(msg.contains("110010000.geo"), msg);
		assertTrue(msg.contains("110010000.png"), msg);
		assertTrue(msg.contains("110010000.nav"), msg);
		assertTrue(msg.contains("110010000_"), msg);
	}

	@Test
	void xmlMergerSkipsDisabledMapXmlsBeforeReadingAndHandlesEmptySingleRootDir(@TempDir Path tempDir) throws Exception {
		EnabledMapsManager mgr = EnabledMapsManager.getInstance();
		mgr.initialize("tiamaranta_mesa", REAL_WORLD_MAPS_XML, tempDir, tempDir, tempDir, false, false, false);

		Path staticDir = Files.createDirectories(tempDir.resolve("static_data"));
		Path spawnsDir = Files.createDirectories(staticDir.resolve("spawns/Npcs"));
		Path zonesDir = Files.createDirectories(staticDir.resolve("zones"));
		Path cacheDir = Files.createDirectories(tempDir.resolve("cache"));

		// Valid enabled-map spawn XML
		Files.writeString(spawnsDir.resolve("800040000_Tiamaranta_Mesa.xml"),
			"<?xml version=\"1.0\" encoding=\"UTF-8\"?><spawns><spawn_map map_id=\"800040000\"/></spawns>",
			StandardCharsets.UTF_8);

		// Intentionally invalid/corrupted XML for a DISABLED map — if XmlMerger tried to read/parse it, merge() would fail!
		Files.writeString(spawnsDir.resolve("110010000_Sanctum.xml"),
			"<<<THIS IS CORRUPTED XML THAT MUST NEVER BE OPENED OR PARSED>>>",
			StandardCharsets.UTF_8);

		// Disabled-map zone XML only -> directory yields 0 enabled files (tests empty singleRootTag handling!)
		Files.writeString(zonesDir.resolve("zones_110010000.xml"),
			"<<<THIS DISABLED ZONE XML MUST NEVER BE READ>>>",
			StandardCharsets.UTF_8);

		Path mainXml = staticDir.resolve("static_data.xml");
		Files.writeString(mainXml,
			"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"
				+ "<static_data>\n"
				+ "\t<import file=\"spawns\" singleRootTag=\"true\" />\n"
				+ "\t<import file=\"zones\" singleRootTag=\"true\" />\n"
				+ "</static_data>\n",
			StandardCharsets.UTF_8);

		File mergedFile = cacheDir.resolve("static_data.xml").toFile();
		XmlMerger.MergeResult result = new XmlMerger(mainXml.toFile(), mergedFile).merge();
		assertTrue(result.waitUntilFileIsWritten());

		String mergedContent;
		try (Reader r = result.newReader()) {
			StringBuilder sb = new StringBuilder();
			char[] buf = new char[1024];
			int n;
			while ((n = r.read(buf)) >= 0) {
				sb.append(buf, 0, n);
			}
			mergedContent = sb.toString();
		}

		assertTrue(mergedContent.contains("800040000"), "Enabled map XML must be included");
		assertFalse(mergedContent.contains("110010000"), "Disabled map XML must never be included");
		assertTrue(mergedContent.endsWith("</static_data>"), "Merged XML must remain well-formed when a singleRootTag dir has 0 enabled files");
	}

	private static void createDummyAssets(Path geoDir, Path navDir, Path nativeDir, int mapId, String cName) throws Exception {
		Files.writeString(geoDir.resolve("models.mesh"), "mesh");
		Files.writeString(geoDir.resolve(mapId + ".geo"), "geo");
		Files.writeString(geoDir.resolve(mapId + ".png"), "png");
		Files.writeString(navDir.resolve(mapId + ".nav"), "nav");
		Path mapNativeDir = Files.createDirectories(nativeDir.resolve(mapId + "_" + cName));
		Files.writeString(mapNativeDir.resolve(cName + "-path.dat"), "dat");
	}
}
