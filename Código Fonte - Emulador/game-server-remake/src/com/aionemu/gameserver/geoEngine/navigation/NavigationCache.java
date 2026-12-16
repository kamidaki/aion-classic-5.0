package com.aionemu.gameserver.geoEngine.navigation;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collection;
import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.Executor;
import java.util.concurrent.ScheduledFuture;
import java.util.concurrent.Semaphore;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.function.BiFunction;
import java.util.function.IntPredicate;
import java.util.function.IntSupplier;
import java.util.function.LongSupplier;
import java.util.stream.Stream;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.geoEngine.models.GeoMap;
import com.aionemu.gameserver.utils.ThreadPoolManager;

/**
 * Demand-driven lazy loader and bounded LRU cache for BANV v2 {@code <mapId>.nav} graphs.
 *
 * <p>Design invariants:
 * <ul>
 *   <li>Hot-path lookups ({@link #getNavigation(int)}) are strictly lock-free, allocation-free, and non-blocking.</li>
 *   <li>Loading is triggered exclusively by real-player presence ({@link #onRealPlayerEnter(int)}), never by bots or NPC ticks.</li>
 *   <li>Single-flight deduplication and a bounded decode semaphore prevent concurrent decode storms.</li>
 *   <li>Active maps (with real players or inside the preload grace window) are never evicted, even if cache size exceeds the soft cap.</li>
 *   <li>Empty maps are evicted after {@code idleUnloadMs} or oldest-empty-first under LRU pressure, without ever invoking {@code System.gc()}.</li>
 * </ul>
 *
 * @author Lost Academy Group
 */
public final class NavigationCache {

	private static final Logger log = LoggerFactory.getLogger(NavigationCache.class);
	private static final String FILE_EXTENSION = ".nav";
	private static final long CLEANUP_INTERVAL_MS = 60_000L;
	static final long PRELOAD_GRACE_MS = 30_000L;
	private static final int MAX_CONCURRENT_DECODES = 2;

	@FunctionalInterface
	public interface NavigationMapLoader {
		LoadedNavigation load(int worldId) throws IOException;
	}

	private static final class CachedEntry {
		final NavigationSnapshot snapshot;
		volatile long pinnedUntilMs;
		volatile long emptySinceMs;

		CachedEntry(NavigationSnapshot snapshot, long pinnedUntilMs, long emptySinceMs) {
			this.snapshot = snapshot;
			this.pinnedUntilMs = pinnedUntilMs;
			this.emptySinceMs = emptySinceMs;
		}
	}

	private final Path navDir;
	private final boolean lazyEnable;
	private final IntSupplier maxCachedMaps;
	private final LongSupplier idleUnloadMs;
	private final Executor asyncExecutor;
	private final LongSupplier clock;
	private final NavigationMapLoader loader;
	private final BiFunction<Integer, Map<String, int[]>, BlockedNodes> blockedFactory;
	private final IntPredicate worldHasRealPlayers;
	private final boolean startScheduler;

	private final Map<Integer, GeoMap> geoMapsById = new ConcurrentHashMap<>();
	private final Set<Integer> availableWorlds = ConcurrentHashMap.newKeySet();
	private final Set<Integer> failedWorlds = ConcurrentHashMap.newKeySet();
	private final Set<Integer> loadingWorlds = ConcurrentHashMap.newKeySet();
	private final ConcurrentHashMap<Integer, CachedEntry> cache = new ConcurrentHashMap<>();
	private final Semaphore decodePermits = new Semaphore(MAX_CONCURRENT_DECODES);
	private final AtomicBoolean shuttingDown = new AtomicBoolean(false);
	private volatile ScheduledFuture<?> cleanupTask;

	public NavigationCache(Path navDir, boolean lazyEnable, IntSupplier maxCachedMaps, LongSupplier idleUnloadMs,
		BiFunction<Integer, Map<String, int[]>, BlockedNodes> blockedFactory, IntPredicate worldHasRealPlayers) {
		this(navDir, lazyEnable, maxCachedMaps, idleUnloadMs,
			task -> ThreadPoolManager.getInstance().executeLongRunning(task),
			System::currentTimeMillis,
			null,
			blockedFactory,
			worldHasRealPlayers,
			true);
	}

	/**
	 * Package/public constructor with injectable seams for deterministic unit tests.
	 */
	public NavigationCache(Path navDir, boolean lazyEnable, IntSupplier maxCachedMaps, LongSupplier idleUnloadMs,
		Executor asyncExecutor, LongSupplier clock, NavigationMapLoader customLoader,
		BiFunction<Integer, Map<String, int[]>, BlockedNodes> blockedFactory,
		IntPredicate worldHasRealPlayers, boolean startScheduler) {
		this.navDir = navDir;
		this.lazyEnable = lazyEnable;
		this.maxCachedMaps = maxCachedMaps;
		this.idleUnloadMs = idleUnloadMs;
		this.asyncExecutor = asyncExecutor;
		this.clock = clock;
		this.loader = customLoader != null ? customLoader : this::loadFromDisk;
		this.blockedFactory = blockedFactory;
		this.worldHasRealPlayers = worldHasRealPlayers;
		this.startScheduler = startScheduler;
	}

	public void init(Collection<GeoMap> maps) {
		geoMapsById.clear();
		if (maps != null) {
			for (GeoMap map : maps) {
				if (map != null) {
					geoMapsById.put(map.getMapId(), map);
				}
			}
		}
		if (!lazyEnable) {
			if (maps != null && !maps.isEmpty()) {
				Map<Integer, LoadedNavigation> loadedMaps = NavigationLoader.loadMaps(maps, navDir);
				long now = clock.getAsLong();
				loadedMaps.forEach((worldId, loaded) -> {
					if (loaded != null && loaded.graph() != null) {
						BlockedNodes blocked = blockedFactory.apply(worldId, loaded.blockedNodes());
						cache.put(worldId, new CachedEntry(new NavigationSnapshot(loaded.graph(), blocked), now, 0L));
						availableWorlds.add(worldId);
					}
				});
			}
			return;
		}

		long start = clock.getAsLong();
		if (navDir == null || !Files.isDirectory(navDir)) {
			log.warn("Navigation directory {} does not exist, no lazy navigation maps indexed", navDir);
			return;
		}
		try (Stream<Path> files = Files.list(navDir)) {
			files.forEach(file -> {
				if (!Files.isRegularFile(file)) {
					return;
				}
				String fileName = file.getFileName().toString();
				if (!fileName.endsWith(FILE_EXTENSION)) {
					return;
				}
				String stem = fileName.substring(0, fileName.length() - FILE_EXTENSION.length());
				try {
					int worldId = Integer.parseInt(stem);
					if (geoMapsById.isEmpty() || geoMapsById.containsKey(worldId)) {
						availableWorlds.add(worldId);
					}
				} catch (NumberFormatException ignored) {
				}
			});
		} catch (IOException e) {
			log.warn("Failed to index navigation directory {}: {}", navDir, e.toString());
			return;
		}

		if (startScheduler) {
			cleanupTask = ThreadPoolManager.getInstance().scheduleAtFixedRate(
				this::cleanupIdleAndEnforceLru, CLEANUP_INTERVAL_MS, CLEANUP_INTERVAL_MS);
		}
		log.info("Indexed {} lazy navigation maps from {} in {} ms (maxCachedMaps={}, idleUnloadSeconds={})",
			availableWorlds.size(), navDir, Math.max(0L, clock.getAsLong() - start),
			Math.max(1, maxCachedMaps.getAsInt()), Math.max(1L, idleUnloadMs.getAsLong()) / 1000L);
	}

	private LoadedNavigation loadFromDisk(int worldId) throws IOException {
		GeoMap map = geoMapsById.get(worldId);
		if (map == null) {
			Path file = navDir.resolve(worldId + FILE_EXTENSION);
			return NavigationLoader.load(file, (x, y) -> Float.NaN);
		}
		return NavigationLoader.loadMap(map, navDir);
	}

	/**
	 * Whether the world has a valid navigation file indexed (lazy mode) or loaded (eager mode).
	 */
	public boolean hasNavigationForWorld(int worldId) {
		if (lazyEnable) {
			return availableWorlds.contains(worldId) && !failedWorlds.contains(worldId);
		}
		return cache.containsKey(worldId);
	}

	/**
	 * Lock-free, non-blocking snapshot lookup for hot NPC/AI movement ticks.
	 * Returns null if navigation is disabled, unavailable, or still loading asynchronously.
	 */
	public NavigationSnapshot getNavigation(int worldId) {
		CachedEntry entry = cache.get(worldId);
		return entry != null ? entry.snapshot : null;
	}

	/**
	 * Triggers asynchronous single-flight loading for a real player entering {@code worldId}, or refreshes its grace pin if already loaded.
	 */
	public void onRealPlayerEnter(int worldId) {
		if (!lazyEnable || shuttingDown.get() || !hasNavigationForWorld(worldId)) {
			return;
		}
		long now = clock.getAsLong();
		long pinUntil = now + PRELOAD_GRACE_MS;
		boolean[] hit = {false};
		cache.computeIfPresent(worldId, (id, entry) -> {
			if (pinUntil > entry.pinnedUntilMs) {
				entry.pinnedUntilMs = pinUntil;
			}
			entry.emptySinceMs = 0L;
			hit[0] = true;
			return entry;
		});
		if (hit[0]) {
			return;
		}
		if (!loadingWorlds.add(worldId)) {
			return;
		}
		try {
			asyncExecutor.execute(() -> loadAsync(worldId));
		} catch (RuntimeException e) {
			loadingWorlds.remove(worldId);
			if (!shuttingDown.get()) {
				log.warn("Failed to schedule lazy navigation load for map {}: {}", worldId, e.toString());
			}
		}
	}

	private void loadAsync(int worldId) {
		boolean permitAcquired = false;
		try {
			if (shuttingDown.get() || cache.containsKey(worldId) || failedWorlds.contains(worldId)) {
				return;
			}
			decodePermits.acquire();
			permitAcquired = true;
			if (shuttingDown.get() || cache.containsKey(worldId) || failedWorlds.contains(worldId)) {
				return;
			}
			long startMs = clock.getAsLong();
			LoadedNavigation loaded = loader.load(worldId);
			if (loaded == null || loaded.graph() == null) {
				markFailed(worldId, "decoded null navigation graph");
				return;
			}
			BlockedNodes blocked = blockedFactory.apply(worldId, loaded.blockedNodes());
			NavigationSnapshot snapshot = new NavigationSnapshot(loaded.graph(), blocked);
			long finishedMs = clock.getAsLong();
			if (!shuttingDown.get()) {
				cache.put(worldId, new CachedEntry(snapshot, finishedMs + PRELOAD_GRACE_MS, 0L));
				log.info("Lazy-loaded navigation for map {} in {} ms (cachedMaps={})",
					worldId, Math.max(0L, finishedMs - startMs), cache.size());
				enforceLruCap(finishedMs);
			}
		} catch (InterruptedException ie) {
			Thread.currentThread().interrupt();
		} catch (Exception e) {
			markFailed(worldId, e.toString());
		} finally {
			if (permitAcquired) {
				decodePermits.release();
			}
			loadingWorlds.remove(worldId);
		}
	}

	private void markFailed(int worldId, String reason) {
		availableWorlds.remove(worldId);
		if (failedWorlds.add(worldId)) {
			log.warn("Lazy navigation file for map {} could not be loaded and was disabled: {}", worldId, reason);
		}
	}

	/**
	 * Marks a cached map as empty when the last real player leaves it.
	 */
	public void onRealPlayerLeave(int worldId) {
		if (!lazyEnable || shuttingDown.get()) {
			return;
		}
		long now = clock.getAsLong();
		cache.computeIfPresent(worldId, (id, entry) -> {
			if (!worldHasRealPlayers.test(id) && entry.emptySinceMs == 0L) {
				entry.emptySinceMs = now;
			}
			return entry;
		});
	}

	/**
	 * Periodic cleanup pass: self-heals empty timestamps, evicts maps empty past {@code idleUnloadMs},
	 * and trims excess empty maps oldest-empty-first under LRU pressure while never evicting active maps.
	 */
	public void cleanupIdleAndEnforceLru() {
		if (!lazyEnable || shuttingDown.get()) {
			return;
		}
		long now = clock.getAsLong();
		long unloadMs = Math.max(1L, idleUnloadMs.getAsLong());
		for (Integer worldId : cache.keySet()) {
			cache.computeIfPresent(worldId, (id, entry) -> {
				if (worldHasRealPlayers.test(id) || now < entry.pinnedUntilMs) {
					entry.emptySinceMs = 0L;
					return entry;
				}
				if (entry.emptySinceMs == 0L) {
					entry.emptySinceMs = now;
					return entry;
				}
				if (now - entry.emptySinceMs >= unloadMs) {
					log.info("Evicted idle navigation for map {} after {}s empty (remaining={})",
						id, (now - entry.emptySinceMs) / 1000L, Math.max(0, cache.size() - 1));
					return null;
				}
				return entry;
			});
		}
		enforceLruCap(now);
	}

	private void enforceLruCap(long now) {
		int cap = Math.max(1, maxCachedMaps.getAsInt());
		if (cache.size() <= cap) {
			return;
		}
		List<Map.Entry<Integer, Long>> candidates = new ArrayList<>();
		for (Map.Entry<Integer, CachedEntry> e : cache.entrySet()) {
			int id = e.getKey();
			CachedEntry entry = e.getValue();
			if (entry == null || worldHasRealPlayers.test(id) || now < entry.pinnedUntilMs) {
				continue;
			}
			long emptySince = entry.emptySinceMs > 0L ? entry.emptySinceMs : now;
			candidates.add(Map.entry(id, emptySince));
		}
		if (candidates.isEmpty()) {
			return;
		}
		candidates.sort(Comparator.comparingLong(Map.Entry::getValue));
		for (Map.Entry<Integer, Long> candidate : candidates) {
			if (cache.size() <= cap) {
				break;
			}
			int id = candidate.getKey();
			cache.computeIfPresent(id, (k, entry) -> {
				if (cache.size() <= cap || worldHasRealPlayers.test(k) || now < entry.pinnedUntilMs) {
					return entry;
				}
				log.info("LRU-evicted empty navigation for map {} (cap={}, remaining={})",
					k, cap, Math.max(0, cache.size() - 1));
				return null;
			});
		}
	}

	public void invalidateInstance(int worldId, int instanceId) {
		NavigationSnapshot snapshot = getNavigation(worldId);
		if (snapshot != null && snapshot.blockedNodes() != null) {
			snapshot.blockedNodes().invalidateInstance(instanceId);
		}
	}

	public void removeInstance(int worldId, int instanceId) {
		NavigationSnapshot snapshot = getNavigation(worldId);
		if (snapshot != null && snapshot.blockedNodes() != null) {
			snapshot.blockedNodes().removeInstance(instanceId);
		}
		onRealPlayerLeave(worldId);
	}

	public void invalidateAll() {
		for (CachedEntry entry : cache.values()) {
			if (entry.snapshot.blockedNodes() != null) {
				entry.snapshot.blockedNodes().invalidate();
			}
		}
	}

	public void shutdown() {
		shuttingDown.set(true);
		ScheduledFuture<?> task = cleanupTask;
		cleanupTask = null;
		if (task != null) {
			task.cancel(false);
		}
		cache.clear();
		loadingWorlds.clear();
	}

	public int getCachedMapCount() {
		return cache.size();
	}

	public int getIndexedMapCount() {
		return availableWorlds.size();
	}

	public boolean isWorldLoaded(int worldId) {
		return cache.containsKey(worldId);
	}

	public boolean isWorldFailed(int worldId) {
		return failedWorlds.contains(worldId);
	}
}
