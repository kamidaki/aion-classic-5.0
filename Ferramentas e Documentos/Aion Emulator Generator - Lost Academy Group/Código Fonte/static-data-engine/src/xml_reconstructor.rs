use crate::compute_classic50_item_mask;
use eg_client_parser::{ClientXmlRecord, validate_xml_well_formed};
use eg_core::{
    EgError, EgResult, assert_not_protected_reference_path, ensure_writable_generated_path,
    hidden_command, safe_write_string,
};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XmlMutationReport {
    pub target_file: String,
    pub records_added: usize,
    pub records_updated: usize,
    pub records_removed: usize,
    pub records_unchanged: usize,
    pub well_formed_elements: usize,
    pub xsd_validated: bool,
    pub xsd_message: String,
}

/// Verified Classic 5.0 client -> server `ItemQuality` mapping (fixing `import_missing_50_items.py`
/// omission of `DIVINITY` and aligning with `ItemQuality.java`).
pub fn map_client_quality_to_server(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "junk" => "JUNK",
        "common" | "" => "COMMON",
        "rare" => "RARE",
        "legend" | "legendary" => "LEGEND",
        "unique" => "UNIQUE",
        "epic" => "EPIC",
        "mythic" => "MYTHIC",
        "divinity" => "DIVINITY",
        _ => "COMMON",
    }
}

/// Verified Classic 5.0 client -> server `Race` mapping.
pub fn map_client_race_to_server(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pc_light" | "elyos" => "ELYOS",
        "pc_dark" | "asmodians" => "ASMODIANS",
        "pc_light pc_dark" | "pc_dark pc_light" | "all" | "pc_all" | "" => "PC_ALL",
        _ => "PC_ALL",
    }
}

/// Verified Classic 5.0 client -> server `ItemType` mapping.
pub fn map_client_item_type_to_server(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "abyss" => "ABYSS",
        "draconic" => "DRACONIC",
        "devanion" => "DEVANION",
        _ => "NORMAL",
    }
}

/// Verified Classic 5.0 client -> server `PlayerClass` mapping (fixing `parse_quests_50.py`
/// `'elementallist'` double-L typo by accepting both spellings).
pub fn map_client_class_to_server(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "warrior" => Some("WARRIOR"),
        "fighter" => Some("GLADIATOR"),
        "knight" => Some("TEMPLAR"),
        "scout" => Some("SCOUT"),
        "assassin" => Some("ASSASSIN"),
        "ranger" => Some("RANGER"),
        "mage" => Some("MAGE"),
        "wizard" => Some("SORCERER"),
        "elementalist" | "elementallist" => Some("SPIRIT_MASTER"),
        "cleric" => Some("CLERIC"),
        "priest" => Some("PRIEST"),
        "chanter" => Some("CHANTER"),
        "monk" => Some("MONK"),
        "thunderer" => Some("THUNDERER"),
        "striker" => Some("MARTIAL_ARTIST"),
        "battlemaster" => Some("BRAWLER"),
        "orchestrator" | "bard" => Some("BARD"),
        "lumines" | "luminess" => Some("LUMINESS"),
        "engineer" => Some("ENGINEER"),
        "gunner" => Some("GUNNER"),
        "runewarrior" | "rider" => Some("RIDER"),
        "runeblade" | "revenant" => Some("REVENANT"),
        _ => None,
    }
}

pub fn map_client_weapon_group(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1h_sword" => Some("SWORD"),
        "2h_sword" => Some("GREATSWORD"),
        "1h_dagger" => Some("DAGGER"),
        "1h_mace" => Some("MACE"),
        "2h_staff" => Some("STAFF"),
        "2h_polearm" => Some("POLEARM"),
        "bow" => Some("BOW"),
        "2h_book" => Some("SPELLBOOK"),
        "2h_orb" => Some("ORB"),
        "1h_gun" => Some("GUN"),
        "2h_cannon" => Some("CANNON"),
        "2h_harp" => Some("HARP"),
        "keyblade" => Some("KEYBLADE"),
        "2h_blade" => Some("CHAINBLADE"),
        "1h_gauntlet" => Some("GAUNTLET"),
        "2h_dimensionsword" => Some("DIMENSIONSWORD"),
        "2h_runesword" => Some("RUNESWORD"),
        _ => None,
    }
}

pub fn xml_escape_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\r', "")
        .replace('\n', " ")
}

/// Generates a 100% `item_templates.xsd`-compliant `<item_template>` from a parsed `<client_item>`.
/// Fixes ALL bugs found in `import_missing_50_items.py` and v2:
/// - Uses XSD attribute `quality="..."` (NOT invalid `item_quality`),
/// - Supports `DIVINITY` quality tier,
/// - Extracts real client `<weapon_stats>` instead of hardcoded defaults,
/// - Converts `attack_range` meters -> mm (`convert_weapon_attack_range_mm`),
/// - Preserves strict `item_templates.xsd` child order (`modifiers -> actions -> ... -> weapon_stats`).
pub fn generate_item_template_xml_xsd(
    rec: &ClientXmlRecord,
    resolved_name_en: Option<&str>,
    resolved_name_id: Option<u32>,
) -> String {
    let id = rec.id.unwrap_or(0);
    let cname = rec.name.as_deref().unwrap_or("unknown_item");
    let display_name = resolved_name_en.filter(|s| !s.is_empty()).unwrap_or(cname);
    let level = rec.fields.get("level").map(String::as_str).unwrap_or("1");
    let price = rec.fields.get("price").map(String::as_str).unwrap_or("0");
    let max_stack = rec
        .fields
        .get("max_stack_count")
        .map(String::as_str)
        .unwrap_or("1");
    let quality = map_client_quality_to_server(
        rec.fields.get("quality").map(String::as_str).unwrap_or("common"),
    );
    let item_type = map_client_item_type_to_server(
        rec.fields
            .get("item_type")
            .map(String::as_str)
            .unwrap_or("normal"),
    );
    let race = map_client_race_to_server(
        rec.fields
            .get("race_permitted")
            .map(String::as_str)
            .unwrap_or("pc_light pc_dark"),
    );
    let mask = compute_classic50_item_mask(&rec.fields);
    let desc_id = resolved_name_id.unwrap_or(0);

    let weapon_group = rec
        .fields
        .get("weapon_type")
        .and_then(|w| map_client_weapon_group(w));
    let item_group = weapon_group.unwrap_or_else(|| {
        match rec
            .fields
            .get("armor_type")
            .map(|s| s.to_ascii_lowercase())
            .as_deref()
        {
            Some("shield") => "SHIELD",
            _ => match rec
                .fields
                .get("equipment_slots")
                .map(|s| s.to_ascii_lowercase())
                .as_deref()
            {
                Some("head") => "HELMET",
                Some("torso") => "TORSO",
                Some("glove") => "GLOVE",
                Some("foot") => "SHOES",
                Some("shoulder") => "SHOULDER",
                Some("leg") => "PANTS",
                Some("right_or_left_ear") => "EARRINGS",
                Some("right_or_left_finger") => "RINGS",
                Some("neck") => "NECKLACE",
                Some("waist") => "BELT",
                Some("wing") => "WINGS",
                _ => "NONE",
            },
        }
    });

    let mut attrs = vec![
        format!("id=\"{id}\""),
        format!("name=\"{}\"", xml_escape_attr(display_name)),
        format!("cName=\"{}\"", xml_escape_attr(cname)),
        format!("level=\"{}\"", xml_escape_attr(level)),
        format!("mask=\"{mask}\""),
        format!("max_stack_count=\"{}\"", xml_escape_attr(max_stack)),
        format!("item_group=\"{item_group}\""),
        format!("quality=\"{quality}\""),
        format!("item_type=\"{item_type}\""),
        format!("race=\"{race}\""),
        format!("price=\"{}\"", xml_escape_attr(price)),
    ];
    if desc_id > 0 {
        attrs.push(format!("desc=\"{desc_id}\""));
    }
    if let Some(eg) = rec.fields.get("enchant_group").filter(|v| !v.is_empty()) {
        attrs.push(format!("enchant_group=\"{}\"", xml_escape_attr(eg)));
    }
    if let Some(cd) = rec.fields.get("casting_delay").filter(|v| v.as_str() != "0" && !v.is_empty()) {
        attrs.push(format!("casting_delay=\"{}\"", xml_escape_attr(cd)));
    }
    if let Some(exp) = rec.fields.get("expire_time").filter(|v| v.as_str() != "0" && !v.is_empty()) {
        attrs.push(format!("expire_time=\"{}\"", xml_escape_attr(exp)));
    }

    // Build optional <weapon_stats> from real client fields (never hardcoded fake values)
    let mut ws_attrs = Vec::new();
    let push_int_attr = |vec: &mut Vec<String>, client_key: &str, server_attr: &str| {
        if let Some(v) = rec.fields.get(client_key).and_then(|s| s.trim().parse::<i32>().ok()) {
            if v > 0 {
                vec.push(format!("{server_attr}=\"{v}\""));
            }
        }
    };
    push_int_attr(&mut ws_attrs, "min_damage", "min_damage");
    push_int_attr(&mut ws_attrs, "max_damage", "max_damage");
    push_int_attr(&mut ws_attrs, "attack_delay", "attack_speed");
    push_int_attr(&mut ws_attrs, "critical", "critical");
    push_int_attr(&mut ws_attrs, "hit_accuracy", "physical_accuracy");
    push_int_attr(&mut ws_attrs, "parry", "parry");
    push_int_attr(&mut ws_attrs, "magical_hit_accuracy", "magical_accuracy");
    push_int_attr(&mut ws_attrs, "magical_skill_boost", "boost_magical_skill");
    push_int_attr(&mut ws_attrs, "hit_count", "hit_count");
    if let Some(rng_f) = rec.fields.get("attack_range").and_then(|s| s.trim().parse::<f64>().ok()) {
        if rng_f > 0.0 {
            let mm = if rng_f < 100.0 {
                crate::convert_weapon_attack_range_mm(rng_f)
            } else {
                rng_f.round() as i32
            };
            ws_attrs.push(format!("attack_range=\"{mm}\""));
        }
    }

    if ws_attrs.is_empty() {
        format!("\t<item_template {}/>", attrs.join(" "))
    } else {
        format!(
            "\t<item_template {}>\n\t\t<weapon_stats {}/>\n\t</item_template>",
            attrs.join(" "),
            ws_attrs.join(" ")
        )
    }
}

/// Generates a 100% `teleport_location.xsd`-compliant `<teleloc_template>` (fixing `parse_teleport.py`
/// bug that emitted invalid `id/x/y/z` instead of `loc_id/posX/posY/posZ`).
pub fn generate_teleport_location_xml_xsd(
    loc_id: u32,
    map_id: u32,
    name_en: &str,
    name_id: u32,
    x: f64,
    y: f64,
    z: f64,
    heading: u8,
) -> String {
    format!(
        "\t<teleloc_template loc_id=\"{loc_id}\" mapid=\"{map_id}\" name_en=\"{}\" name_id=\"{name_id}\" posX=\"{x:.4}\" posY=\"{y:.4}\" posZ=\"{z:.4}\" heading=\"{heading}\"/>",
        xml_escape_attr(name_en)
    )
}

/// Generates a 100% `quest_data.xsd`-compliant `<quest>` element obeying the exact `<xs:sequence>`
/// order (`collect_items -> inventory_items -> rewards -> bonus -> extended_rewards -> quest_drop ->
/// quest_kill -> start_conditions -> class_permitted -> gender_permitted -> quest_work_items ->
/// class selectable rewards`).
#[derive(Debug, Clone, Default)]
pub struct QuestXmlSpec {
    pub id: u32,
    pub name_en: String,
    pub name_pt: Option<String>,
    pub name_id: u32,
    pub quest_zone: Option<String>,
    pub minlevel_permitted: u32,
    pub maxlevel_permitted: u32,
    pub max_repeat_count: u32,
    pub cannot_share: bool,
    pub cannot_giveup: bool,
    pub race_permitted: String,
    pub category: String,
    pub collect_items: Vec<(u32, u32)>,
    pub reward_exp: u64,
    pub reward_gold: u64,
    pub reward_ap: u64,
    pub reward_title: Option<u32>,
    pub selectable_reward_items: Vec<(u32, u32)>,
    pub reward_items: Vec<(u32, u32)>,
    pub quest_drops: Vec<(u32, u32, u32)>, // (npc_id, item_id, chance)
    pub quest_kills: Vec<(u32, Vec<u32>, u32, u32)>, // (seq, npc_ids, count, var)
    pub finished_prereq_quests: Vec<u32>,
    pub class_permitted: Vec<String>,
    pub work_items: Vec<(u32, u32)>,
}

pub fn generate_quest_xml_xsd(spec: &QuestXmlSpec) -> String {
    let mut attrs = vec![
        format!("id=\"{}\"", spec.id),
        format!("name_en=\"{}\"", xml_escape_attr(&spec.name_en)),
    ];
    if let Some(ref pt) = spec.name_pt {
        if !pt.is_empty() {
            attrs.push(format!("name_pt=\"{}\"", xml_escape_attr(pt)));
        }
    }
    if spec.name_id > 0 {
        attrs.push(format!("nameId=\"{}\"", spec.name_id));
    }
    if let Some(ref zone) = spec.quest_zone {
        if !zone.is_empty() {
            attrs.push(format!("quest_zone=\"{}\"", xml_escape_attr(zone)));
        }
    }
    attrs.push(format!("minlevel_permitted=\"{}\"", spec.minlevel_permitted));
    if spec.maxlevel_permitted > 0 {
        attrs.push(format!("maxlevel_permitted=\"{}\"", spec.maxlevel_permitted));
    }
    attrs.push(format!("max_repeat_count=\"{}\"", spec.max_repeat_count.max(1)));
    attrs.push(format!("cannot_share=\"{}\"", spec.cannot_share));
    attrs.push(format!("cannot_giveup=\"{}\"", spec.cannot_giveup));
    let race = if spec.race_permitted.is_empty() {
        "PC_ALL"
    } else {
        spec.race_permitted.as_str()
    };
    attrs.push(format!("race_permitted=\"{race}\""));
    let cat = if spec.category.is_empty() {
        "QUEST"
    } else {
        spec.category.as_str()
    };
    attrs.push(format!("category=\"{cat}\""));

    let mut children = Vec::new();

    // 1. <collect_items>
    if !spec.collect_items.is_empty() {
        let mut blk = String::from("\t\t<collect_items>\n");
        for &(item_id, count) in &spec.collect_items {
            blk.push_str(&format!(
                "\t\t\t<collect_item item_id=\"{item_id}\" count=\"{}\"/>\n",
                count.max(1)
            ));
        }
        blk.push_str("\t\t</collect_items>");
        children.push(blk);
    }

    // 2. <rewards> (XSD strictly requires selectable_reward_item BEFORE reward_item!)
    let has_reward = spec.reward_exp > 0
        || spec.reward_gold > 0
        || spec.reward_ap > 0
        || spec.reward_title.is_some()
        || !spec.selectable_reward_items.is_empty()
        || !spec.reward_items.is_empty();
    if has_reward {
        let mut r_attrs = Vec::new();
        if spec.reward_gold > 0 {
            r_attrs.push(format!("gold=\"{}\"", spec.reward_gold));
        }
        if spec.reward_exp > 0 {
            r_attrs.push(format!("exp=\"{}\"", spec.reward_exp));
        }
        if spec.reward_ap > 0 {
            r_attrs.push(format!("ap=\"{}\"", spec.reward_ap));
        }
        if let Some(t) = spec.reward_title {
            r_attrs.push(format!("title=\"{t}\""));
        }
        let attr_str = if r_attrs.is_empty() {
            String::new()
        } else {
            format!(" {}", r_attrs.join(" "))
        };
        if spec.selectable_reward_items.is_empty() && spec.reward_items.is_empty() {
            children.push(format!("\t\t<rewards{attr_str}/>"));
        } else {
            let mut blk = format!("\t\t<rewards{attr_str}>\n");
            for &(item_id, count) in &spec.selectable_reward_items {
                blk.push_str(&format!(
                    "\t\t\t<selectable_reward_item item_id=\"{item_id}\" count=\"{}\"/>\n",
                    count.max(1)
                ));
            }
            for &(item_id, count) in &spec.reward_items {
                blk.push_str(&format!(
                    "\t\t\t<reward_item item_id=\"{item_id}\" count=\"{}\"/>\n",
                    count.max(1)
                ));
            }
            blk.push_str("\t\t</rewards>");
            children.push(blk);
        }
    }

    // 3. <quest_drop>
    for &(npc_id, item_id, chance) in &spec.quest_drops {
        children.push(format!(
            "\t\t<quest_drop npc_id=\"{npc_id}\" item_id=\"{item_id}\" chance=\"{}\"/>",
            chance.clamp(1, 100)
        ));
    }

    // 4. <quest_kill>
    for (seq, npc_ids, count, var) in &spec.quest_kills {
        if npc_ids.is_empty() {
            continue;
        }
        let ids_str: String = npc_ids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        children.push(format!(
            "\t\t<quest_kill seq=\"{seq}\" npc_ids=\"{ids_str}\" count=\"{}\" var=\"{var}\"/>",
            (*count).max(1)
        ));
    }

    // 5. <start_conditions>
    if !spec.finished_prereq_quests.is_empty() {
        let mut blk = String::from("\t\t<start_conditions>\n");
        for &pq in &spec.finished_prereq_quests {
            blk.push_str(&format!("\t\t\t<finished quest_id=\"{pq}\"/>\n"));
        }
        blk.push_str("\t\t</start_conditions>");
        children.push(blk);
    }

    // 6. <class_permitted>
    if !spec.class_permitted.is_empty() {
        children.push(format!(
            "\t\t<class_permitted>{}</class_permitted>",
            spec.class_permitted.join(" ")
        ));
    }

    // 7. <quest_work_items>
    if !spec.work_items.is_empty() {
        let mut blk = String::from("\t\t<quest_work_items>\n");
        for &(item_id, count) in &spec.work_items {
            blk.push_str(&format!(
                "\t\t\t<quest_work_item item_id=\"{item_id}\" count=\"{}\"/>\n",
                count.max(1)
            ));
        }
        blk.push_str("\t\t</quest_work_items>");
        children.push(blk);
    }

    if children.is_empty() {
        format!("\t<quest {}/>", attrs.join(" "))
    } else {
        format!(
            "\t<quest {}>\n{}\n\t</quest>",
            attrs.join(" "),
            children.join("\n")
        )
    }
}

/// Idempotently inserts missing XML records before the closing root tag of an existing XML file.
/// NEVER writes outside `generated_root` and ALWAYS refuses protected reference folders.
pub fn insert_missing_xml_records_idempotent(
    generated_root: &Path,
    xml_path: &Path,
    root_tag: &str,
    record_tag: &str,
    id_attr: &str,
    records_to_add: &[(String, String)], // (id_val, full_xml_element)
) -> EgResult<XmlMutationReport> {
    assert_not_protected_reference_path(generated_root)?;
    let safe_path = ensure_writable_generated_path(generated_root, xml_path)?;
    let original = std::fs::read_to_string(&safe_path).map_err(|e| EgError::io(&safe_path, e))?;

    let existing_ids = collect_element_ids_in_xml(&original, record_tag, id_attr);
    let mut to_insert = Vec::new();
    let mut seen_new = BTreeSet::new();
    let mut unchanged = 0usize;

    for (id_val, elem_xml) in records_to_add {
        if existing_ids.contains(id_val) || !seen_new.insert(id_val.clone()) {
            unchanged += 1;
            continue;
        }
        to_insert.push(elem_xml.as_str());
    }

    if to_insert.is_empty() {
        let elem_count = validate_xml_well_formed(&original)?;
        return Ok(XmlMutationReport {
            target_file: safe_path.display().to_string(),
            records_added: 0,
            records_updated: 0,
            records_removed: 0,
            records_unchanged: unchanged,
            well_formed_elements: elem_count,
            xsd_validated: false,
            xsd_message: "Nenhuma inserção necessária (idempotente).".into(),
        });
    }

    let closing = format!("</{root_tag}>");
    let Some(close_pos) = original.rfind(&closing) else {
        return Err(EgError::Parse {
            format: "XML".into(),
            message: format!(
                "Tag raiz de fechamento '{closing}' não encontrada em {}",
                safe_path.display()
            ),
        });
    };

    let mut updated = String::with_capacity(original.len() + to_insert.len() * 160);
    updated.push_str(&original[..close_pos]);
    if !updated.ends_with('\n') {
        updated.push('\n');
    }
    for elem in &to_insert {
        updated.push_str(elem);
        updated.push('\n');
    }
    updated.push_str(&original[close_pos..]);

    let elem_count = validate_xml_well_formed(&updated)?;
    safe_write_string(generated_root, &safe_path, &updated)?;

    Ok(XmlMutationReport {
        target_file: safe_path.display().to_string(),
        records_added: to_insert.len(),
        records_updated: 0,
        records_removed: 0,
        records_unchanged: unchanged,
        well_formed_elements: elem_count,
        xsd_validated: false,
        xsd_message: "XML bem-formado gravado em runtime gerado.".into(),
    })
}

/// Surgically updates divergent attributes on existing XML elements while preserving ALL compatible
/// and server-only attributes (`protected_attrs`) and child elements verbatim. 100% idempotent.
pub fn patch_xml_attributes_idempotent(
    generated_root: &Path,
    xml_path: &Path,
    record_tag: &str,
    id_attr: &str,
    patches_by_id: &HashMap<String, BTreeMap<String, String>>,
    protected_attrs: &[String],
) -> EgResult<XmlMutationReport> {
    assert_not_protected_reference_path(generated_root)?;
    let safe_path = ensure_writable_generated_path(generated_root, xml_path)?;
    let original = std::fs::read_to_string(&safe_path).map_err(|e| EgError::io(&safe_path, e))?;

    let protected_set: BTreeSet<String> = protected_attrs
        .iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();

    let open_re = Regex::new(&format!(
        r#"(<{tag}\b[^>]*\b{id_attr}\s*=\s*"([^"]+)"[^>]*)(/?>)"#,
        tag = regex::escape(record_tag),
        id_attr = regex::escape(id_attr)
    ))
    .map_err(|e| EgError::Config(e.to_string()))?;

    let mut updated_records = 0usize;
    let mut unchanged_records = 0usize;

    let result = open_re.replace_all(&original, |caps: &regex::Captures<'_>| {
        let full_match = caps.get(0).map(|m| m.as_str()).unwrap_or("");
        let head = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let id_val = caps.get(2).map(|m| m.as_str()).unwrap_or("");
        let tail = caps.get(3).map(|m| m.as_str()).unwrap_or(">");

        let Some(attr_map) = patches_by_id.get(id_val) else {
            return full_match.to_string();
        };

        let mut new_head = head.to_string();
        let mut changed_any = false;

        for (attr_k, new_v) in attr_map {
            if protected_set.contains(&attr_k.to_ascii_lowercase()) {
                continue;
            }
            let escaped = xml_escape_attr(new_v);
            let attr_re = Regex::new(&format!(
                r#"(\b{}\s*=\s*")([^"]*)(")"#,
                regex::escape(attr_k)
            ))
            .ok();
            if let Some(re) = attr_re {
                if let Some(m) = re.captures(&new_head) {
                    let old_v = m.get(2).map(|x| x.as_str()).unwrap_or("");
                    if old_v != escaped {
                        new_head = re
                            .replace(&new_head, format!("${{1}}{escaped}${{3}}"))
                            .into_owned();
                        changed_any = true;
                    }
                } else {
                    new_head.push_str(&format!(" {attr_k}=\"{escaped}\""));
                    changed_any = true;
                }
            }
        }

        if changed_any {
            updated_records += 1;
            format!("{new_head}{tail}")
        } else {
            unchanged_records += 1;
            full_match.to_string()
        }
    });

    let final_xml = result.into_owned();
    let elem_count = validate_xml_well_formed(&final_xml)?;
    if updated_records > 0 {
        safe_write_string(generated_root, &safe_path, &final_xml)?;
    }

    Ok(XmlMutationReport {
        target_file: safe_path.display().to_string(),
        records_added: 0,
        records_updated: updated_records,
        records_removed: 0,
        records_unchanged: unchanged_records,
        well_formed_elements: elem_count,
        xsd_validated: false,
        xsd_message: if updated_records > 0 {
            format!("{updated_records} registro(s) atualizado(s) preservando atributos compatíveis.")
        } else {
            "Nenhuma divergência alterada (idempotente).".into()
        },
    })
}

/// Idempotently removes XML elements (both self-closing `<tag .../>` and multi-line `<tag ...>...</tag>`)
/// matching any ID in `ids_to_remove`, strictly inside `generated_root`.
pub fn remove_xml_records_by_ids_idempotent(
    generated_root: &Path,
    xml_path: &Path,
    record_tag: &str,
    id_attr: &str,
    ids_to_remove: &BTreeSet<String>,
) -> EgResult<XmlMutationReport> {
    assert_not_protected_reference_path(generated_root)?;
    let safe_path = ensure_writable_generated_path(generated_root, xml_path)?;
    let original = std::fs::read_to_string(&safe_path).map_err(|e| EgError::io(&safe_path, e))?;

    if ids_to_remove.is_empty() {
        let elem_count = validate_xml_well_formed(&original)?;
        return Ok(XmlMutationReport {
            target_file: safe_path.display().to_string(),
            records_added: 0,
            records_updated: 0,
            records_removed: 0,
            records_unchanged: 0,
            well_formed_elements: elem_count,
            xsd_validated: false,
            xsd_message: "Nenhum ID selecionado para remoção.".into(),
        });
    }

    let open_tag_prefix = format!("<{record_tag}");
    let close_tag = format!("</{record_tag}>");
    let id_re = Regex::new(&format!(r#"\b{}\s*=\s*"([^"]+)""#, regex::escape(id_attr)))
        .map_err(|e| EgError::Config(e.to_string()))?;

    let mut out_lines: Vec<&str> = Vec::new();
    let mut skipping_block = false;
    let mut removed_count = 0usize;

    for line in original.lines() {
        let trimmed = line.trim();
        if skipping_block {
            if trimmed.contains(&close_tag) {
                skipping_block = false;
            }
            continue;
        }
        if trimmed.starts_with(&open_tag_prefix)
            && trimmed
                .as_bytes()
                .get(open_tag_prefix.len())
                .map(|&b| b.is_ascii_whitespace() || b == b'>' || b == b'/')
                .unwrap_or(false)
        {
            if let Some(cap) = id_re.captures(trimmed) {
                let id_val = cap.get(1).map(|m| m.as_str()).unwrap_or("");
                if ids_to_remove.contains(id_val) {
                    removed_count += 1;
                    let is_single_line = trimmed.ends_with("/>") || trimmed.contains(&close_tag);
                    if !is_single_line {
                        skipping_block = true;
                    }
                    continue;
                }
            }
        }
        out_lines.push(line);
    }

    let updated = format!("{}\n", out_lines.join("\n"));
    let elem_count = validate_xml_well_formed(&updated)?;
    if removed_count > 0 {
        safe_write_string(generated_root, &safe_path, &updated)?;
    }

    Ok(XmlMutationReport {
        target_file: safe_path.display().to_string(),
        records_added: 0,
        records_updated: 0,
        records_removed: removed_count,
        records_unchanged: 0,
        well_formed_elements: elem_count,
        xsd_validated: false,
        xsd_message: format!("{removed_count} registro(s) excedente(s) removido(s) com segurança."),
    })
}

/// Prunes dangling `<finished quest_id="..."/>` references in `quest_data.xml` pointing to removed
/// quest IDs (preventing `QuestSpawnAnalyzer` NPEs when surplus quests are removed!).
pub fn prune_dangling_quest_prereq_refs(
    generated_root: &Path,
    quest_data_xml: &Path,
    removed_quest_ids: &BTreeSet<String>,
) -> EgResult<usize> {
    if removed_quest_ids.is_empty() {
        return Ok(0);
    }
    let safe_path = ensure_writable_generated_path(generated_root, quest_data_xml)?;
    let original = std::fs::read_to_string(&safe_path).map_err(|e| EgError::io(&safe_path, e))?;
    let fin_re = Regex::new(r#"<finished\b[^>]*\bquest_id\s*=\s*"([^"]+)"[^>]*/?>"#)
        .map_err(|e| EgError::Config(e.to_string()))?;

    let mut pruned = 0usize;
    let mut kept_lines = Vec::new();
    for line in original.lines() {
        let trimmed = line.trim();
        if let Some(cap) = fin_re.captures(trimmed) {
            let qid = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            if removed_quest_ids.contains(qid) {
                pruned += 1;
                continue;
            }
        }
        kept_lines.push(line);
    }
    if pruned > 0 {
        let updated = format!("{}\n", kept_lines.join("\n"));
        validate_xml_well_formed(&updated)?;
        safe_write_string(generated_root, &safe_path, &updated)?;
    }
    Ok(pruned)
}

/// Validates an XML file against a W3C XSD 1.0 schema using JDK 25 `javax.xml.validation.SchemaFactory`
/// (the exact same XSD engine used by `XmlDataLoader.java` at GameServer boot!).
pub fn validate_xml_against_xsd_jdk25(
    xml_file: &Path,
    xsd_file: &Path,
    scratch_dir: &Path,
) -> EgResult<(bool, String)> {
    let tc = eg_integrations::detect_toolchain();
    let Some(jdk_home) = tc.jdk25_home else {
        return Ok((false, "JDK 25 não localizado para validação XSD".into()));
    };
    let java_exe = PathBuf::from(&jdk_home).join("bin").join("java.exe");
    if !java_exe.is_file() {
        return Ok((false, format!("java.exe ausente em {jdk_home}")));
    }

    assert_not_protected_reference_path(scratch_dir)?;
    std::fs::create_dir_all(scratch_dir).map_err(|e| EgError::io(scratch_dir, e))?;
    let validator_java = scratch_dir.join("XsdCheck.java");
    let src = r#"import javax.xml.XMLConstants;
import javax.xml.transform.stream.StreamSource;
import javax.xml.validation.SchemaFactory;
import java.io.File;
public class XsdCheck {
    public static void main(String[] args) throws Exception {
        SchemaFactory sf = SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI);
        sf.newSchema(new File(args[0])).newValidator().validate(new StreamSource(new File(args[1])));
        System.out.println("XSD_VALID_OK");
    }
}
"#;
    std::fs::write(&validator_java, src).map_err(|e| EgError::io(&validator_java, e))?;

    let clean_xsd = strip_verbatim(xsd_file);
    let clean_xml = strip_verbatim(xml_file);
    let clean_java = strip_verbatim(&validator_java);

    let out = hidden_command(&java_exe)
        .arg(&clean_java)
        .arg(&clean_xsd)
        .arg(&clean_xml)
        .output()
        .map_err(|e| EgError::io(&java_exe, e))?;

    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() && stdout.contains("XSD_VALID_OK") {
        Ok((true, "XSD_VALID_OK (JDK 25 SchemaFactory)".into()))
    } else {
        Ok((
            false,
            format!(
                "Falha XSD (exit={:?}): {} {}",
                out.status.code(),
                stdout,
                stderr
            ),
        ))
    }
}

fn collect_element_ids_in_xml(xml: &str, record_tag: &str, id_attr: &str) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    let Ok(re) = Regex::new(&format!(
        r#"<{tag}\b[^>]*\b{id_attr}\s*=\s*"([^"]+)""#,
        tag = regex::escape(record_tag),
        id_attr = regex::escape(id_attr)
    )) else {
        return ids;
    };
    for cap in re.captures_iter(xml) {
        if let Some(m) = cap.get(1) {
            ids.insert(m.as_str().to_string());
        }
    }
    ids
}

fn strip_verbatim(p: &Path) -> String {
    let s = p.to_string_lossy();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn item_xml_uses_quality_attr_and_real_weapon_stats() {
        let mut fields = HashMap::new();
        fields.insert("level".into(), "65".into());
        fields.insert("quality".into(), "divinity".into());
        fields.insert("weapon_type".into(), "1h_sword".into());
        fields.insert("min_damage".into(), "310".into());
        fields.insert("max_damage".into(), "390".into());
        fields.insert("attack_delay".into(), "1400".into());
        fields.insert("attack_range".into(), "1.5".into());
        fields.insert("can_exchange".into(), "1".into());
        let rec = ClientXmlRecord {
            tag: "client_item".into(),
            id: Some(100099999),
            name: Some("test_divinity_sword".into()),
            desc: None,
            fields,
        };
        let xml = generate_item_template_xml_xsd(&rec, Some("Divinity Blade"), Some(777));
        assert!(xml.contains("quality=\"DIVINITY\""));
        assert!(!xml.contains("item_quality="));
        assert!(xml.contains("<weapon_stats"));
        assert!(xml.contains("min_damage=\"310\""));
        assert!(xml.contains("attack_range=\"1500\""));
    }

    #[test]
    fn xml_insert_patch_remove_are_strictly_idempotent() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("items.xml");
        std::fs::write(
            &file,
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<item_templates>\n\t<item_template id=\"100000001\" name=\"Sword\" level=\"1\" quality=\"COMMON\" name_pt=\"Espada\"/>\n</item_templates>\n",
        )
        .unwrap();

        // 1. Insert twice -> second run must add 0
        let new_rec = vec![(
            "100000002".to_string(),
            "\t<item_template id=\"100000002\" name=\"Bow\" level=\"5\" quality=\"RARE\"/>".to_string(),
        )];
        let r1 = insert_missing_xml_records_idempotent(
            dir.path(),
            &file,
            "item_templates",
            "item_template",
            "id",
            &new_rec,
        )
        .unwrap();
        assert_eq!(r1.records_added, 1);
        let r2 = insert_missing_xml_records_idempotent(
            dir.path(),
            &file,
            "item_templates",
            "item_template",
            "id",
            &new_rec,
        )
        .unwrap();
        assert_eq!(r2.records_added, 0);

        // 2. Patch attribute twice preserving protected `name_pt`
        let mut patches = HashMap::new();
        let mut attrs = BTreeMap::new();
        attrs.insert("level".to_string(), "10".to_string());
        attrs.insert("name_pt".to_string(), "SHOULD_BE_PROTECTED".to_string());
        patches.insert("100000001".to_string(), attrs);
        let p1 = patch_xml_attributes_idempotent(
            dir.path(),
            &file,
            "item_template",
            "id",
            &patches,
            &["name_pt".to_string()],
        )
        .unwrap();
        assert_eq!(p1.records_updated, 1);
        let content = std::fs::read_to_string(&file).unwrap();
        assert!(content.contains("level=\"10\""));
        assert!(content.contains("name_pt=\"Espada\""));

        let p2 = patch_xml_attributes_idempotent(
            dir.path(),
            &file,
            "item_template",
            "id",
            &patches,
            &["name_pt".to_string()],
        )
        .unwrap();
        assert_eq!(p2.records_updated, 0);

        // 3. Remove surplus twice -> second run removes 0
        let rm_set: BTreeSet<String> = ["100000002".to_string()].into_iter().collect();
        let d1 = remove_xml_records_by_ids_idempotent(
            dir.path(),
            &file,
            "item_template",
            "id",
            &rm_set,
        )
        .unwrap();
        assert_eq!(d1.records_removed, 1);
        let d2 = remove_xml_records_by_ids_idempotent(
            dir.path(),
            &file,
            "item_template",
            "id",
            &rm_set,
        )
        .unwrap();
        assert_eq!(d2.records_removed, 0);
    }
}
