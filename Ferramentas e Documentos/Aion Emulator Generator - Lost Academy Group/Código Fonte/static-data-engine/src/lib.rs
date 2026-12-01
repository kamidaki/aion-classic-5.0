use chrono::{DateTime, Utc};
use eg_client_parser::{
    ClientXmlRecord, PakArchive, decode_bxml_to_xml_string, decode_xml_bytes_to_utf8,
    extract_xml_records, is_bxml,
};
use eg_core::{EgError, EgResult, TaskCancellation, TaskHandle};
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

        if let Some(t) = task {
            t.update(
                "Static Data Engine concluído",
                total_domains,
                total_domains,
                0,
                0,
                format!("{total_domains} domínios mapeados, {total_missing} IDs ausentes no servidor"),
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
}
