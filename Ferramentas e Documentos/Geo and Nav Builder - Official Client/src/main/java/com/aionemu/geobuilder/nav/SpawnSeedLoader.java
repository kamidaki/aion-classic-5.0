package com.aionemu.geobuilder.nav;

import javax.xml.stream.XMLInputFactory;
import javax.xml.stream.XMLStreamConstants;
import javax.xml.stream.XMLStreamReader;
import java.io.BufferedInputStream;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.*;
import java.util.logging.Logger;
import java.util.stream.Stream;

/**
 * Loads gameplay spawn, portal, and teleport coordinates from server {@code data/static_data} XMLs
 * so {@link BanvNavBuilder} can keep every walkable component reachable from real world coordinates
 * and prune unreachable exterior terrain, hollow rock cavities, and unplayable roofs.
 */
public final class SpawnSeedLoader {

  private static final Logger log = Logger.getLogger("GeoBuilder");

  private SpawnSeedLoader() {
  }

  public static Map<String, List<float[]>> loadSeeds(List<Path> staticDataRoots) {
    Map<String, List<float[]>> seedsByMap = new HashMap<>();
    if (staticDataRoots == null || staticDataRoots.isEmpty()) {
      return seedsByMap;
    }
    XMLInputFactory factory = XMLInputFactory.newInstance();
    factory.setProperty(XMLInputFactory.SUPPORT_DTD, false);
    factory.setProperty(XMLInputFactory.IS_SUPPORTING_EXTERNAL_ENTITIES, false);

    int filesScanned = 0;
    long totalSeeds = 0;

    for (Path root : staticDataRoots) {
      if (root == null || !Files.exists(root)) {
        log.warning("Static data seed path not found: " + root);
        continue;
      }
      // 1. spawns/**/*.xml (<spawn_map map_id="..."> ... <spot x="..." y="..." z="..."/>)
      Path spawnsDir = Files.isDirectory(root.resolve("spawns")) ? root.resolve("spawns") : root;
      if (Files.isDirectory(spawnsDir)) {
        try (Stream<Path> walk = Files.walk(spawnsDir)) {
          List<Path> xmls = walk.filter(p -> Files.isRegularFile(p) && p.getFileName().toString().toLowerCase().endsWith(".xml")).toList();
          for (Path xml : xmls) {
            totalSeeds += parseSpawnXml(factory, xml, seedsByMap);
            filesScanned++;
          }
        } catch (Exception e) {
          log.warning("Error scanning spawns directory " + spawnsDir + ": " + e.getMessage());
        }
      }
      // 2. portals/portal_loc.xml (<portal_loc world_id="..." x="..." y="..." z="..."/>)
      Path portalLoc = root.resolve("portals").resolve("portal_loc.xml");
      if (Files.isRegularFile(portalLoc)) {
        totalSeeds += parsePortalLocXml(factory, portalLoc, seedsByMap);
        filesScanned++;
      }
      // 3. teleport_location.xml (<teleloc_template mapid="..." posX="..." posY="..." posZ="..."/>)
      Path teleportLoc = root.resolve("teleport_location.xml");
      if (Files.isRegularFile(teleportLoc)) {
        totalSeeds += parseTeleportLocXml(factory, teleportLoc, seedsByMap);
        filesScanned++;
      }
    }

    log.info("Loaded " + totalSeeds + " navigation seed coordinates across " + seedsByMap.size()
        + " maps from " + filesScanned + " XML file(s)");
    return seedsByMap;
  }

  private static long parseSpawnXml(XMLInputFactory factory, Path xml, Map<String, List<float[]>> out) {
    long added = 0;
    try (InputStream in = new BufferedInputStream(Files.newInputStream(xml), 32768)) {
      XMLStreamReader r = factory.createXMLStreamReader(in);
      String currentMapId = null;
      while (r.hasNext()) {
        int ev = r.next();
        if (ev == XMLStreamConstants.START_ELEMENT) {
          String local = r.getLocalName();
          if ("spawn_map".equals(local)) {
            currentMapId = r.getAttributeValue(null, "map_id");
          } else if ("spot".equals(local) && currentMapId != null) {
            added += tryAdd(out, currentMapId,
                r.getAttributeValue(null, "x"),
                r.getAttributeValue(null, "y"),
                r.getAttributeValue(null, "z"));
          }
        } else if (ev == XMLStreamConstants.END_ELEMENT && "spawn_map".equals(r.getLocalName())) {
          currentMapId = null;
        }
      }
      r.close();
    } catch (Exception ignored) {
      // Non-spawn XML files (e.g. templates or XSD helpers) are safely skipped
    }
    return added;
  }

  private static long parsePortalLocXml(XMLInputFactory factory, Path xml, Map<String, List<float[]>> out) {
    long added = 0;
    try (InputStream in = new BufferedInputStream(Files.newInputStream(xml), 32768)) {
      XMLStreamReader r = factory.createXMLStreamReader(in);
      while (r.hasNext()) {
        if (r.next() == XMLStreamConstants.START_ELEMENT && "portal_loc".equals(r.getLocalName())) {
          added += tryAdd(out,
              r.getAttributeValue(null, "world_id"),
              r.getAttributeValue(null, "x"),
              r.getAttributeValue(null, "y"),
              r.getAttributeValue(null, "z"));
        }
      }
      r.close();
    } catch (Exception e) {
      log.warning("Error reading " + xml + ": " + e.getMessage());
    }
    return added;
  }

  private static long parseTeleportLocXml(XMLInputFactory factory, Path xml, Map<String, List<float[]>> out) {
    long added = 0;
    try (InputStream in = new BufferedInputStream(Files.newInputStream(xml), 32768)) {
      XMLStreamReader r = factory.createXMLStreamReader(in);
      while (r.hasNext()) {
        if (r.next() == XMLStreamConstants.START_ELEMENT && "teleloc_template".equals(r.getLocalName())) {
          added += tryAdd(out,
              r.getAttributeValue(null, "mapid"),
              r.getAttributeValue(null, "posX"),
              r.getAttributeValue(null, "posY"),
              r.getAttributeValue(null, "posZ"));
        }
      }
      r.close();
    } catch (Exception e) {
      log.warning("Error reading " + xml + ": " + e.getMessage());
    }
    return added;
  }

  private static int tryAdd(Map<String, List<float[]>> out, String mapId, String xs, String ys, String zs) {
    if (mapId == null || xs == null || ys == null || zs == null) {
      return 0;
    }
    try {
      float x = Float.parseFloat(xs);
      float y = Float.parseFloat(ys);
      float z = Float.parseFloat(zs);
      if (Float.isFinite(x) && Float.isFinite(y) && Float.isFinite(z) && (x != 0f || y != 0f || z != 0f)) {
        out.computeIfAbsent(mapId.trim(), k -> new ArrayList<>()).add(new float[] { x, y, z });
        return 1;
      }
    } catch (NumberFormatException ignored) {
    }
    return 0;
  }
}
