use chrono::{DateTime, Utc};
use eg_client_parser::{
    ClientXmlRecord, PakArchive, decode_bxml_to_xml_string, decode_xml_bytes_to_utf8,
    extract_xml_records, is_bxml,
};
use eg_core::{DiagnosticCertainty, EgError, EgResult, TaskCancellation, TaskHandle};
use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticMappingRule {
    pub domain: String,
    pub client_pak_candidates: Vec<String>,
    pub client_entry_names: Vec<String>,
    pub client_record_tags: Vec<String>,
    pub server_static_data_rel: String,
    pub server_record_tags: Vec<String>,
    pub server_java_holder: String,
    pub server_only_protected_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaticDataDomainAudit {
    pub domain: String,
    pub client_source_found: Option<String>,
    pub server_target_found: bool,
    pub server_target_path: String,
    pub server_java_holder: String,
    pub client_record_count: usize,
    pub server_record_count: usize,
    pub matched_ids: usize,
    pub missing_in_server_count: usize,
    pub server_only_custom_count: usize,
    pub coverage_percent: f64,
    pub sample_missing_ids: Vec<u64>,
    pub sample_server_only_ids: Vec<u64>,
    pub notes: Vec<String>,
}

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaticDataAuditReport {
    pub client_root: String,
    pub emulator_root: String,
    pub region_tag: String,
    pub analyzed_at: DateTime<Utc>,
    pub total_domains: usize,
    pub domains_mapped: usize,
    pub total_missing_in_server: usize,
    pub total_server_only_custom: usize,
    pub domains: Vec<StaticDataDomainAudit>,
    #[serde(default)]
    pub spawn_terrain: Option<SpawnTerrainAuditReport>,
}

pub struct StaticDataEngine {
    rules: Vec<SemanticMappingRule>,
}

impl Default for StaticDataEngine {
    fn default() -> Self {
        Self::classic_50_eu()
    }
}

impl StaticDataEngine {
    /// Default semantic mapping matrix derived from Phase 0 audit of Aion Classic 5.0 + 268 Python parsers.
    pub fn classic_50_eu() -> Self {
        Self {
            rules: vec![
                SemanticMappingRule {
                    domain: "items".into(),
                    client_pak_candidates: vec![
                        "data/europe/Items/Items.pak".into(),
                        "data/items/items.pak".into(),
                    ],
                    client_entry_names: vec!["client_items.xml".into()],
                    client_record_tags: vec!["client_item".into()],
                    server_static_data_rel: "items/item_templates.xml".into(),
                    server_record_tags: vec!["item_template".into()],
                    server_java_holder: "com.aionemu.gameserver.dataholders.ItemData".into(),
                    server_only_protected_fields: vec!["name_pt".into(), "desc_pt".into()],
                },
                SemanticMappingRule {
                    domain: "npcs".into(),
                    client_pak_candidates: vec![
                        "data/europe/Npcs/Npcs.pak".into(),
                        "data/npcs/npcs.pak".into(),
                    ],
                    client_entry_names: vec!["client_npcs.xml".into()],
                    client_record_tags: vec!["npc_client".into()],
                    server_static_data_rel: "npcs".into(),
                    server_record_tags: vec!["npc_template".into()],
                    server_java_holder: "com.aionemu.gameserver.dataholders.NpcData".into(),
                    server_only_protected_fields: vec![
                        "level".into(),
                        "maxHp".into(),
                        "rank".into(),
                        "rating".into(),
                        "group_drop".into(),
                        "attack".into(),
                    ],
                },
                SemanticMappingRule {
                    domain: "skills".into(),
                    client_pak_candidates: vec!["data/skills/skills.pak".into()],
                    client_entry_names: vec!["client_skills.xml".into()],
                    client_record_tags: vec!["skill_base_client".into()],
                    server_static_data_rel: "skills/skill_templates.xml".into(),
                    server_record_tags: vec!["skill_template".into()],
                    server_java_holder: "com.aionemu.gameserver.dataholders.SkillData".into(),
                    server_only_protected_fields: vec!["name_pt".into()],
                },
                SemanticMappingRule {
                    domain: "quests".into(),
                    client_pak_candidates: vec![
                        "data/europe/Quest/Quest.pak".into(),
                        "data/Quest/Quest.pak".into(),
                    ],
                    client_entry_names: vec!["quest.xml".into()],
                    client_record_tags: vec!["quest".into()],
                    server_static_data_rel: "quest_data/quest_data.xml".into(),
                    server_record_tags: vec!["quest".into()],
                    server_java_holder: "com.aionemu.gameserver.dataholders.QuestsData".into(),
                    server_only_protected_fields: vec!["name_pt".into()],
                },
                SemanticMappingRule {
                    domain: "worlds".into(),
                    client_pak_candidates: vec!["data/world/world.pak".into()],
                    client_entry_names: vec!["WorldId.xml".into()],
                    client_record_tags: vec!["data".into()],
                    server_static_data_rel: "world_maps.xml".into(),
                    server_record_tags: vec!["map".into()],
                    server_java_holder: "com.aionemu.gameserver.dataholders.WorldMapsData".into(),
                    server_only_protected_fields: vec!["twin_count".into(), "max_user".into()],
                },
                SemanticMappingRule {
                    domain: "gatherables".into(),
                    client_pak_candidates: vec!["data/Gather/Gather.pak".into()],
                    client_entry_names: vec!["gather_src.xml".into()],
                    client_record_tags: vec!["gather_src".into()],
                    server_static_data_rel: "gatherables/gatherable_templates.xml".into(),
                    server_record_tags: vec!["gatherable_template".into()],
                    server_java_holder: "com.aionemu.gameserver.dataholders.GatherableData".into(),
                    server_only_protected_fields: vec![],
                },
                SemanticMappingRule {
                    domain: "recipes".into(),
                    client_pak_candidates: vec!["data/items/items.pak".into()],
                    client_entry_names: vec!["client_combine_recipe.xml".into()],
                    client_record_tags: vec!["combine_recipe".into()],
                    server_static_data_rel: "recipe/recipe_templates.xml".into(),
                    server_record_tags: vec!["recipe_template".into()],
                    server_java_holder: "com.aionemu.gameserver.dataholders.RecipeData".into(),
                    server_only_protected_fields: vec![],
                },
                SemanticMappingRule {
                    domain: "titles".into(),
                    client_pak_candidates: vec!["data/PC/PC.pak".into()],
                    client_entry_names: vec!["client_titles.xml".into()],
                    client_record_tags: vec!["client_title".into()],
                    server_static_data_rel: "player_titles.xml".into(),
                    server_record_tags: vec!["title".into()],
                    server_java_holder: "com.aionemu.gameserver.dataholders.TitleData".into(),
                    server_only_protected_fields: vec!["available".into()],
                },
                SemanticMappingRule {
                    domain: "pets".into(),
                    client_pak_candidates: vec!["data/func_pet/func_pet.pak".into()],
                    client_entry_names: vec!["toypets.xml".into()],
                    client_record_tags: vec!["toypet".into()],
                    server_static_data_rel: "pets/pets.xml".into(),
                    server_record_tags: vec!["pet".into()],
                    server_java_holder: "com.aionemu.gameserver.dataholders.PetData".into(),
                    server_only_protected_fields: vec![],
                },
                SemanticMappingRule {
                    domain: "goodslists".into(),
                    client_pak_candidates: vec![
                        "data/europe/Npcs/Npcs.pak".into(),
                        "data/npcs/npcs.pak".into(),
                    ],
                    client_entry_names: vec!["client_npc_goodslist.xml".into()],
                    client_record_tags: vec!["goodslist".into()],
                    server_static_data_rel: "goodslists/goodslists.xml".into(),
                    server_record_tags: vec!["list".into()],
                    server_java_holder: "com.aionemu.gameserver.dataholders.GoodsListData".into(),
                    server_only_protected_fields: vec![],
                },
                SemanticMappingRule {
                    domain: "moros".into(),
                    client_pak_candidates: vec!["data/PC/PC.pak".into()],
                    client_entry_names: vec!["client_moros_setting.xml".into()],
                    client_record_tags: vec!["client_moros_setting".into(), "moros_setting".into()],
                    server_static_data_rel: "moros/moros.xml".into(),
                    server_record_tags: vec!["level".into(), "moros".into()],
                    server_java_holder: "com.aionemu.gameserver.dataholders.MorosData".into(),
                    server_only_protected_fields: vec![],
                },
                SemanticMappingRule {
                    domain: "storybook".into(),
                    client_pak_candidates: vec!["data/PC/PC.pak".into()],
                    client_entry_names: vec!["client_storybook.xml".into()],
                    client_record_tags: vec!["client_storybook".into()],
                    server_static_data_rel: "storybook/storybook.xml".into(),
                    server_record_tags: vec!["storybook".into(), "book".into()],
                    server_java_holder: "com.aionemu.gameserver.dataholders.StorybookData".into(),
                    server_only_protected_fields: vec![],
                },
            ],
        }
    }

    pub fn rules(&self) -> &[SemanticMappingRule] {
        &self.rules
    }

    /// Executes full semantic mapping audit comparing client `DATA/` against emulator `static_data/`.
    pub fn audit(
        &self,
        client_root: &Path,
        emulator_root: &Path,
        region_tag: &str,
        task: Option<&TaskHandle>,
        cancel: Option<&TaskCancellation>,
    ) -> EgResult<StaticDataAuditReport> {
        let sd_root = emulator_root.join("data").join("static_data");
        let total_domains = self.rules.len();
        let mut domains = Vec::with_capacity(total_domains);
        let mut total_missing = 0usize;
        let mut total_server_only = 0usize;

        for (idx, rule) in self.rules.iter().enumerate() {
            if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                return Err(EgError::Cancelled);
            }
            if let Some(t) = task {
                t.update(
                    format!("Auditando static_data: {}", rule.domain),
                    idx,
                    total_domains,
                    0,
                    0,
                    format!("Comparando IDs cliente ↔ {}...", rule.server_static_data_rel),
                );
            }

            let (client_src, client_ids) = load_client_domain_ids(client_root, rule);
            let server_path = sd_root.join(&rule.server_static_data_rel);
            let server_exists = server_path.exists();
            let server_ids = if server_exists {
                load_server_domain_ids(&server_path, &rule.server_record_tags)
            } else {
                BTreeSet::new()
            };

            let matched = client_ids.intersection(&server_ids).count();
            let missing_in_server: Vec<u64> = client_ids.difference(&server_ids).copied().collect();
            let server_only: Vec<u64> = server_ids.difference(&client_ids).copied().collect();

            let coverage = if client_ids.is_empty() {
                if server_exists { 100.0 } else { 0.0 }
            } else {
                (matched as f64 / client_ids.len() as f64) * 100.0
            };

            total_missing += missing_in_server.len();
            total_server_only += server_only.len();

            let mut notes = Vec::new();
            if !rule.server_only_protected_fields.is_empty() {
                notes.push(format!(
                    "Campos exclusivos do servidor protegidos contra sobrescrita: {}",
                    rule.server_only_protected_fields.join(", ")
                ));
            }
            if !server_exists {
                notes.push(format!(
                    "Arquivo/diretório '{}' ausente em data/static_data/.",
                    rule.server_static_data_rel
                ));
            }

            domains.push(StaticDataDomainAudit {
                domain: rule.domain.clone(),
                client_source_found: client_src,
                server_target_found: server_exists,
                server_target_path: server_path.display().to_string(),
                server_java_holder: rule.server_java_holder.clone(),
                client_record_count: client_ids.len(),
                server_record_count: server_ids.len(),
                matched_ids: matched,
                missing_in_server_count: missing_in_server.len(),
                server_only_custom_count: server_only.len(),
                coverage_percent: (coverage * 100.0).round() / 100.0,
                sample_missing_ids: missing_in_server.into_iter().take(30).collect(),
                sample_server_only_ids: server_only.into_iter().take(20).collect(),
                notes,
            });
        }

        let spawn_terrain =
            audit_npc_spawns_against_client_terrain(client_root, emulator_root, task, cancel).ok();

        if let Some(t) = task {
            let anom_cnt = spawn_terrain
                .as_ref()
                .map(|s| s.anomalies.len())
                .unwrap_or(0);
            t.update(
                "Static Data Engine concluído",
                total_domains,
                total_domains,
                0,
                0,
                format!(
                    "{total_domains} domínios mapeados, {total_missing} IDs ausentes, {anom_cnt} anomalias Z prováveis"
                ),
            );
        }

        let domains_mapped = domains
            .iter()
            .filter(|d| d.client_source_found.is_some() && d.server_target_found)
            .count();

        Ok(StaticDataAuditReport {
            client_root: client_root.display().to_string(),
            emulator_root: emulator_root.display().to_string(),
            region_tag: region_tag.to_string(),
            analyzed_at: Utc::now(),
            total_domains,
            domains_mapped,
            total_missing_in_server: total_missing,
            total_server_only_custom: total_server_only,
            domains,
            spawn_terrain,
        })
    }
}

/// Verified Aion Classic 5.0 heading conversion (`mission_mission0.xml` Angles Z → server heading 0..119, 96.1% exact).
pub fn convert_client_angle_z_to_heading(angle_z: f64) -> u8 {
    let raw = ((angle_z + 0.5) / 3.0).floor() as i64 - 30;
    raw.rem_euclid(120) as u8
}

/// Verified Aion Classic 5.0 walker route ID hashing (`SHA1(route_name.utf8).to_uppercase()`).
pub fn compute_walker_route_id(route_name: &str) -> String {
    let mut h = Sha1::new();
    h.update(route_name.as_bytes());
    hex::encode_upper(h.finalize())
}

/// Verified Aion Classic 5.0 skill cooldown conversion (`delay_time` ms → tenths of second).
pub fn convert_skill_cooldown(delay_time_ms: u64) -> u64 {
    delay_time_ms / 100
}

/// Verified Aion Classic 5.0 weapon attack range conversion (meters → mm).
pub fn convert_weapon_attack_range_mm(meters: f64) -> i32 {
    (meters * 1000.0).round() as i32
}

/// Generates an emulator-compatible `<item_template>` XML fragment from a parsed client `<client_item>` record.
pub fn generate_item_template_xml(rec: &ClientXmlRecord, resolved_name_id: Option<u32>) -> String {
    let id = rec.id.unwrap_or(0);
    let cname = rec.name.as_deref().unwrap_or("unknown_item");
    let level = rec.fields.get("level").map(String::as_str).unwrap_or("1");
    let quality = rec
        .fields
        .get("quality")
        .map(|q| q.to_ascii_uppercase())
        .unwrap_or_else(|| "COMMON".to_string());
    let max_stack = rec
        .fields
        .get("max_stack_count")
        .map(String::as_str)
        .unwrap_or("1");
    let mask = compute_classic50_item_mask(&rec.fields);
    let name_id = resolved_name_id.unwrap_or(0);

    format!(
        "    <item_template id=\"{id}\" name=\"{cname}\" desc=\"{name_id}\" level=\"{level}\" mask=\"{mask}\" max_stack_count=\"{max_stack}\" item_quality=\"{quality}\" />"
    )
}

/// Computes `ItemMask.java` bitmask following verified `sync_50_item_masks.py` rules.
pub fn compute_classic50_item_mask(fields: &std::collections::HashMap<String, String>) -> u32 {
    let is_true = |k: &str| -> bool {
        fields
            .get(k)
            .map(|v| matches!(v.trim().to_ascii_uppercase().as_str(), "1" | "TRUE"))
            .unwrap_or(false)
    };
    let mut mask = 0u32;
    if is_true("lore") { mask |= 1 << 0; }
    if is_true("can_exchange") { mask |= 1 << 1; }
    if is_true("can_sell_to_npc") { mask |= 1 << 2; }
    if is_true("can_deposit_to_character_warehouse") { mask |= 1 << 3; }
    if is_true("can_deposit_to_account_warehouse") { mask |= 1 << 4; }
    if is_true("can_deposit_to_guild_warehouse") { mask |= 1 << 5; }
    if is_true("breakable") {
        mask |= (1 << 6) | (1 << 14);
    }
    if is_true("soul_bind") { mask |= 1 << 7; }
    if is_true("remove_when_logout") { mask |= 1 << 8; }
    if is_true("no_enchant") { mask |= 1 << 9; }
    if is_true("can_proc_enchant") { mask |= 1 << 10; }
    if is_true("can_composite_weapon") { mask |= 1 << 11; }
    if fields.get("cannot_changeskin").map(|v| v.trim() == "0").unwrap_or(false) {
        mask |= 1 << 12;
    }
    if is_true("can_split") { mask |= 1 << 13; }
    if fields
        .get("can_dye")
        .map(|v| !matches!(v.trim().to_ascii_uppercase().as_str(), "" | "0" | "FALSE"))
        .unwrap_or(false)
    {
        mask |= 1 << 15;
    }
    mask
}

fn load_client_domain_ids(client_root: &Path, rule: &SemanticMappingRule) -> (Option<String>, BTreeSet<u64>) {
    let mut ids = BTreeSet::new();
    let tag_refs: Vec<&str> = rule.client_record_tags.iter().map(String::as_str).collect();

    for rel_pak in &rule.client_pak_candidates {
        let pak_path = client_root.join(rel_pak.replace('/', "\\"));
        if !pak_path.is_file() {
            continue;
        }
        let Ok(pak) = PakArchive::open(&pak_path) else {
            continue;
        };
        for entry_name in &rule.client_entry_names {
            if let Some(entry) = pak.find_entry_ci(entry_name) {
                if let Ok(raw) = pak.read_entry(&pak_path, entry) {
                    let xml_opt = if is_bxml(&raw) {
                        decode_bxml_to_xml_string(&raw).ok()
                    } else {
                        decode_xml_bytes_to_utf8(&raw).ok()
                    };
                    if let Some(xml) = xml_opt {
                        if let Ok(mut recs) = extract_xml_records(&xml, &tag_refs, 300_000) {
                            if recs.is_empty() {
                                recs = extract_xml_records(&xml, &[], 300_000).unwrap_or_default();
                            }
                            for r in recs {
                                if let Some(id) = r.id.or_else(|| {
                                    r.fields
                                        .get("level")
                                        .and_then(|v| v.trim().parse::<u64>().ok())
                                }) {
                                    ids.insert(id);
                                }
                            }
                            return (Some(format!("{rel_pak}::{}", entry.name)), ids);
                        }
                    }
                }
            }
        }
    }
    (None, ids)
}

fn load_server_domain_ids(server_path: &Path, record_tags: &[String]) -> BTreeSet<u64> {
    let mut ids = BTreeSet::new();
    let mut xml_files: Vec<PathBuf> = Vec::new();
    if server_path.is_file() {
        xml_files.push(server_path.to_path_buf());
    } else if server_path.is_dir() {
        for e in WalkDir::new(server_path).into_iter().flatten() {
            if e.file_type().is_file()
                && e.path()
                    .extension()
                    .and_then(|x| x.to_str())
                    .map(|x| x.eq_ignore_ascii_case("xml"))
                    .unwrap_or(false)
            {
                xml_files.push(e.into_path());
            }
        }
    }

    for f in xml_files {
        let Ok(content) = std::fs::read_to_string(&f) else {
            continue;
        };
        let mut reader = Reader::from_str(&content);
        let mut buf = Vec::new();
        let mut tag_map: BTreeMap<String, ()> = BTreeMap::new();
        for t in record_tags {
            tag_map.insert(t.to_ascii_lowercase(), ());
        }
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                    let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                    if tag_map.contains_key(&tag) {
                        for attr in e.attributes().flatten() {
                            let k = String::from_utf8_lossy(attr.key.as_ref());
                            if k.eq_ignore_ascii_case("id")
                                || k.eq_ignore_ascii_case("npc_id")
                                || k.eq_ignore_ascii_case("skill_id")
                                || (tag == "level" && k.eq_ignore_ascii_case("level"))
                            {
                                if let Ok(v) = attr.unescape_value() {
                                    if let Ok(num) = v.trim().parse::<u64>() {
                                        ids.insert(num);
                                    }
                                }
                            }
                        }
                    }
                }
                Ok(Event::Eof) | Err(_) => break,
                _ => {}
            }
            buf.clear();
        }
    }
    ids
}

/// Parsed CryEngine / Aion `land_map.h32` terrain grid (3 bytes per vertex, column-major `y + x * N`).
/// Format verified against Aion `GeoBuilder/Terrain.java` and `game-server/Terrain.java`.
#[derive(Debug, Clone)]
pub struct LandMapTerrain {
    pub grid_size: usize,
    pub unit_size: f32,
    /// Height in world units (`raw_u16 / 32.0`) or `f32::NAN` when `(mat & 0x3F) == 0x3F` cutout.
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
        // Column-major layout verified in Aion Terrain.java: index = y + x * heightmapYSize
        self.heights[y_idx + x_idx * self.grid_size]
    }

    /// Samples terrain Z height at world coordinates `(x, y)` using Aion's exact 2-triangle interpolation.
    /// Returns `None` if out of bounds or if ANY of the 4 cell corners is a terrain cutout (`0x3F`).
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

/// Compares emulator NPC spawn XML Z coordinates against client `Levels/<cName>/land_map.h32` terrain heights.
/// Respects Aion PAK patch layering (`z_*level*.pak` > `z_*.pak` > `Level.pak`), skips non-terrain maps
/// (`Render_Terrain="0"` / `UseTerrain="0"`), skips cutout cells (`0x3F`) and `z <= 0`, and classifies every
/// anomaly strictly as `DiagnosticCertainty::Probable` (never `ConfirmedIncompatible` without 3D `.geo` mesh proof).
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
    let emu_world_map = load_emulator_world_map_names(emulator_root);
    for (id, cname) in emu_world_map {
        world_map.entry(id).or_insert(cname);
    }
    if world_map.is_empty() {
        report.notes.push(
            "WorldId.xml / world_maps.xml não encontrados; comparação Z-height ignorada.".into(),
        );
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

            // Guard: z <= 0.0 is often an intentional auto-ground marker in Aion emulators
            if emu_z <= 0.0 {
                continue;
            }

            report.spots_checked += 1;
            if let Some(terrain_z) = terrain.sample_z(x, y) {
                let delta = emu_z - terrain_z;
                // Only flag NPCs buried significantly underneath terrain surface (> 1.5m below)
                // Always DiagnosticCertainty::Probable because caves/interiors use 3D CGF meshes.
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
        "Verificados {} spots em {} mapas com terreno ativo ({} mapas pulados sem terreno/cutout). Anomalias Z classificadas como PROVÁVEL (cavernas/CGF 3D exigem validação visual).",
        report.spots_checked, report.maps_loaded, report.maps_skipped_no_terrain
    ));
    Ok(report)
}

fn load_client_world_map_names(client_root: &Path) -> BTreeMap<u32, String> {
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
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if tag == "data" {
                    current_id = None;
                    for attr in e.attributes().flatten() {
                        let k = String::from_utf8_lossy(attr.key.as_ref());
                        if k.eq_ignore_ascii_case("id") {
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
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if tag == "data" {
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

fn load_emulator_world_map_names(emulator_root: &Path) -> BTreeMap<u32, String> {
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
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if tag == "map" {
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

    // Collect PAKs in exact CryEngine/Aion patch priority order:
    // 1. z_*level*.pak (desc)  2. z_*.pak (desc)  3. level.pak  4. remaining .pak files (<map>.pak, terrainlm.pak, etc.)
    let mut z_level_paks: Vec<PathBuf> = Vec::new();
    let mut z_other_paks: Vec<PathBuf> = Vec::new();
    let mut level_paks: Vec<PathBuf> = Vec::new();
    let mut other_paks: Vec<PathBuf> = Vec::new();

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

    // Check leveldata.xml first: if Render_Terrain="0" or UseTerrain="0", skip map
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

    // Load highest-priority land_map.h32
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

fn replace_xml_attr(line: &str, attr_name: &str, new_val: &str) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_50_conversion_formulas_match_phase0_audit() {
        assert_eq!(convert_client_angle_z_to_heading(90.0), 0);
        assert_eq!(convert_client_angle_z_to_heading(0.0), 90);
        assert_eq!(convert_skill_cooldown(12500), 125);
        assert_eq!(convert_weapon_attack_range_mm(1.5), 1500);
        let route = compute_walker_route_id("lc1_patrol_01");
        assert_eq!(route.len(), 40);
        assert!(route.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn land_map_h32_column_major_two_triangle_interpolation_and_cutout_exclusion() {
        // 3x3 terrain grid (unit_size = 2.0): vertex index = y + x * 3
        // Set heights:
        // (x=0,y=0)=100.0, (x=1,y=0)=104.0, (x=0,y=1)=102.0, (x=1,y=1)=110.0
        // (x=2,y=2)=cutout (mat=0x3F)
        let mut bytes = vec![0u8; 9 * 3];
        let set_v = |buf: &mut [u8], x: usize, y: usize, z: f32, mat: u8| {
            let idx = (y + x * 3) * 3;
            let raw = (z * 32.0).round() as u16;
            let le = raw.to_le_bytes();
            buf[idx] = le[0];
            buf[idx + 1] = le[1];
            buf[idx + 2] = mat;
        };
        set_v(&mut bytes, 0, 0, 100.0, 0x01);
        set_v(&mut bytes, 1, 0, 104.0, 0x01);
        set_v(&mut bytes, 0, 1, 102.0, 0x01);
        set_v(&mut bytes, 1, 1, 110.0, 0x01);
        set_v(&mut bytes, 2, 0, 100.0, 0x01);
        set_v(&mut bytes, 2, 1, 100.0, 0x01);
        set_v(&mut bytes, 0, 2, 100.0, 0x01);
        set_v(&mut bytes, 1, 2, 100.0, 0x01);
        set_v(&mut bytes, 2, 2, 0.0, 0x3F); // cutout!

        let terrain = LandMapTerrain::parse_h32(&bytes).expect("valid 3x3 h32");
        // Lower-left triangle: x=0.5 (dx=0.25), y=0.5 (dy=0.25) -> 100 + 0.25*4 + 0.25*2 = 101.5
        let z_ll = terrain.sample_z(0.5, 0.5).unwrap();
        assert!((z_ll - 101.5).abs() < 0.01, "got {z_ll}");

        // Upper-right triangle: x=1.5 (dx=0.75), y=1.5 (dy=0.75) -> 110 + 0.25*(102-110) + 0.25*(104-110) = 106.5
        let z_ur = terrain.sample_z(1.5, 1.5).unwrap();
        assert!((z_ur - 106.5).abs() < 0.01, "got {z_ur}");

        // Cell touching cutout (x=3.0, y=3.0 -> cell x0=1, y0=1 touching (2,2)) MUST return None!
        assert!(terrain.sample_z(3.0, 3.0).is_none());

        // XML attribute replacement keeps exact surrounding formatting
        let orig = "        <spot x=\"123.4\" y=\"567.8\" z=\"95.000\" h=\"60\"/>";
        let repl = replace_xml_attr(orig, "z", "101.650");
        assert_eq!(repl, "        <spot x=\"123.4\" y=\"567.8\" z=\"101.650\" h=\"60\"/>");
    }
}
