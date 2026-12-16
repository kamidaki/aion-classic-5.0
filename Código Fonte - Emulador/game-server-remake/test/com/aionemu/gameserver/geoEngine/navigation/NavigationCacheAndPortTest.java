package com.aionemu.gameserver.geoEngine.navigation;

import static org.junit.jupiter.api.Assertions.*;

import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.Properties;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.Executor;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicLong;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import com.aionemu.commons.configuration.ConfigurableProcessor;
import com.aionemu.gameserver.configs.main.GeoDataConfig;
import com.aionemu.gameserver.geoEngine.navigation.model.Graph;
import com.aionemu.gameserver.geoEngine.navigation.model.NavigationCodec;
import com.aionemu.gameserver.geoEngine.navigation.model.NavigationModel;
import com.aionemu.gameserver.geoEngine.navigation.search.EdgeObstacles;
import com.aionemu.gameserver.geoEngine.navigation.search.LinkWalk;
import com.aionemu.gameserver.geoEngine.navigation.search.PathSearch;
import com.aionemu.gameserver.geoEngine.navigation.search.SearchResult;

/**
 * Verification suite for the ported BANV v2 navigation system in Aion Classic 5.0:
 * lazy loading, single-flight deduplication, preload grace pin, idle eviction, LRU cap,
 * dynamic blocked-node invalidation, FFM zero-copy decoding, pathfinding, config binding,
 * and complete removal of legacy Navmesh/Eleanor/NativePath classes.
 *
 * @author Lost Academy Group
 */
public class NavigationCacheAndPortTest {

	private static LoadedNavigation emptyLoadedNavigation() {
		Graph graph = Graph.build(new NavigationModel(1, List.of()), (x, y) -> Float.NaN);
		return new LoadedNavigation(graph, Map.of());
	}

	private static BlockedNodes dummyBlocked(int worldId, Map<String, int[]> masks) {
		return new BlockedNodes(masks != null ? masks : Map.of(), (t, id, inst) -> false, inst -> true);
	}

	@Test
	void legacyNavmeshEleanorAndNativePathClassesAreCompletelyRemoved() {
		for (String legacyClass : List.of(
			"com.lostacademy.nav.NavService",
			"com.lostacademy.nav.NavData",
			"com.lostacademy.nativepath.PathDatService",
			"com.lostacademy.nativepath.NativePathConfig",
			"com.lostacademy.eleanor.EleanorService",
			"com.aionemu.gameserver.geoEngine.scene.NavGeometry"
		)) {
			assertThrows(ClassNotFoundException.class, () -> Class.forName(legacyClass),
				"Legacy class must be completely removed: " + legacyClass);
		}
		assertFalse(Files.exists(Path.of("data/nav")), "Legacy data/nav directory must be removed");
		assertFalse(Files.exists(Path.of("data/native-path")), "Legacy data/native-path directory must be removed");
	}

	@Test
	void lazyInitIndexesOnlyWithoutDecodingAndNonBlockingLookupReturnsNull(@TempDir Path tempDir) throws Exception {
		Files.writeString(tempDir.resolve("110010000.nav"), "dummy");
		Files.writeString(tempDir.resolve("210010000.nav"), "dummy");
		Files.writeString(tempDir.resolve("not_a_map.nav"), "dummy");

		AtomicInteger loadCalls = new AtomicInteger();
		AtomicLong clock = new AtomicLong(1_000_000L);
		NavigationCache cache = new NavigationCache(
			tempDir, true, () -> 15, () -> 300_000L,
			Runnable::run, clock::get,
			worldId -> {
				loadCalls.incrementAndGet();
				return emptyLoadedNavigation();
			},
			NavigationCacheAndPortTest::dummyBlocked,
			worldId -> false,
			false);

		cache.init(List.of());

		assertEquals(2, cache.getIndexedMapCount());
		assertEquals(0, cache.getCachedMapCount());
		assertEquals(0, loadCalls.get());
		assertTrue(cache.hasNavigationForWorld(110010000));
		assertTrue(cache.hasNavigationForWorld(210010000));
		assertFalse(cache.hasNavigationForWorld(999999999));
		assertNull(cache.getNavigation(110010000));
		assertEquals(0, loadCalls.get());
	}

	@Test
	void singleFlightDeduplicatesConcurrentEntersAndFailedWorldsWarnOnce(@TempDir Path tempDir) throws Exception {
		Files.writeString(tempDir.resolve("110010000.nav"), "ok");
		Files.writeString(tempDir.resolve("120010000.nav"), "corrupt");

		AtomicInteger okLoads = new AtomicInteger();
		AtomicInteger failLoads = new AtomicInteger();
		CountDownLatch gate = new CountDownLatch(1);
		CountDownLatch started = new CountDownLatch(1);
		Executor pool = Executors.newFixedThreadPool(4);
		try {
			NavigationCache cache = new NavigationCache(
				tempDir, true, () -> 15, () -> 300_000L,
				pool, System::currentTimeMillis,
				worldId -> {
					if (worldId == 120010000) {
						failLoads.incrementAndGet();
						throw new IOException("corrupted header");
					}
					okLoads.incrementAndGet();
					started.countDown();
					try {
						gate.await(5, TimeUnit.SECONDS);
					} catch (InterruptedException ignored) {
						Thread.currentThread().interrupt();
					}
					return emptyLoadedNavigation();
				},
				NavigationCacheAndPortTest::dummyBlocked,
				worldId -> true,
				false);
			cache.init(List.of());

			for (int i = 0; i < 10; i++) {
				cache.onRealPlayerEnter(110010000);
			}
			assertTrue(started.await(5, TimeUnit.SECONDS));
			gate.countDown();

			long deadline = System.currentTimeMillis() + 5_000L;
			while (cache.getNavigation(110010000) == null && System.currentTimeMillis() < deadline) {
				Thread.sleep(10L);
			}
			NavigationSnapshot snap = cache.getNavigation(110010000);
			assertNotNull(snap);
			assertEquals(1, okLoads.get());

			cache.onRealPlayerEnter(120010000);
			deadline = System.currentTimeMillis() + 5_000L;
			while (!cache.isWorldFailed(120010000) && System.currentTimeMillis() < deadline) {
				Thread.sleep(10L);
			}
			assertTrue(cache.isWorldFailed(120010000));
			assertFalse(cache.hasNavigationForWorld(120010000));
			cache.onRealPlayerEnter(120010000);
			Thread.sleep(50L);
			assertEquals(1, failLoads.get());
		} finally {
			if (pool instanceof java.util.concurrent.ExecutorService es) {
				es.shutdownNow();
			}
		}
	}

	@Test
	void gracePinIdleTimeoutLruEvictionAndBlockedInvalidationWorkCorrectly(@TempDir Path tempDir) throws Exception {
		for (int w : new int[] { 101, 102, 103, 104 }) {
			Files.writeString(tempDir.resolve(w + ".nav"), "ok");
		}
		Set<Integer> activeWorlds = ConcurrentHashMap.newKeySet();
		AtomicLong clock = new AtomicLong(1_000_000L);
		AtomicBoolean doorActive = new AtomicBoolean(true);

		NavigationCache cache = new NavigationCache(
			tempDir, true, () -> 2, () -> 300_000L,
			Runnable::run, clock::get,
			worldId -> new LoadedNavigation(
				Graph.build(new NavigationModel(1, List.of()), (x, y) -> Float.NaN),
				Map.of("6:42", new int[] { 7 })),
			(worldId, masks) -> new BlockedNodes(masks, (type, id, inst) -> type == 6 && id == 42 && doorActive.get(), inst -> true),
			activeWorlds::contains,
			false);
		cache.init(List.of());

		cache.onRealPlayerEnter(101);
		assertTrue(cache.isWorldLoaded(101));
		NavigationSnapshot snap = cache.getNavigation(101);
		assertTrue(snap.blockedNodes().forInstance(1).isBlocked(7));

		doorActive.set(false);
		cache.invalidateInstance(101, 1);
		assertFalse(snap.blockedNodes().forInstance(1).isBlocked(7), "Door state invalidation must unblock node");

		clock.addAndGet(10_000L);
		cache.cleanupIdleAndEnforceLru();
		assertTrue(cache.isWorldLoaded(101), "Preload grace pin must protect map");

		clock.addAndGet(25_000L);
		cache.cleanupIdleAndEnforceLru();
		clock.addAndGet(300_000L);
		cache.cleanupIdleAndEnforceLru();
		assertFalse(cache.isWorldLoaded(101), "Empty map past idle timeout must be evicted");

		activeWorlds.add(101);
		cache.onRealPlayerEnter(101);
		activeWorlds.add(102);
		cache.onRealPlayerEnter(102);
		cache.onRealPlayerEnter(103);
		clock.addAndGet(35_000L);
		cache.onRealPlayerLeave(103);
		clock.addAndGet(10_000L);
		cache.onRealPlayerEnter(104);
		clock.addAndGet(35_000L);
		cache.onRealPlayerLeave(104);

		cache.cleanupIdleAndEnforceLru();
		assertTrue(cache.isWorldLoaded(101));
		assertTrue(cache.isWorldLoaded(102));
		assertFalse(cache.isWorldLoaded(103));
		assertFalse(cache.isWorldLoaded(104));

		cache.shutdown();
		assertEquals(0, cache.getCachedMapCount());
	}

	@Test
	void geodataPropertiesBindCleanlyAndRealClassic50BanvFilesLoadAndPathfind() throws Exception {
		Properties props = new Properties();
		try (InputStream in = Files.newInputStream(Path.of("config/main/geodata.properties"))) {
			props.load(in);
		}
		Set<String> unused = ConfigurableProcessor.process(props, GeoDataConfig.class);
		assertTrue(unused.isEmpty(), "Unbound geodata.properties keys: " + unused);
		assertTrue(GeoDataConfig.NAVIGATION_ENABLE);
		assertEquals("data/navigation", GeoDataConfig.NAVIGATION_DIRECTORY);
		assertTrue(GeoDataConfig.NAVIGATION_LAZY_ENABLE);
		assertEquals(30, GeoDataConfig.NAVIGATION_CACHE_MAX_MAPS);
		assertEquals(300, GeoDataConfig.NAVIGATION_CACHE_IDLE_UNLOAD_SECONDS);

		Path navDir = Path.of("data/navigation");
		assertTrue(Files.isDirectory(navDir), "data/navigation directory must exist");
		List<Path> navFiles;
		try (var stream = Files.list(navDir)) {
			navFiles = stream.filter(p -> p.toString().endsWith(".nav")).sorted().toList();
		}
		assertFalse(navFiles.isEmpty(), "At least one regenerated Classic 5.0 BANV v2 .nav file must exist");

		// Pick the first real .nav file (e.g. 110010000.nav on GF/RK or 210080000.nav on BR)
		Path sampleNav = navFiles.get(0);
		int mapId = Integer.parseInt(sampleNav.getFileName().toString().replace(".nav", ""));
		LoadedNavigation viaFfm = NavigationLoader.load(sampleNav, (x, y) -> 100f);
		LoadedNavigation viaBuf = NavigationCodec.decode(ByteBuffer.wrap(Files.readAllBytes(sampleNav)), (x, y) -> 100f);

		assertNotNull(viaFfm.graph());
		assertNotNull(viaBuf.graph());
		assertEquals(viaBuf.blockedNodes().size(), viaFfm.blockedNodes().size());

		// Find two connected nodes in the loaded graph and verify LinkWalk + PathSearch succeed!
		Graph graph = viaFfm.graph();
		float[] p0 = new float[3];
		float[] p1 = new float[3];
		boolean foundPair = false;
		for (int id = 0; id < 50_000 && !foundPair; id++) {
			try {
				graph.writePosition(id, p0);
			} catch (IndexOutOfBoundsException e) {
				break;
			}
			if (!Float.isFinite(p0[2])) continue;
			int cur = id;
			int steps = 0;
			for (int step = 0; step < 6; step++) {
				int nxt = graph.neighbour(cur, 0);
				if (nxt < 0) break;
				cur = nxt;
				steps++;
			}
			if (steps >= 3) {
				graph.writePosition(cur, p1);
				if (Float.isFinite(p1[2])) {
					foundPair = true;
				}
			}
		}
		assertTrue(foundPair, "Expected connected walkable nodes in Classic 5.0 .nav map " + mapId);

		EdgeObstacles noObstacles = new EdgeObstacles() {
			@Override public boolean blocked(int node) { return false; }
			@Override public boolean creatureAt(float[] point) { return false; }
		};
		assertTrue(LinkWalk.isWalkable(graph, noObstacles, p0, p1), "LinkWalk must succeed across connected nodes in map " + mapId);
		SearchResult result = PathSearch.findRoute(graph, mapId, p0, p1, 0, noObstacles, (from, to) -> true);
		assertNotNull(result.points(), "PathSearch must return a valid route in map " + mapId);
		assertTrue(result.points().length >= 2, "Route must contain start and goal waypoints");
	}
}
