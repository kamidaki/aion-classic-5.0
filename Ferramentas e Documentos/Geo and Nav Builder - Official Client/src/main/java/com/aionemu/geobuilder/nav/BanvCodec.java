package com.aionemu.geobuilder.nav;

import java.io.ByteArrayOutputStream;
import java.io.DataOutputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.*;

/**
 * Exact binary encoder and validator for the BANV v2 navigation container format consumed by
 * {@code com.aionemu.gameserver.geoEngine.navigation.model.NavigationCodec}.
 *
 * <p>Container layout (Big-Endian):
 * <pre>
 *   4 bytes  MAGIC = "BANV"
 *   int32    version = 2
 *   int32    tiles (1..1024; each tile is a 16 m square of 32 x 32 cells of 0.5 m)
 *   int64    fingerprint (deterministic 64-bit hash of the built map)
 *   int32    navigationLength (byte length of payload)
 *   bytes    payload (sectorCount, nodeCount, sectors sorted by NavigationModel.key)
 *   int32    blockedEntries
 *   entries  [u8 type (0..7), int16 id, varint count, delta-varint nodeIds...]
 * </pre>
 */
public final class BanvCodec {

  public static final byte[] MAGIC = { 'B', 'A', 'N', 'V' };
  public static final int CONTAINER_VERSION = 2;

  public static final int CELLS_PER_SIDE = 32;
  public static final int CELLS_PER_SECTOR = CELLS_PER_SIDE * CELLS_PER_SIDE;
  public static final int EDGE_LINKS = 4 * CELLS_PER_SIDE;
  public static final int MAX_LAYER = 127;

  public static final byte NODE_EXACT = 0;
  public static final byte NODE_TERRAIN = 1;
  public static final byte NODE_BLOCKED = 2;

  public static final int KIND_UNIFORM = 0;
  public static final int KIND_DENSE = 1;
  public static final int KIND_SPARSE = 2;

  public static final int RULE_OPEN = 1;
  public static final int RULE_WHOLE_CENTIMETRES = 2;
  public static final int ALL_RULES = RULE_OPEN | RULE_WHOLE_CENTIMETRES;

  private BanvCodec() {
  }

  public static long sectorKey(int tileX, int tileY, int layer) {
    return (((long) tileY * 100000L + tileX) << 7) | (layer & 0x7F);
  }

  /**
   * Cell index inside a 32x32 sector for edge link {@code idx = d * 32 + n}.
   * Direction 0: +X (x=31, y=n), 1: +Y (x=n, y=31), 2: -X (x=0, y=n), 3: -Y (x=n, y=0).
   */
  public static int edgeCell(int idx) {
    int d = idx / CELLS_PER_SIDE;
    int n = idx % CELLS_PER_SIDE;
    return switch (d) {
      case 0 -> n * CELLS_PER_SIDE + CELLS_PER_SIDE - 1;
      case 1 -> (CELLS_PER_SIDE - 1) * CELLS_PER_SIDE + n;
      case 2 -> n * CELLS_PER_SIDE;
      default -> n;
    };
  }

  public record SectorData(
      int tileX,
      int tileY,
      int layer,
      int kind,
      int rules,
      int firstNodeId,
      int size,
      byte[] cellKinds,
      float[] heights,
      byte[] intraLinks,
      int[] links,
      int[] recordX,
      int[] recordY,
      int[] recordZ
  ) {
    public boolean isSparse() {
      return kind == KIND_SPARSE;
    }
  }

  public record BlockedEntry(byte type, short id, int[] nodeIds) {
  }

  public record BanvContainer(
      int tiles,
      long fingerprint,
      int nodeCount,
      List<SectorData> sectors,
      List<BlockedEntry> blockedEntries
  ) {
  }

  /**
   * Encodes a {@link BanvContainer} into exact BANV v2 bytes and writes them to {@code out}.
   */
  public static void write(BanvContainer container, OutputStream out) throws IOException {
    if (container.tiles() < 1 || container.tiles() > 1024) {
      throw new IOException("Invalid tile count: " + container.tiles());
    }

    ByteArrayOutputStream payloadOut = new ByteArrayOutputStream(Math.max(4096, container.sectors().size() * 256));
    encodePayload(container, payloadOut);
    byte[] payload = payloadOut.toByteArray();

    DataOutputStream dos = new DataOutputStream(out);
    dos.write(MAGIC);
    dos.writeInt(CONTAINER_VERSION);
    dos.writeInt(container.tiles());
    dos.writeLong(container.fingerprint());
    dos.writeInt(payload.length);
    dos.write(payload);

    List<BlockedEntry> blocked = container.blockedEntries();
    dos.writeInt(blocked.size());
    Set<String> seenKeys = new HashSet<>(blocked.size() * 2);
    for (BlockedEntry entry : blocked) {
      if (entry.type() < 0 || entry.type() > 7) {
        throw new IOException("Invalid blocked-node type: " + (entry.type() & 0xFF));
      }
      String key = entry.type() + ":" + entry.id();
      if (!seenKeys.add(key)) {
        throw new IOException("Duplicate blocked-node key: " + key);
      }
      int[] ids = entry.nodeIds();
      dos.writeByte(entry.type());
      dos.writeShort(entry.id());
      writeVarint(dos, ids.length);
      int prev = 0;
      for (int i = 0; i < ids.length; i++) {
        int id = ids[i];
        if (id < 0 || id >= container.nodeCount()) {
          throw new IOException("Blocked node id out of range: " + id + " (nodeCount=" + container.nodeCount() + ")");
        }
        if (i > 0 && id < prev) {
          throw new IOException("Blocked node ids not sorted ascending for " + key);
        }
        writeVarint(dos, i == 0 ? id : (long) id - prev);
        prev = id;
      }
    }
    dos.flush();
  }

  public static byte[] encodeToBytes(BanvContainer container) throws IOException {
    ByteArrayOutputStream baos = new ByteArrayOutputStream();
    write(container, baos);
    return baos.toByteArray();
  }

  private static void encodePayload(BanvContainer container, ByteArrayOutputStream out) throws IOException {
    List<SectorData> sectors = container.sectors();
    long nodeCount = container.nodeCount();
    writeVarint(out, sectors.size());
    writeVarint(out, nodeCount);

    long expectedFirst = 0;
    long prevKey = Long.MIN_VALUE;
    for (SectorData s : sectors) {
      if (s.tileX() < 0 || s.tileY() < 0 || s.tileX() >= container.tiles() || s.tileY() >= container.tiles()) {
        throw new IOException("Sector outside map: " + s.tileX() + "," + s.tileY());
      }
      if (s.layer() < 0 || s.layer() > MAX_LAYER) {
        throw new IOException("Invalid sector layer: " + s.layer());
      }
      long key = sectorKey(s.tileX(), s.tileY(), s.layer());
      if (key <= prevKey) {
        throw new IOException("Sectors not strictly sorted by key");
      }
      if (s.firstNodeId() != expectedFirst) {
        throw new IOException("Non-contiguous firstNodeId: expected " + expectedFirst + ", got " + s.firstNodeId());
      }
      if (s.size() <= 0) {
        throw new IOException("Empty sector");
      }
      prevKey = key;

      writeVarint(out, s.tileX());
      writeVarint(out, s.tileY());
      out.write(s.layer());
      out.write(s.kind());

      if (s.isSparse()) {
        int size = s.size();
        writeVarint(out, size);
        int[] rx = s.recordX();
        int[] ry = s.recordY();
        int[] rz = s.recordZ();
        int[] links = s.links();
        for (int j = 0; j < size; j++) {
          if (rx[j] / CELLS_PER_SIDE != s.tileX() || ry[j] / CELLS_PER_SIDE != s.tileY()) {
            throw new IOException("Sparse record outside sector");
          }
          if (j > 0 && compareRecords(rx, ry, rz, j - 1, j) > 0) {
            throw new IOException("Sparse records not sorted");
          }
          writeVarint(out, rx[j]);
          writeVarint(out, ry[j]);
          writeSigned(out, rz[j]);
          int mask = 0;
          for (int d = 0; d < 4; d++) {
            if (links[j * 4 + d] >= 0) {
              mask |= (1 << d);
            }
          }
          out.write(mask);
          for (int d = 0; d < 4; d++) {
            int target = links[j * 4 + d];
            if (target >= 0) {
              if (target >= nodeCount) {
                throw new IOException("Sparse link target out of range: " + target);
              }
              writeSigned(out, (long) target - (expectedFirst + j));
            }
          }
        }
        expectedFirst += size;
      } else {
        if (s.size() != CELLS_PER_SECTOR) {
          throw new IOException("Non-sparse sector must have 1024 nodes, got " + s.size());
        }
        if ((s.rules() & ~ALL_RULES) != 0) {
          throw new IOException("Unknown sector rules: " + s.rules());
        }
        int expectedKinds = s.kind() == KIND_UNIFORM ? 1 : CELLS_PER_SECTOR;
        if (s.cellKinds().length != expectedKinds || s.heights().length != expectedKinds) {
          throw new IOException("Unexpected cellKinds/heights length for kind " + s.kind());
        }
        if ((s.rules() & RULE_WHOLE_CENTIMETRES) != 0) {
          int wholeCm = Math.round(s.heights()[0] * 100f);
          if (s.kind() != KIND_UNIFORM || s.cellKinds()[0] != NODE_EXACT
              || Float.floatToIntBits(wholeCm / 100f) != Float.floatToIntBits(s.heights()[0])) {
            throw new IOException("RULE_WHOLE_CENTIMETRES invalid for sector " + s.tileX() + "," + s.tileY());
          }
        }
        out.write(s.rules());
        out.write(s.cellKinds(), 0, expectedKinds);
        writeHeights(out, s.cellKinds(), s.heights());

        byte[] intra = s.intraLinks();
        for (int c = 0; c < CELLS_PER_SECTOR; c += 2) {
          int packed = (intra[c] & 0x0F) | ((intra[c + 1] & 0x0F) << 4);
          out.write(packed);
        }

        int[] links = s.links();
        byte[] presence = new byte[EDGE_LINKS / 8];
        for (int idx = 0; idx < EDGE_LINKS; idx++) {
          if (links[idx] >= 0) {
            presence[idx >> 3] |= (byte) (1 << (idx & 7));
          }
        }
        out.write(presence, 0, presence.length);
        for (int idx = 0; idx < EDGE_LINKS; idx++) {
          int target = links[idx];
          if (target < 0) {
            continue;
          }
          if (target >= nodeCount) {
            throw new IOException("Edge link target out of range: " + target);
          }
          writeSigned(out, (long) target - (expectedFirst + edgeCell(idx)));
        }
        expectedFirst += CELLS_PER_SECTOR;
      }
    }
    if (expectedFirst != nodeCount) {
      throw new IOException("Node count mismatch: expected " + nodeCount + ", got " + expectedFirst);
    }
  }

  private static void writeHeights(ByteArrayOutputStream out, byte[] kinds, float[] heights) throws IOException {
    long base = 0;
    boolean hasBase = false;
    int[] cmValues = new int[kinds.length];
    List<Integer> exceptionIndices = null;
    for (int k = 0; k < kinds.length; k++) {
      if (kinds[k] != NODE_EXACT) {
        continue;
      }
      int cm = Math.round(heights[k] * 100f);
      cmValues[k] = cm;
      if (!hasBase) {
        base = cm;
        hasBase = true;
      }
      if (Float.floatToIntBits(cm / 100f) != Float.floatToIntBits(heights[k])) {
        if (exceptionIndices == null) {
          exceptionIndices = new ArrayList<>();
        }
        exceptionIndices.add(k);
      }
    }
    writeSigned(out, base);
    for (int k = 0; k < kinds.length; k++) {
      if (kinds[k] == NODE_EXACT) {
        writeSigned(out, cmValues[k] - base);
      }
    }
    if (exceptionIndices == null || exceptionIndices.isEmpty()) {
      writeVarint(out, 0);
    } else {
      writeVarint(out, exceptionIndices.size());
      int prevK = 0;
      for (int idx : exceptionIndices) {
        writeVarint(out, idx - prevK);
        prevK = idx;
        int bits = Float.floatToRawIntBits(heights[idx]);
        out.write((bits >>> 24) & 0xFF);
        out.write((bits >>> 16) & 0xFF);
        out.write((bits >>> 8) & 0xFF);
        out.write(bits & 0xFF);
      }
    }
  }

  private static int compareRecords(int[] rx, int[] ry, int[] rz, int a, int b) {
    int cmp = Integer.compare(rx[a], rx[b]);
    if (cmp == 0) {
      cmp = Integer.compare(ry[a], ry[b]);
    }
    return cmp == 0 ? Integer.compare(rz[a], rz[b]) : cmp;
  }

  public static void writeVarint(OutputStream out, long value) throws IOException {
    if (value < 0) {
      throw new IOException("Negative unsigned varint: " + value);
    }
    long v = value;
    while ((v & ~0x7FL) != 0L) {
      out.write((int) ((v & 0x7FL) | 0x80L));
      v >>>= 7;
    }
    out.write((int) v);
  }

  public static void writeSigned(OutputStream out, long value) throws IOException {
    long encoded = (value << 1) ^ (value >> 63);
    long v = encoded;
    while ((v & ~0x7FL) != 0L) {
      out.write((int) ((v & 0x7FL) | 0x80L));
      v >>>= 7;
    }
    out.write((int) v);
  }

  /**
   * Strict self-validator mirroring {@code NavigationCodec.decode} checks byte-for-byte.
   */
  public static ValidationSummary validate(byte[] data) throws IOException {
    ByteBuffer in = ByteBuffer.wrap(data).order(ByteOrder.BIG_ENDIAN);
    if (in.remaining() < 24) {
      throw new IOException("Truncated header");
    }
    byte[] magic = new byte[4];
    in.get(magic);
    if (!Arrays.equals(magic, MAGIC)) {
      throw new IOException("Invalid magic");
    }
    int version = in.getInt();
    if (version != CONTAINER_VERSION) {
      throw new IOException("Unsupported version " + version);
    }
    int tiles = in.getInt();
    if (tiles < 1 || tiles > 1024) {
      throw new IOException("Invalid tiles " + tiles);
    }
    in.getLong(); // fingerprint
    int navLen = in.getInt();
    if (navLen < 0 || navLen > in.remaining()) {
      throw new IOException("Invalid navigationLength " + navLen);
    }
    ByteBuffer payload = in.slice(in.position(), navLen).order(ByteOrder.BIG_ENDIAN);
    in.position(in.position() + navLen);

    long sectorCount = readVarint(payload);
    long nodeCount = readVarint(payload);
    if (nodeCount < 0 || nodeCount > Integer.MAX_VALUE) {
      throw new IOException("Invalid nodeCount " + nodeCount);
    }
    long first = 0;
    long prevKey = Long.MIN_VALUE;
    int uniformCount = 0, denseCount = 0, sparseCount = 0;
    for (long s = 0; s < sectorCount; s++) {
      int tileX = readIntVarint(payload);
      int tileY = readIntVarint(payload);
      int layer = readU8(payload);
      int kind = readU8(payload);
      if (layer > MAX_LAYER || kind > KIND_SPARSE) {
        throw new IOException("Invalid sector header");
      }
      if (tileX < 0 || tileY < 0 || tileX >= tiles || tileY >= tiles) {
        throw new IOException("Sector outside map");
      }
      long key = sectorKey(tileX, tileY, layer);
      if (key <= prevKey) {
        throw new IOException("Sectors not sorted");
      }
      prevKey = key;
      if (kind == KIND_SPARSE) {
        sparseCount++;
        int size = readIntVarint(payload);
        if (size <= 0) {
          throw new IOException("Invalid sparse size " + size);
        }
        int prevX = -1, prevY = -1, prevZ = 0;
        for (int j = 0; j < size; j++) {
          int rx = readIntVarint(payload);
          int ry = readIntVarint(payload);
          int rz = readIntSigned(payload);
          if (rx / CELLS_PER_SIDE != tileX || ry / CELLS_PER_SIDE != tileY) {
            throw new IOException("Sparse record outside sector");
          }
          if (j > 0) {
            int cmp = Integer.compare(prevX, rx);
            if (cmp == 0) cmp = Integer.compare(prevY, ry);
            if (cmp == 0) cmp = Integer.compare(prevZ, rz);
            if (cmp > 0) {
              throw new IOException("Unsorted sparse records");
            }
          }
          prevX = rx; prevY = ry; prevZ = rz;
          int mask = readU8(payload);
          for (int d = 0; d < 4; d++) {
            if ((mask & (1 << d)) != 0) {
              long target = first + j + readSigned(payload);
              if (target < 0 || target >= nodeCount) {
                throw new IOException("Sparse link target out of range: " + target);
              }
            }
          }
        }
        first += size;
      } else {
        if (kind == KIND_UNIFORM) uniformCount++; else denseCount++;
        int rules = readU8(payload);
        if ((rules & ~ALL_RULES) != 0) {
          throw new IOException("Unknown rules " + rules);
        }
        int klen = kind == KIND_UNIFORM ? 1 : CELLS_PER_SECTOR;
        byte[] kinds = new byte[klen];
        payload.get(kinds);
        long base = readSigned(payload);
        float firstHeight = Float.NaN;
        for (int k = 0; k < klen; k++) {
          if (kinds[k] < NODE_EXACT || kinds[k] > NODE_BLOCKED) {
            throw new IOException("Invalid cell kind " + kinds[k]);
          }
          if (kinds[k] == NODE_EXACT) {
            long cm = base + readSigned(payload);
            if (k == 0) firstHeight = ((int) cm) / 100f;
          }
        }
        long exCount = readVarint(payload);
        int ek = 0;
        for (long e = 0; e < exCount; e++) {
          ek += readIntVarint(payload);
          if (ek < 0 || ek >= klen || kinds[ek] != NODE_EXACT) {
            throw new IOException("Invalid height exception");
          }
          float h = Float.intBitsToFloat(payload.getInt());
          if (ek == 0) firstHeight = h;
        }
        if ((rules & RULE_WHOLE_CENTIMETRES) != 0) {
          int wholeCm = Math.round(firstHeight * 100f);
          if (kind != KIND_UNIFORM || kinds[0] != NODE_EXACT
              || Float.floatToIntBits(wholeCm / 100f) != Float.floatToIntBits(firstHeight)) {
            throw new IOException("Whole-centimetre rule violated");
          }
        }
        // intra links
        if (payload.remaining() < CELLS_PER_SECTOR / 2 + EDGE_LINKS / 8) {
          throw new IOException("Truncated intra/edge data");
        }
        payload.position(payload.position() + CELLS_PER_SECTOR / 2);
        byte[] pres = new byte[EDGE_LINKS / 8];
        payload.get(pres);
        for (int idx = 0; idx < EDGE_LINKS; idx++) {
          if ((pres[idx >> 3] & (1 << (idx & 7))) != 0) {
            long target = first + edgeCell(idx) + readSigned(payload);
            if (target < 0 || target >= nodeCount) {
              throw new IOException("Edge link target out of range: " + target);
            }
          }
        }
        first += CELLS_PER_SECTOR;
      }
    }
    if (payload.remaining() != 0) {
      throw new IOException("Unconsumed payload bytes: " + payload.remaining());
    }
    if (first != nodeCount) {
      throw new IOException("Node count mismatch");
    }

    int blockedEntries = in.getInt();
    if (blockedEntries < 0 || blockedEntries > in.remaining()) {
      throw new IOException("Invalid blocked entry count");
    }
    int blockedNodeTotal = 0;
    Set<String> keys = new HashSet<>();
    for (int e = 0; e < blockedEntries; e++) {
      byte type = (byte) readU8(in);
      if (type < 0 || type > 7) {
        throw new IOException("Invalid blocked type " + type);
      }
      short id = in.getShort();
      int count = readIntVarint(in);
      long val = 0;
      for (int i = 0; i < count; i++) {
        val = i == 0 ? readVarint(in) : val + readVarint(in);
        if (val > Integer.MAX_VALUE || val >= nodeCount) {
          throw new IOException("Blocked node id out of range: " + val);
        }
      }
      blockedNodeTotal += count;
      if (!keys.add(type + ":" + id)) {
        throw new IOException("Duplicate blocked key " + type + ":" + id);
      }
    }
    if (in.remaining() != 0) {
      throw new IOException("Unconsumed container bytes: " + in.remaining());
    }
    return new ValidationSummary(tiles, (int) sectorCount, (int) nodeCount, uniformCount, denseCount, sparseCount, blockedEntries, blockedNodeTotal);
  }

  public record ValidationSummary(
      int tiles,
      int sectors,
      int nodes,
      int uniformSectors,
      int denseSectors,
      int sparseSectors,
      int blockedEntries,
      int blockedNodes
  ) {
  }

  private static int readU8(ByteBuffer in) throws IOException {
    if (!in.hasRemaining()) throw new IOException("Truncated");
    return in.get() & 0xFF;
  }

  private static long readVarint(ByteBuffer in) throws IOException {
    long v = 0;
    for (int shift = 0; shift < 64; shift += 7) {
      int b = readU8(in);
      v |= (long) (b & 0x7F) << shift;
      if ((b & 0x80) == 0) return v;
    }
    throw new IOException("Varint too long");
  }

  private static long readSigned(ByteBuffer in) throws IOException {
    long raw = readVarint(in);
    return (raw >>> 1) ^ -(raw & 1);
  }

  private static int readIntVarint(ByteBuffer in) throws IOException {
    long v = readVarint(in);
    if (v < 0 || v > Integer.MAX_VALUE) throw new IOException("Out of range " + v);
    return (int) v;
  }

  private static int readIntSigned(ByteBuffer in) throws IOException {
    long v = readSigned(in);
    if (v < Integer.MIN_VALUE || v > Integer.MAX_VALUE) throw new IOException("Out of range " + v);
    return (int) v;
  }
}
