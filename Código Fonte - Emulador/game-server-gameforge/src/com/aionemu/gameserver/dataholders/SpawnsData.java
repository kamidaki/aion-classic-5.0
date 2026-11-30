package com.aionemu.gameserver.dataholders;

import java.io.File;
import java.io.IOException;
import java.nio.file.*;
import java.nio.file.attribute.BasicFileAttributes;
import java.util.*;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicReference;
import java.util.stream.Collectors;
import java.util.stream.Stream;

import javax.xml.bind.Unmarshaller;
import javax.xml.bind.annotation.*;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.gameobjects.Gatherable;
import com.aionemu.gameserver.model.gameobjects.VisibleObject;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.templates.event.EventTemplate;
import com.aionemu.gameserver.model.templates.spawns.*;
import com.aionemu.gameserver.model.templates.spawns.basespawns.BaseSpawn;
import com.aionemu.gameserver.model.templates.spawns.mercenaries.MercenaryRace;
import com.aionemu.gameserver.model.templates.spawns.mercenaries.MercenarySpawn;
import com.aionemu.gameserver.model.templates.spawns.mercenaries.MercenaryZone;
import com.aionemu.gameserver.model.templates.spawns.riftspawns.RiftSpawn;
import com.aionemu.gameserver.model.templates.spawns.siegespawns.SiegeSpawn;
import com.aionemu.gameserver.model.templates.spawns.vortexspawns.VortexSpawn;
import com.aionemu.gameserver.model.templates.world.WorldMapTemplate;
import com.aionemu.gameserver.spawnengine.SpawnHandlerType;
import com.aionemu.gameserver.utils.PositionUtil;
import com.aionemu.gameserver.utils.xml.JAXBUtil;
import com.aionemu.gameserver.world.WorldPosition;
import com.aionemu.gameserver.world.WorldType;

/**
 * @author Lost Academy Team & Durak
 */
@XmlRootElement(name = "spawns")
@XmlType(namespace = "", name = "SpawnsData")
@XmlAccessorType(XmlAccessType.NONE)
public class SpawnsData {

	private static final Logger log = LoggerFactory.getLogger(SpawnsData.class);

	@XmlElement(name = "spawn_map", type = SpawnMap.class)
	private List<SpawnMap> templates;

	@XmlTransient
	private final Map<Integer, Map<Integer, List<SpawnGroup>>> allSpawnMaps = new ConcurrentHashMap<>();
	@XmlTransient
	private final Map<Integer, List<SpawnGroup>> baseSpawnMaps = new HashMap<>();
	@XmlTransient
	private final Map<Integer, List<SpawnGroup>> riftSpawnMaps = new HashMap<>();
	@XmlTransient
	private final Map<Integer, List<SpawnGroup>> siegeSpawnMaps = new HashMap<>();
	@XmlTransient
	private final Map<Integer, List<SpawnGroup>> vortexSpawnMaps = new HashMap<>();
	@XmlTransient
	private final Map<Integer, MercenarySpawn> mercenarySpawns = new HashMap<>();

	void afterUnmarshal(Unmarshaller u, Object parent) {
		if (templates != null) {
			// Process non-custom base spawn maps first, then custom/New overrides so New/ deletions always win
			List<SpawnMap> baseMaps = new ArrayList<>();
			List<SpawnMap> customMaps = new ArrayList<>();
			for (SpawnMap map : templates) {
				boolean hasCustom = map.getSpawns() != null && map.getSpawns().stream().anyMatch(s -> s.isCustom() && s.getEventTemplate() == null);
				if (hasCustom) {
					customMaps.add(map);
				} else {
					baseMaps.add(map);
				}
			}
			for (SpawnMap map : baseMaps) {
				addRegularSpawns(map);
				addBaseSpawns(map);
				addRiftSpawns(map);
				addSiegeSpawns(map);
				addVortexSpawns(map);
				addMercenarySpawns(map);
			}
			for (SpawnMap map : customMaps) {
				addRegularSpawns(map);
				addBaseSpawns(map);
				addRiftSpawns(map);
				addSiegeSpawns(map);
				addVortexSpawns(map);
				addMercenarySpawns(map);
			}
		}
		if (parent instanceof StaticData)
			templates = null;
	}

	public void addRegularSpawns(SpawnMap map) {
		if (map.getSpawns() == null)
			return;
		allSpawnMaps.compute(map.getMapId(), (_, mapSpawns) -> {
			if (mapSpawns == null)
				mapSpawns = new HashMap<>();
			List<Integer> customs = new ArrayList<>();
			for (Spawn spawn : map.getSpawns()) {
				if (customs.contains(spawn.getNpcId()))
					continue;
				if (spawn.isCustom() && spawn.getEventTemplate() == null) { // custom event spawns are handled in Event class
					mapSpawns.remove(spawn.getNpcId());
					customs.add(spawn.getNpcId());
				}
				List<SpawnGroup> spawnGroups = mapSpawns.computeIfAbsent(spawn.getNpcId(), _ -> new ArrayList<>(1));
				spawnGroups.add(new SpawnGroup(map.getMapId(), spawn));
			}
			return mapSpawns;
		});
	}

	private void addBaseSpawns(SpawnMap map) {
		if (map.getBaseSpawns() == null)
			return;
		for (BaseSpawn baseSpawn : map.getBaseSpawns()) {
			int baseId = baseSpawn.getId();
			List<SpawnGroup> baseSpawns = baseSpawnMaps.computeIfAbsent(baseId, _ -> new ArrayList<>());
			if (baseSpawn.getOccupierTemplates() == null)
				continue;
			for (BaseSpawn.BaseOccupierTemplate simpleRace : baseSpawn.getOccupierTemplates()) {
				if (simpleRace == null || simpleRace.getSpawns() == null)
					continue;
				for (Spawn spawn : simpleRace.getSpawns())
					baseSpawns.add(new SpawnGroup(map.getMapId(), spawn, baseId, simpleRace.getOccupier()));
			}
		}
	}

	private void addRiftSpawns(SpawnMap map) {
		if (map.getRiftSpawns() == null)
			return;
		for (RiftSpawn rift : map.getRiftSpawns()) {
			List<SpawnGroup> riftSpawns = riftSpawnMaps.computeIfAbsent(rift.getId(), _ -> new ArrayList<>());
			if (rift.getSpawns() == null)
				continue;
			for (Spawn spawn : rift.getSpawns())
				riftSpawns.add(new SpawnGroup(map.getMapId(), spawn, rift.getId()));
		}
	}

	private void addSiegeSpawns(SpawnMap map) {
		if (map.getSiegeSpawns() == null)
			return;
		for (SiegeSpawn siegeSpawn : map.getSiegeSpawns()) {
			int siegeId = siegeSpawn.getSiegeId();
			List<SpawnGroup> siegeSpawns = siegeSpawnMaps.computeIfAbsent(siegeId, _ -> new ArrayList<>());
			if (siegeSpawn.getSiegeRaceTemplates() == null)
				continue;
			for (SiegeSpawn.SiegeRaceTemplate race : siegeSpawn.getSiegeRaceTemplates()) {
				if (race.getSiegeModTemplates() == null)
					continue;
				for (SiegeSpawn.SiegeRaceTemplate.SiegeModTemplate mod : race.getSiegeModTemplates()) {
					if (mod.getSpawns() == null)
						continue;
					for (Spawn spawn : mod.getSpawns())
						siegeSpawns.add(new SpawnGroup(map.getMapId(), spawn, siegeId, race.getSiegeRace(), mod.getSiegeModType()));
				}
			}
		}
	}

	private void addVortexSpawns(SpawnMap map) {
		if (map.getVortexSpawns() == null)
			return;
		for (VortexSpawn vortexSpawn : map.getVortexSpawns()) {
			int id = vortexSpawn.getId();
			List<SpawnGroup> vortexSpawns = vortexSpawnMaps.computeIfAbsent(id, _ -> new ArrayList<>());
			if (vortexSpawn.getStateTemplates() == null)
				continue;
			for (VortexSpawn.VortexStateTemplate type : vortexSpawn.getStateTemplates()) {
				if (type.getSpawns() == null)
					continue;
				for (Spawn spawn : type.getSpawns())
					vortexSpawns.add(new SpawnGroup(map.getMapId(), spawn, id, type.getStateType()));
			}
		}
	}

	private void addMercenarySpawns(SpawnMap map) {
		if (map.getMercenarySpawns() == null)
			return;
		for (MercenarySpawn mercenarySpawn : map.getMercenarySpawns()) {
			int id = mercenarySpawn.getSiegeId();
			mercenarySpawns.put(id, mercenarySpawn);
			if (mercenarySpawn.getMercenaryRaces() == null)
				continue;
			for (MercenaryRace mrace : mercenarySpawn.getMercenaryRaces()) {
				if (mrace.getMercenaryZones() == null)
					continue;
				for (MercenaryZone mzone : mrace.getMercenaryZones()) {
					mzone.setWorldId(map.getMapId());
					mzone.setSiegeId(mercenarySpawn.getSiegeId());
				}
			}
		}
	}

	public List<SpawnGroup> getSpawnsByWorldId(int worldId) {
		Map<Integer, List<SpawnGroup>> spawnGroupsByNpcId = allSpawnMaps.get(worldId);
		if (spawnGroupsByNpcId == null)
			return Collections.emptyList();
		return spawnGroupsByNpcId.values().stream().flatMap(Collection::stream).collect(Collectors.toList());
	}

	public List<SpawnGroup> getSpawnsForNpc(int worldId, int npcId) {
		Map<Integer, List<SpawnGroup>> spawnGroupsByNpcId = allSpawnMaps.get(worldId);
		List<SpawnGroup> spawnGroups = spawnGroupsByNpcId == null ? null : spawnGroupsByNpcId.get(npcId);
		return spawnGroups == null ? Collections.emptyList() : spawnGroups;
	}

	public List<SpawnGroup> getBaseSpawnsByLocId(int id) {
		List<SpawnGroup> spawns = baseSpawnMaps.get(id);
		return spawns != null ? spawns : Collections.emptyList();
	}

	public List<SpawnGroup> getRiftSpawnsByLocId(int id) {
		List<SpawnGroup> spawns = riftSpawnMaps.get(id);
		return spawns != null ? spawns : Collections.emptyList();
	}

	public List<SpawnGroup> getSiegeSpawnsByLocId(int siegeId) {
		List<SpawnGroup> spawns = siegeSpawnMaps.get(siegeId);
		return spawns != null ? spawns : Collections.emptyList();
	}

	public List<SpawnGroup> getVortexSpawnsByLocId(int id) {
		List<SpawnGroup> spawns = vortexSpawnMaps.get(id);
		return spawns != null ? spawns : Collections.emptyList();
	}

	public MercenarySpawn getMercenarySpawnBySiegeId(int id) {
		return mercenarySpawns.get(id);
	}

	/**
	 * Builds the canonical ASCII English filename matching the main spawns/Npcs/ folder
	 * (e.g. {@code 800040000_Tiamaranta_Mesa.xml}) instead of localized/accented Portuguese names.
	 */
	public static String buildCanonicalSpawnFileName(int worldId, String englishMapName) {
		String clean = englishMapName == null ? "" : java.text.Normalizer.normalize(englishMapName, java.text.Normalizer.Form.NFD)
			.replaceAll("\\p{M}+", "")
			.trim()
			.replaceAll("[^A-Za-z0-9]+", "_")
			.replaceAll("^_+|_+$", "");
		return clean.isEmpty() ? (worldId + ".xml") : (worldId + "_" + clean + ".xml");
	}

	/**
	 * Resolves an existing spawn file in {@code newDir} using canonical English name first,
	 * then falling back to any {@code <worldId>_*.xml} or {@code <worldId>.xml} prefix match.
	 */
	public static File findExistingNewSpawnFile(File newDir, int worldId, String canonicalName) {
		File canonical = new File(newDir, canonicalName);
		if (canonical.isFile()) {
			return canonical;
		}
		if (newDir == null || !newDir.isDirectory()) {
			return null;
		}
		String prefix = worldId + "_";
		String exact = worldId + ".xml";
		File[] matches = newDir.listFiles((dir, name) -> {
			String lower = name.toLowerCase(Locale.ROOT);
			return lower.endsWith(".xml") && (lower.startsWith(prefix) || lower.equals(exact));
		});
		if (matches != null && matches.length > 0) {
			Arrays.sort(matches, Comparator.comparing(File::getName, String.CASE_INSENSITIVE_ORDER));
			return matches[0];
		}
		return null;
	}

	public synchronized boolean saveSpawn(VisibleObject visibleObject, boolean delete) {
		SpawnTemplate spawn = visibleObject.getSpawn();
		if (spawn == null) // some objects like house objects have no spawn template
			return false;
		if (!spawn.getClass().equals(SpawnTemplate.class)) // do not save special/temporary spawns (siege, base, rift spawn, ...) as world spawns
			return false;
		if (spawn.getRespawnTime() <= 0) // do not save single time spawns (world raid, handler spawn, ...) as world spawns
			return false;
		if (spawn.isTemporarySpawn()) // spawn start and end times of temporary world spawns (shugos, agrints, ...) would get lost
			return false;

		int worldId = visibleObject.getWorldId();
		String folder = "./data/static_data/spawns/" + getRelativePath(visibleObject);
		String englishName = visibleObject.getPosition().getWorldMapInstance().getParent().getNameEn();
		String fileName = buildCanonicalSpawnFileName(worldId, englishName);
		File newDir = new File(folder + "/New");
		File xml = new File(newDir, fileName);
		File existingFile = findExistingNewSpawnFile(newDir, worldId, fileName);
		String schema = "./data/static_data/spawns/spawns.xsd";
		SpawnsData data = (existingFile != null && existingFile.isFile())
			? JAXBUtil.deserialize(existingFile, SpawnsData.class, schema)
			: new SpawnsData();
		SpawnMap spawnMap = data.getTemplates().stream().filter(m -> m.getMapId() == worldId).findFirst().orElse(null);
		if (spawnMap == null) {
			spawnMap = new SpawnMap(worldId);
			data.getTemplates().add(spawnMap);
		}
		Spawn oldGroup = findSpawnTemplate(spawnMap, spawn, delete); // find in new file
		if (oldGroup == null) {
			oldGroup = loadSpawnsFromTemplateFiles(folder, schema, spawn, delete); // load from old files
			if (oldGroup != null)
				spawnMap.getSpawns().add(oldGroup);
		}
		if (oldGroup == null) {
			oldGroup = new Spawn(spawn.getNpcId(), spawn.getRespawnTime(), spawn.getHandlerType());
			spawnMap.getSpawns().add(oldGroup);
		}
		oldGroup.setCustom(true);

		SpawnSpotTemplate spot = new SpawnSpotTemplate(visibleObject.getX(), visibleObject.getY(), visibleObject.getZ(), visibleObject.getHeading(),
			visibleObject.getSpawn().getRandomWalkRange(), visibleObject.getSpawn().getWalkerId(), visibleObject.getSpawn().getWalkerIndex());
		int oldSpotIndex = -1;
		for (int i = 0; i < oldGroup.getSpawnSpotTemplates().size(); i++) {
			SpawnSpotTemplate s = oldGroup.getSpawnSpotTemplates().get(i);
			if (positionMatches(spawn, s)) {
				oldSpotIndex = i;
				break;
			}
		}
		if (oldSpotIndex >= 0) {
			if (delete)
				oldGroup.getSpawnSpotTemplates().remove(oldSpotIndex);
			else
				oldGroup.getSpawnSpotTemplates().set(oldSpotIndex, spot);
		} else if (!delete)
			oldGroup.getSpawnSpotTemplates().add(spot);

		File parentDir = xml.getParentFile();
		if (parentDir != null && !parentDir.exists()) {
			parentDir.mkdirs();
		}
		try {
			Files.writeString(xml.toPath(), JAXBUtil.serialize(data, schema));
			// If we migrated from a legacy/localized filename, remove the stale duplicate
			if (existingFile != null && !existingFile.getName().equals(xml.getName()) && existingFile.isFile()) {
				try {
					Files.deleteIfExists(existingFile.toPath());
				} catch (IOException ignored) {
				}
			}
		} catch (Exception e) {
			log.error("Could not save XML file!", e);
			return false;
		}
		// update spawn coords at the end, because we need previous coords above to find the old spawn template
		spawn.setX(spot.getX());
		spawn.setY(spot.getY());
		spawn.setZ(spot.getZ());
		spawn.setHeading(spot.getHeading());
		addRegularSpawns(spawnMap);
		return true;
	}

	private Spawn loadSpawnsFromTemplateFiles(String folder, String schema, SpawnTemplate spawn, boolean exactMatch) {
		Path folderPath = Paths.get(folder);
		if (!Files.exists(folderPath)) {
			return null;
		}
		String worldPrefix = spawn.getWorldId() + "_";
		String worldExact = spawn.getWorldId() + ".xml";
		List<Path> prefixMatches = new ArrayList<>();
		List<Path> otherMatches = new ArrayList<>();
		try {
			Files.walkFileTree(folderPath, new SimpleFileVisitor<>() {

				@Override
				public FileVisitResult preVisitDirectory(Path dir, BasicFileAttributes attrs) {
					if (dir.getFileName() != null && dir.getFileName().toString().equalsIgnoreCase("New")) {
						return FileVisitResult.SKIP_SUBTREE;
					}
					return FileVisitResult.CONTINUE;
				}

				@Override
				public FileVisitResult visitFile(Path file, BasicFileAttributes attrs) {
					if (attrs.isRegularFile()) {
						String name = file.getFileName().toString().toLowerCase(Locale.ROOT);
						if (name.endsWith(".xml")) {
							if (name.startsWith(worldPrefix) || name.equals(worldExact)) {
								prefixMatches.add(file);
							} else {
								otherMatches.add(file);
							}
						}
					}
					return FileVisitResult.CONTINUE;
				}
			});
		} catch (IOException e) {
			log.error("Error reading spawn template files from folder: " + folder, e);
		}
		for (List<Path> batch : List.of(prefixMatches, otherMatches)) {
			for (Path file : batch) {
				try {
					SpawnsData fileData = JAXBUtil.deserialize(file.toFile(), SpawnsData.class, schema);
					if (fileData != null && fileData.getTemplates() != null) {
						for (SpawnMap spawnMap : fileData.getTemplates()) {
							Spawn s = findSpawnTemplate(spawnMap, spawn, exactMatch);
							if (s != null) {
								return s;
							}
						}
					}
				} catch (Exception e) {
					log.warn("Could not deserialize spawn template file: " + file, e);
				}
			}
		}
		return null;
	}

	private Spawn findSpawnTemplate(SpawnMap spawnMap, SpawnTemplate spawn, boolean exactMatch) {
		if (spawnMap.getMapId() != spawn.getWorldId())
			return null;
		return spawnMap.getSpawns().stream()
			.filter(
				s -> s.getNpcId() == spawn.getNpcId() && (!exactMatch || s.getSpawnSpotTemplates().stream().anyMatch(spot -> positionMatches(spawn, spot))))
			.findFirst().orElse(null);
	}

	private boolean positionMatches(SpawnTemplate spawn, SpawnSpotTemplate spawnSpotTemplate) {
		return Math.abs(spawnSpotTemplate.getX() - spawn.getX()) < 0.001f
			&& Math.abs(spawnSpotTemplate.getY() - spawn.getY()) < 0.001f
			&& Math.abs(spawnSpotTemplate.getZ() - spawn.getZ()) < 0.001f
			&& spawnSpotTemplate.getHeading() == spawn.getHeading();
	}

	private static String getRelativePath(VisibleObject visibleObject) {
		if (visibleObject.getSpawn().getHandlerType() == SpawnHandlerType.RIFT)
			return "Rifts";
		else if (visibleObject instanceof Gatherable)
			return "Gather";
		else if (visibleObject.getPosition().getWorldMapInstance().getParent().isInstanceType())
			return "Instances";
		else
			return "Npcs";
	}

	public int size() {
		return allSpawnMaps.size();
	}

	/**
	 * first search: current map
	 * second search: all maps of players race
	 * third search: all other maps
	 */
	public SpawnSearchResult getNearestSpawnByNpcId(Player player, int npcId, int worldId) {
		List<SpawnGroup> spawns = getSpawnsForNpc(worldId, npcId);
		if (spawns.isEmpty()) { // -> there are no spawns for this npcId on the current map
			// search all maps of players race
			for (WorldMapTemplate template : DataManager.WORLD_MAPS_DATA) {
				if (template.getMapId() == worldId)
					continue;
				if ((template.getWorldType() == WorldType.ELYSEA && player.getRace() == Race.ELYOS)
					|| (template.getWorldType() == WorldType.ASMODAE && player.getRace() == Race.ASMODIANS)) {
					spawns = getSpawnsForNpc(template.getMapId(), npcId);
					if (!spawns.isEmpty()) {
						worldId = template.getMapId();
						break;
					}
				}
			}

			// -> there are no spawns for this npcId on all maps of players race
			// search all other maps
			if (spawns.isEmpty()) {
				for (WorldMapTemplate template : DataManager.WORLD_MAPS_DATA) {
					if ((template.getMapId() == worldId) || (template.getWorldType() == WorldType.ELYSEA && player.getRace() == Race.ELYOS)
						|| (template.getWorldType() == WorldType.ASMODAE && player.getRace() == Race.ASMODIANS)) {
						continue;
					}
					spawns = getSpawnsForNpc(template.getMapId(), npcId);
					if (!spawns.isEmpty()) {
						worldId = template.getMapId();
						break;
					}
				}
			}
		}

		return getNearestSpawn((player != null ? player.getPosition() : null), spawns, worldId);
	}

	private SpawnSearchResult getNearestSpawn(WorldPosition position, List<SpawnGroup> spawnGroups, int worldId) {
		if (position == null || spawnGroups.isEmpty()) {
			return null;
		}
		if (worldId != position.getMapId()) {
			SpawnGroup spawnGroup = spawnGroups.get(0);
			return spawnGroup.getSpawnTemplates().isEmpty() ? null : toSpawnSearchResult(worldId, spawnGroup.getSpawnTemplates().get(0));
		}

		SpawnTemplate temp = null;
		float distance = 0;
		outerLoop:
		for (SpawnGroup spawnGroup : spawnGroups) {
			for (SpawnTemplate spot : spawnGroup.getSpawnTemplates()) {
				if (temp == null) {
					temp = spot;
					distance = (float) PositionUtil.getDistance(position.getX(), position.getY(), position.getZ(), spot.getX(), spot.getY(), spot.getZ());
					if (distance <= 1f)
						break outerLoop;
				} else {
					float dist = (float) PositionUtil.getDistance(position.getX(), position.getY(), position.getZ(), spot.getX(), spot.getY(), spot.getZ());
					if (dist < distance) {
						distance = dist;
						temp = spot;
						if (distance <= 1f)
							break outerLoop;
					}
				}
			}
		}

		return temp == null ? null : toSpawnSearchResult(worldId, temp);
	}

	private SpawnSearchResult toSpawnSearchResult(int worldId, SpawnTemplate spot) {
		return new SpawnSearchResult(worldId, new SpawnSpotTemplate(spot.getX(), spot.getY(), spot.getZ(), spot.getHeading(), spot.getRandomWalkRange(),
			spot.getWalkerId(), spot.getWalkerIndex()));
	}

	/**
	 * @param worldId
	 *          Optional. If provided, searches in this world first
	 * @param npcId
	 * @return template for the spot
	 */
	public SpawnSearchResult getFirstSpawnByNpcId(int worldId, int npcId) {
		List<SpawnGroup> spawnGroups = getSpawnsForNpc(worldId, npcId);

		if (spawnGroups.isEmpty()) {
			for (WorldMapTemplate template : DataManager.WORLD_MAPS_DATA) {
				if (template.getMapId() == worldId)
					continue;
				spawnGroups = getSpawnsForNpc(template.getMapId(), npcId);
				if (!spawnGroups.isEmpty()) {
					worldId = template.getMapId();
					break;
				}
			}
			if (spawnGroups.isEmpty())
				return null;
		}
		List<SpawnTemplate> spawnSpots = spawnGroups.get(0).getSpawnTemplates();
		return spawnSpots.isEmpty() ? null : toSpawnSearchResult(worldId, spawnSpots.get(0));
	}

	public void removeEventSpawnObjects(EventTemplate eventTemplate) {
		allSpawnMaps.values().forEach(spawnGroupsByNpcId -> {
			Collection<List<SpawnGroup>> allSpawnGroups = spawnGroupsByNpcId.values();
			allSpawnGroups.forEach(spawnGroups -> spawnGroups.removeIf(spawnGroup -> eventTemplate.equals(spawnGroup.getEventTemplate())));
			allSpawnGroups.removeIf(List::isEmpty);
		});
	}

	public List<SpawnMap> getTemplates() {
		if (templates == null) {
			templates = new ArrayList<>();
		}
		return templates;
	}

	public void addAllNpcIdsToSet(Set<Integer> npcIds) {
		allSpawnMaps.values().forEach(spawnGroupsByNpcId -> npcIds.addAll(spawnGroupsByNpcId.keySet()));
		mercenarySpawns.values().stream()
			.flatMap(s -> s.getMercenaryRaces().stream())
			.flatMap(r -> r.getMercenaryZones().stream())
			.flatMap(z -> z.getSpawns().stream())
			.map(Spawn::getNpcId)
			.forEach(npcIds::add);
		Stream.of(baseSpawnMaps, riftSpawnMaps, siegeSpawnMaps, vortexSpawnMaps)
			.flatMap(map -> map.values().stream())
			.flatMap(Collection::stream)
			.map(SpawnGroup::getNpcId)
			.forEach(npcIds::add);
	}

}
