use crate::{
    InstanceAuditReport, QuestAuditReport, QuestHandlerKind, audit_all_instances, audit_all_quests,
    compute_walker_route_id, load_client_world_map_names, load_emulator_world_map_names,
    terrain::LandMapTerrain,
};
use eg_client_parser::{
    ClientXmlRecord, PakArchive, decode_bxml_to_xml_string, decode_xml_bytes_to_utf8,
    extract_xml_records, is_bxml,
};
use eg_core::EgResult;
use eg_database::Database;
use quick_xml::Reader;
use quick_xml::events::Event;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

// ============================================================================
// 1. Official Client vs Modified Client Comparison
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientDatasetDiff {
    pub dataset: String,
    pub pak_path: String,
    pub entry_name: String,
    pub official_count: usize,
    pub modified_count: usize,
    pub added_in_modified_count: usize,
    pub removed_in_modified_count: usize,
    pub changed_records_count: usize,
    pub added_ids_sample: Vec<u64>,
    pub removed_ids_sample: Vec<u64>,
    pub changed_samples: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientComparisonReport {
    pub official_root: String,
    pub modified_root: String,
    pub datasets: Vec<ClientDatasetDiff>,
}

pub fn compare_clients(
    official_root: &Path,
    modified_root: &Path,
) -> EgResult<ClientComparisonReport> {
    let specs: &[(&str, &str, &str, &[&str])] = &[
        ("npcs_europe", "data/europe/Npcs/Npcs.pak", "client_npcs.xml", &["npc_client"]),
        ("npcs_base", "data/npcs/npcs.pak", "client_npcs.xml", &["npc_client"]),
        ("goodslist_europe", "data/europe/Npcs/Npcs.pak", "client_npc_goodslist.xml", &["client_npc_goodslist"]),
        ("trade_in_europe", "data/europe/Npcs/Npcs.pak", "client_npc_trade_in_list.xml", &["client_npc_trade_in_list"]),
        ("purchase_base", "data/npcs/npcs.pak", "client_npc_purchase_list.xml", &["client_npc_purchase_list"]),
        ("items_europe", "data/europe/Items/Items.pak", "client_items.xml", &["client_item"]),
        ("items_base", "data/items/items.pak", "client_items.xml", &["client_item"]),
        ("skills_base", "data/skills/skills.pak", "client_skills.xml", &["skill_base_client"]),
        ("quests_europe", "data/europe/Quest/Quest.pak", "quest.xml", &["quest"]),
        ("quests_base", "data/Quest/Quest.pak", "quest.xml", &["quest"]),
        ("instance_cooltime_europe", "data/europe/World/World.pak", "client_instance_cooltime.xml", &["client_instance_cooltime"]),
        ("instance_init_europe", "data/europe/World/World.pak", "client_instance_init.xml", &["client_instance_init"]),
        ("world_ids", "data/world/world.pak", "WorldId.xml", &["data"]),
        ("pc_classes", "data/PC/PC.pak", "client_character_class_info.xml", &["client_character_class_info"]),
    ];

    let mut datasets = Vec::new();
    for &(name, pak_rel, entry, tags) in specs {
        let off_map = load_pak_xml_records_map(official_root, pak_rel, entry, tags);
        let mod_map = load_pak_xml_records_map(modified_root, pak_rel, entry, tags);

        let off_ids: BTreeSet<u64> = off_map.keys().copied().collect();
        let mod_ids: BTreeSet<u64> = mod_map.keys().copied().collect();

        let added: Vec<u64> = mod_ids.difference(&off_ids).copied().collect();
        let removed: Vec<u64> = off_ids.difference(&mod_ids).copied().collect();

        let mut changed_count = 0usize;
        let mut changed_samples = Vec::new();
        for id in off_ids.intersection(&mod_ids) {
            let o = &off_map[id];
            let m = &mod_map[id];
            let mut field_diffs = Vec::new();
            let all_keys: BTreeSet<&String> = o.fields.keys().chain(m.fields.keys()).collect();
            for k in all_keys {
                let ov = o.fields.get(k).map(String::as_str).unwrap_or("");
                let mv = m.fields.get(k).map(String::as_str).unwrap_or("");
                if ov != mv {
                    field_diffs.push(format!("{k}: '{ov}' -> '{mv}'"));
                }
            }
            if !field_diffs.is_empty() {
                changed_count += 1;
                if changed_samples.len() < 40 {
                    let lbl = m.name.as_deref().or(o.name.as_deref()).unwrap_or("");
                    changed_samples.push(format!(
                        "#{id} ({lbl}): {}",
                        field_diffs.into_iter().take(6).collect::<Vec<_>>().join("; ")
                    ));
                }
            }
        }

        datasets.push(ClientDatasetDiff {
            dataset: name.into(),
            pak_path: pak_rel.into(),
            entry_name: entry.into(),
            official_count: off_map.len(),
            modified_count: mod_map.len(),
            added_in_modified_count: added.len(),
            removed_in_modified_count: removed.len(),
            changed_records_count: changed_count,
            added_ids_sample: added.into_iter().take(50).collect(),
            removed_ids_sample: removed.into_iter().take(50).collect(),
            changed_samples,
        });
    }

    Ok(ClientComparisonReport {
        official_root: official_root.display().to_string(),
        modified_root: modified_root.display().to_string(),
        datasets,
    })
}

fn read_pak_xml_utf8(client_root: &Path, pak_rel: &str, entry_name: &str) -> Option<String> {
    let pak_path = client_root.join(pak_rel.replace('/', "\\"));
    if !pak_path.is_file() {
        return None;
    }
    let pak = PakArchive::open(&pak_path).ok()?;
    let entry = pak.find_entry_ci(entry_name)?;
    let raw = pak.read_entry(&pak_path, entry).ok()?;
    if is_bxml(&raw) {
        decode_bxml_to_xml_string(&raw).ok()
    } else {
        decode_xml_bytes_to_utf8(&raw).ok()
    }
}

fn load_pak_xml_records_map(
    client_root: &Path,
    pak_rel: &str,
    entry_name: &str,
    tags: &[&str],
) -> BTreeMap<u64, ClientXmlRecord> {
    let mut map = BTreeMap::new();
    let Some(xml) = read_pak_xml_utf8(client_root, pak_rel, entry_name) else {
        return map;
    };
    if let Ok(recs) = extract_xml_records(&xml, tags, 300_000) {
        for r in recs {
            if let Some(id) = r.id {
                map.insert(id, r);
            }
        }
    }
    map
}

// ============================================================================
// 2. Exhaustive Deep Audit (Sections 3, 4, 5)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateSpawnFinding {
    pub file: String,
    pub map_id: u32,
    pub npc_id: u32,
    pub line_a: usize,
    pub line_b: usize,
    pub x_a: f32,
    pub y_a: f32,
    pub z_a: f32,
    pub x_b: f32,
    pub y_b: f32,
    pub z_b: f32,
    pub dist_2d: f32,
    pub dz: f32,
    pub walker_a: Option<String>,
    pub walker_b: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpawnZIssue {
    pub file: String,
    pub map_id: u32,
    pub npc_id: u32,
    pub line: usize,
    pub x: f32,
    pub y: f32,
    pub emu_z: f32,
    pub terrain_z: f32,
    pub delta_z: f32,
    pub kind: String, // "BURIED" | "FLOATING"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpcDeepAudit {
    pub total_client_npcs: usize,
    pub total_server_npcs: usize,
    pub missing_in_server_count: usize,
    pub surplus_in_server_count: usize,
    pub registered_ai_names_count: usize,
    pub aggro_ai_names_count: usize,
    pub invalid_ai_count: usize,
    pub invalid_ai_samples: Vec<String>,
    pub spawned_npc_ids_count: usize,
    pub handler_spawned_npc_ids_count: usize,
    pub missing_template_for_spawned_count: usize,
    pub missing_template_for_spawned: Vec<u32>,
    pub missing_template_for_handler_spawned: Vec<u32>,
    pub reassigned_name_id_count: usize,
    pub reassigned_name_id_spawned_count: usize,
    pub title_id_mismatch_count: usize,
    pub speed_mismatch_count: usize,
    pub range_or_hpgauge_mismatch_count: usize,
    pub tribe_mismatch_count: usize,
    pub ai_mismatch_vs_client_count: usize,
    pub suspicious_zero_hp_or_lvl_count: usize,
    pub suspicious_zero_hp_samples: Vec<String>,
    pub missing_in_server_sample: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpawnDeepAudit {
    pub total_spawn_files: usize,
    pub total_spots: usize,
    pub total_walker_spots: usize,
    pub duplicate_pairs_count: usize,
    pub duplicate_pairs_sample: Vec<DuplicateSpawnFinding>,
    pub duplicates_by_file: BTreeMap<String, usize>,
    pub invalid_npc_id_spawns_count: usize,
    pub invalid_npc_id_spawns: Vec<String>,
    pub terrain_maps_loaded: usize,
    pub buried_spots_count: usize,
    pub buried_spots_by_file: BTreeMap<String, usize>,
    pub buried_spots_sample: Vec<SpawnZIssue>,
    pub client_world_maps_parsed: usize,
    pub client_world_spots_total: usize,
    pub client_spots_missing_in_server_count: usize,
    pub client_spots_mispositioned_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalkerDeepAudit {
    pub client_waypoint_routes_count: usize,
    pub server_walker_routes_count: usize,
    pub missing_client_routes_in_server: usize,
    pub broken_walker_ids_in_spawns_count: usize,
    pub broken_walker_ids_in_spawns: Vec<String>,
    pub broken_walker_ids_in_handlers_count: usize,
    pub broken_walker_ids_in_handlers: Vec<String>,
    pub spawns_with_walker_and_random_walk_count: usize,
    pub spawns_with_walker_and_random_walk_sample: Vec<String>,
    pub divergent_route_steps_count: usize,
    pub route_step_z_buried_count: usize,
    pub stationary_spawns_matching_route_start_count: usize,
    pub stationary_spawns_matching_route_start_sample: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopDeepAudit {
    pub client_goodslists_europe: usize,
    pub server_goodslists_europe: usize,
    pub missing_goodslists_europe: Vec<u32>,
    pub surplus_goodslists_europe: Vec<u32>,
    pub divergent_goodslists_europe_count: usize,
    pub divergent_goodslists_europe_sample: Vec<String>,
    pub client_trade_in_lists_europe: usize,
    pub server_trade_in_lists_europe: usize,
    pub client_purchase_lists: usize,
    pub server_purchase_lists: usize,
    pub client_trade_npcs_count: usize,
    pub server_tradelist_templates_count: usize,
    pub missing_npc_tradelists_count: usize,
    pub surplus_npc_tradelists_count: usize,
    pub divergent_npc_tradelists_count: usize,
    pub divergent_npc_tradelists_sample: Vec<String>,
    pub invalid_shop_item_ids_count: usize,
    pub invalid_shop_item_ids_sample: Vec<u32>,
    pub invalid_shop_npc_ids_count: usize,
    pub invalid_shop_npc_ids_sample: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DialogDeepAudit {
    pub client_npcs_with_talk_or_trade_cursor: usize,
    pub client_npcs_with_governed_funcs: usize,
    pub server_npcs_with_func_dialog_mismatch: usize,
    pub server_npcs_with_obsolete_code_103: usize,
    pub server_npcs_missing_is_dialog: usize,
    pub server_npcs_talk_distance_mismatch: usize,
    pub func_dialog_mismatch_samples: Vec<String>,
    pub broken_teleporter_npcs_count: usize,
    pub broken_teleporter_locs_count: usize,
    pub broken_portal_npcs_count: usize,
    pub broken_portal_locs_count: usize,
    pub client_dialog_html_entries_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestDeepSummary {
    pub total_client_quests: usize,
    pub total_server_quests: usize,
    pub matched_quests: usize,
    pub missing_in_server_count: usize,
    pub surplus_in_server_count: usize,
    pub client_by_category: BTreeMap<String, usize>,
    pub client_by_sub_type: BTreeMap<String, usize>,
    pub client_missing_handler_total: usize,
    pub client_missing_handler_by_category: BTreeMap<String, usize>,
    pub client_missing_handler_ids: Vec<u32>,
    pub client_incomplete_handler_count: usize,
    pub client_incomplete_handler_ids: Vec<(u32, String, String)>,
    pub client_duplicate_handler_count: usize,
    pub client_property_diffs_count: usize,
    pub client_missing_deps_count: usize,
    pub client_unspawned_start_npc_quests_count: usize,
    pub client_unspawned_start_npc_samples: Vec<String>,
    pub missing_npc_ids_in_quests: Vec<u32>,
    pub missing_item_ids_in_quests: Vec<u32>,
    pub client_prereq_broken_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceDeepSummary {
    pub client_world_instances_count: usize,
    pub client_cooltimes_count: usize,
    pub client_inits_count: usize,
    pub server_instances_total: usize,
    pub server_with_complete_handler: usize,
    pub server_with_incomplete_handler: usize,
    pub server_missing_handler: usize,
    pub client_instances_missing_in_server_maps: Vec<(u32, String)>,
    pub client_instances_missing_handler: Vec<(u32, String, String, usize, usize)>,
    pub server_incomplete_handlers: Vec<(u32, String, Vec<String>)>,
    pub cooltime_divergences: Vec<String>,
    pub surplus_legacy_cooltime_ids: Vec<u32>,
    pub instances_without_spawns: Vec<(u32, String)>,
    pub instances_without_portals: Vec<(u32, String)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeepAuditReport {
    pub client_root: String,
    pub emulator_root: String,
    pub npcs: NpcDeepAudit,
    pub spawns: SpawnDeepAudit,
    pub walkers: WalkerDeepAudit,
    pub shops: ShopDeepAudit,
    pub dialogs: DialogDeepAudit,
    pub quests: QuestDeepSummary,
    pub instances: InstanceDeepSummary,
}

pub fn run_deep_audit(
    client_root: &Path,
    emulator_root: &Path,
    db: Option<&Database>,
) -> EgResult<DeepAuditReport> {
    let sd_root = emulator_root.join("data").join("static_data");

    // 1. Load Client Strings (name_lower -> id)
    let client_strings = load_all_client_strings_map(client_root);

    // 2. Load Client NPCs (rich fields: bound_radius, speeds, trade tags, dialog funcs)
    let client_npcs = load_rich_client_npcs(client_root);

    // 3. Load Server NPC Templates + Item IDs + Map IDs
    let server_npcs = load_rich_server_npcs(&sd_root.join("npcs").join("npc_templates.xml"));
    let server_item_ids = load_server_id_set(&sd_root.join("items").join("item_templates.xml"), "item_template", "id");
    let server_npc_ids: HashSet<u32> = server_npcs.keys().copied().collect();

    // 4. Load Registered AI Names
    let (registered_ais, aggro_ais) = scan_registered_ais(emulator_root);

    // 5. Scan Java Handlers for spawned NPC IDs and walker IDs
    let (handler_npc_ids, handler_walker_refs) = scan_handlers_for_spawns_and_walkers(emulator_root);

    // 6. World map names & terrain cache
    let client_world_names = load_client_world_map_names(client_root);
    let mut world_names = client_world_names.clone();
    for (id, cname) in load_emulator_world_map_names(emulator_root) {
        world_names.entry(id).or_insert(cname);
    }

    // 7. Load client waypoint.csv routes
    let client_routes = load_client_waypoint_csv(client_root);
    let server_routes = load_server_walker_routes(&sd_root.join("npc_walker"));

    // 8. Audit Spawns (duplicates < 2m preserving walker_id, terrain Z, invalid NPCs, client_world_*.xml)
    let (spawn_audit, spawned_npc_ids, spawn_walker_refs, spawn_both_rw, stationary_near_route) =
        audit_spawns_deep(
            client_root,
            emulator_root,
            &server_npc_ids,
            &world_names,
            &client_routes,
            &server_routes,
        );

    // 9. Audit Walkers
    let walker_audit = audit_walkers_deep(
        client_root,
        &world_names,
        &client_routes,
        &server_routes,
        &spawn_walker_refs,
        &handler_walker_refs,
        spawn_both_rw,
        stationary_near_route,
    );

    // 10. Audit NPCs (AI + Attributes)
    let npc_audit = audit_npcs_deep(
        &client_npcs,
        &server_npcs,
        &client_strings,
        &registered_ais,
        &aggro_ais,
        &spawned_npc_ids,
        &handler_npc_ids,
    );

    // 11. Audit Shops (goodslists + goodslists_europe + npc_trade_list)
    let shop_audit = audit_shops_deep(
        client_root,
        &sd_root,
        &client_npcs,
        &server_item_ids,
        &server_npc_ids,
    );

    // 12. Audit Dialogs (func_dialogs, is_dialog, talk_distance, teleporters, portals, client html count)
    let dialog_audit = audit_dialogs_deep(
        client_root,
        &sd_root,
        &client_npcs,
        &server_npcs,
        &server_npc_ids,
    );

    // 13. Audit Quests (full categories, handlers, dependencies, unspawned start NPCs)
    let qa = audit_all_quests(client_root, emulator_root, db, &server_npc_ids, &server_item_ids)?;
    let quest_summary = build_quest_deep_summary(
        client_root,
        &qa,
        &spawned_npc_ids,
        &handler_npc_ids,
        &server_npc_ids,
        &server_item_ids,
    );

    // 14. Audit Instances (all client instances + handlers + cooltimes + spawns + portals)
    let ia = audit_all_instances(client_root, emulator_root, db)?;
    let instance_summary = build_instance_deep_summary(client_root, &sd_root, &client_world_names, &ia);

    Ok(DeepAuditReport {
        client_root: client_root.display().to_string(),
        emulator_root: emulator_root.display().to_string(),
        npcs: npc_audit,
        spawns: spawn_audit,
        walkers: walker_audit,
        shops: shop_audit,
        dialogs: dialog_audit,
        quests: quest_summary,
        instances: instance_summary,
    })
}

// ============================================================================
// Internal Loaders & Auditors
// ============================================================================

fn load_all_client_strings_map(client_root: &Path) -> HashMap<String, u32> {
    let mut map = HashMap::new();
    let pak_candidates = [
        client_root.join("l10n").join("ENG").join("data").join("data.pak"),
        client_root.join("L10N").join("ENG").join("data").join("data.pak"),
        client_root.join("data").join("Strings").join("Strings.pak"),
    ];
    for pak_path in pak_candidates {
        if !pak_path.is_file() {
            continue;
        }
        let Ok(pak) = PakArchive::open(&pak_path) else {
            continue;
        };
        for entry in &pak.entries {
            let lower = entry.name.to_ascii_lowercase();
            if lower.contains("client_strings_") && lower.ends_with(".xml") {
                if let Ok(raw) = pak.read_entry(&pak_path, entry) {
                    let xml_opt = if is_bxml(&raw) {
                        decode_bxml_to_xml_string(&raw).ok()
                    } else {
                        decode_xml_bytes_to_utf8(&raw).ok()
                    };
                    if let Some(xml) = xml_opt {
                        let mut reader = Reader::from_str(&xml);
                        let mut buf = Vec::new();
                        let mut in_str = false;
                        let mut cur_tag = String::new();
                        let mut cur_id = String::new();
                        let mut cur_name = String::new();
                        loop {
                            match reader.read_event_into(&mut buf) {
                                Ok(Event::Start(e)) => {
                                    let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                                    if t == "string" {
                                        in_str = true;
                                        cur_id.clear();
                                        cur_name.clear();
                                    } else if in_str {
                                        cur_tag = t;
                                    }
                                }
                                Ok(Event::Text(t)) if in_str => {
                                    if let Ok(s) = t.unescape() {
                                        match cur_tag.as_str() {
                                            "id" => cur_id.push_str(s.trim()),
                                            "name" => cur_name.push_str(s.trim()),
                                            _ => {}
                                        }
                                    }
                                }
                                Ok(Event::End(e)) => {
                                    let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                                    if t == "string" && in_str {
                                        if let Ok(id) = cur_id.parse::<u32>() {
                                            if !cur_name.is_empty() {
                                                map.entry(cur_name.to_ascii_lowercase()).or_insert(id);
                                            }
                                        }
                                        in_str = false;
                                        cur_tag.clear();
                                    } else if t == cur_tag {
                                        cur_tag.clear();
                                    }
                                }
                                Ok(Event::Eof) | Err(_) => break,
                                _ => {}
                            }
                            buf.clear();
                        }
                    }
                }
            }
        }
    }
    map
}

#[derive(Default, Clone)]
struct RichClientNpc {
    id: u32,
    name: String,
    desc: String,
    npc_title: String,
    npc_type: String,
    race_type: String,
    tribe: String,
    ai_name: String,
    npc_function_type: String,
    cursor_type: String,
    gather_skill_levelup: String,
    talking_distance: Option<i32>,
    hpgauge_level: Option<i32>,
    sensory_range: Option<f32>,
    attack_range: Option<f32>,
    attack_delay: Option<i32>,
    walk: Option<f32>,
    group_walk: Option<f32>,
    run: Option<f32>,
    run_fight: Option<f32>,
    group_run_fight: Option<f32>,
    present_tags: HashSet<String>,
    // Trade sections: tag -> (tabs, buy_rate, sell_rate)
    trade_sections: HashMap<String, (Vec<String>, Option<i32>, Option<i32>)>,
}

fn load_rich_client_npcs(client_root: &Path) -> BTreeMap<u32, RichClientNpc> {
    let xml = read_pak_xml_utf8(client_root, "data/europe/Npcs/Npcs.pak", "client_npcs.xml")
        .or_else(|| read_pak_xml_utf8(client_root, "data/npcs/npcs.pak", "client_npcs.xml"));
    let Some(xml) = xml else {
        return BTreeMap::new();
    };
    let mut map = BTreeMap::new();
    let mut reader = Reader::from_str(&xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut cur: Option<RichClientNpc> = None;
    let mut stack: Vec<String> = Vec::new();
    let trade_parents = [
        "trade_info",
        "abyss_trade_info",
        "extra_currency_trade_info",
        "coupon_trade_info",
        "trade_in_trade_info",
        "abyss_trade_buy_info",
    ];

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if tag == "npc_client" {
                    cur = Some(RichClientNpc::default());
                    stack.clear();
                } else if let Some(ref mut n) = cur {
                    if stack.is_empty() {
                        n.present_tags.insert(tag.clone());
                        if trade_parents.contains(&tag.as_str()) {
                            n.trade_sections.entry(tag.clone()).or_insert_with(|| (Vec::new(), None, None));
                        }
                    }
                    stack.push(tag);
                }
            }
            Ok(Event::Empty(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if let Some(ref mut n) = cur {
                    if stack.is_empty() {
                        n.present_tags.insert(tag);
                    }
                }
            }
            Ok(Event::Text(t)) => {
                if let Some(ref mut n) = cur {
                    if let Ok(raw) = t.unescape() {
                        let v = raw.trim();
                        if v.is_empty() {
                            buf.clear();
                            continue;
                        }
                        if stack.len() == 1 {
                            match stack[0].as_str() {
                                "id" => n.id = v.parse().unwrap_or(0),
                                "name" => n.name = v.to_string(),
                                "desc" => n.desc = v.to_string(),
                                "npc_title" => n.npc_title = v.to_string(),
                                "npc_type" => n.npc_type = v.to_string(),
                                "race_type" => n.race_type = v.to_string(),
                                "tribe" => n.tribe = v.to_string(),
                                "ai_name" => n.ai_name = v.to_string(),
                                "npc_function_type" => n.npc_function_type = v.to_string(),
                                "cursor_type" => n.cursor_type = v.to_string(),
                                "gather_skill_levelup" => n.gather_skill_levelup = v.to_string(),
                                "talking_distance" => n.talking_distance = v.parse().ok(),
                                "hpgauge_level" => n.hpgauge_level = v.parse().ok(),
                                "sensory_range" => n.sensory_range = v.parse().ok(),
                                "attack_range" => n.attack_range = v.parse().ok(),
                                "attack_delay" => n.attack_delay = v.parse().ok(),
                                "move_speed_normal_walk" => n.walk = v.parse().ok(),
                                "art_org_move_speed_normal_walk" => n.group_walk = v.parse().ok(),
                                "move_speed_normal_run" => n.run = v.parse().ok(),
                                "move_speed_combat_run" => n.run_fight = v.parse().ok(),
                                "art_org_speed_combat_run" => n.group_run_fight = v.parse().ok(),
                                _ => {}
                            }
                        } else if stack.len() >= 2 && trade_parents.contains(&stack[0].as_str()) {
                            let parent = &stack[0];
                            let leaf = stack.last().unwrap().as_str();
                            let entry = n.trade_sections.entry(parent.clone()).or_insert_with(|| (Vec::new(), None, None));
                            match leaf {
                                "tab" | "atab" | "etab" | "ctab" | "ttab" | "buy_atab" => {
                                    entry.0.push(v.to_string());
                                }
                                "buy_price_rate" => entry.1 = v.parse().ok(),
                                "sell_price_rate" => entry.2 = v.parse().ok(),
                                _ => {}
                            }
                        }
                    }
                }
            }
            Ok(Event::End(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if tag == "npc_client" {
                    if let Some(n) = cur.take() {
                        if n.id > 0 {
                            map.insert(n.id, n);
                        }
                    }
                    stack.clear();
                } else {
                    stack.pop();
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    map
}

#[derive(Default, Clone)]
struct RichServerNpc {
    npc_id: u32,
    name: String,
    name_id: u32,
    title_id: u32,
    level: u32,
    ai: String,
    tribe: String,
    race: String,
    npc_type: String,
    hpgauge: Option<i32>,
    srange: Option<i32>,
    arange: Option<i32>,
    attack_speed: Option<i32>,
    max_hp: i64,
    max_mp: i64,
    max_xp: i64,
    walk: Option<f32>,
    run: Option<f32>,
    run_fight: Option<f32>,
    talk_distance: Option<i32>,
    is_dialog: bool,
    func_dialogs: BTreeSet<i32>,
}

fn load_rich_server_npcs(path: &Path) -> BTreeMap<u32, RichServerNpc> {
    let Ok(xml) = std::fs::read_to_string(path) else {
        return BTreeMap::new();
    };
    let mut map = BTreeMap::new();
    let mut reader = Reader::from_str(&xml);
    let mut buf = Vec::new();
    let mut cur: Option<RichServerNpc> = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if tag == "npc_template" {
                    let mut n = RichServerNpc::default();
                    for a in e.attributes().flatten() {
                        let k = String::from_utf8_lossy(a.key.as_ref()).to_ascii_lowercase();
                        let v = a.unescape_value().unwrap_or_default();
                        match k.as_str() {
                            "npc_id" => n.npc_id = v.trim().parse().unwrap_or(0),
                            "name" | "name_en" if n.name.is_empty() => n.name = v.into_owned(),
                            "name_id" => n.name_id = v.trim().parse().unwrap_or(0),
                            "title_id" => n.title_id = v.trim().parse().unwrap_or(0),
                            "level" => n.level = v.trim().parse().unwrap_or(0),
                            "ai" => n.ai = v.into_owned(),
                            "tribe" => n.tribe = v.into_owned(),
                            "race" => n.race = v.into_owned(),
                            "type" => n.npc_type = v.into_owned(),
                            "hpgauge" => n.hpgauge = v.trim().parse().ok(),
                            "srange" => n.srange = v.trim().parse().ok(),
                            "arange" => n.arange = v.trim().parse().ok(),
                            "attack_speed" => n.attack_speed = v.trim().parse().ok(),
                            _ => {}
                        }
                    }
                    cur = Some(n);
                } else if let Some(ref mut n) = cur {
                    parse_server_npc_subtag(&tag, &e, n);
                }
            }
            Ok(Event::Empty(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if tag == "npc_template" {
                    let mut n = RichServerNpc::default();
                    for a in e.attributes().flatten() {
                        let k = String::from_utf8_lossy(a.key.as_ref()).to_ascii_lowercase();
                        let v = a.unescape_value().unwrap_or_default();
                        match k.as_str() {
                            "npc_id" => n.npc_id = v.trim().parse().unwrap_or(0),
                            "name" | "name_en" if n.name.is_empty() => n.name = v.into_owned(),
                            "name_id" => n.name_id = v.trim().parse().unwrap_or(0),
                            "title_id" => n.title_id = v.trim().parse().unwrap_or(0),
                            "level" => n.level = v.trim().parse().unwrap_or(0),
                            "ai" => n.ai = v.into_owned(),
                            "tribe" => n.tribe = v.into_owned(),
                            "race" => n.race = v.into_owned(),
                            "type" => n.npc_type = v.into_owned(),
                            "hpgauge" => n.hpgauge = v.trim().parse().ok(),
                            "srange" => n.srange = v.trim().parse().ok(),
                            "arange" => n.arange = v.trim().parse().ok(),
                            "attack_speed" => n.attack_speed = v.trim().parse().ok(),
                            _ => {}
                        }
                    }
                    if n.npc_id > 0 {
                        map.insert(n.npc_id, n);
                    }
                } else if let Some(ref mut n) = cur {
                    parse_server_npc_subtag(&tag, &e, n);
                }
            }
            Ok(Event::End(e)) => {
                if e.name().as_ref().eq_ignore_ascii_case(b"npc_template") {
                    if let Some(n) = cur.take() {
                        if n.npc_id > 0 {
                            map.insert(n.npc_id, n);
                        }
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

fn parse_server_npc_subtag(
    tag: &str,
    e: &quick_xml::events::BytesStart<'_>,
    n: &mut RichServerNpc,
) {
    match tag {
        "stats" => {
            for a in e.attributes().flatten() {
                let k = String::from_utf8_lossy(a.key.as_ref()).to_ascii_lowercase();
                let v = a.unescape_value().unwrap_or_default();
                match k.as_str() {
                    "maxhp" => n.max_hp = v.trim().parse().unwrap_or(0),
                    "maxmp" => n.max_mp = v.trim().parse().unwrap_or(0),
                    "maxxp" => n.max_xp = v.trim().parse().unwrap_or(0),
                    _ => {}
                }
            }
        }
        "speeds" => {
            for a in e.attributes().flatten() {
                let k = String::from_utf8_lossy(a.key.as_ref()).to_ascii_lowercase();
                let v = a.unescape_value().unwrap_or_default();
                match k.as_str() {
                    "walk" => n.walk = v.trim().parse().ok(),
                    "run" => n.run = v.trim().parse().ok(),
                    "run_fight" => n.run_fight = v.trim().parse().ok(),
                    _ => {}
                }
            }
        }
        "talk_info" => {
            for a in e.attributes().flatten() {
                let k = String::from_utf8_lossy(a.key.as_ref()).to_ascii_lowercase();
                let v = a.unescape_value().unwrap_or_default();
                match k.as_str() {
                    "distance" => n.talk_distance = v.trim().parse().ok(),
                    "is_dialog" => n.is_dialog = v.trim().eq_ignore_ascii_case("true"),
                    "func_dialogs" => {
                        for tok in v.split_whitespace() {
                            if let Ok(code) = tok.parse::<i32>() {
                                n.func_dialogs.insert(code);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

fn load_server_id_set(path: &Path, tag_name: &str, id_attr: &str) -> HashSet<u32> {
    let mut set = HashSet::new();
    let Ok(xml) = std::fs::read_to_string(path) else {
        return set;
    };
    let mut reader = Reader::from_str(&xml);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                if e.name().as_ref().eq_ignore_ascii_case(tag_name.as_bytes()) {
                    for a in e.attributes().flatten() {
                        if a.key.as_ref().eq_ignore_ascii_case(id_attr.as_bytes()) {
                            if let Ok(v) = a.unescape_value() {
                                if let Ok(id) = v.trim().parse::<u32>() {
                                    set.insert(id);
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
    set
}

fn scan_registered_ais(emulator_root: &Path) -> (HashSet<String>, HashSet<String>) {
    let ai_re = Regex::new(r#"@AIName\s*\(\s*"([^"]+)"\s*\)"#).unwrap();
    let cls_re = Regex::new(r"(?:public\s+|abstract\s+|final\s+)*class\s+(\w+)(?:<[^>]*>)?\s+extends\s+(\w+)").unwrap();
    let mut name_to_cls: HashMap<String, String> = HashMap::new();
    let mut parent_map: HashMap<String, String> = HashMap::new();
    let mut all_names: HashSet<String> = HashSet::new();

    for sub in ["data/handlers", "src"] {
        let dir = emulator_root.join(sub.replace('/', "\\"));
        if !dir.is_dir() {
            continue;
        }
        for e in WalkDir::new(&dir).into_iter().flatten() {
            if !e.file_type().is_file() {
                continue;
            }
            if !e.path().extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("java")).unwrap_or(false) {
                continue;
            }
            let Ok(txt) = std::fs::read_to_string(e.path()) else {
                continue;
            };
            let cls_cap = cls_re.captures(&txt);
            if let Some(ref c) = cls_cap {
                let cls = c[1].to_string();
                let par = c[2].to_string();
                parent_map.entry(cls.clone()).or_insert(par);
                for m in ai_re.captures_iter(&txt) {
                    let an = m[1].trim().to_string();
                    all_names.insert(an.to_ascii_lowercase());
                    name_to_cls.insert(an.to_ascii_lowercase(), cls.clone());
                }
            } else {
                for m in ai_re.captures_iter(&txt) {
                    all_names.insert(m[1].trim().to_ascii_lowercase());
                }
            }
        }
    }

    let mut aggro = HashSet::new();
    for (an, cls) in &name_to_cls {
        let mut cur = cls.as_str();
        let mut seen = HashSet::new();
        while seen.insert(cur) {
            if cur == "AggressiveNpcAI" || cur == "AbyssGuardSimpleAI" {
                aggro.insert(an.clone());
                break;
            }
            match parent_map.get(cur) {
                Some(p) => cur = p.as_str(),
                None => break,
            }
        }
    }
    (all_names, aggro)
}

fn scan_handlers_for_spawns_and_walkers(
    emulator_root: &Path,
) -> (HashSet<u32>, Vec<(String, String)>) {
    let mut npc_ids = HashSet::new();
    let mut walker_refs = Vec::new();
    let spawn_re = Regex::new(r"\bspawn\s*\(\s*(\d{5,7})\b").unwrap();
    let add_spawn_re = Regex::new(r"\baddNew(?:SingleTime)?Spawn\s*\([^,]+,\s*(\d{5,7})\b").unwrap();
    let walker_re = Regex::new(r#"(?:setWalkerId|addNewSpawn|spawn)\s*\([^;\n]*?"([0-9A-Fa-f]{40})""#).unwrap();

    let dir = emulator_root.join("data").join("handlers");
    if dir.is_dir() {
        for e in WalkDir::new(&dir).into_iter().flatten() {
            if !e.file_type().is_file() {
                continue;
            }
            if !e.path().extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("java")).unwrap_or(false) {
                continue;
            }
            let Ok(txt) = std::fs::read_to_string(e.path()) else {
                continue;
            };
            let rel = e.path().strip_prefix(emulator_root).unwrap_or(e.path()).display().to_string().replace('\\', "/");
            for c in spawn_re.captures_iter(&txt) {
                if let Ok(id) = c[1].parse::<u32>() {
                    if (200_000..=900_000).contains(&id) {
                        npc_ids.insert(id);
                    }
                }
            }
            for c in add_spawn_re.captures_iter(&txt) {
                if let Ok(id) = c[1].parse::<u32>() {
                    if (200_000..=900_000).contains(&id) {
                        npc_ids.insert(id);
                    }
                }
            }
            for c in walker_re.captures_iter(&txt) {
                walker_refs.push((rel.clone(), c[1].to_ascii_uppercase()));
            }
        }
    }
    (npc_ids, walker_refs)
}

fn load_client_waypoint_csv(client_root: &Path) -> BTreeMap<String, (String, Vec<(f32, f32, f32)>)> {
    let mut map = BTreeMap::new();
    let pak_path = client_root.join("data").join("world").join("world.pak");
    let Ok(pak) = PakArchive::open(&pak_path) else {
        return map;
    };
    let Some(entry) = pak.find_entry_ci("waypoint.csv") else {
        return map;
    };
    let Ok(raw) = pak.read_entry(&pak_path, entry) else {
        return map;
    };
    let text = String::from_utf8_lossy(&raw);
    for line in text.lines() {
        let parts: Vec<&str> = line.trim().split(',').collect();
        if parts.len() >= 5 {
            let wname = parts[0].trim();
            let Ok(num) = parts[1].trim().parse::<usize>() else {
                continue;
            };
            let rid = compute_walker_route_id(wname);
            let mut steps = Vec::with_capacity(num);
            for i in 0..num {
                let idx = 2 + i * 3;
                if idx + 2 < parts.len() {
                    if let (Ok(x), Ok(y), Ok(z)) = (
                        parts[idx].trim().parse::<f32>(),
                        parts[idx + 1].trim().parse::<f32>(),
                        parts[idx + 2].trim().parse::<f32>(),
                    ) {
                        steps.push((x, y, z));
                    }
                }
            }
            if !steps.is_empty() {
                map.insert(rid, (wname.to_string(), steps));
            }
        }
    }
    map
}

fn load_server_walker_routes(walker_dir: &Path) -> BTreeMap<String, Vec<(f32, f32, f32)>> {
    let mut map = BTreeMap::new();
    if !walker_dir.is_dir() {
        return map;
    }
    for e in WalkDir::new(walker_dir).into_iter().flatten() {
        if !e.file_type().is_file() {
            continue;
        }
        if !e.path().extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("xml")).unwrap_or(false) {
            continue;
        }
        let Ok(xml) = std::fs::read_to_string(e.path()) else {
            continue;
        };
        let mut reader = Reader::from_str(&xml);
        let mut buf = Vec::new();
        let mut cur_rid: Option<String> = None;
        let mut cur_steps: Vec<(f32, f32, f32)> = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(ev)) => {
                    let tag = String::from_utf8_lossy(ev.name().as_ref()).to_ascii_lowercase();
                    if tag == "walker_template" {
                        cur_rid = None;
                        cur_steps.clear();
                        for a in ev.attributes().flatten() {
                            if a.key.as_ref().eq_ignore_ascii_case(b"route_id") {
                                cur_rid = Some(a.unescape_value().unwrap_or_default().trim().to_string());
                            }
                        }
                    } else if tag == "routestep" && cur_rid.is_some() {
                        if let Some(pt) = parse_xyz_attrs(&ev) {
                            cur_steps.push(pt);
                        }
                    }
                }
                Ok(Event::Empty(ev)) => {
                    let tag = String::from_utf8_lossy(ev.name().as_ref()).to_ascii_lowercase();
                    if tag == "routestep" && cur_rid.is_some() {
                        if let Some(pt) = parse_xyz_attrs(&ev) {
                            cur_steps.push(pt);
                        }
                    }
                }
                Ok(Event::End(ev)) => {
                    if ev.name().as_ref().eq_ignore_ascii_case(b"walker_template") {
                        if let Some(rid) = cur_rid.take() {
                            map.insert(rid, std::mem::take(&mut cur_steps));
                        }
                    }
                }
                Ok(Event::Eof) | Err(_) => break,
                _ => {}
            }
            buf.clear();
        }
    }
    map
}

fn parse_xyz_attrs(ev: &quick_xml::events::BytesStart<'_>) -> Option<(f32, f32, f32)> {
    let (mut x, mut y, mut z) = (None, None, None);
    for a in ev.attributes().flatten() {
        let k = String::from_utf8_lossy(a.key.as_ref()).to_ascii_lowercase();
        if let Ok(v) = a.unescape_value() {
            match k.as_str() {
                "x" => x = v.trim().parse().ok(),
                "y" => y = v.trim().parse().ok(),
                "z" => z = v.trim().parse().ok(),
                _ => {}
            }
        }
    }
    Some((x?, y?, z?))
}

fn load_level_terrain(client_root: &Path, map_name: &str) -> Option<LandMapTerrain> {
    let level_dir = client_root.join("Levels").join(map_name);
    if !level_dir.is_dir() {
        return None;
    }
    let mut paks: Vec<PathBuf> = std::fs::read_dir(&level_dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("pak")).unwrap_or(false))
        .collect();
    paks.sort();
    for pak_path in &paks {
        if let Ok(pak) = PakArchive::open(pak_path) {
            if let Some(entry) = pak.find_entry_ci("leveldata.xml") {
                if let Ok(raw) = pak.read_entry(pak_path, entry) {
                    let xml = if is_bxml(&raw) {
                        decode_bxml_to_xml_string(&raw).ok()
                    } else {
                        decode_xml_bytes_to_utf8(&raw).ok()
                    };
                    if let Some(txt) = xml {
                        let l = txt.to_ascii_lowercase();
                        if l.contains("render_terrain=\"0\"") || l.contains("useterrain=\"0\"") {
                            return None;
                        }
                    }
                }
            }
        }
    }
    for pak_path in &paks {
        if let Ok(pak) = PakArchive::open(pak_path) {
            if let Some(entry) = pak.find_entry_ci("land_map.h32") {
                if let Ok(raw) = pak.read_entry(pak_path, entry) {
                    if let Some(t) = LandMapTerrain::parse_h32(&raw) {
                        return Some(t);
                    }
                }
            }
        }
    }
    None
}

fn load_client_world_npc_infos(
    client_root: &Path,
    world_names: &BTreeMap<u32, String>,
) -> HashMap<u32, HashMap<u32, Vec<(f32, f32, f32)>>> {
    let mut out: HashMap<u32, HashMap<u32, Vec<(f32, f32, f32)>>> = HashMap::new();
    let pak_path = client_root.join("data").join("world").join("world.pak");
    let Ok(pak) = PakArchive::open(&pak_path) else {
        return out;
    };
    let name_to_mid: HashMap<String, u32> = world_names
        .iter()
        .map(|(&id, n)| (n.to_ascii_lowercase(), id))
        .collect();

    for entry in &pak.entries {
        let lower = entry.name.to_ascii_lowercase();
        let base = lower.rsplit('/').next().unwrap_or(&lower);
        if !base.starts_with("client_world_") || !base.ends_with(".xml") {
            continue;
        }
        let cname = &base["client_world_".len()..base.len() - 4];
        let Some(&map_id) = name_to_mid.get(cname) else {
            continue;
        };
        let Ok(raw) = pak.read_entry(&pak_path, entry) else {
            continue;
        };
        let xml_opt = if is_bxml(&raw) {
            decode_bxml_to_xml_string(&raw).ok()
        } else {
            decode_xml_bytes_to_utf8(&raw).ok()
        };
        let Some(xml) = xml_opt else {
            continue;
        };
        let mut reader = Reader::from_str(&xml);
        let mut buf = Vec::new();
        let mut in_npc = false;
        let mut cur_tag = String::new();
        let (mut nid, mut x, mut y, mut z) = (None, None, None, None);
        let map_entry = out.entry(map_id).or_default();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) => {
                    let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                    if t == "npc_info" {
                        in_npc = true;
                        nid = None;
                        x = None;
                        y = None;
                        z = None;
                    } else if in_npc {
                        cur_tag = t;
                    }
                }
                Ok(Event::Text(t)) if in_npc => {
                    if let Ok(s) = t.unescape() {
                        let v = s.trim();
                        match cur_tag.as_str() {
                            "nameid" => nid = v.parse::<u32>().ok(),
                            "x" => x = v.parse::<f32>().ok(),
                            "y" => y = v.parse::<f32>().ok(),
                            "z" => z = v.parse::<f32>().ok(),
                            _ => {}
                        }
                    }
                }
                Ok(Event::End(e)) => {
                    let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                    if t == "npc_info" && in_npc {
                        if let (Some(id), Some(xv), Some(yv), Some(zv)) = (nid, x, y, z) {
                            map_entry.entry(id).or_default().push((xv, yv, zv));
                        }
                        in_npc = false;
                        cur_tag.clear();
                    } else if t == cur_tag {
                        cur_tag.clear();
                    }
                }
                Ok(Event::Eof) | Err(_) => break,
                _ => {}
            }
            buf.clear();
        }
    }
    out
}

#[derive(Clone)]
struct SpotRec {
    file: String,
    line: usize,
    x: f32,
    y: f32,
    z: f32,
    walker_id: Option<String>,
    walker_index: Option<i32>,
}

fn audit_spawns_deep(
    client_root: &Path,
    emulator_root: &Path,
    server_npc_ids: &HashSet<u32>,
    world_names: &BTreeMap<u32, String>,
    client_routes: &BTreeMap<String, (String, Vec<(f32, f32, f32)>)>,
    server_routes: &BTreeMap<String, Vec<(f32, f32, f32)>>,
) -> (
    SpawnDeepAudit,
    HashSet<u32>,
    Vec<(String, String)>,
    Vec<String>,
    Vec<String>,
) {
    let spawns_root = emulator_root.join("data").join("static_data").join("spawns");
    let mut spawn_files = Vec::new();
    for sub in ["Npcs", "Instances", "Bases", "Rifts", "Statics"] {
        let dir = spawns_root.join(sub);
        if dir.is_dir() {
            for e in WalkDir::new(&dir).into_iter().flatten() {
                if e.file_type().is_file()
                    && e.path().extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("xml")).unwrap_or(false)
                {
                    spawn_files.push(e.into_path());
                }
            }
        }
    }
    spawn_files.sort();

    let mut total_spots = 0usize;
    let mut total_walker_spots = 0usize;
    let mut spawned_npc_ids: HashSet<u32> = HashSet::new();
    let mut invalid_npc_spawns: Vec<String> = Vec::new();
    let mut invalid_npc_seen: HashSet<(String, u32)> = HashSet::new();
    let mut spawn_walker_refs: Vec<(String, String)> = Vec::new();
    let mut spawn_both_rw: Vec<String> = Vec::new();

    // Group spots by (map_id, npc_id, context_key) for accurate duplicate detection
    let mut grouped_spots: HashMap<(u32, u32, String), Vec<SpotRec>> = HashMap::new();
    let mut server_spots_by_map_npc: HashMap<(u32, u32), Vec<(f32, f32, f32)>> = HashMap::new();

    let mut terrain_cache: BTreeMap<u32, Option<LandMapTerrain>> = BTreeMap::new();
    let mut terrain_maps_loaded = 0usize;
    let mut buried_spots_count = 0usize;
    let mut buried_spots_by_file: BTreeMap<String, usize> = BTreeMap::new();
    let mut buried_spots_sample: Vec<SpawnZIssue> = Vec::new();

    // Index route start points by map prefix (first token of route name)
    let mut route_starts_by_prefix: HashMap<String, Vec<(String, String, f32, f32, f32)>> = HashMap::new();
    for (rid, (rname, steps)) in client_routes {
        if let Some(&(sx, sy, sz)) = steps.first() {
            let pref = rname.split('_').next().unwrap_or("").to_ascii_lowercase();
            route_starts_by_prefix.entry(pref).or_default().push((rid.clone(), rname.clone(), sx, sy, sz));
        }
    }
    let mut stationary_near_route: Vec<String> = Vec::new();

    for fpath in &spawn_files {
        let Ok(raw) = std::fs::read_to_string(fpath) else {
            continue;
        };
        let rel = fpath.strip_prefix(emulator_root).unwrap_or(fpath).display().to_string().replace('\\', "/");
        let is_custom = rel.to_ascii_lowercase().contains("/custom/");
        let mut cur_map: Option<u32> = None;
        let mut cur_npc: Option<u32> = None;
        let mut cur_ctx = String::new();
        let mut siege_ctx = String::new();

        for (idx, line) in raw.lines().enumerate() {
            let t = line.trim();
            if t.starts_with("<spawn_map") {
                cur_map = extract_attr(t, "map_id").and_then(|v| v.parse().ok());
                siege_ctx.clear();
                continue;
            }
            if t.starts_with("<siege_mod") || t.starts_with("<base_mod") || t.starts_with("<rift_mod") || t.starts_with("<siege_race") || t.starts_with("<base_race") {
                siege_ctx = t.to_string();
                continue;
            }
            if t.starts_with("</siege_mod") || t.starts_with("</base_mod") || t.starts_with("</rift_mod") {
                siege_ctx.clear();
                continue;
            }
            if t.starts_with("<spawn ") {
                cur_npc = extract_attr(t, "npc_id").and_then(|v| v.parse().ok());
                let handler = extract_attr(t, "handler").unwrap_or("");
                let pool = extract_attr(t, "pool").unwrap_or("");
                let spawn_time = extract_attr(t, "spawn_time").unwrap_or("");
                cur_ctx = format!("{siege_ctx}|h={handler}|p={pool}|t={spawn_time}");
                if let Some(nid) = cur_npc {
                    spawned_npc_ids.insert(nid);
                    if !server_npc_ids.contains(&nid) && invalid_npc_seen.insert((rel.clone(), nid)) {
                        invalid_npc_spawns.push(format!("{rel}:L{} npc_id={nid}", idx + 1));
                    }
                }
                continue;
            }
            if !t.starts_with("<spot") {
                continue;
            }
            let (Some(map_id), Some(npc_id)) = (cur_map, cur_npc) else {
                continue;
            };
            let (Some(x), Some(y), Some(z)) = (
                extract_attr(t, "x").and_then(|v| v.parse::<f32>().ok()),
                extract_attr(t, "y").and_then(|v| v.parse::<f32>().ok()),
                extract_attr(t, "z").and_then(|v| v.parse::<f32>().ok()),
            ) else {
                continue;
            };
            let walker_id = extract_attr(t, "walker_id").map(|s| s.to_string());
            let walker_index = extract_attr(t, "walker_index").and_then(|v| v.parse::<i32>().ok());
            let random_walk = extract_attr(t, "random_walk").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
            let static_id = extract_attr(t, "static_id").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);

            total_spots += 1;
            if let Some(ref wid) = walker_id {
                total_walker_spots += 1;
                spawn_walker_refs.push((format!("{rel}:L{} npc={npc_id}", idx + 1), wid.clone()));
                if random_walk > 0 {
                    spawn_both_rw.push(format!("{rel}:L{} npc={npc_id} walker_id={wid} random_walk={random_walk}", idx + 1));
                }
            } else if !is_custom {
                // Check if this stationary spawn sits right on top of a client route start point
                if let Some(cname) = world_names.get(&map_id) {
                    if let Some(candidates) = route_starts_by_prefix.get(&cname.to_ascii_lowercase()) {
                        for (rid, rname, sx, sy, sz) in candidates {
                            let d2 = ((x - sx).powi(2) + (y - sy).powi(2)).sqrt();
                            if d2 <= 2.0 && (z - sz).abs() <= 3.0 && server_routes.contains_key(rid) {
                                if stationary_near_route.len() < 5000 {
                                    stationary_near_route.push(format!(
                                        "{rel}:L{} map={map_id} npc={npc_id} ({x:.1},{y:.1},{z:.1}) matches route {rname} ({rid}, d={d2:.2}m)",
                                        idx + 1
                                    ));
                                }
                                break;
                            }
                        }
                    }
                }
            }

            server_spots_by_map_npc.entry((map_id, npc_id)).or_default().push((x, y, z));
            let key = (map_id, npc_id, format!("{rel}|{cur_ctx}|s={static_id}"));
            grouped_spots.entry(key).or_default().push(SpotRec {
                file: rel.clone(),
                line: idx + 1,
                x,
                y,
                z,
                walker_id,
                walker_index,
            });

            // Terrain Z check (open-world non-custom spots)
            if !is_custom && z > 0.0 && !rel.contains("/Instances/") {
                if let Some(cname) = world_names.get(&map_id) {
                    let terrain_opt = terrain_cache.entry(map_id).or_insert_with(|| {
                        let t = load_level_terrain(client_root, cname);
                        if t.is_some() {
                            terrain_maps_loaded += 1;
                        }
                        t
                    });
                    if let Some(terrain) = terrain_opt.as_ref() {
                        if let Some(tz) = terrain.sample_z(x, y) {
                            let delta = z - tz;
                            if delta < -1.5 {
                                buried_spots_count += 1;
                                *buried_spots_by_file.entry(rel.clone()).or_insert(0) += 1;
                                if buried_spots_sample.len() < 120 {
                                    buried_spots_sample.push(SpawnZIssue {
                                        file: rel.clone(),
                                        map_id,
                                        npc_id,
                                        line: idx + 1,
                                        x,
                                        y,
                                        emu_z: z,
                                        terrain_z: tz,
                                        delta_z: delta,
                                        kind: "BURIED".into(),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Duplicate detection (< 2.0m circular 2D, |dz| < 2.0m), STRICTLY preserving walker_id spots
    let mut duplicate_pairs_count = 0usize;
    let mut duplicate_pairs_sample = Vec::new();
    let mut duplicates_by_file: BTreeMap<String, usize> = BTreeMap::new();

    for ((map_id, npc_id, _ctx), spots) in &grouped_spots {
        if spots.len() < 2 {
            continue;
        }
        for i in 0..spots.len() {
            for j in (i + 1)..spots.len() {
                let a = &spots[i];
                let b = &spots[j];
                let dist = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt();
                let dz = (a.z - b.z).abs();
                if dist >= 2.0 || dz >= 2.0 {
                    continue;
                }
                // Preserve walker_id spawns (Section 3.2):
                // If EITHER spot has a walker_id, only flag if BOTH have the exact same walker_id AND same walker_index AND < 0.1m!
                let is_dup = match (&a.walker_id, &b.walker_id) {
                    (None, None) => true,
                    (Some(wa), Some(wb)) => wa == wb && a.walker_index == b.walker_index && dist < 0.1,
                    _ => false,
                };
                if is_dup {
                    duplicate_pairs_count += 1;
                    *duplicates_by_file.entry(a.file.clone()).or_insert(0) += 1;
                    if duplicate_pairs_sample.len() < 120 {
                        duplicate_pairs_sample.push(DuplicateSpawnFinding {
                            file: a.file.clone(),
                            map_id: *map_id,
                            npc_id: *npc_id,
                            line_a: a.line,
                            line_b: b.line,
                            x_a: a.x,
                            y_a: a.y,
                            z_a: a.z,
                            x_b: b.x,
                            y_b: b.y,
                            z_b: b.z,
                            dist_2d: dist,
                            dz,
                            walker_a: a.walker_id.clone(),
                            walker_b: b.walker_id.clone(),
                        });
                    }
                }
            }
        }
    }

    // Compare against client_world_*.xml <npc_info>
    let client_world = load_client_world_npc_infos(client_root, world_names);
    let mut client_world_spots_total = 0usize;
    let mut client_spots_missing = 0usize;
    let mut client_spots_mispos = 0usize;
    for (&mid, npc_map) in &client_world {
        for (&nid, pts) in npc_map {
            client_world_spots_total += pts.len();
            let srv_pts = server_spots_by_map_npc.get(&(mid, nid));
            for &(cx, cy, _cz) in pts {
                match srv_pts {
                    None => client_spots_missing += 1,
                    Some(spts) => {
                        let min_d = spts
                            .iter()
                            .map(|&(sx, sy, _)| ((sx - cx).powi(2) + (sy - cy).powi(2)).sqrt())
                            .fold(f32::INFINITY, f32::min);
                        if min_d > 10.0 {
                            client_spots_missing += 1;
                        } else if min_d > 0.5 {
                            client_spots_mispos += 1;
                        }
                    }
                }
            }
        }
    }

    let audit = SpawnDeepAudit {
        total_spawn_files: spawn_files.len(),
        total_spots,
        total_walker_spots,
        duplicate_pairs_count,
        duplicate_pairs_sample,
        duplicates_by_file,
        invalid_npc_id_spawns_count: invalid_npc_spawns.len(),
        invalid_npc_id_spawns: invalid_npc_spawns.into_iter().take(100).collect(),
        terrain_maps_loaded,
        buried_spots_count,
        buried_spots_by_file,
        buried_spots_sample,
        client_world_maps_parsed: client_world.len(),
        client_world_spots_total,
        client_spots_missing_in_server_count: client_spots_missing,
        client_spots_mispositioned_count: client_spots_mispos,
    };

    (
        audit,
        spawned_npc_ids,
        spawn_walker_refs,
        spawn_both_rw,
        stationary_near_route,
    )
}

#[allow(clippy::too_many_arguments)]
fn audit_walkers_deep(
    client_root: &Path,
    world_names: &BTreeMap<u32, String>,
    client_routes: &BTreeMap<String, (String, Vec<(f32, f32, f32)>)>,
    server_routes: &BTreeMap<String, Vec<(f32, f32, f32)>>,
    spawn_walker_refs: &[(String, String)],
    handler_walker_refs: &[(String, String)],
    spawn_both_rw: Vec<String>,
    stationary_near_route: Vec<String>,
) -> WalkerDeepAudit {
    let missing_client_routes = client_routes
        .keys()
        .filter(|rid| !server_routes.contains_key(*rid))
        .count();

    let mut broken_spawns = Vec::new();
    for (loc, wid) in spawn_walker_refs {
        if !server_routes.contains_key(wid) {
            broken_spawns.push(format!("{loc} -> {wid}"));
        }
    }
    let mut broken_handlers = Vec::new();
    for (loc, wid) in handler_walker_refs {
        if !server_routes.contains_key(wid) {
            broken_handlers.push(format!("{loc} -> {wid}"));
        }
    }

    let mut divergent_steps = 0usize;
    let mut terrain_by_prefix: HashMap<String, Option<LandMapTerrain>> = HashMap::new();
    let known_prefixes: HashSet<String> = world_names.values().map(|n| n.to_ascii_lowercase()).collect();
    let mut step_z_buried = 0usize;

    for (rid, (rname, csteps)) in client_routes {
        if let Some(ssteps) = server_routes.get(rid) {
            let mut diff = csteps.len() != ssteps.len();
            if !diff {
                for (cs, ss) in csteps.iter().zip(ssteps.iter()) {
                    if (cs.0 - ss.0).abs() > 0.5 || (cs.1 - ss.1).abs() > 0.5 || (cs.2 - ss.2).abs() > 1.5 {
                        diff = true;
                        break;
                    }
                }
            }
            if diff {
                divergent_steps += 1;
            }
            let pref = rname.split('_').next().unwrap_or("").to_ascii_lowercase();
            if known_prefixes.contains(&pref) {
                let t_opt = terrain_by_prefix
                    .entry(pref.clone())
                    .or_insert_with(|| load_level_terrain(client_root, &pref));
                if let Some(t) = t_opt.as_ref() {
                    for &(sx, sy, sz) in ssteps {
                        if sz > 0.0 {
                            if let Some(tz) = t.sample_z(sx, sy) {
                                if sz - tz < -1.5 {
                                    step_z_buried += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    WalkerDeepAudit {
        client_waypoint_routes_count: client_routes.len(),
        server_walker_routes_count: server_routes.len(),
        missing_client_routes_in_server: missing_client_routes,
        broken_walker_ids_in_spawns_count: broken_spawns.len(),
        broken_walker_ids_in_spawns: broken_spawns.into_iter().take(100).collect(),
        broken_walker_ids_in_handlers_count: broken_handlers.len(),
        broken_walker_ids_in_handlers: broken_handlers.into_iter().take(100).collect(),
        spawns_with_walker_and_random_walk_count: spawn_both_rw.len(),
        spawns_with_walker_and_random_walk_sample: spawn_both_rw.into_iter().take(100).collect(),
        divergent_route_steps_count: divergent_steps,
        route_step_z_buried_count: step_z_buried,
        stationary_spawns_matching_route_start_count: stationary_near_route.len(),
        stationary_spawns_matching_route_start_sample: stationary_near_route.into_iter().take(100).collect(),
    }
}

fn audit_npcs_deep(
    client_npcs: &BTreeMap<u32, RichClientNpc>,
    server_npcs: &BTreeMap<u32, RichServerNpc>,
    client_strings: &HashMap<String, u32>,
    registered_ais: &HashSet<String>,
    aggro_ais: &HashSet<String>,
    spawned_npc_ids: &HashSet<u32>,
    handler_npc_ids: &HashSet<u32>,
) -> NpcDeepAudit {
    let missing_in_server: Vec<u32> = client_npcs
        .keys()
        .filter(|id| !server_npcs.contains_key(*id))
        .copied()
        .collect();
    let surplus_in_server = server_npcs
        .keys()
        .filter(|id| !client_npcs.contains_key(*id))
        .count();

    let mut invalid_ais = Vec::new();
    let mut suspicious_zero = Vec::new();
    let mut reassigned_count = 0usize;
    let mut reassigned_spawned = 0usize;
    let mut title_mismatch = 0usize;
    let mut speed_mismatch = 0usize;
    let mut range_mismatch = 0usize;
    let mut tribe_mismatch = 0usize;
    let mut ai_mismatch = 0usize;

    // Learn canonical client ai_name -> server ai mapping from matching NPCs
    let mut ai_votes: HashMap<String, HashMap<String, usize>> = HashMap::new();
    for (&id, sn) in server_npcs {
        if let Some(cn) = client_npcs.get(&id) {
            let expected_nid = client_strings.get(&cn.desc.to_ascii_lowercase()).copied().unwrap_or(0);
            if expected_nid > 0 && expected_nid == sn.name_id && !cn.ai_name.is_empty() && !sn.ai.is_empty() {
                *ai_votes
                    .entry(cn.ai_name.to_ascii_lowercase())
                    .or_default()
                    .entry(sn.ai.clone())
                    .or_insert(0) += 1;
            }
        }
    }
    let ai_table: HashMap<String, String> = ai_votes
        .into_iter()
        .filter_map(|(k, counts)| {
            counts
                .into_iter()
                .max_by_key(|&(_, v)| v)
                .map(|(best, _)| (k, best))
        })
        .collect();

    for (&id, sn) in server_npcs {
        let is_spawned = spawned_npc_ids.contains(&id) || handler_npc_ids.contains(&id);
        if !sn.ai.is_empty() && !registered_ais.contains(&sn.ai.to_ascii_lowercase()) {
            invalid_ais.push(format!("npc={id} ({}) ai='{}' spawned={is_spawned}", sn.name, sn.ai));
        }
        if (sn.max_hp <= 0 || sn.level == 0) && sn.npc_type.eq_ignore_ascii_case("ATTACKABLE") {
            if suspicious_zero.len() < 100 {
                suspicious_zero.push(format!("npc={id} ({}) lvl={} hp={} spawned={is_spawned}", sn.name, sn.level, sn.max_hp));
            }
        }
        if let Some(cn) = client_npcs.get(&id) {
            let expected_nid = client_strings.get(&cn.desc.to_ascii_lowercase()).copied().unwrap_or(0);
            if expected_nid > 0 && sn.name_id != expected_nid {
                reassigned_count += 1;
                if is_spawned {
                    reassigned_spawned += 1;
                }
            }
            let expected_tid = if cn.npc_title.is_empty() {
                0
            } else {
                client_strings.get(&cn.npc_title.to_ascii_lowercase()).copied().unwrap_or(0)
            };
            if sn.title_id != expected_tid && (cn.npc_title.is_empty() || expected_tid > 0) {
                title_mismatch += 1;
            }
            if let (Some(cw), Some(sw)) = (cn.walk, sn.walk) {
                if (cw - sw).abs() > 0.25 {
                    speed_mismatch += 1;
                }
            } else if let (Some(cr), Some(sr)) = (cn.run, sn.run) {
                if (cr - sr).abs() > 0.25 {
                    speed_mismatch += 1;
                }
            }
            let mut rm = false;
            if let (Some(chp), Some(shp)) = (cn.hpgauge_level, sn.hpgauge) {
                if chp > 0 && chp != shp {
                    rm = true;
                }
            }
            if let (Some(car), Some(sar)) = (cn.attack_range, sn.arange) {
                if (car.round() as i32 - sar).abs() > 1 {
                    rm = true;
                }
            }
            if rm {
                range_mismatch += 1;
            }
            if !cn.tribe.is_empty() && !sn.tribe.is_empty() && !cn.tribe.eq_ignore_ascii_case(&sn.tribe) {
                tribe_mismatch += 1;
            }
            if let Some(expected_ai) = ai_table.get(&cn.ai_name.to_ascii_lowercase()) {
                if !sn.ai.eq_ignore_ascii_case(expected_ai) && expected_ai != "general" {
                    ai_mismatch += 1;
                }
            }
        }
    }

    let missing_spawned: Vec<u32> = spawned_npc_ids
        .iter()
        .filter(|id| !server_npcs.contains_key(*id))
        .copied()
        .collect();
    let missing_handler_spawned: Vec<u32> = handler_npc_ids
        .iter()
        .filter(|id| !server_npcs.contains_key(*id))
        .copied()
        .collect();

    NpcDeepAudit {
        total_client_npcs: client_npcs.len(),
        total_server_npcs: server_npcs.len(),
        missing_in_server_count: missing_in_server.len(),
        surplus_in_server_count: surplus_in_server,
        registered_ai_names_count: registered_ais.len(),
        aggro_ai_names_count: aggro_ais.len(),
        invalid_ai_count: invalid_ais.len(),
        invalid_ai_samples: invalid_ais.into_iter().take(80).collect(),
        spawned_npc_ids_count: spawned_npc_ids.len(),
        handler_spawned_npc_ids_count: handler_npc_ids.len(),
        missing_template_for_spawned_count: missing_spawned.len(),
        missing_template_for_spawned: missing_spawned.into_iter().take(100).collect(),
        missing_template_for_handler_spawned: missing_handler_spawned.into_iter().take(100).collect(),
        reassigned_name_id_count: reassigned_count,
        reassigned_name_id_spawned_count: reassigned_spawned,
        title_id_mismatch_count: title_mismatch,
        speed_mismatch_count: speed_mismatch,
        range_or_hpgauge_mismatch_count: range_mismatch,
        tribe_mismatch_count: tribe_mismatch,
        ai_mismatch_vs_client_count: ai_mismatch,
        suspicious_zero_hp_or_lvl_count: suspicious_zero.len(),
        suspicious_zero_hp_samples: suspicious_zero,
        missing_in_server_sample: missing_in_server.into_iter().take(80).collect(),
    }
}

fn load_client_item_name_to_id(client_root: &Path) -> HashMap<String, u32> {
    let mut map = HashMap::new();
    for pak_rel in ["data/items/items.pak", "data/europe/Items/Items.pak"] {
        if let Some(xml) = read_pak_xml_utf8(client_root, pak_rel, "client_items.xml") {
            if let Ok(recs) = extract_xml_records(&xml, &["client_item"], 200_000) {
                for r in recs {
                    if let (Some(id), Some(name)) = (r.id, r.name) {
                        map.insert(name.to_ascii_lowercase(), id as u32);
                    }
                }
            }
        }
    }
    map
}

fn load_client_goodslists(
    client_root: &Path,
    pak_rel: &str,
    entry: &str,
    rec_tag: &str,
    item_name_to_id: &HashMap<String, u32>,
) -> BTreeMap<u32, (String, Vec<u32>)> {
    let mut map = BTreeMap::new();
    let Some(xml) = read_pak_xml_utf8(client_root, pak_rel, entry) else {
        return map;
    };
    let mut reader = Reader::from_str(&xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut in_rec = false;
    let mut cur_id = 0u32;
    let mut cur_name = String::new();
    let mut cur_items: Vec<u32> = Vec::new();
    let mut cur_tag = String::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if t == rec_tag {
                    in_rec = true;
                    cur_id = 0;
                    cur_name.clear();
                    cur_items.clear();
                } else if in_rec {
                    cur_tag = t;
                }
            }
            Ok(Event::Text(t)) if in_rec => {
                if let Ok(s) = t.unescape() {
                    let v = s.trim();
                    match cur_tag.as_str() {
                        "id" => cur_id = v.parse().unwrap_or(0),
                        "name" if cur_name.is_empty() => cur_name = v.to_string(),
                        "item" => {
                            if let Some(&iid) = item_name_to_id.get(&v.to_ascii_lowercase()) {
                                cur_items.push(iid);
                            }
                        }
                        _ => {}
                    }
                }
            }
            Ok(Event::End(e)) => {
                let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if t == rec_tag && in_rec {
                    if cur_id > 0 {
                        map.insert(cur_id, (cur_name.clone(), std::mem::take(&mut cur_items)));
                    }
                    in_rec = false;
                } else if t == cur_tag {
                    cur_tag.clear();
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    map
}

fn load_server_goodslists(
    path: &Path,
) -> (
    BTreeMap<u32, Vec<u32>>,
    BTreeMap<u32, Vec<u32>>,
    BTreeMap<u32, Vec<u32>>,
) {
    let (mut lists, mut in_lists, mut purchase_lists) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    let Ok(xml) = std::fs::read_to_string(path) else {
        return (lists, in_lists, purchase_lists);
    };
    let mut reader = Reader::from_str(&xml);
    let mut buf = Vec::new();
    let mut cur_section = String::new();
    let mut cur_id = 0u32;
    let mut cur_items: Vec<u32> = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if t == "list" || t == "in_list" || t == "purchase_list" {
                    cur_section = t;
                    cur_id = 0;
                    cur_items.clear();
                    for a in e.attributes().flatten() {
                        if a.key.as_ref().eq_ignore_ascii_case(b"id") {
                            cur_id = a.unescape_value().unwrap_or_default().trim().parse().unwrap_or(0);
                        }
                    }
                } else if t == "item" && cur_id > 0 {
                    for a in e.attributes().flatten() {
                        if a.key.as_ref().eq_ignore_ascii_case(b"id") {
                            if let Ok(iid) = a.unescape_value().unwrap_or_default().trim().parse::<u32>() {
                                cur_items.push(iid);
                            }
                        }
                    }
                }
            }
            Ok(Event::Empty(e)) => {
                let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if t == "item" && cur_id > 0 {
                    for a in e.attributes().flatten() {
                        if a.key.as_ref().eq_ignore_ascii_case(b"id") {
                            if let Ok(iid) = a.unescape_value().unwrap_or_default().trim().parse::<u32>() {
                                cur_items.push(iid);
                            }
                        }
                    }
                }
            }
            Ok(Event::End(e)) => {
                let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if (t == "list" || t == "in_list" || t == "purchase_list") && cur_id > 0 {
                    match cur_section.as_str() {
                        "list" => { lists.insert(cur_id, std::mem::take(&mut cur_items)); }
                        "in_list" => { in_lists.insert(cur_id, std::mem::take(&mut cur_items)); }
                        "purchase_list" => { purchase_lists.insert(cur_id, std::mem::take(&mut cur_items)); }
                        _ => {}
                    }
                    cur_id = 0;
                    cur_section.clear();
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    (lists, in_lists, purchase_lists)
}

fn audit_shops_deep(
    client_root: &Path,
    sd_root: &Path,
    client_npcs: &BTreeMap<u32, RichClientNpc>,
    server_item_ids: &HashSet<u32>,
    server_npc_ids: &HashSet<u32>,
) -> ShopDeepAudit {
    let item_name_to_id = load_client_item_name_to_id(client_root);
    let cli_gl_eu = load_client_goodslists(
        client_root,
        "data/europe/Npcs/Npcs.pak",
        "client_npc_goodslist.xml",
        "client_npc_goodslist",
        &item_name_to_id,
    );
    let cli_ti_eu = load_client_goodslists(
        client_root,
        "data/europe/Npcs/Npcs.pak",
        "client_npc_trade_in_list.xml",
        "client_npc_trade_in_list",
        &item_name_to_id,
    );
    let cli_pu_base = load_client_goodslists(
        client_root,
        "data/npcs/npcs.pak",
        "client_npc_purchase_list.xml",
        "client_npc_purchase_list",
        &item_name_to_id,
    );

    let gl_eu_path = sd_root.join("goodslists").join("goodslists_europe.xml");
    let gl_path = if gl_eu_path.is_file() { gl_eu_path } else { sd_root.join("goodslists").join("goodslists.xml") };
    let (srv_gl, srv_ti, srv_pu) = load_server_goodslists(&gl_path);

    let cli_ids: BTreeSet<u32> = cli_gl_eu.keys().copied().collect();
    let srv_ids: BTreeSet<u32> = srv_gl.keys().copied().collect();
    let missing_gl: Vec<u32> = cli_ids.difference(&srv_ids).copied().collect();
    let surplus_gl: Vec<u32> = srv_ids.difference(&cli_ids).copied().collect();

    let mut div_gl_count = 0usize;
    let mut div_gl_sample = Vec::new();
    let mut invalid_shop_items: BTreeSet<u32> = BTreeSet::new();

    for (&lid, items) in srv_gl.iter().chain(srv_ti.iter()).chain(srv_pu.iter()) {
        for &iid in items {
            if !server_item_ids.contains(&iid) {
                invalid_shop_items.insert(iid);
            }
        }
        let _ = lid;
    }

    for id in cli_ids.intersection(&srv_ids) {
        let (cname, citems) = &cli_gl_eu[id];
        let sitems = &srv_gl[id];
        if citems != sitems {
            div_gl_count += 1;
            if div_gl_sample.len() < 60 {
                div_gl_sample.push(format!("list #{id} ({cname}): client_items={} server_items={}", citems.len(), sitems.len()));
            }
        }
    }

    // Build client tab name -> goodslist ID maps
    let gl_name_to_id: HashMap<String, u32> = cli_gl_eu.iter().map(|(&id, (n, _))| (n.to_ascii_lowercase(), id)).collect();
    let mut cli_sell_npcs: BTreeMap<u32, (String, Vec<u32>)> = BTreeMap::new();
    for (&nid, cn) in client_npcs {
        for (sec_tag, ntype) in [
            ("trade_info", "NORMAL"),
            ("abyss_trade_info", "ABYSS"),
            ("extra_currency_trade_info", "REWARD"),
            ("coupon_trade_info", "NORMAL"),
        ] {
            if let Some((tabs, _, _)) = cn.trade_sections.get(sec_tag) {
                let ids: Vec<u32> = tabs
                    .iter()
                    .filter_map(|tn| gl_name_to_id.get(&tn.to_ascii_lowercase()).copied())
                    .collect();
                if !ids.is_empty() {
                    cli_sell_npcs.insert(nid, (ntype.to_string(), ids));
                }
            }
        }
    }

    // Parse server npc_trade_list.xml
    let mut srv_tradelists: BTreeMap<u32, (String, Vec<u32>)> = BTreeMap::new();
    let mut invalid_shop_npcs: BTreeSet<u32> = BTreeSet::new();
    if let Ok(xml) = std::fs::read_to_string(sd_root.join("npc_trade_list.xml")) {
        let mut reader = Reader::from_str(&xml);
        let mut buf = Vec::new();
        let mut cur_npc = 0u32;
        let mut cur_type = String::new();
        let mut cur_tabs: Vec<u32> = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) => {
                    let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                    if t == "tradelist_template" {
                        cur_npc = 0;
                        cur_type = "NORMAL".into();
                        cur_tabs.clear();
                        for a in e.attributes().flatten() {
                            let k = String::from_utf8_lossy(a.key.as_ref()).to_ascii_lowercase();
                            let v = a.unescape_value().unwrap_or_default();
                            if k == "npc_id" {
                                cur_npc = v.trim().parse().unwrap_or(0);
                            } else if k == "npc_type" {
                                cur_type = v.trim().to_ascii_uppercase();
                            }
                        }
                        if cur_npc > 0 && !server_npc_ids.contains(&cur_npc) {
                            invalid_shop_npcs.insert(cur_npc);
                        }
                    } else if t == "tradelist" && cur_npc > 0 {
                        for a in e.attributes().flatten() {
                            if a.key.as_ref().eq_ignore_ascii_case(b"id") {
                                if let Ok(lid) = a.unescape_value().unwrap_or_default().trim().parse::<u32>() {
                                    cur_tabs.push(lid);
                                }
                            }
                        }
                    }
                }
                Ok(Event::Empty(e)) => {
                    let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                    if t == "tradelist" && cur_npc > 0 {
                        for a in e.attributes().flatten() {
                            if a.key.as_ref().eq_ignore_ascii_case(b"id") {
                                if let Ok(lid) = a.unescape_value().unwrap_or_default().trim().parse::<u32>() {
                                    cur_tabs.push(lid);
                                }
                            }
                        }
                    }
                }
                Ok(Event::End(e)) => {
                    if e.name().as_ref().eq_ignore_ascii_case(b"tradelist_template") && cur_npc > 0 {
                        srv_tradelists.insert(cur_npc, (cur_type.clone(), std::mem::take(&mut cur_tabs)));
                        cur_npc = 0;
                    }
                }
                Ok(Event::Eof) | Err(_) => break,
                _ => {}
            }
            buf.clear();
        }
    }

    let c_tnpcs: BTreeSet<u32> = cli_sell_npcs.keys().copied().collect();
    let s_tnpcs: BTreeSet<u32> = srv_tradelists.keys().copied().collect();
    let missing_tnpcs = c_tnpcs.difference(&s_tnpcs).count();
    let surplus_tnpcs = s_tnpcs.difference(&c_tnpcs).count();
    let mut div_tnpcs = 0usize;
    let mut div_tnpcs_sample = Vec::new();
    for id in c_tnpcs.intersection(&s_tnpcs) {
        let (ct, clists) = &cli_sell_npcs[id];
        let (st, slists) = &srv_tradelists[id];
        if ct != st || clists != slists {
            div_tnpcs += 1;
            if div_tnpcs_sample.len() < 60 {
                div_tnpcs_sample.push(format!("npc={id}: client=({ct}, {clists:?}) vs server=({st}, {slists:?})"));
            }
        }
    }

    ShopDeepAudit {
        client_goodslists_europe: cli_gl_eu.len(),
        server_goodslists_europe: srv_gl.len(),
        missing_goodslists_europe: missing_gl.into_iter().take(100).collect(),
        surplus_goodslists_europe: surplus_gl.into_iter().take(100).collect(),
        divergent_goodslists_europe_count: div_gl_count,
        divergent_goodslists_europe_sample: div_gl_sample,
        client_trade_in_lists_europe: cli_ti_eu.len(),
        server_trade_in_lists_europe: srv_ti.len(),
        client_purchase_lists: cli_pu_base.len(),
        server_purchase_lists: srv_pu.len(),
        client_trade_npcs_count: cli_sell_npcs.len(),
        server_tradelist_templates_count: srv_tradelists.len(),
        missing_npc_tradelists_count: missing_tnpcs,
        surplus_npc_tradelists_count: surplus_tnpcs,
        divergent_npc_tradelists_count: div_tnpcs,
        divergent_npc_tradelists_sample: div_tnpcs_sample,
        invalid_shop_item_ids_count: invalid_shop_items.len(),
        invalid_shop_item_ids_sample: invalid_shop_items.into_iter().take(80).collect(),
        invalid_shop_npc_ids_count: invalid_shop_npcs.len(),
        invalid_shop_npc_ids_sample: invalid_shop_npcs.into_iter().take(80).collect(),
    }
}

fn audit_dialogs_deep(
    client_root: &Path,
    sd_root: &Path,
    client_npcs: &BTreeMap<u32, RichClientNpc>,
    server_npcs: &BTreeMap<u32, RichServerNpc>,
    server_npc_ids: &HashSet<u32>,
) -> DialogDeepAudit {
    // Load trade template sets from npc_trade_list.xml
    let mut trade_buy_npcs: HashSet<u32> = HashSet::new();
    let mut trade_in_npcs: HashSet<u32> = HashSet::new();
    let mut purchase_npcs: HashSet<u32> = HashSet::new();
    if let Ok(xml) = std::fs::read_to_string(sd_root.join("npc_trade_list.xml")) {
        let mut reader = Reader::from_str(&xml);
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                    let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                    let target = match t.as_str() {
                        "tradelist_template" => Some(&mut trade_buy_npcs),
                        "trade_in_list_template" => Some(&mut trade_in_npcs),
                        "purchase_template" => Some(&mut purchase_npcs),
                        _ => None,
                    };
                    if let Some(set) = target {
                        for a in e.attributes().flatten() {
                            if a.key.as_ref().eq_ignore_ascii_case(b"npc_id") {
                                if let Ok(id) = a.unescape_value().unwrap_or_default().trim().parse::<u32>() {
                                    set.insert(id);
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

    let governed: HashSet<i32> = [
        2, 3, 4, 26, 35, 41, 42, 43, 44, 45, 46, 47, 53, 58, 61, 62, 63, 66, 67, 71, 72, 75, 76,
        78, 79, 80, 125, 10256,
    ]
    .into_iter()
    .collect();

    let mut cli_talk_trade = 0usize;
    let mut cli_with_funcs = 0usize;
    let mut func_mismatch = 0usize;
    let mut obsolete_103 = 0usize;
    let mut missing_is_dialog = 0usize;
    let mut dist_mismatch = 0usize;
    let mut mismatch_samples = Vec::new();

    for (&nid, cn) in client_npcs {
        let is_talk_cursor = matches!(cn.cursor_type.to_ascii_lowercase().as_str(), "talk" | "trade");
        if is_talk_cursor {
            cli_talk_trade += 1;
        }
        let mut expected: BTreeSet<i32> = BTreeSet::new();
        if trade_buy_npcs.contains(&nid) { expected.insert(2); }
        if trade_in_npcs.contains(&nid) { expected.insert(78); }
        if purchase_npcs.contains(&nid) { expected.insert(10256); }
        if cn.present_tags.contains("trade_info") { expected.insert(3); }
        if cn.npc_function_type.eq_ignore_ascii_case("stigma_master") || cn.npc_title.to_ascii_lowercase().contains("stigma_master") {
            expected.insert(4);
            expected.insert(125);
        }
        if cn.present_tags.contains("extendcharwarehouse_start") {
            expected.insert(26);
        } else if cn.npc_function_type.eq_ignore_ascii_case("warehouse") {
            expected.insert(53);
        }
        if !cn.gather_skill_levelup.is_empty() {
            let g = cn.gather_skill_levelup.to_ascii_lowercase();
            if g.starts_with("gathering") || g.starts_with("aerial_gathering") {
                expected.insert(45);
            } else {
                expected.insert(46);
            }
        }
        for (tag, codes) in [
            ("recovery", &[35][..]),
            ("give_item_proc", &[41][..]),
            ("remove_item_option", &[42][..]),
            ("change_item_skin", &[43][..]),
            ("airlines_name", &[44][..]),
            ("extendinventory_start", &[47][..]),
            ("edit_character_all", &[61][..]),
            ("edit_character_gender", &[62][..]),
            ("match_maker", &[63][..]),
            ("func_giveup_craftskill", &[58, 79, 80][..]),
            ("compound_weapon", &[66, 67][..]),
            ("func_pet_manage", &[71, 72][..]),
            ("func_itemcharge", &[75, 76][..]),
        ] {
            if cn.present_tags.contains(tag) {
                for &c in codes {
                    expected.insert(c);
                }
            }
        }
        if !expected.is_empty() {
            cli_with_funcs += 1;
        }

        if let Some(sn) = server_npcs.get(&nid) {
            if sn.func_dialogs.contains(&103) {
                obsolete_103 += 1;
            }
            let srv_gov: BTreeSet<i32> = sn.func_dialogs.iter().copied().filter(|c| governed.contains(c)).collect();
            if srv_gov != expected {
                func_mismatch += 1;
                if mismatch_samples.len() < 80 {
                    mismatch_samples.push(format!("npc={nid} ({}): client={expected:?} vs server={srv_gov:?}", sn.name));
                }
            }
            if is_talk_cursor && !sn.is_dialog && sn.func_dialogs.is_empty() {
                missing_is_dialog += 1;
            }
            if let (Some(cd), Some(sd)) = (cn.talking_distance, sn.talk_distance) {
                if cd > 0 && cd != sd {
                    dist_mismatch += 1;
                }
            }
        }
    }

    // Check npc_teleporter.xml and portal_template2.xml integrity
    let valid_tele_locs = load_server_id_set(&sd_root.join("teleport_location.xml"), "teleloc_template", "loc_id");
    let valid_portal_locs = load_server_id_set(&sd_root.join("portals").join("portal_loc.xml"), "portal_loc", "loc_id");
    let mut broken_tele_npcs = 0usize;
    let mut broken_tele_locs = 0usize;
    if let Ok(xml) = std::fs::read_to_string(sd_root.join("npc_teleporter.xml")) {
        let mut reader = Reader::from_str(&xml);
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                    let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                    if t == "teleporter_template" {
                        for a in e.attributes().flatten() {
                            if a.key.as_ref().eq_ignore_ascii_case(b"npc_id") {
                                if let Ok(id) = a.unescape_value().unwrap_or_default().trim().parse::<u32>() {
                                    if !server_npc_ids.contains(&id) { broken_tele_npcs += 1; }
                                }
                            }
                        }
                    } else if t == "telelocation" {
                        for a in e.attributes().flatten() {
                            if a.key.as_ref().eq_ignore_ascii_case(b"loc_id") {
                                if let Ok(id) = a.unescape_value().unwrap_or_default().trim().parse::<u32>() {
                                    if !valid_tele_locs.contains(&id) { broken_tele_locs += 1; }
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
    let mut broken_portal_npcs = 0usize;
    let mut broken_portal_locs = 0usize;
    if let Ok(xml) = std::fs::read_to_string(sd_root.join("portals").join("portal_template2.xml")) {
        let mut reader = Reader::from_str(&xml);
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                    let t = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                    if t == "portal_use" || t == "portal_dialog" {
                        for a in e.attributes().flatten() {
                            if a.key.as_ref().eq_ignore_ascii_case(b"npc_id") {
                                if let Ok(id) = a.unescape_value().unwrap_or_default().trim().parse::<u32>() {
                                    if !server_npc_ids.contains(&id) { broken_portal_npcs += 1; }
                                }
                            }
                        }
                    } else if t == "portal_path" {
                        for a in e.attributes().flatten() {
                            if a.key.as_ref().eq_ignore_ascii_case(b"loc_id") {
                                if let Ok(id) = a.unescape_value().unwrap_or_default().trim().parse::<u32>() {
                                    if !valid_portal_locs.contains(&id) { broken_portal_locs += 1; }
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

    // Count dialog html files across data/dialogs/**/*.pak
    let mut html_entries = 0usize;
    let dialogs_dir = client_root.join("data").join("dialogs");
    if dialogs_dir.is_dir() {
        for e in WalkDir::new(&dialogs_dir).into_iter().flatten() {
            if e.file_type().is_file()
                && e.path().extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("pak")).unwrap_or(false)
            {
                if let Ok(pak) = PakArchive::open(e.path()) {
                    html_entries += pak
                        .entries
                        .iter()
                        .filter(|en| en.name.to_ascii_lowercase().ends_with(".html"))
                        .count();
                }
            }
        }
    }

    DialogDeepAudit {
        client_npcs_with_talk_or_trade_cursor: cli_talk_trade,
        client_npcs_with_governed_funcs: cli_with_funcs,
        server_npcs_with_func_dialog_mismatch: func_mismatch,
        server_npcs_with_obsolete_code_103: obsolete_103,
        server_npcs_missing_is_dialog: missing_is_dialog,
        server_npcs_talk_distance_mismatch: dist_mismatch,
        func_dialog_mismatch_samples: mismatch_samples,
        broken_teleporter_npcs_count: broken_tele_npcs,
        broken_teleporter_locs_count: broken_tele_locs,
        broken_portal_npcs_count: broken_portal_npcs,
        broken_portal_locs_count: broken_portal_locs,
        client_dialog_html_entries_count: html_entries,
    }
}

fn build_quest_deep_summary(
    client_root: &Path,
    qa: &QuestAuditReport,
    spawned_npc_ids: &HashSet<u32>,
    handler_npc_ids: &HashSet<u32>,
    server_npc_ids: &HashSet<u32>,
    server_item_ids: &HashSet<u32>,
) -> QuestDeepSummary {
    // Load raw client quest sub-categories (repeat_cycle, combineskill, party_drop, extra_category)
    let cli_q_raw = load_pak_xml_records_map(client_root, "data/europe/Quest/Quest.pak", "quest.xml", &["quest"]);
    let mut by_cat: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_sub: BTreeMap<String, usize> = BTreeMap::new();
    let mut miss_h_by_cat: BTreeMap<String, usize> = BTreeMap::new();
    let mut miss_h_ids: Vec<u32> = Vec::new();
    let mut inc_h_ids: Vec<(u32, String, String)> = Vec::new();
    let mut dup_h = 0usize;
    let mut prop_diffs = 0usize;
    let mut miss_deps = 0usize;
    let mut unspawned_start = 0usize;
    let mut unspawned_samples = Vec::new();
    let mut missing_npcs: BTreeSet<u32> = BTreeSet::new();
    let mut missing_items: BTreeSet<u32> = BTreeSet::new();
    let mut broken_prereqs = 0usize;

    let server_quest_ids: HashSet<u32> = qa
        .records
        .iter()
        .filter(|r| r.exists_in_static_data)
        .map(|r| r.quest_id)
        .collect();

    for r in &qa.records {
        if !r.exists_in_client {
            continue;
        }
        *by_cat.entry(r.category.clone()).or_insert(0) += 1;

        if let Some(cr) = cli_q_raw.get(&(r.quest_id as u64)) {
            if let Some(rc) = cr.fields.get("repeat_cycle").filter(|s| !s.is_empty()) {
                *by_sub.entry(format!("repeat_cycle:{rc}")).or_insert(0) += 1;
            }
            if let Some(mr) = cr.fields.get("max_repeat_count").and_then(|s| s.parse::<u32>().ok()) {
                if mr > 1 {
                    *by_sub.entry("repeatable(max_repeat>1)".into()).or_insert(0) += 1;
                }
            }
            if let Some(cs) = cr.fields.get("combineskill").filter(|s| !s.is_empty()) {
                *by_sub.entry(format!("craft:{cs}")).or_insert(0) += 1;
            }
            if cr.fields.get("party_drop").map(|s| s == "1" || s.eq_ignore_ascii_case("true")).unwrap_or(false) {
                *by_sub.entry("party_drop".into()).or_insert(0) += 1;
            }
            if let Some(ec) = cr.fields.get("extra_category").filter(|s| !s.is_empty()) {
                *by_sub.entry(format!("extra_category:{ec}")).or_insert(0) += 1;
            }
            if let Some(st) = cr.fields.get("surface_type").filter(|s| !s.is_empty()) {
                *by_sub.entry(format!("surface_type:{st}")).or_insert(0) += 1;
            }
        }

        match &r.handler_kind {
            QuestHandlerKind::None => {
                *miss_h_by_cat.entry(r.category.clone()).or_insert(0) += 1;
                miss_h_ids.push(r.quest_id);
            }
            QuestHandlerKind::BothDuplicate(_) => {
                dup_h += 1;
            }
            QuestHandlerKind::JavaHandler if !r.handler_is_complete => {
                inc_h_ids.push((r.quest_id, r.category.clone(), r.handler_path.clone().unwrap_or_default()));
            }
            _ => {}
        }

        if !r.property_diffs.is_empty() {
            prop_diffs += 1;
        }
        if !r.missing_dependencies.is_empty() {
            miss_deps += 1;
        }
        for &nid in r.start_npc_ids.iter().chain(r.end_npc_ids.iter()).chain(r.intermediate_npc_ids.iter()) {
            if nid > 0 && !server_npc_ids.contains(&nid) {
                missing_npcs.insert(nid);
            }
        }
        for &(iid, _) in r.collect_items.iter().chain(r.work_items.iter()).chain(r.reward_items.iter()).chain(r.selectable_reward_items.iter()) {
            if iid > 0 && !server_item_ids.contains(&iid) {
                missing_items.insert(iid);
            }
        }
        for &pq in &r.prereq_quest_ids {
            if pq > 0 && !server_quest_ids.contains(&pq) {
                broken_prereqs += 1;
            }
        }
        if !r.start_npc_ids.is_empty() {
            let any_spawned = r.start_npc_ids.iter().any(|nid| spawned_npc_ids.contains(nid) || handler_npc_ids.contains(nid));
            if !any_spawned {
                unspawned_start += 1;
                if unspawned_samples.len() < 80 {
                    unspawned_samples.push(format!("Q{} ({}): start_npcs={:?}", r.quest_id, r.category, r.start_npc_ids));
                }
            }
        }
    }

    QuestDeepSummary {
        total_client_quests: qa.total_client_quests,
        total_server_quests: qa.total_server_quests,
        matched_quests: qa.matched_quests,
        missing_in_server_count: qa.missing_in_server_count,
        surplus_in_server_count: qa.surplus_in_server_count,
        client_by_category: by_cat,
        client_by_sub_type: by_sub,
        client_missing_handler_total: miss_h_ids.len(),
        client_missing_handler_by_category: miss_h_by_cat,
        client_missing_handler_ids: miss_h_ids,
        client_incomplete_handler_count: inc_h_ids.len(),
        client_incomplete_handler_ids: inc_h_ids,
        client_duplicate_handler_count: dup_h,
        client_property_diffs_count: prop_diffs,
        client_missing_deps_count: miss_deps,
        client_unspawned_start_npc_quests_count: unspawned_start,
        client_unspawned_start_npc_samples: unspawned_samples,
        missing_npc_ids_in_quests: missing_npcs.into_iter().collect(),
        missing_item_ids_in_quests: missing_items.into_iter().collect(),
        client_prereq_broken_count: broken_prereqs,
    }
}

fn build_instance_deep_summary(
    client_root: &Path,
    sd_root: &Path,
    client_world_names: &BTreeMap<u32, String>,
    ia: &InstanceAuditReport,
) -> InstanceDeepSummary {
    let cli_cooltimes = load_pak_xml_records_map(
        client_root,
        "data/europe/World/World.pak",
        "client_instance_cooltime.xml",
        &["client_instance_cooltime"],
    );
    let cli_inits = load_pak_xml_records_map(
        client_root,
        "data/europe/World/World.pak",
        "client_instance_init.xml",
        &["client_instance_init"],
    );

    let srv_world_ids = load_server_id_set(&sd_root.join("world_maps.xml"), "map", "id");

    let client_inst_maps: BTreeMap<u32, String> = client_world_names
        .iter()
        .filter(|(id, name)| (300_000_000..400_000_000).contains(*id) || name.to_ascii_lowercase().starts_with("id"))
        .map(|(&id, n)| (id, n.clone()))
        .collect();

    let missing_in_server_maps: Vec<(u32, String)> = client_inst_maps
        .iter()
        .filter(|(id, _)| !srv_world_ids.contains(*id))
        .map(|(&id, n)| (id, n.clone()))
        .collect();

    let mut complete_h = 0usize;
    let mut incomplete_h = Vec::new();
    let mut missing_h = Vec::new();
    let mut cooltime_divs = Vec::new();
    let mut surplus_legacy = Vec::new();
    let mut no_spawns = Vec::new();
    let mut no_portals = Vec::new();

    for r in &ia.records {
        let in_client = client_inst_maps.contains_key(&r.map_id);
        if !in_client && r.cname.is_empty() {
            surplus_legacy.push(r.map_id);
            continue;
        }
        if r.handler_is_complete {
            complete_h += 1;
        } else if r.handler_exists {
            incomplete_h.push((r.map_id, r.name_en.clone(), r.handler_issues.clone()));
        } else if in_client {
            missing_h.push((
                r.map_id,
                r.name_en.clone(),
                r.cname.clone(),
                r.spawn_npc_count,
                r.re_dll_classes.len(),
            ));
        }
        if !r.property_diffs.is_empty() {
            let ds: Vec<String> = r.property_diffs.iter().map(|d| format!("{}: {}->{}", d.property, d.emulator_value, d.client_value)).collect();
            cooltime_divs.push(format!("{} ({}): {}", r.map_id, r.name_en, ds.join(", ")));
        }
        if in_client && r.spawn_npc_count == 0 {
            no_spawns.push((r.map_id, r.name_en.clone()));
        }
        if in_client && r.entry_portal_npcs.is_empty() {
            no_portals.push((r.map_id, r.name_en.clone()));
        }
    }

    InstanceDeepSummary {
        client_world_instances_count: client_inst_maps.len(),
        client_cooltimes_count: cli_cooltimes.len(),
        client_inits_count: cli_inits.len(),
        server_instances_total: ia.total_instances_found,
        server_with_complete_handler: complete_h,
        server_with_incomplete_handler: incomplete_h.len(),
        server_missing_handler: missing_h.len(),
        client_instances_missing_in_server_maps: missing_in_server_maps,
        client_instances_missing_handler: missing_h,
        server_incomplete_handlers: incomplete_h,
        cooltime_divergences: cooltime_divs,
        surplus_legacy_cooltime_ids: surplus_legacy,
        instances_without_spawns: no_spawns,
        instances_without_portals: no_portals,
    }
}

fn extract_attr<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    let pos = line.find(&needle)?;
    let rest = &line[pos + needle.len()..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}
