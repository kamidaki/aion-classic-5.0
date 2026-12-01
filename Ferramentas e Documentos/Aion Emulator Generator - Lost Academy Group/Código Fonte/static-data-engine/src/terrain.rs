use eg_client_parser::{PakArchive, decode_bxml_to_xml_string, decode_xml_bytes_to_utf8, is_bxml};
use eg_core::{DiagnosticCertainty, EgError, EgResult, TaskCancellation, TaskHandle};
use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpawnHeightAnomaly {
    pub map_id: u32,
    pub map_name: String,
    pub npc_id: u32,
    pub xml_relative_path: String,
    pub line_number: usize,
    pub x: f32,
    pub y: f32,
    pub emulator_z: f32,
    pub client_terrain_z: f32,
    pub delta_z: f32,
    pub spot_line_original: String,
    pub spot_line_suggested: String,
    pub certainty: DiagnosticCertainty,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SpawnTerrainAuditReport {
    pub maps_loaded: usize,
    pub maps_skipped_no_terrain: usize,
    pub spots_checked: usize,
    pub anomalies: Vec<SpawnHeightAnomaly>,
    pub notes: Vec<String>,
}

/// Parsed CryEngine / Aion `land_map.h32` terrain grid (3 bytes per vertex, column-major `y + x * N`).
#[derive(Debug, Clone)]
pub struct LandMapTerrain {
    pub grid_size: usize,
    pub unit_size: f32,
    pub heights: Vec<f32>,
}

impl LandMapTerrain {
    pub fn parse_h32(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 12 || bytes.len() % 3 != 0 {
            return None;
        }
        let num_verts = bytes.len() / 3;
        let grid_size = (num_verts as f64).sqrt().round() as usize;
        if grid_size < 2 || grid_size * grid_size != num_verts {
            return None;
        }
        let mut heights = Vec::with_capacity(num_verts);
        for chunk in bytes.chunks_exact(3) {
            let raw_h = u16::from_le_bytes([chunk[0], chunk[1]]);
            let mat = chunk[2];
            if (mat & 0x3F) == 0x3F {
                heights.push(f32::NAN);
            } else {
                heights.push((raw_h as f32) / 32.0);
            }
        }
        Some(Self {
            grid_size,
            unit_size: 2.0,
            heights,
        })
    }

    #[inline]
    fn vertex(&self, x_idx: usize, y_idx: usize) -> f32 {
        self.heights[y_idx + x_idx * self.grid_size]
    }

    pub fn sample_z(&self, x: f32, y: f32) -> Option<f32> {
        if !x.is_finite() || !y.is_finite() || x < 0.0 || y < 0.0 {
            return None;
        }
        let fx = x / self.unit_size;
        let fy = y / self.unit_size;
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        if x0 + 1 >= self.grid_size || y0 + 1 >= self.grid_size {
            return None;
        }
        let z00 = self.vertex(x0, y0);
        let z10 = self.vertex(x0 + 1, y0);
        let z01 = self.vertex(x0, y0 + 1);
        let z11 = self.vertex(x0 + 1, y0 + 1);
        if z00.is_nan() || z10.is_nan() || z01.is_nan() || z11.is_nan() {
            return None;
        }
        let dx = fx - (x0 as f32);
        let dy = fy - (y0 as f32);
        let z = if dx + dy <= 1.0 {
            z00 + dx * (z10 - z00) + dy * (z01 - z00)
        } else {
            z11 + (1.0 - dx) * (z01 - z11) + (1.0 - dy) * (z10 - z11)
        };
        Some(z)
    }
}

pub fn audit_npc_spawns_against_client_terrain(
    client_root: &Path,
    emulator_root: &Path,
    task: Option<&TaskHandle>,
    cancel: Option<&TaskCancellation>,
) -> EgResult<SpawnTerrainAuditReport> {
    let mut report = SpawnTerrainAuditReport::default();
    let spawns_dir = emulator_root
        .join("data")
        .join("static_data")
        .join("spawns")
        .join("Npcs");
    if !spawns_dir.is_dir() {
        report
            .notes
            .push("Diretório data/static_data/spawns/Npcs não encontrado no emulador.".into());
        return Ok(report);
    }

    let mut world_map = load_client_world_map_names(client_root);
    for (id, cname) in load_emulator_world_map_names(emulator_root) {
        world_map.entry(id).or_insert(cname);
    }
    if world_map.is_empty() {
        report
            .notes
            .push("WorldId.xml / world_maps.xml não encontrados; comparação Z-height ignorada.".into());
        return Ok(report);
    }

    let mut spawn_files: Vec<PathBuf> = WalkDir::new(&spawns_dir)
        .into_iter()
        .flatten()
        .filter(|e| {
            e.file_type().is_file()
                && e.path()
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("xml"))
                    .unwrap_or(false)
        })
        .map(|e| e.into_path())
        .collect();
    spawn_files.sort();

    let mut terrain_cache: BTreeMap<u32, Option<LandMapTerrain>> = BTreeMap::new();
    let total_files = spawn_files.len();

    for (idx, file_path) in spawn_files.iter().enumerate() {
        if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
            return Err(EgError::Cancelled);
        }
        if let Some(t) = task {
            if idx % 10 == 0 || idx + 1 == total_files {
                t.update(
                    "Comparando Z-height de spawns ↔ terreno do cliente",
                    idx + 1,
                    total_files.max(1),
                    0,
                    0,
                    file_path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default(),
                );
            }
        }
        let Ok(raw) = std::fs::read_to_string(file_path) else {
            continue;
        };
        let rel_path = file_path
            .strip_prefix(emulator_root)
            .unwrap_or(file_path)
            .display()
            .to_string()
            .replace('\\', "/");

        let mut current_map_id: Option<u32> = None;
        let mut current_npc_id: Option<u32> = None;

        for (line_idx, line) in raw.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("<spawn_map") {
                current_map_id = extract_xml_attr(trimmed, "map_id").and_then(|v| v.parse().ok());
                continue;
            }
            if trimmed.starts_with("<spawn ") {
                current_npc_id = extract_xml_attr(trimmed, "npc_id").and_then(|v| v.parse().ok());
                continue;
            }
            if !trimmed.starts_with("<spot") {
                continue;
            }
            let (Some(map_id), Some(npc_id)) = (current_map_id, current_npc_id) else {
                continue;
            };
            let Some(map_name) = world_map.get(&map_id) else {
                continue;
            };
            let terrain_opt = terrain_cache.entry(map_id).or_insert_with(|| {
                match load_client_level_terrain(client_root, map_name) {
                    Some(t) => {
                        report.maps_loaded += 1;
                        Some(t)
                    }
                    None => {
                        report.maps_skipped_no_terrain += 1;
                        None
                    }
                }
            });
            let Some(terrain) = terrain_opt.as_ref() else {
                continue;
            };
            let Some(x) = extract_xml_attr(trimmed, "x").and_then(|v| v.parse::<f32>().ok()) else {
                continue;
            };
            let Some(y) = extract_xml_attr(trimmed, "y").and_then(|v| v.parse::<f32>().ok()) else {
                continue;
            };
            let Some(emu_z) = extract_xml_attr(trimmed, "z").and_then(|v| v.parse::<f32>().ok()) else {
                continue;
            };
            if emu_z <= 0.0 {
                continue;
            }
            report.spots_checked += 1;
            if let Some(terrain_z) = terrain.sample_z(x, y) {
                let delta = emu_z - terrain_z;
                if delta < -1.5 && report.anomalies.len() < 500 {
                    let suggested_z = format!("{:.3}", terrain_z + 0.15);
                    let suggested_line = replace_xml_attr(line, "z", &suggested_z);
                    report.anomalies.push(SpawnHeightAnomaly {
                        map_id,
                        map_name: map_name.clone(),
                        npc_id,
                        xml_relative_path: rel_path.clone(),
                        line_number: line_idx + 1,
                        x,
                        y,
                        emulator_z: emu_z,
                        client_terrain_z: terrain_z,
                        delta_z: delta,
                        spot_line_original: line.to_string(),
                        spot_line_suggested: suggested_line,
                        certainty: DiagnosticCertainty::Probable,
                    });
                }
            }
        }
    }

    report.notes.push(format!(
        "Verificados {} spots em {} mapas com terreno ativo ({} mapas pulados sem terreno/cutout).",
        report.spots_checked, report.maps_loaded, report.maps_skipped_no_terrain
    ));
    Ok(report)
}

pub fn load_client_world_map_names(client_root: &Path) -> BTreeMap<u32, String> {
    let mut map = BTreeMap::new();
    let pak_path = client_root.join("data").join("world").join("world.pak");
    if !pak_path.is_file() {
        return map;
    }
    let Ok(pak) = PakArchive::open(&pak_path) else {
        return map;
    };
    let Some(entry) = pak.find_entry_ci("WorldId.xml") else {
        return map;
    };
    let Ok(raw) = pak.read_entry(&pak_path, entry) else {
        return map;
    };
    let xml = if is_bxml(&raw) {
        decode_bxml_to_xml_string(&raw).ok()
    } else {
        decode_xml_bytes_to_utf8(&raw).ok()
    };
    let Some(xml) = xml else { return map };
    let mut reader = Reader::from_str(&xml);
    let mut buf = Vec::new();
    let mut current_id: Option<u32> = None;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                if e.name().as_ref().eq_ignore_ascii_case(b"data") {
                    current_id = None;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref().eq_ignore_ascii_case(b"id") {
                            if let Ok(v) = attr.unescape_value() {
                                current_id = v.trim().parse::<u32>().ok();
                            }
                        }
                    }
                }
            }
            Ok(Event::Text(t)) => {
                if let Some(id) = current_id {
                    if let Ok(txt) = t.unescape() {
                        let name = txt.trim();
                        if !name.is_empty() {
                            map.insert(id, name.to_string());
                        }
                    }
                }
            }
            Ok(Event::End(e)) => {
                if e.name().as_ref().eq_ignore_ascii_case(b"data") {
                    current_id = None;
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    map
}

pub fn load_emulator_world_map_names(emulator_root: &Path) -> BTreeMap<u32, String> {
    let mut map = BTreeMap::new();
    let wm_path = emulator_root
        .join("data")
        .join("static_data")
        .join("world_maps.xml");
    let Ok(xml) = std::fs::read_to_string(&wm_path) else {
        return map;
    };
    let mut reader = Reader::from_str(&xml);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                if e.name().as_ref().eq_ignore_ascii_case(b"map") {
                    let mut id: Option<u32> = None;
                    let mut cname: Option<String> = None;
                    for attr in e.attributes().flatten() {
                        let k = String::from_utf8_lossy(attr.key.as_ref());
                        if k.eq_ignore_ascii_case("id") {
                            if let Ok(v) = attr.unescape_value() {
                                id = v.trim().parse::<u32>().ok();
                            }
                        } else if k.eq_ignore_ascii_case("cname") {
                            if let Ok(v) = attr.unescape_value() {
                                let t = v.trim();
                                if !t.is_empty() {
                                    cname = Some(t.to_string());
                                }
                            }
                        }
                    }
                    if let (Some(mid), Some(cn)) = (id, cname) {
                        map.insert(mid, cn);
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    map
}

fn load_client_level_terrain(client_root: &Path, map_name: &str) -> Option<LandMapTerrain> {
    let level_dir = client_root.join("Levels").join(map_name);
    if !level_dir.is_dir() {
        return None;
    }
    let mut z_level_paks = Vec::new();
    let mut z_other_paks = Vec::new();
    let mut level_paks = Vec::new();
    let mut other_paks = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&level_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let name_lower = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if !name_lower.ends_with(".pak") {
                continue;
            }
            if name_lower.starts_with("z_") && name_lower.contains("level") {
                z_level_paks.push(p);
            } else if name_lower.starts_with("z_") {
                z_other_paks.push(p);
            } else if name_lower == "level.pak" {
                level_paks.push(p);
            } else {
                other_paks.push(p);
            }
        }
    }
    z_level_paks.sort_by(|a, b| b.cmp(a));
    z_other_paks.sort_by(|a, b| b.cmp(a));
    level_paks.sort();
    other_paks.sort();
    let mut ordered = Vec::new();
    ordered.extend(z_level_paks);
    ordered.extend(z_other_paks);
    ordered.extend(level_paks);
    ordered.extend(other_paks);

    for pak_path in &ordered {
        if let Ok(pak) = PakArchive::open(pak_path) {
            if let Some(entry) = pak.find_entry_ci("leveldata.xml") {
                if let Ok(raw) = pak.read_entry(pak_path, entry) {
                    let xml = if is_bxml(&raw) {
                        decode_bxml_to_xml_string(&raw).ok()
                    } else {
                        decode_xml_bytes_to_utf8(&raw).ok()
                    };
                    if let Some(txt) = xml {
                        let lower = txt.to_ascii_lowercase();
                        if lower.contains("render_terrain=\"0\"")
                            || lower.contains("useterrain=\"0\"")
                            || lower.contains("use_terrain=\"0\"")
                        {
                            return None;
                        }
                    }
                }
                break;
            }
        }
    }

    for pak_path in &ordered {
        if let Ok(pak) = PakArchive::open(pak_path) {
            if let Some(entry) = pak.find_entry_ci("land_map.h32") {
                if let Ok(raw) = pak.read_entry(pak_path, entry) {
                    if let Some(terrain) = LandMapTerrain::parse_h32(&raw) {
                        return Some(terrain);
                    }
                }
            }
        }
    }
    None
}

fn extract_xml_attr<'a>(line: &'a str, attr_name: &str) -> Option<&'a str> {
    let needle = format!("{attr_name}=\"");
    let pos = line.find(&needle)?;
    let rest = &line[pos + needle.len()..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

pub fn replace_xml_attr(line: &str, attr_name: &str, new_val: &str) -> String {
    let needle = format!("{attr_name}=\"");
    if let Some(pos) = line.find(&needle) {
        let start = pos + needle.len();
        if let Some(rel_end) = line[start..].find('"') {
            let mut out = String::with_capacity(line.len() + 8);
            out.push_str(&line[..start]);
            out.push_str(new_val);
            out.push_str(&line[start + rel_end..]);
            return out;
        }
    }
    line.to_string()
}
