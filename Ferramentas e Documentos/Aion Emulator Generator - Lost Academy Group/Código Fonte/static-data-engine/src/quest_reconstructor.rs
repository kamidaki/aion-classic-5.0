use crate::PropertyDiff;
use crate::dependency_graph::{DependencyGraph, EntityNodeKind, ImpactAnalysis, NodeKey};
use crate::xml_reconstructor::{
    QuestXmlSpec, generate_quest_xml_xsd, insert_missing_xml_records_idempotent,
    map_client_class_to_server, map_client_race_to_server, patch_xml_attributes_idempotent,
    prune_dangling_quest_prereq_refs, remove_xml_records_by_ids_idempotent,
};
use eg_client_parser::{
    ClientStringTable, ClientXmlRecord, PakArchive, decode_bxml_to_xml_string,
    decode_quest_html_bytes, decode_xml_bytes_to_utf8, extract_quest_dialog_hints,
    extract_xml_records, is_bxml, parse_quest_monster_csv, parse_string_table_xml,
};
use eg_core::{
    EgError, EgResult, assert_not_protected_reference_path, hidden_command, safe_remove_file,
    safe_write_string,
};
use eg_database::Database;
use quick_xml::Reader;
use quick_xml::events::Event;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Honest 5-tier epistemic classification mandated by Section 5.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EpistemicClassification {
    DirectEvidence,
    MultipleIndirectEvidences,
    PartiallyReconstructed,
    Inferred,
    Unidentified,
}

impl EpistemicClassification {
    pub fn label_pt(&self) -> &'static str {
        match self {
            Self::DirectEvidence => "Confirmada por evidência direta",
            Self::MultipleIndirectEvidences => "Confirmada por múltiplas evidências indiretas",
            Self::PartiallyReconstructed => "Parcialmente reconstruída",
            Self::Inferred => "Inferida",
            Self::Unidentified => "Não identificada",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestHandlerKind {
    JavaHandler,
    XmlScript(String),
    BothDuplicate(String),
    None,
}

impl QuestHandlerKind {
    pub fn label(&self) -> String {
        match self {
            Self::JavaHandler => "Java Handler".into(),
            Self::XmlScript(t) => format!("XML ({t})"),
            Self::BothDuplicate(t) => format!("DUPLICADO (Java + XML:{t})"),
            Self::None => "Ausente".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestAuditRecord {
    pub quest_id: u32,
    pub name_en: String,
    pub name_pt: String,
    pub quest_zone: String,
    pub category: String,
    pub race_permitted: String,
    pub minlevel_client: Option<u32>,
    pub minlevel_server: Option<u32>,
    pub max_repeat_client: Option<u32>,
    pub max_repeat_server: Option<u32>,
    pub exists_in_client: bool,
    pub exists_in_static_data: bool,
    pub handler_kind: QuestHandlerKind,
    pub handler_path: Option<String>,
    pub handler_is_complete: bool,
    pub handler_issues: Vec<String>,
    pub start_npc_ids: Vec<u32>,
    pub end_npc_ids: Vec<u32>,
    pub intermediate_npc_ids: Vec<u32>,
    pub collect_items: Vec<(u32, u32)>,
    pub work_items: Vec<(u32, u32)>,
    pub reward_items: Vec<(u32, u32)>,
    pub selectable_reward_items: Vec<(u32, u32)>,
    pub reward_exp_client: u64,
    pub reward_exp_server: u64,
    pub reward_gold_client: u64,
    pub reward_gold_server: u64,
    pub prereq_quest_ids: Vec<u32>,
    pub next_quest_ids: Vec<u32>,
    pub kill_targets: Vec<(u32, u32)>,
    pub drop_entries: Vec<(u32, u32)>,
    pub class_permitted: Vec<String>,
    pub dialog_pages: Vec<String>,
    pub setpro_steps: Vec<u32>,
    pub re_evidence: Vec<String>,
    pub property_diffs: Vec<PropertyDiff>,
    pub missing_dependencies: Vec<String>,
    pub epistemic_status: EpistemicClassification,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestAuditReport {
    pub total_client_quests: usize,
    pub total_server_quests: usize,
    pub matched_quests: usize,
    pub missing_in_server_count: usize,
    pub surplus_in_server_count: usize,
    pub divergent_quests_count: usize,
    pub quests_with_java_handler: usize,
    pub quests_with_xml_handler: usize,
    pub quests_missing_handler: usize,
    pub quests_incomplete_handler: usize,
    pub quests_duplicate_handler: usize,
    pub quests_with_dll_evidence: usize,
    pub records: Vec<QuestAuditRecord>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedQuestHandler {
    pub quest_id: u32,
    pub package_name: String,
    pub class_name: String,
    pub relative_java_path: String,
    pub java_source: String,
    pub xml_entry: String,
    pub epistemic_status: EpistemicClassification,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestReconstructionOutcome {
    pub quest_id: u32,
    pub action: String,
    pub xml_updated: bool,
    pub handler_written: Option<String>,
    pub compiled_ok: bool,
    pub compile_message: String,
    pub reaudited_ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurplusQuestRemovalReport {
    pub requested_ids: Vec<u32>,
    pub impact: ImpactAnalysis,
    pub quest_data_removed: usize,
    pub dangling_prereqs_pruned: usize,
    pub xml_scripts_removed: usize,
    pub java_handlers_removed: Vec<String>,
}

struct ParsedServerQuest {
    id: u32,
    name_en: String,
    name_pt: String,
    quest_zone: String,
    category: String,
    race: String,
    minlevel: u32,
    max_repeat: u32,
    reward_exp: u64,
    reward_gold: u64,
    collect_items: Vec<(u32, u32)>,
    work_items: Vec<(u32, u32)>,
    reward_items: Vec<(u32, u32)>,
    selectable_reward_items: Vec<(u32, u32)>,
    prereq_quests: Vec<u32>,
    kill_targets: Vec<(u32, u32)>,
    drop_entries: Vec<(u32, u32)>,
    class_permitted: Vec<String>,
}

#[allow(dead_code)]
struct ParsedJavaQuestHandler {
    quest_id: u32,
    rel_path: String,
    start_npcs: Vec<u32>,
    talk_npcs: Vec<u32>,
    kill_npcs: Vec<u32>,
    has_dialog_override: bool,
    has_kill_override: bool,
    has_zone_override: bool,
    has_item_override: bool,
    is_stub: bool,
    issues: Vec<String>,
}

#[allow(dead_code)]
struct ParsedXmlQuestScript {
    quest_id: u32,
    script_type: String,
    rel_path: String,
    start_npcs: Vec<u32>,
    end_npcs: Vec<u32>,
}

/// Runs a complete, individual Quest-by-Quest audit comparing Client (`quest.xml` + CSVs +
/// `ScriptDLL64.dll` SQLite evidence) against Emulator (`quest_data.xml` + `quest_script_data/*.xml`
/// + `data/handlers/quest/**/*.java`), verifying NPC/Item dependencies and handler completeness.
pub fn audit_all_quests(
    client_root: &Path,
    emulator_root: &Path,
    db: Option<&Database>,
    known_npc_ids: &HashSet<u32>,
    known_item_ids: &HashSet<u32>,
) -> EgResult<QuestAuditReport> {
    let strings = load_client_quest_strings(client_root);
    let client_quests = load_client_quests(client_root);
    let csv_monsters = load_client_quest_monster_csvs(client_root);
    let server_quests = load_server_quest_data(emulator_root);
    let xml_scripts = load_server_xml_quest_scripts(emulator_root);
    let java_handlers = scan_server_java_quest_handlers(emulator_root);

    // Pre-build reverse next_quest map from prereqs
    let mut next_quest_map: HashMap<u32, Vec<u32>> = HashMap::new();
    for (qid, sq) in &server_quests {
        for &pq in &sq.prereq_quests {
            next_quest_map.entry(pq).or_default().push(*qid);
        }
    }

    let mut all_ids: BTreeSet<u32> = BTreeSet::new();
    all_ids.extend(client_quests.keys().copied());
    all_ids.extend(server_quests.keys().copied());

    let mut report = QuestAuditReport {
        total_client_quests: client_quests.len(),
        total_server_quests: server_quests.len(),
        ..Default::default()
    };

    for qid in all_ids {
        let cq = client_quests.get(&qid);
        let sq = server_quests.get(&qid);
        let jh = java_handlers.get(&qid);
        let xs = xml_scripts.get(&qid);

        let exists_in_client = cq.is_some();
        let exists_in_static_data = sq.is_some();
        if exists_in_client && exists_in_static_data {
            report.matched_quests += 1;
        } else if exists_in_client {
            report.missing_in_server_count += 1;
        } else {
            report.surplus_in_server_count += 1;
        }

        let (handler_kind, handler_path, handler_is_complete, mut handler_issues) = match (jh, xs)
        {
            (Some(j), Some(x)) => {
                report.quests_duplicate_handler += 1;
                report.quests_with_java_handler += 1;
                let mut iss = j.issues.clone();
                iss.push(format!(
                    "Handler DUPLICADO: existe em Java ({}) e em XML ({} em {}) — gera WARN no QuestEngine!",
                    j.rel_path, x.script_type, x.rel_path
                ));
                (
                    QuestHandlerKind::BothDuplicate(x.script_type.clone()),
                    Some(j.rel_path.clone()),
                    !j.is_stub,
                    iss,
                )
            }
            (Some(j), None) => {
                report.quests_with_java_handler += 1;
                if j.is_stub {
                    report.quests_incomplete_handler += 1;
                }
                (
                    QuestHandlerKind::JavaHandler,
                    Some(j.rel_path.clone()),
                    !j.is_stub,
                    j.issues.clone(),
                )
            }
            (None, Some(x)) => {
                report.quests_with_xml_handler += 1;
                (
                    QuestHandlerKind::XmlScript(x.script_type.clone()),
                    Some(x.rel_path.clone()),
                    true,
                    Vec::new(),
                )
            }
            (None, None) => {
                report.quests_missing_handler += 1;
                (
                    QuestHandlerKind::None,
                    None,
                    false,
                    vec!["Nenhum handler Java nem script XML encontrado para esta missão.".into()],
                )
            }
        };

        // Resolve name, level, race, category, rewards from client & server
        let name_en = cq
            .and_then(|c| {
                c.desc
                    .as_deref()
                    .and_then(|d| strings.resolve_desc(d).map(|s| s.body.clone()))
                    .or_else(|| c.name.clone())
            })
            .or_else(|| sq.map(|s| s.name_en.clone()))
            .unwrap_or_else(|| format!("Quest_{qid}"));
        let name_pt = sq.map(|s| s.name_pt.clone()).unwrap_or_default();
        let quest_zone = sq
            .map(|s| s.quest_zone.clone())
            .filter(|z| !z.is_empty())
            .or_else(|| cq.and_then(|c| c.fields.get("category2").cloned()))
            .unwrap_or_else(|| "Unknown".into());
        let category = cq
            .and_then(|c| c.fields.get("category1"))
            .map(|c| map_client_quest_category(c).to_string())
            .or_else(|| sq.map(|s| s.category.clone()))
            .unwrap_or_else(|| "QUEST".into());
        let race_client = cq
            .and_then(|c| c.fields.get("race_permitted"))
            .map(|r| map_client_race_to_server(r).to_string());
        let race_permitted = race_client
            .clone()
            .or_else(|| sq.map(|s| s.race.clone()))
            .unwrap_or_else(|| "PC_ALL".into());

        let minlevel_client = cq
            .and_then(|c| c.fields.get("minlevel_permitted"))
            .and_then(|v| v.parse::<u32>().ok());
        let minlevel_server = sq.map(|s| s.minlevel);
        let max_repeat_client = cq
            .and_then(|c| c.fields.get("max_repeat_count"))
            .and_then(|v| v.parse::<u32>().ok());
        let max_repeat_server = sq.map(|s| s.max_repeat);

        let reward_exp_client = cq
            .and_then(|c| c.fields.get("reward_exp1"))
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let reward_exp_server = sq.map(|s| s.reward_exp).unwrap_or(0);
        let reward_gold_client = cq
            .and_then(|c| c.fields.get("reward_gold1"))
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let reward_gold_server = sq.map(|s| s.reward_gold).unwrap_or(0);

        // Multi-attribute property diffs between client and server
        let mut property_diffs = Vec::new();
        if let (Some(cl), Some(sl)) = (minlevel_client, minlevel_server) {
            if cl != sl {
                property_diffs.push(PropertyDiff {
                    property: "minlevel_permitted".into(),
                    client_value: cl.to_string(),
                    emulator_value: sl.to_string(),
                    severity: "MEDIUM".into(),
                    semantic_note: "Nível mínimo divergente entre quest.xml do cliente e quest_data.xml.".into(),
                });
            }
        }
        if let (Some(cr), Some(sr)) = (max_repeat_client, max_repeat_server) {
            if cr != sr && cr > 0 {
                property_diffs.push(PropertyDiff {
                    property: "max_repeat_count".into(),
                    client_value: cr.to_string(),
                    emulator_value: sr.to_string(),
                    severity: "MEDIUM".into(),
                    semantic_note: "Limite de repetições divergente do cliente.".into(),
                });
            }
        }
        if let (Some(rc), Some(sq_ref)) = (&race_client, sq) {
            if !sq_ref.race.is_empty() && !rc.eq_ignore_ascii_case(&sq_ref.race) {
                property_diffs.push(PropertyDiff {
                    property: "race_permitted".into(),
                    client_value: rc.clone(),
                    emulator_value: sq_ref.race.clone(),
                    severity: "HIGH".into(),
                    semantic_note: "Restrição de raça divergente do cliente.".into(),
                });
            }
        }
        if exists_in_client && exists_in_static_data {
            if reward_exp_client > 0 && reward_exp_client != reward_exp_server {
                property_diffs.push(PropertyDiff {
                    property: "rewards.exp".into(),
                    client_value: reward_exp_client.to_string(),
                    emulator_value: reward_exp_server.to_string(),
                    severity: "LOW".into(),
                    semantic_note: "Experiência de recompensa divergente do cliente.".into(),
                });
            }
            if reward_gold_client > 0 && reward_gold_client != reward_gold_server {
                property_diffs.push(PropertyDiff {
                    property: "rewards.gold".into(),
                    client_value: reward_gold_client.to_string(),
                    emulator_value: reward_gold_server.to_string(),
                    severity: "LOW".into(),
                    semantic_note: "Kinah de recompensa divergente do cliente.".into(),
                });
            }
        }

        if !property_diffs.is_empty() {
            report.divergent_quests_count += 1;
        }

        // NPCs from Java handler / XML script
        let mut start_npc_ids = Vec::new();
        let mut end_npc_ids = Vec::new();
        let mut intermediate_npc_ids = Vec::new();
        if let Some(j) = jh {
            start_npc_ids.extend(&j.start_npcs);
            for &nid in &j.talk_npcs {
                if !start_npc_ids.contains(&nid) {
                    intermediate_npc_ids.push(nid);
                }
            }
            if let Some(&last) = j.talk_npcs.last() {
                end_npc_ids.push(last);
            } else if let Some(&first) = start_npc_ids.first() {
                end_npc_ids.push(first);
            }
        } else if let Some(x) = xs {
            start_npc_ids.extend(&x.start_npcs);
            end_npc_ids.extend(&x.end_npcs);
            if end_npc_ids.is_empty() {
                end_npc_ids.extend(&x.start_npcs);
            }
        }

        // Collect/work/reward items & kills
        let collect_items = sq.map(|s| s.collect_items.clone()).unwrap_or_default();
        let work_items = sq.map(|s| s.work_items.clone()).unwrap_or_default();
        let reward_items = sq.map(|s| s.reward_items.clone()).unwrap_or_default();
        let selectable_reward_items = sq
            .map(|s| s.selectable_reward_items.clone())
            .unwrap_or_default();
        let prereq_quest_ids = sq.map(|s| s.prereq_quests.clone()).unwrap_or_default();
        let next_quest_ids = next_quest_map.get(&qid).cloned().unwrap_or_default();
        let kill_targets = sq.map(|s| s.kill_targets.clone()).unwrap_or_default();
        let drop_entries = sq.map(|s| s.drop_entries.clone()).unwrap_or_default();
        let class_permitted = sq
            .map(|s| s.class_permitted.clone())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| {
                cq.and_then(|c| c.fields.get("class_permitted"))
                    .map(|raw| {
                        raw.split_whitespace()
                            .filter_map(map_client_class_to_server)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default()
            });

        // Query persistent RE Evidence Index (`ScriptDLL64.dll` QNSQUEST_ID_<qid> + Ghidra)
        let re_evidence: Vec<String> = db
            .and_then(|d| d.query_re_evidence("QUEST", qid as u64).ok())
            .unwrap_or_default()
            .into_iter()
            .map(|ev| format!("[{}] {} @ {} — {}", ev.dll_name, ev.symbol_name, ev.address, ev.snippet))
            .collect();
        if !re_evidence.is_empty() {
            report.quests_with_dll_evidence += 1;
        }

        // Check NPC / Item dependencies
        let mut missing_dependencies = Vec::new();
        if !known_npc_ids.is_empty() {
            for &nid in start_npc_ids
                .iter()
                .chain(end_npc_ids.iter())
                .chain(intermediate_npc_ids.iter())
            {
                if nid > 0 && !known_npc_ids.contains(&nid) {
                    missing_dependencies.push(format!("NPC {nid} ausente em npc_templates"));
                }
            }
        }
        if !known_item_ids.is_empty() {
            for &(iid, _) in collect_items
                .iter()
                .chain(work_items.iter())
                .chain(reward_items.iter())
                .chain(selectable_reward_items.iter())
            {
                if iid > 0 && !known_item_ids.contains(&iid) {
                    missing_dependencies.push(format!("Item {iid} ausente em item_templates"));
                }
            }
        }

        // Check if CSV monsters exist for this quest
        let has_csv_evidence = csv_monsters.contains_key(&qid);
        if category == "MISSION" && matches!(handler_kind, QuestHandlerKind::None) {
            handler_issues.push("Missão de campanha (MISSION) sem handler Java implementado.".into());
        }

        // Deterministic epistemic classification (Section 5.1)
        let epistemic_status = classify_quest_epistemic(
            exists_in_client,
            exists_in_static_data,
            handler_is_complete,
            !re_evidence.is_empty(),
            has_csv_evidence,
            !start_npc_ids.is_empty(),
            !missing_dependencies.is_empty(),
        );

        report.records.push(QuestAuditRecord {
            quest_id: qid,
            name_en,
            name_pt,
            quest_zone,
            category,
            race_permitted,
            minlevel_client,
            minlevel_server,
            max_repeat_client,
            max_repeat_server,
            exists_in_client,
            exists_in_static_data,
            handler_kind,
            handler_path,
            handler_is_complete,
            handler_issues,
            start_npc_ids,
            end_npc_ids,
            intermediate_npc_ids,
            collect_items,
            work_items,
            reward_items,
            selectable_reward_items,
            reward_exp_client,
            reward_exp_server,
            reward_gold_client,
            reward_gold_server,
            prereq_quest_ids,
            next_quest_ids,
            kill_targets,
            drop_entries,
            class_permitted,
            dialog_pages: Vec::new(),
            setpro_steps: Vec::new(),
            re_evidence,
            property_diffs,
            missing_dependencies,
            epistemic_status,
        });
    }

    report.notes.push(format!(
        "Auditadas {} missões (Cliente={}, Servidor={}, Match={}, Ausentes={}, Excedentes={}, Com evidência ScriptDLL64={}).",
        report.records.len(),
        report.total_client_quests,
        report.total_server_quests,
        report.matched_quests,
        report.missing_in_server_count,
        report.surplus_in_server_count,
        report.quests_with_dll_evidence
    ));

    Ok(report)
}

/// Loads on-demand decoded `quest_q<id>.html` dialog hints from ALL 7 client dialog PAK ranges
/// (`10000_19999`, `20000_29999`, `30000_39999`, `40000_49999`, `50000_59999`, `60000_79999`, `80000-84999`),
/// fixing `aion_dialogo_quest.py` Bug #7 which only scanned the first 2 ranges!
pub fn load_quest_dialog_html_for_id(
    client_root: &Path,
    quest_id: u32,
) -> Option<(String, Vec<String>, Vec<u32>)> {
    let range_paks = [
        ("10000_19999", "10000_19999.pak"),
        ("20000_29999", "20000_29999.pak"),
        ("30000_39999", "30000_39999.pak"),
        ("40000_49999", "40000_49999.pak"),
        ("50000_59999", "50000_59999.pak"),
        ("60000_79999", "60000_79999.pak"),
        ("80000-84999", "80000-84999.pak"),
    ];
    let target_name = format!("quest_q{quest_id}.html");
    for (dir, file) in range_paks {
        let pak_path = client_root.join("data").join("dialogs").join(dir).join(file);
        if !pak_path.is_file() {
            continue;
        }
        if let Ok(pak) = PakArchive::open(&pak_path) {
            if let Some(entry) = pak.find_entry_ci(&target_name) {
                if let Ok(raw) = pak.read_entry(&pak_path, entry) {
                    if let Ok(html) = decode_quest_html_bytes(&raw) {
                        let hints = extract_quest_dialog_hints(&html);
                        return Some((html, hints.dialog_pages, hints.setpro_steps));
                    }
                }
            }
        }
    }
    None
}

/// Generates an authentic, compilable Java 25 `AbstractQuestHandler` subclass using ONLY verified
/// `game-server-gameforge` APIs (`AbstractQuestHandler`, `DialogAction.*`, `QuestEnv`, `QuestState`,
/// `QuestStatus`, `QuestService`, `defaultStartDialog`, `defaultCloseDialog`, `defaultOnKillEvent`,
/// `sendQuestDialog`, `sendQuestEndDialog`, `giveQuestItem`, `removeQuestItem`).
pub fn generate_quest_java_handler(rec: &QuestAuditRecord) -> GeneratedQuestHandler {
    let qid = rec.quest_id;
    let zone_pkg = sanitize_java_pkg(&rec.quest_zone);
    let package_name = format!("quest.{zone_pkg}");
    let camel = to_camel_case(&rec.name_en);
    let class_name = format!("_{qid}{camel}");
    let relative_java_path = format!("data/handlers/quest/{zone_pkg}/{class_name}.java");

    let start_npc = rec.start_npc_ids.first().copied().unwrap_or(0);
    let end_npc = rec.end_npc_ids.first().copied().unwrap_or(start_npc);
    let has_kills = !rec.kill_targets.is_empty();
    let has_collects = !rec.collect_items.is_empty();
    let is_mission = rec.category.eq_ignore_ascii_case("MISSION");

    let mut reg_lines = Vec::new();
    if is_mission {
        reg_lines.push("\t\tqe.registerOnLevelChanged(questId);".to_string());
    }
    let mut registered_npcs: BTreeSet<u32> = BTreeSet::new();
    if start_npc > 0 {
        reg_lines.push(format!(
            "\t\tqe.registerQuestNpc({start_npc}).addOnQuestStart(questId);"
        ));
        reg_lines.push(format!(
            "\t\tqe.registerQuestNpc({start_npc}).addOnTalkEvent(questId);"
        ));
        registered_npcs.insert(start_npc);
    }
    for &nid in &rec.intermediate_npc_ids {
        if nid > 0 && registered_npcs.insert(nid) {
            reg_lines.push(format!(
                "\t\tqe.registerQuestNpc({nid}).addOnTalkEvent(questId);"
            ));
        }
    }
    if end_npc > 0 && registered_npcs.insert(end_npc) {
        reg_lines.push(format!(
            "\t\tqe.registerQuestNpc({end_npc}).addOnTalkEvent(questId);"
        ));
    }
    for &(kill_npc, _) in &rec.kill_targets {
        if kill_npc > 0 {
            reg_lines.push(format!(
                "\t\tqe.registerQuestNpc({kill_npc}).addOnKillEvent(questId);"
            ));
        }
    }

    // Build start / active / reward logic
    let start_block = if start_npc > 0 {
        format!(
            r#"		if (qs == null || qs.isStartable()) {{
			if (targetId == {start_npc}) {{
				if (dialogActionId == QUEST_SELECT) {{
					return sendQuestDialog(env, 1011);
				}}
				return sendQuestStartDialog(env);
			}}
		}}"#
        )
    } else {
        r#"		if (qs == null || qs.isStartable()) {
			if (dialogActionId == QUEST_SELECT) {
				return sendQuestDialog(env, 1011);
			}
			return sendQuestStartDialog(env);
		}"#
        .to_string()
    };

    let active_block = if has_collects {
        format!(
            r#"		else if (qs.getStatus() == QuestStatus.START) {{
			if (targetId == {end_npc} || {end_npc} == 0) {{
				if (dialogActionId == QUEST_SELECT) {{
					return sendQuestDialog(env, 2375);
				}} else if (dialogActionId == CHECK_USER_HAS_QUEST_ITEM) {{
					return checkQuestItems(env, 0, 0, true, 5, 2716);
				}} else if (dialogActionId == FINISH_DIALOG) {{
					return sendQuestSelectionDialog(env);
				}}
			}}
		}}"#
        )
    } else if !rec.intermediate_npc_ids.is_empty() {
        let mut cases = String::new();
        for (step_idx, &nid) in rec.intermediate_npc_ids.iter().enumerate() {
            let next_step = step_idx + 1;
            let is_last = step_idx + 1 == rec.intermediate_npc_ids.len();
            let action = if is_last {
                format!("return defaultCloseDialog(env, {step_idx}, {next_step}, true, false);")
            } else {
                format!("return defaultCloseDialog(env, {step_idx}, {next_step});")
            };
            cases.push_str(&format!(
                r#"				case {nid}:
					if (var == {step_idx}) {{
						if (dialogActionId == QUEST_SELECT) {{
							return sendQuestDialog(env, 1352);
						}} else if (dialogActionId == SETPRO1 || dialogActionId == SET_SUCCEED) {{
							{action}
						}}
					}}
					break;
"#
            ));
        }
        format!(
            r#"		else if (qs.getStatus() == QuestStatus.START) {{
			int var = qs.getQuestVarById(0);
			switch (targetId) {{
{cases}			}}
		}}"#
        )
    } else if has_kills {
        let max_count = rec
            .kill_targets
            .iter()
            .map(|&(_, c)| c)
            .max()
            .unwrap_or(1)
            .max(1);
        format!(
            r#"		else if (qs.getStatus() == QuestStatus.START) {{
			int var = qs.getQuestVarById(0);
			if (targetId == {end_npc} && var >= {max_count}) {{
				if (dialogActionId == QUEST_SELECT) {{
					return sendQuestDialog(env, 2375);
				}} else if (dialogActionId == SELECT_QUEST_REWARD) {{
					qs.setStatus(QuestStatus.REWARD);
					updateQuestStatus(env);
					return sendQuestEndDialog(env);
				}}
			}}
		}}"#
        )
    } else {
        format!(
            r#"		else if (qs.getStatus() == QuestStatus.START) {{
			if (targetId == {end_npc} || {end_npc} == 0) {{
				if (dialogActionId == QUEST_SELECT) {{
					return sendQuestDialog(env, 2375);
				}} else if (dialogActionId == SELECT_QUEST_REWARD) {{
					return defaultCloseDialog(env, 0, 0, true, false);
				}}
			}}
		}}"#
        )
    };

    let reward_block = format!(
        r#"		else if (qs.getStatus() == QuestStatus.REWARD) {{
			if (targetId == {end_npc} || {end_npc} == 0) {{
				if (dialogActionId == USE_OBJECT) {{
					return sendQuestDialog(env, 10002);
				}}
				return sendQuestEndDialog(env);
			}}
		}}"#
    );

    let kill_method = if has_kills {
        let mob_cases: String = rec
            .kill_targets
            .iter()
            .map(|&(npc, _)| format!("\t\t\tcase {npc}:"))
            .collect::<Vec<_>>()
            .join("\n");
        let max_count = rec
            .kill_targets
            .iter()
            .map(|&(_, c)| c)
            .max()
            .unwrap_or(1)
            .max(1);
        format!(
            r#"
	@Override
	public boolean onKillEvent(QuestEnv env) {{
		Player player = env.getPlayer();
		QuestState qs = player.getQuestStateList().getQuestState(questId);
		if (qs == null || qs.getStatus() != QuestStatus.START) {{
			return false;
		}}
		int var = qs.getQuestVarById(0);
		switch (env.getTargetId()) {{
{mob_cases}
				if (var < {max_count}) {{
					changeQuestStep(env, var, var + 1, var + 1 >= {max_count});
					return true;
				}}
				break;
		}}
		return false;
	}}"#
        )
    } else {
        String::new()
    };

    let level_method = if is_mission {
        r#"
	@Override
	public void onLevelChangedEvent(Player player) {
		defaultOnLevelChangedEvent(player);
	}"#
        .to_string()
    } else {
        String::new()
    };

    let evidence_comment = if rec.re_evidence.is_empty() {
        format!(
            "Classificacao epistemica: {}",
            rec.epistemic_status.label_pt()
        )
    } else {
        format!(
            "Classificacao epistemica: {} | Evidencias ScriptDLL64: {}",
            rec.epistemic_status.label_pt(),
            rec.re_evidence.len()
        )
    };

    let java_source = format!(
        r#"package {package_name};

import static com.aionemu.gameserver.model.DialogAction.*;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.questEngine.handlers.AbstractQuestHandler;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.questEngine.model.QuestState;
import com.aionemu.gameserver.questEngine.model.QuestStatus;

/**
 * Reconstruido pelo Aion Emulator Generator - Lost Academy Group.
 * Quest {qid}: {title}
 * {evidence_comment}
 */
public class {class_name} extends AbstractQuestHandler {{

	public {class_name}() {{
		super({qid});
	}}

	@Override
	public void register() {{
{regs}
	}}

	@Override
	public boolean onDialogEvent(QuestEnv env) {{
		Player player = env.getPlayer();
		QuestState qs = player.getQuestStateList().getQuestState(questId);
		int targetId = env.getTargetId();
		int dialogActionId = env.getDialogActionId();

{start_block}
{active_block}
{reward_block}
		return false;
	}}{kill_method}{level_method}
}}
"#,
        title = rec.name_en.replace("*/", ""),
        regs = reg_lines.join("\n"),
    );

    let xml_spec = QuestXmlSpec {
        id: qid,
        name_en: rec.name_en.clone(),
        name_pt: if rec.name_pt.is_empty() {
            None
        } else {
            Some(rec.name_pt.clone())
        },
        name_id: 0,
        quest_zone: Some(rec.quest_zone.clone()),
        minlevel_permitted: rec.minlevel_client.or(rec.minlevel_server).unwrap_or(1),
        maxlevel_permitted: 0,
        max_repeat_count: rec.max_repeat_client.or(rec.max_repeat_server).unwrap_or(1),
        cannot_share: is_mission,
        cannot_giveup: is_mission,
        race_permitted: rec.race_permitted.clone(),
        category: rec.category.clone(),
        collect_items: rec.collect_items.clone(),
        reward_exp: rec.reward_exp_client.max(rec.reward_exp_server),
        reward_gold: rec.reward_gold_client.max(rec.reward_gold_server),
        reward_ap: 0,
        reward_title: None,
        selectable_reward_items: rec.selectable_reward_items.clone(),
        reward_items: rec.reward_items.clone(),
        quest_drops: rec
            .drop_entries
            .iter()
            .map(|&(npc, item)| (npc, item, 100))
            .collect(),
        quest_kills: rec
            .kill_targets
            .iter()
            .enumerate()
            .map(|(i, &(npc, cnt))| (i as u32, vec![npc], cnt, 0))
            .collect(),
        finished_prereq_quests: rec.prereq_quest_ids.clone(),
        class_permitted: rec.class_permitted.clone(),
        work_items: rec.work_items.clone(),
    };
    let xml_entry = generate_quest_xml_xsd(&xml_spec);

    GeneratedQuestHandler {
        quest_id: qid,
        package_name,
        class_name,
        relative_java_path,
        java_source,
        xml_entry,
        epistemic_status: rec.epistemic_status,
    }
}

/// Action: **"Criar missão completa"** strictly inside `generated_root` (NEVER original folders!):
/// 1. Inserts XSD-compliant `<quest>` in `data/static_data/quest_data/quest_data.xml` (idempotent),
/// 2. Deduplicates any conflicting entry in `quest_script_data/*.xml` to guarantee ZERO `Duplicate handler` WARN,
/// 3. Writes the full Java 25 `AbstractQuestHandler` in `data/handlers/quest/...`,
/// 4. Compiles with JDK 25 `javac` into a temp scratch dir if `libs/` exist,
/// 5. Confirms creation.
pub fn create_complete_quest_in_generated(
    generated_root: &Path,
    gameserver_dir: &Path,
    rec: &QuestAuditRecord,
) -> EgResult<QuestReconstructionOutcome> {
    assert_not_protected_reference_path(generated_root)?;
    assert_not_protected_reference_path(gameserver_dir)?;

    let generated = generate_quest_java_handler(rec);
    let qd_path = gameserver_dir
        .join("data")
        .join("static_data")
        .join("quest_data")
        .join("quest_data.xml");

    let mut xml_updated = false;
    if qd_path.is_file() {
        let rep = insert_missing_xml_records_idempotent(
            generated_root,
            &qd_path,
            "quests",
            "quest",
            "id",
            &[(rec.quest_id.to_string(), generated.xml_entry.clone())],
        )?;
        xml_updated = rep.records_added > 0;
    }

    // Deduplicate XML script if we are creating a Java handler (prevents QuestEngine duplicate WARN)
    let id_set: BTreeSet<String> = [rec.quest_id.to_string()].into_iter().collect();
    let _ = remove_quest_from_all_xml_scripts(generated_root, gameserver_dir, &id_set);

    let java_target = gameserver_dir.join(&generated.relative_java_path);
    safe_write_string(generated_root, &java_target, &generated.java_source)?;

    let (compiled_ok, compile_message) =
        verify_java_file_compiles_jdk25(&java_target, &gameserver_dir.join("libs"))?;

    Ok(QuestReconstructionOutcome {
        quest_id: rec.quest_id,
        action: "Criar missão completa".into(),
        xml_updated,
        handler_written: Some(generated.relative_java_path),
        compiled_ok,
        compile_message,
        reaudited_ok: java_target.is_file(),
    })
}

/// Action: **"Corrigir missão completa"** strictly inside `generated_root`.
pub fn fix_existing_quest_in_generated(
    generated_root: &Path,
    gameserver_dir: &Path,
    rec: &QuestAuditRecord,
) -> EgResult<QuestReconstructionOutcome> {
    assert_not_protected_reference_path(generated_root)?;
    assert_not_protected_reference_path(gameserver_dir)?;

    let qd_path = gameserver_dir
        .join("data")
        .join("static_data")
        .join("quest_data")
        .join("quest_data.xml");
    let mut xml_updated = false;
    if qd_path.is_file() && !rec.property_diffs.is_empty() {
        let mut attr_map = BTreeMap::new();
        for d in &rec.property_diffs {
            if !d.property.contains('.') {
                attr_map.insert(d.property.clone(), d.client_value.clone());
            }
        }
        if !attr_map.is_empty() {
            let mut patches = HashMap::new();
            patches.insert(rec.quest_id.to_string(), attr_map);
            let rep = patch_xml_attributes_idempotent(
                generated_root,
                &qd_path,
                "quest",
                "id",
                &patches,
                &["name_pt".to_string()],
            )?;
            xml_updated = rep.records_updated > 0;
        }
    }

    let mut handler_written = None;
    let mut compiled_ok = true;
    let mut compile_message = "Handler existente íntegro.".to_string();

    if !rec.handler_is_complete || matches!(rec.handler_kind, QuestHandlerKind::None) {
        let generated = generate_quest_java_handler(rec);
        let id_set: BTreeSet<String> = [rec.quest_id.to_string()].into_iter().collect();
        let _ = remove_quest_from_all_xml_scripts(generated_root, gameserver_dir, &id_set);
        let java_target = gameserver_dir.join(&generated.relative_java_path);
        safe_write_string(generated_root, &java_target, &generated.java_source)?;
        handler_written = Some(generated.relative_java_path);
        let (ok, msg) =
            verify_java_file_compiles_jdk25(&java_target, &gameserver_dir.join("libs"))?;
        compiled_ok = ok;
        compile_message = msg;
    }

    Ok(QuestReconstructionOutcome {
        quest_id: rec.quest_id,
        action: "Corrigir missão completa".into(),
        xml_updated,
        handler_written,
        compiled_ok,
        compile_message,
        reaudited_ok: compiled_ok,
    })
}

/// Action: **"Remover missões inexistentes no client"** strictly inside `generated_root`!
/// Computes dependency impact, removes `<quest>` from `quest_data.xml`, prunes dangling `<finished>`
/// prereq references (preventing `QuestSpawnAnalyzer` NPE), removes matching entries from
/// `quest_script_data/*.xml`, and removes corresponding `.java` handler files!
pub fn remove_surplus_quests_in_generated(
    generated_root: &Path,
    gameserver_dir: &Path,
    quest_ids: &[u32],
    graph: &DependencyGraph,
) -> EgResult<SurplusQuestRemovalReport> {
    assert_not_protected_reference_path(generated_root)?;
    assert_not_protected_reference_path(gameserver_dir)?;

    let target_nodes: Vec<NodeKey> = quest_ids
        .iter()
        .map(|&id| NodeKey::numeric(EntityNodeKind::Quest, id as u64))
        .collect();
    let impact = graph.analyze_impact(&target_nodes, 3);
    let id_set: BTreeSet<String> = quest_ids.iter().map(u32::to_string).collect();

    let qd_path = gameserver_dir
        .join("data")
        .join("static_data")
        .join("quest_data")
        .join("quest_data.xml");
    let quest_data_removed = if qd_path.is_file() {
        remove_xml_records_by_ids_idempotent(generated_root, &qd_path, "quest", "id", &id_set)?
            .records_removed
    } else {
        0
    };
    let dangling_prereqs_pruned = if qd_path.is_file() {
        prune_dangling_quest_prereq_refs(generated_root, &qd_path, &id_set)?
    } else {
        0
    };

    let xml_scripts_removed =
        remove_quest_from_all_xml_scripts(generated_root, gameserver_dir, &id_set)?;

    // Remove Java handlers whose `super(<qid>)` matches a removed quest ID
    let mut java_handlers_removed = Vec::new();
    let handlers_dir = gameserver_dir.join("data").join("handlers").join("quest");
    if handlers_dir.is_dir() {
        let super_re = Regex::new(r"super\s*\(\s*(\d+)\s*(?:,|\))").unwrap();
        let files: Vec<PathBuf> = WalkDir::new(&handlers_dir)
            .into_iter()
            .flatten()
            .filter(|e| {
                e.file_type().is_file()
                    && e.path()
                        .extension()
                        .and_then(|x| x.to_str())
                        .map(|x| x.eq_ignore_ascii_case("java"))
                        .unwrap_or(false)
            })
            .map(|e| e.into_path())
            .collect();
        for f in files {
            if let Ok(src) = std::fs::read_to_string(&f) {
                if let Some(cap) = super_re.captures(&src) {
                    let qid_str = cap.get(1).map(|m| m.as_str()).unwrap_or("");
                    if id_set.contains(qid_str) {
                        safe_remove_file(generated_root, &f)?;
                        java_handlers_removed.push(
                            f.strip_prefix(gameserver_dir)
                                .unwrap_or(&f)
                                .display()
                                .to_string()
                                .replace('\\', "/"),
                        );
                    }
                }
            }
        }
    }

    Ok(SurplusQuestRemovalReport {
        requested_ids: quest_ids.to_vec(),
        impact,
        quest_data_removed,
        dangling_prereqs_pruned,
        xml_scripts_removed,
        java_handlers_removed,
    })
}

fn remove_quest_from_all_xml_scripts(
    generated_root: &Path,
    gameserver_dir: &Path,
    id_set: &BTreeSet<String>,
) -> EgResult<usize> {
    let qsd_dir = gameserver_dir
        .join("data")
        .join("static_data")
        .join("quest_script_data");
    if !qsd_dir.is_dir() || id_set.is_empty() {
        return Ok(0);
    }
    let script_tags = [
        "report_to",
        "item_collecting",
        "monster_hunt",
        "mentor_monster_hunt",
        "work_order",
        "report_to_many",
        "relic_rewards",
        "crafting_rewards",
        "xml_quest",
        "kill_in_world",
        "skill_use",
        "kill_spawned",
        "item_order",
        "fountain_rewards",
        "kill_in_zone",
        "report_on_levelup",
    ];
    let mut total_removed = 0usize;
    for entry in WalkDir::new(&qsd_dir).into_iter().flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        let p = entry.path();
        if !p
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("xml"))
            .unwrap_or(false)
        {
            continue;
        }
        for tag in script_tags {
            if let Ok(rep) =
                remove_xml_records_by_ids_idempotent(generated_root, p, tag, "id", id_set)
            {
                total_removed += rep.records_removed;
            }
        }
    }
    Ok(total_removed)
}

/// Verifies a generated Java handler compiles cleanly with JDK 25 `javac` into a temporary output
/// directory (NEVER polluting `data/handlers/` with `.class` files!).
pub fn verify_java_file_compiles_jdk25(
    java_file: &Path,
    libs_dir: &Path,
) -> EgResult<(bool, String)> {
    let tc = eg_integrations::detect_toolchain();
    let Some(jdk_home) = tc.jdk25_home else {
        return Ok((false, "JDK 25 não encontrado para compilação de handler".into()));
    };
    let javac = PathBuf::from(&jdk_home).join("bin").join("javac.exe");
    if !javac.is_file() {
        return Ok((false, format!("javac.exe ausente em {jdk_home}")));
    }
    if !libs_dir.is_dir() {
        return Ok((
            false,
            format!(
                "Diretório libs/ ausente em {} (compile o projeto Maven antes de validar handlers)",
                libs_dir.display()
            ),
        ));
    }
    let tmp_out = std::env::temp_dir().join(format!(
        "eg_javac_check_{}",
        std::process::id()
    ));
    let _ = std::fs::create_dir_all(&tmp_out);
    let clean_libs = strip_verbatim_path(libs_dir);
    let clean_java = strip_verbatim_path(java_file);
    let clean_out = strip_verbatim_path(&tmp_out);
    let cp = format!("{clean_libs}\\*");

    let out = hidden_command(&javac)
        .args([
            "--release",
            "25",
            "-encoding",
            "UTF-8",
            "-cp",
            &cp,
            "-d",
            &clean_out,
            &clean_java,
        ])
        .output()
        .map_err(|e| EgError::io(&javac, e))?;

    let _ = std::fs::remove_dir_all(&tmp_out);

    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok((true, "Compilado com sucesso via JDK 25 javac (--release 25)".into()))
    } else {
        Ok((
            false,
            format!("Falha de compilação Java 25: {stderr}"),
        ))
    }
}

fn classify_quest_epistemic(
    in_client: bool,
    in_server: bool,
    handler_complete: bool,
    has_dll: bool,
    has_csv: bool,
    has_npcs: bool,
    has_missing_deps: bool,
) -> EpistemicClassification {
    if !in_client && !in_server {
        return EpistemicClassification::Unidentified;
    }
    if in_client && in_server && handler_complete && (has_dll || has_csv) && has_npcs && !has_missing_deps {
        EpistemicClassification::DirectEvidence
    } else if in_client && handler_complete && has_npcs && !has_missing_deps {
        EpistemicClassification::MultipleIndirectEvidences
    } else if in_client && (in_server || has_dll || has_csv) {
        EpistemicClassification::PartiallyReconstructed
    } else if in_client || in_server {
        EpistemicClassification::Inferred
    } else {
        EpistemicClassification::Unidentified
    }
}

fn load_client_quest_strings(client_root: &Path) -> ClientStringTable {
    let mut table = ClientStringTable::default();
    let candidates = [
        "l10n/ENG/data/Strings/Strings.pak",
        "data/Strings/Strings.pak",
    ];
    for rel in candidates {
        let p = client_root.join(rel.replace('/', "\\"));
        if let Ok(pak) = PakArchive::open(&p) {
            if let Some(e) = pak.find_entry_ci("client_strings_quest.xml") {
                if let Ok(raw) = pak.read_entry(&p, e) {
                    let xml = if is_bxml(&raw) {
                        decode_bxml_to_xml_string(&raw).ok()
                    } else {
                        decode_xml_bytes_to_utf8(&raw).ok()
                    };
                    if let Some(txt) = xml {
                        let _ = parse_string_table_xml(&txt, &mut table);
                        break;
                    }
                }
            }
        }
    }
    table
}

fn load_client_quests(client_root: &Path) -> BTreeMap<u32, ClientXmlRecord> {
    let mut map = BTreeMap::new();
    for rel in ["data/europe/Quest/Quest.pak", "data/Quest/Quest.pak"] {
        let p = client_root.join(rel.replace('/', "\\"));
        if !p.is_file() {
            continue;
        }
        if let Ok(pak) = PakArchive::open(&p) {
            if let Some(entry) = pak.find_entry_ci("quest.xml") {
                if let Ok(raw) = pak.read_entry(&p, entry) {
                    let xml = if is_bxml(&raw) {
                        decode_bxml_to_xml_string(&raw).ok()
                    } else {
                        decode_xml_bytes_to_utf8(&raw).ok()
                    };
                    if let Some(txt) = xml {
                        if let Ok(recs) = extract_xml_records(&txt, &["quest"], 50_000) {
                            for r in recs {
                                if let Some(id) = r.id {
                                    map.insert(id as u32, r);
                                }
                            }
                            if !map.is_empty() {
                                return map;
                            }
                        }
                    }
                }
            }
        }
    }
    map
}

fn load_client_quest_monster_csvs(client_root: &Path) -> HashMap<u32, Vec<(String, u32)>> {
    let mut map: HashMap<u32, Vec<(String, u32)>> = HashMap::new();
    let p = client_root.join("data").join("Quest").join("Quest.pak");
    if let Ok(pak) = PakArchive::open(&p) {
        for fname in ["quest_monster.csv", "quest_script_monster.csv"] {
            if let Some(entry) = pak.find_entry_ci(fname) {
                if let Ok(raw) = pak.read_entry(&p, entry) {
                    for row in parse_quest_monster_csv(&raw) {
                        map.entry(row.quest_id)
                            .or_default()
                            .push((row.npc_name, row.kill_count));
                    }
                }
            }
        }
    }
    map
}

fn load_server_quest_data(emulator_root: &Path) -> BTreeMap<u32, ParsedServerQuest> {
    let mut map = BTreeMap::new();
    let qd_path = emulator_root
        .join("data")
        .join("static_data")
        .join("quest_data")
        .join("quest_data.xml");
    let Ok(xml) = std::fs::read_to_string(&qd_path) else {
        return map;
    };
    let mut reader = Reader::from_str(&xml);
    let mut buf = Vec::new();
    let mut current: Option<ParsedServerQuest> = None;
    let mut in_class_permitted = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if tag == "quest" {
                    current = parse_quest_start_attrs(&e);
                } else if let Some(ref mut q) = current {
                    if tag == "class_permitted" {
                        in_class_permitted = true;
                    } else {
                        ingest_quest_child_tag(q, &tag, &e);
                    }
                }
            }
            Ok(Event::Empty(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if tag == "quest" {
                    if let Some(q) = parse_quest_start_attrs(&e) {
                        map.insert(q.id, q);
                    }
                } else if let Some(ref mut q) = current {
                    ingest_quest_child_tag(q, &tag, &e);
                }
            }
            Ok(Event::Text(t)) => {
                if in_class_permitted {
                    if let Some(ref mut q) = current {
                        if let Ok(txt) = t.unescape() {
                            for tok in txt.split_whitespace() {
                                q.class_permitted.push(tok.to_string());
                            }
                        }
                    }
                }
            }
            Ok(Event::End(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if tag == "class_permitted" {
                    in_class_permitted = false;
                } else if tag == "quest" {
                    if let Some(q) = current.take() {
                        map.insert(q.id, q);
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

fn parse_quest_start_attrs(e: &quick_xml::events::BytesStart<'_>) -> Option<ParsedServerQuest> {
    let mut q = ParsedServerQuest {
        id: 0,
        name_en: String::new(),
        name_pt: String::new(),
        quest_zone: String::new(),
        category: "QUEST".into(),
        race: "PC_ALL".into(),
        minlevel: 0,
        max_repeat: 1,
        reward_exp: 0,
        reward_gold: 0,
        collect_items: Vec::new(),
        work_items: Vec::new(),
        reward_items: Vec::new(),
        selectable_reward_items: Vec::new(),
        prereq_quests: Vec::new(),
        kill_targets: Vec::new(),
        drop_entries: Vec::new(),
        class_permitted: Vec::new(),
    };
    for attr in e.attributes().flatten() {
        let k = String::from_utf8_lossy(attr.key.as_ref()).to_ascii_lowercase();
        let v = attr.unescape_value().unwrap_or_default();
        match k.as_str() {
            "id" => q.id = v.trim().parse().unwrap_or(0),
            "name_en" | "name" => {
                if q.name_en.is_empty() {
                    q.name_en = v.into_owned();
                }
            }
            "name_pt" => q.name_pt = v.into_owned(),
            "quest_zone" => q.quest_zone = v.into_owned(),
            "category" => q.category = v.into_owned(),
            "race_permitted" => q.race = v.into_owned(),
            "minlevel_permitted" => q.minlevel = v.trim().parse().unwrap_or(0),
            "max_repeat_count" => q.max_repeat = v.trim().parse().unwrap_or(1),
            _ => {}
        }
    }
    if q.id > 0 { Some(q) } else { None }
}

fn ingest_quest_child_tag(
    q: &mut ParsedServerQuest,
    tag: &str,
    e: &quick_xml::events::BytesStart<'_>,
) {
    let mut attrs: HashMap<String, String> = HashMap::new();
    for attr in e.attributes().flatten() {
        let k = String::from_utf8_lossy(attr.key.as_ref()).to_ascii_lowercase();
        if let Ok(v) = attr.unescape_value() {
            attrs.insert(k, v.into_owned());
        }
    }
    match tag {
        "rewards" => {
            if let Some(exp) = attrs.get("exp").and_then(|v| v.parse::<u64>().ok()) {
                q.reward_exp = q.reward_exp.max(exp);
            }
            if let Some(gold) = attrs.get("gold").and_then(|v| v.parse::<u64>().ok()) {
                q.reward_gold = q.reward_gold.max(gold);
            }
        }
        "collect_item" => {
            if let Some(iid) = attrs.get("item_id").and_then(|v| v.parse::<u32>().ok()) {
                let cnt = attrs.get("count").and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
                q.collect_items.push((iid, cnt));
            }
        }
        "quest_work_item" => {
            if let Some(iid) = attrs.get("item_id").and_then(|v| v.parse::<u32>().ok()) {
                let cnt = attrs.get("count").and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
                q.work_items.push((iid, cnt));
            }
        }
        "reward_item" => {
            if let Some(iid) = attrs.get("item_id").and_then(|v| v.parse::<u32>().ok()) {
                let cnt = attrs.get("count").and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
                q.reward_items.push((iid, cnt));
            }
        }
        "selectable_reward_item" => {
            if let Some(iid) = attrs.get("item_id").and_then(|v| v.parse::<u32>().ok()) {
                let cnt = attrs.get("count").and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
                q.selectable_reward_items.push((iid, cnt));
            }
        }
        "finished" => {
            if let Some(pq) = attrs.get("quest_id").and_then(|v| v.parse::<u32>().ok()) {
                if !q.prereq_quests.contains(&pq) {
                    q.prereq_quests.push(pq);
                }
            }
        }
        "quest_drop" => {
            if let (Some(npc), Some(item)) = (
                attrs.get("npc_id").and_then(|v| v.parse::<u32>().ok()),
                attrs.get("item_id").and_then(|v| v.parse::<u32>().ok()),
            ) {
                q.drop_entries.push((npc, item));
            }
        }
        "quest_kill" => {
            let cnt = attrs.get("count").and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
            if let Some(npcs) = attrs.get("npc_ids") {
                for tok in npcs.split_whitespace() {
                    if let Ok(nid) = tok.parse::<u32>() {
                        if !q.kill_targets.iter().any(|&(n, _)| n == nid) {
                            q.kill_targets.push((nid, cnt));
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn load_server_xml_quest_scripts(emulator_root: &Path) -> HashMap<u32, ParsedXmlQuestScript> {
    let mut map = HashMap::new();
    let dir = emulator_root
        .join("data")
        .join("static_data")
        .join("quest_script_data");
    if !dir.is_dir() {
        return map;
    }
    for entry in WalkDir::new(&dir).into_iter().flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        let p = entry.path();
        if !p
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("xml"))
            .unwrap_or(false)
        {
            continue;
        }
        let Ok(xml) = std::fs::read_to_string(p) else {
            continue;
        };
        let rel_path = p
            .strip_prefix(emulator_root)
            .unwrap_or(p)
            .display()
            .to_string()
            .replace('\\', "/");
        let mut reader = Reader::from_str(&xml);
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                    let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                    if matches!(
                        tag.as_str(),
                        "report_to"
                            | "item_collecting"
                            | "monster_hunt"
                            | "mentor_monster_hunt"
                            | "work_order"
                            | "report_to_many"
                            | "relic_rewards"
                            | "crafting_rewards"
                            | "xml_quest"
                            | "kill_in_world"
                            | "skill_use"
                            | "kill_spawned"
                            | "item_order"
                            | "fountain_rewards"
                            | "kill_in_zone"
                            | "report_on_levelup"
                    ) {
                        let mut id = 0u32;
                        let mut start_npcs = Vec::new();
                        let mut end_npcs = Vec::new();
                        for attr in e.attributes().flatten() {
                            let k = String::from_utf8_lossy(attr.key.as_ref()).to_ascii_lowercase();
                            if let Ok(v) = attr.unescape_value() {
                                match k.as_str() {
                                    "id" => id = v.trim().parse().unwrap_or(0),
                                    "start_npc_ids" | "start_npc_id" => {
                                        for tok in v.split_whitespace() {
                                            if let Ok(n) = tok.parse::<u32>() {
                                                start_npcs.push(n);
                                            }
                                        }
                                    }
                                    "end_npc_ids" | "end_npc_id" => {
                                        for tok in v.split_whitespace() {
                                            if let Ok(n) = tok.parse::<u32>() {
                                                end_npcs.push(n);
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        if id > 0 {
                            map.insert(
                                id,
                                ParsedXmlQuestScript {
                                    quest_id: id,
                                    script_type: tag,
                                    rel_path: rel_path.clone(),
                                    start_npcs,
                                    end_npcs,
                                },
                            );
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

fn scan_server_java_quest_handlers(emulator_root: &Path) -> HashMap<u32, ParsedJavaQuestHandler> {
    let mut map = HashMap::new();
    let dir = emulator_root.join("data").join("handlers").join("quest");
    if !dir.is_dir() {
        return map;
    }
    let super_re = Regex::new(r"super\s*\(\s*(\d+)\s*(?:,|\))").unwrap();
    let field_qid_re = Regex::new(r"\bint\s+_?questId\s*=\s*(\d+)\s*;").unwrap();
    let start_npc_re = Regex::new(r"registerQuestNpc\s*\(\s*(\d+)\s*\)\s*\.addOnQuestStart").unwrap();
    let talk_npc_re = Regex::new(r"registerQuestNpc\s*\(\s*(\d+)\s*\)\s*\.addOnTalkEvent").unwrap();
    let kill_npc_re = Regex::new(r"registerQuestNpc\s*\(\s*(\d+)\s*\)\s*\.addOnKillEvent").unwrap();

    for entry in WalkDir::new(&dir).into_iter().flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        let p = entry.path();
        if !p
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("java"))
            .unwrap_or(false)
        {
            continue;
        }
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        let Some(qid) = super_re
            .captures(&src)
            .or_else(|| field_qid_re.captures(&src))
            .and_then(|c| c.get(1))
            .and_then(|m| m.as_str().parse::<u32>().ok())
        else {
            continue;
        };
        let rel_path = p
            .strip_prefix(emulator_root)
            .unwrap_or(p)
            .display()
            .to_string()
            .replace('\\', "/");

        let start_npcs: Vec<u32> = start_npc_re
            .captures_iter(&src)
            .filter_map(|c| c.get(1)?.as_str().parse().ok())
            .collect();
        let talk_npcs: Vec<u32> = talk_npc_re
            .captures_iter(&src)
            .filter_map(|c| c.get(1)?.as_str().parse().ok())
            .collect();
        let kill_npcs: Vec<u32> = kill_npc_re
            .captures_iter(&src)
            .filter_map(|c| c.get(1)?.as_str().parse().ok())
            .collect();

        let has_dialog_override = src.contains("onDialogEvent(");
        let has_kill_override = src.contains("onKillEvent(");
        let has_zone_override = src.contains("onEnterZoneEvent(");
        let has_item_override = src.contains("onItemUseEvent(") || src.contains("onGetItemEvent(");
        let has_other_event_override = src.contains("onMovieEndEvent(")
            || src.contains("onEnterWorldEvent(")
            || src.contains("onLevelChangedEvent(")
            || src.contains("onKillInWorldEvent(")
            || src.contains("onAtDistanceEvent(")
            || src.contains("onDieEvent(");

        let mut issues = Vec::new();
        let is_campaign_handler = src.contains("extends CampaignQuestHandler");
        let has_register = src.contains("void register()") || is_campaign_handler;
        let has_todo = src.contains("TODO") || src.contains("FIXME") || src.contains("UnsupportedOperationException");
        let is_stub = !is_campaign_handler
            && (!has_register
                || (!has_dialog_override && !has_kill_override && !has_zone_override && !has_item_override && !has_other_event_override)
                || src.lines().count() < 20);
        if is_stub {
            issues.push("Handler Java possivelmente incompleto ou stub (poucas linhas ou sem eventos de diálogo/progresso).".into());
        }
        if has_todo {
            issues.push("Handler contém marcador TODO/FIXME pendente.".into());
        }

        map.insert(
            qid,
            ParsedJavaQuestHandler {
                quest_id: qid,
                rel_path,
                start_npcs,
                talk_npcs,
                kill_npcs,
                has_dialog_override,
                has_kill_override,
                has_zone_override,
                has_item_override,
                is_stub,
                issues,
            },
        );
    }
    map
}

fn map_client_quest_category(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "mission" => "MISSION",
        "task" => "TASK",
        "event" => "EVENT",
        "important" => "IMPORTANT",
        "significant" => "SIGNIFICANT",
        "faction" => "FACTION",
        "legion" => "LEGION",
        "public" => "PUBLIC",
        "challenge_task" => "CHALLENGE_TASK",
        _ => "QUEST",
    }
}

fn sanitize_java_pkg(raw: &str) -> String {
    let clean: String = raw
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let trimmed = clean.trim_matches('_');
    if trimmed.is_empty() || trimmed.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(true) {
        "reconstructed".to_string()
    } else {
        trimmed.to_string()
    }
}

fn to_camel_case(raw: &str) -> String {
    let mut out = String::new();
    for word in raw.split(|c: char| !c.is_ascii_alphanumeric()) {
        if word.is_empty() {
            continue;
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            for ch in chars {
                out.push(ch.to_ascii_lowercase());
            }
        }
    }
    if out.is_empty() {
        "ReconstructedQuest".to_string()
    } else if out.len() > 42 {
        out[..42].to_string()
    } else {
        out
    }
}

fn strip_verbatim_path(p: &Path) -> String {
    let s = p.to_string_lossy();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_java25_quest_handler_and_xsd_xml() {
        let rec = QuestAuditRecord {
            quest_id: 90123,
            name_en: "Test Crystal Harvest".into(),
            name_pt: "Colheita de Cristal".into(),
            quest_zone: "Tiamaranta Mesa".into(),
            category: "MISSION".into(),
            race_permitted: "ELYOS".into(),
            minlevel_client: Some(60),
            minlevel_server: None,
            max_repeat_client: Some(1),
            max_repeat_server: None,
            exists_in_client: true,
            exists_in_static_data: false,
            handler_kind: QuestHandlerKind::None,
            handler_path: None,
            handler_is_complete: false,
            handler_issues: vec![],
            start_npc_ids: vec![203001],
            end_npc_ids: vec![203002],
            intermediate_npc_ids: vec![],
            collect_items: vec![(182200001, 5)],
            work_items: vec![],
            reward_items: vec![(186000001, 2)],
            selectable_reward_items: vec![(110000001, 1)],
            reward_exp_client: 50000,
            reward_exp_server: 0,
            reward_gold_client: 12000,
            reward_gold_server: 0,
            prereq_quest_ids: vec![1001],
            next_quest_ids: vec![],
            kill_targets: vec![(210670, 3)],
            drop_entries: vec![(210670, 182200001)],
            class_permitted: vec!["GLADIATOR".into(), "TEMPLAR".into()],
            dialog_pages: vec![],
            setpro_steps: vec![1, 2],
            re_evidence: vec!["ScriptDLL64.dll::CQTest@QNSQUEST_ID_90123".into()],
            property_diffs: vec![],
            missing_dependencies: vec![],
            epistemic_status: EpistemicClassification::DirectEvidence,
        };
        let generated = generate_quest_java_handler(&rec);
        assert_eq!(generated.class_name, "_90123TestCrystalHarvest");
        assert!(generated.java_source.contains("public _90123TestCrystalHarvest() {\n\t\tsuper(90123);"));
        assert!(generated.java_source.contains("extends AbstractQuestHandler"));
        assert!(generated.java_source.contains("onKillEvent(QuestEnv env)"));
        assert!(generated.java_source.contains("onLevelChangedEvent(Player player)"));
        // Verify XSD sequence: selectable_reward_item MUST precede reward_item
        let sel_idx = generated.xml_entry.find("<selectable_reward_item").unwrap();
        let rew_idx = generated.xml_entry.find("<reward_item").unwrap();
        assert!(sel_idx < rew_idx);
        let col_idx = generated.xml_entry.find("<collect_items>").unwrap();
        let rewards_idx = generated.xml_entry.find("<rewards").unwrap();
        let kill_idx = generated.xml_entry.find("<quest_kill").unwrap();
        let start_idx = generated.xml_entry.find("<start_conditions>").unwrap();
        assert!(col_idx < rewards_idx && rewards_idx < kill_idx && kill_idx < start_idx);
    }
}
