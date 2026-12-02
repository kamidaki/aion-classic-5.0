pub mod deep_audit;
pub mod dependency_graph;
pub mod instance_reconstructor;
pub mod quest_reconstructor;
pub mod terrain;
pub mod xml_reconstructor;

pub use deep_audit::{
    ClientComparisonReport, ClientDatasetDiff, DeepAuditReport, DialogDeepAudit,
    DuplicateSpawnFinding, InstanceDeepSummary, NpcDeepAudit, QuestDeepSummary, ShopDeepAudit,
    SpawnDeepAudit, SpawnZIssue, WalkerDeepAudit, compare_clients, run_deep_audit,
};
pub use dependency_graph::{
    BrokenReference, DependencyEdge, DependencyEdgeKind, DependencyGraph, DependencyGraphReport,
    DuplicateIdFinding, EntityNodeKind, ImpactAnalysis, NodeKey,
};
pub use instance_reconstructor::{
    GeneratedInstanceHandler, InstanceAuditRecord, InstanceAuditReport,
    InstanceReconstructionOutcome, audit_all_instances, create_or_fix_instance_in_generated,
    generate_instance_java_handler,
};
pub use quest_reconstructor::{
    EpistemicClassification, GeneratedQuestHandler, QuestAuditRecord, QuestAuditReport,
    QuestHandlerKind, QuestReconstructionOutcome, SurplusQuestRemovalReport, audit_all_quests,
    create_complete_quest_in_generated, fix_existing_quest_in_generated,
    generate_quest_java_handler, load_quest_dialog_html_for_id, remove_surplus_quests_in_generated,
    verify_java_file_compiles_jdk25,
};
pub use terrain::{
    LandMapTerrain, SpawnHeightAnomaly, SpawnTerrainAuditReport,
    audit_npc_spawns_against_client_terrain, load_client_world_map_names,
    load_emulator_world_map_names, replace_xml_attr,
};
pub use xml_reconstructor::{
    QuestXmlSpec, XmlMutationReport, generate_item_template_xml_xsd, generate_quest_xml_xsd,
    generate_teleport_location_xml_xsd, insert_missing_xml_records_idempotent,
    map_client_class_to_server, map_client_item_type_to_server, map_client_quality_to_server,
    map_client_race_to_server, map_client_weapon_group, patch_xml_attributes_idempotent,
    prune_dangling_quest_prereq_refs, remove_xml_records_by_ids_idempotent,
    validate_xml_against_xsd_jdk25, xml_escape_attr,
};

use chrono::{DateTime, Utc};
use eg_client_parser::{
    ClientXmlRecord, PakArchive, decode_bxml_to_xml_string, decode_xml_bytes_to_utf8,
    extract_xml_records, is_bxml,
};
use eg_core::{
    EgError, EgResult, TaskCancellation, TaskHandle, assert_not_protected_reference_path,
};
use eg_database::Database;
use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DomainCategory {
    Core,
    World,
    EconomyAndUi,
    Quests,
    Instances,
    ClassicSystems,
}

impl Default for DomainCategory {
    fn default() -> Self {
        Self::Core
    }
}

impl DomainCategory {
    pub fn label_pt(&self) -> &'static str {
        match self {
            Self::Core => "Núcleo (Items / NPCs / Skills / Classes)",
            Self::World => "Mundo (Maps / Regions / Spawns / Teleports / Flypaths / Windstreams)",
            Self::EconomyAndUi => "Economia & UI (Shops / Menus)",
            Self::Quests => "Missões (Quests / Rewards / Conditions / Steps / NPCs / Items)",
            Self::Instances => "Instâncias (Data / Spawns / Conditions / Behaviors)",
            Self::ClassicSystems => "Sistemas Classic 5.0 (Recipes / Titles / Pets / etc.)",
        }
    }
}

/// Property-level attribute divergence between Client and Emulator (Section 3.2: e.g., HP 200 vs 100).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertyDiff {
    pub property: String,
    pub client_value: String,
    pub emulator_value: String,
    pub severity: String, // "CRITICAL" | "HIGH" | "MEDIUM" | "LOW"
    pub semantic_note: String,
}

/// Record present in both Client and Emulator with one or more divergent attributes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DivergentRecord {
    pub id: u64,
    pub name: String,
    pub diffs: Vec<PropertyDiff>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextualDomainAction {
    pub action_id: String,
    pub label: String,
    pub destructive: bool,
    pub affected_count: usize,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttributeComparisonSpec {
    pub client_field: String,
    pub server_attr: String,
    pub normalizer: String, // "exact" | "int" | "quality" | "race" | "item_type" | "upper" | "cooldown_ms" | "item_mask"
    pub severity: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticMappingRule {
    pub domain: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub category: DomainCategory,
    pub client_pak_candidates: Vec<String>,
    pub client_entry_names: Vec<String>,
    pub client_record_tags: Vec<String>,
    pub server_static_data_rel: String,
    pub server_record_tags: Vec<String>,
    #[serde(default)]
    pub server_id_attr: String,
    pub server_java_holder: String,
    pub server_only_protected_fields: Vec<String>,
    #[serde(default)]
    pub compared_attributes: Vec<AttributeComparisonSpec>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StaticDataDomainAudit {
    pub domain: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub category: DomainCategory,
    pub client_source_found: Option<String>,
    pub server_target_found: bool,
    pub server_target_path: String,
    pub server_java_holder: String,
    pub client_record_count: usize,
    pub server_record_count: usize,
    pub matched_ids: usize,
    pub missing_in_server_count: usize,
    pub server_only_custom_count: usize,
    #[serde(default)]
    pub divergent_records_count: usize,
    #[serde(default)]
    pub total_property_diffs: usize,
    #[serde(default)]
    pub duplicate_server_ids_count: usize,
    pub coverage_percent: f64,
    pub sample_missing_ids: Vec<u64>,
    pub sample_server_only_ids: Vec<u64>,
    #[serde(default)]
    pub sample_divergent_records: Vec<DivergentRecord>,
    #[serde(default)]
    pub duplicate_ids: Vec<u64>,
    #[serde(default)]
    pub recommendations: Vec<String>,
    #[serde(default)]
    pub contextual_actions: Vec<ContextualDomainAction>,
    #[serde(default)]
    pub post_fix_revalidated: Option<bool>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StaticDataAuditReport {
    pub client_root: String,
    pub emulator_root: String,
    pub region_tag: String,
    pub analyzed_at: DateTime<Utc>,
    pub total_domains: usize,
    pub domains_mapped: usize,
    pub total_missing_in_server: usize,
    pub total_server_only_custom: usize,
    #[serde(default)]
    pub total_divergent_records: usize,
    #[serde(default)]
    pub total_property_diffs: usize,
    pub domains: Vec<StaticDataDomainAudit>,
    #[serde(default)]
    pub spawn_terrain: Option<SpawnTerrainAuditReport>,
    #[serde(default)]
    pub quest_audit: Option<QuestAuditReport>,
    #[serde(default)]
    pub instance_audit: Option<InstanceAuditReport>,
    #[serde(default)]
    pub dependency_graph: Option<DependencyGraphReport>,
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
    /// Complete v3 Domain-Segmented Semantic Mapping Matrix covering ALL domains mandated in Section 3
    /// plus all discovered Classic 5.0 client/emulator XML domains.
    pub fn classic_50_eu() -> Self {
        let attr = |cf: &str, sa: &str, norm: &str, sev: &str| AttributeComparisonSpec {
            client_field: cf.into(),
            server_attr: sa.into(),
            normalizer: norm.into(),
            severity: sev.into(),
        };

        Self {
            rules: vec![
                // --- CORE ---
                SemanticMappingRule {
                    domain: "items".into(),
                    display_name: "Items".into(),
                    category: DomainCategory::Core,
                    client_pak_candidates: vec![
                        "data/europe/Items/Items.pak".into(),
                        "data/items/items.pak".into(),
                    ],
                    client_entry_names: vec!["client_items.xml".into()],
                    client_record_tags: vec!["client_item".into()],
                    server_static_data_rel: "items/item_templates.xml".into(),
                    server_record_tags: vec!["item_template".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.ItemData".into(),
                    server_only_protected_fields: vec!["name_pt".into(), "desc_pt".into(), "self_resurrect".into()],
                    compared_attributes: vec![
                        attr("level", "level", "int", "MEDIUM"),
                        attr("price", "price", "int", "LOW"),
                        attr("max_stack_count", "max_stack_count", "int", "MEDIUM"),
                        attr("quality", "quality", "quality", "HIGH"),
                        attr("item_type", "item_type", "item_type", "MEDIUM"),
                        attr("race_permitted", "race", "race", "HIGH"),
                        attr("__item_mask__", "mask", "item_mask", "MEDIUM"),
                    ],
                },
                SemanticMappingRule {
                    domain: "npcs".into(),
                    display_name: "NPCs".into(),
                    category: DomainCategory::Core,
                    client_pak_candidates: vec![
                        "data/europe/Npcs/Npcs.pak".into(),
                        "data/npcs/npcs.pak".into(),
                    ],
                    client_entry_names: vec!["client_npcs.xml".into()],
                    client_record_tags: vec!["npc_client".into()],
                    server_static_data_rel: "npcs".into(),
                    server_record_tags: vec!["npc_template".into()],
                    server_id_attr: "npc_id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.NpcData".into(),
                    server_only_protected_fields: vec![
                        "level".into(),
                        "maxHp".into(),
                        "rank".into(),
                        "rating".into(),
                        "group_drop".into(),
                        "attack".into(),
                        "name_pt".into(),
                    ],
                    compared_attributes: vec![
                        attr("tribe", "tribe", "upper", "MEDIUM"),
                        attr("hpgauge_level", "hpgauge", "int", "LOW"),
                        attr("talk_distance", "talk_distance", "int", "LOW"),
                    ],
                },
                SemanticMappingRule {
                    domain: "skills".into(),
                    display_name: "Skills".into(),
                    category: DomainCategory::Core,
                    client_pak_candidates: vec!["data/skills/skills.pak".into()],
                    client_entry_names: vec!["client_skills.xml".into()],
                    client_record_tags: vec!["skill_base_client".into()],
                    server_static_data_rel: "skills/skill_templates.xml".into(),
                    server_record_tags: vec!["skill_template".into()],
                    server_id_attr: "skill_id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.SkillData".into(),
                    server_only_protected_fields: vec!["name_pt".into()],
                    compared_attributes: vec![
                        attr("delay_time", "cooldown", "cooldown_ms", "HIGH"),
                        attr("casting_delay", "duration", "int", "MEDIUM"),
                    ],
                },
                SemanticMappingRule {
                    domain: "classes".into(),
                    display_name: "Classes & Skill Trees".into(),
                    category: DomainCategory::Core,
                    client_pak_candidates: vec!["data/skills/skills.pak".into()],
                    client_entry_names: vec!["client_skill_learns.xml".into()],
                    client_record_tags: vec!["skill_learn".into()],
                    server_static_data_rel: "skill_tree".into(),
                    server_record_tags: vec!["skill".into()],
                    server_id_attr: "skillId".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.SkillTreeData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                // --- WORLD ---
                SemanticMappingRule {
                    domain: "maps".into(),
                    display_name: "Maps".into(),
                    category: DomainCategory::World,
                    client_pak_candidates: vec!["data/world/world.pak".into()],
                    client_entry_names: vec!["WorldId.xml".into()],
                    client_record_tags: vec!["data".into()],
                    server_static_data_rel: "world_maps.xml".into(),
                    server_record_tags: vec!["map".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.WorldMapsData".into(),
                    server_only_protected_fields: vec!["twin_count".into(), "max_user".into(), "name_pt".into()],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "regions".into(),
                    display_name: "Regions & Zones".into(),
                    category: DomainCategory::World,
                    client_pak_candidates: vec!["data/world/world.pak".into()],
                    client_entry_names: vec!["zonemap.xml".into()],
                    client_record_tags: vec!["zonemap".into(), "zone".into()],
                    server_static_data_rel: "zones".into(),
                    server_record_tags: vec!["zone".into()],
                    server_id_attr: "mapid".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.ZoneData".into(),
                    server_only_protected_fields: vec!["name".into()],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "spawns".into(),
                    display_name: "Spawns (NPCs & Gather)".into(),
                    category: DomainCategory::World,
                    client_pak_candidates: vec!["data/world/world.pak".into()],
                    client_entry_names: vec!["WorldId.xml".into()],
                    client_record_tags: vec!["data".into()],
                    server_static_data_rel: "spawns/Npcs".into(),
                    server_record_tags: vec!["spawn_map".into()],
                    server_id_attr: "map_id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.SpawnsData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "teleports".into(),
                    display_name: "Teleports".into(),
                    category: DomainCategory::World,
                    client_pak_candidates: vec!["data/flightpath/flightpath.pak".into()],
                    client_entry_names: vec!["client_airports.xml".into()],
                    client_record_tags: vec!["airport".into(), "client_airport".into()],
                    server_static_data_rel: "teleport_location.xml".into(),
                    server_record_tags: vec!["teleloc_template".into()],
                    server_id_attr: "loc_id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.TeleLocationData".into(),
                    server_only_protected_fields: vec!["name_pt".into()],
                    compared_attributes: vec![
                        attr("world", "mapid", "int", "HIGH"),
                    ],
                },
                SemanticMappingRule {
                    domain: "flypaths".into(),
                    display_name: "Flypaths".into(),
                    category: DomainCategory::World,
                    client_pak_candidates: vec!["data/flightpath/flightpath.pak".into()],
                    client_entry_names: vec!["fly_path.xml".into()],
                    client_record_tags: vec!["path_group".into(), "fly_path".into()],
                    server_static_data_rel: "flypath_template.xml".into(),
                    server_record_tags: vec!["flypath_location".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.FlyPathData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "windstreams".into(),
                    display_name: "Windstreams".into(),
                    category: DomainCategory::World,
                    client_pak_candidates: vec!["data/world/world.pak".into()],
                    client_entry_names: vec!["WorldId.xml".into()],
                    client_record_tags: vec!["data".into()],
                    server_static_data_rel: "windstreams/windstreams.xml".into(),
                    server_record_tags: vec!["windstream".into()],
                    server_id_attr: "mapid".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.WindstreamData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                // --- ECONOMY & UI ---
                SemanticMappingRule {
                    domain: "shops".into(),
                    display_name: "Shops & GoodsLists".into(),
                    category: DomainCategory::EconomyAndUi,
                    client_pak_candidates: vec![
                        "data/europe/Npcs/Npcs.pak".into(),
                        "data/npcs/npcs.pak".into(),
                    ],
                    client_entry_names: vec!["client_npc_goodslist.xml".into()],
                    client_record_tags: vec!["goodslist".into()],
                    server_static_data_rel: "goodslists/goodslists.xml".into(),
                    server_record_tags: vec!["list".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.GoodsListData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "trade_lists".into(),
                    display_name: "NPC Trade Lists".into(),
                    category: DomainCategory::EconomyAndUi,
                    client_pak_candidates: vec![
                        "data/europe/Npcs/Npcs.pak".into(),
                        "data/npcs/npcs.pak".into(),
                    ],
                    client_entry_names: vec!["client_npcs.xml".into()],
                    client_record_tags: vec!["npc_client".into()],
                    server_static_data_rel: "npc_trade_list.xml".into(),
                    server_record_tags: vec!["tradelist_template".into()],
                    server_id_attr: "npc_id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.TradeListData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "menus".into(),
                    display_name: "Menus & Dialog Guides".into(),
                    category: DomainCategory::EconomyAndUi,
                    client_pak_candidates: vec!["data/npcs/npcs.pak".into()],
                    client_entry_names: vec!["npc_ui.xml".into()],
                    client_record_tags: vec!["npc_ui".into(), "ui".into()],
                    server_static_data_rel: "guides/guide.xml".into(),
                    server_record_tags: vec!["guide".into()],
                    server_id_attr: "level".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.GuideHtmlData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                // --- QUESTS (segmented sub-domains per Section 3!) ---
                SemanticMappingRule {
                    domain: "quests".into(),
                    display_name: "Quests (Principal)".into(),
                    category: DomainCategory::Quests,
                    client_pak_candidates: vec![
                        "data/europe/Quest/Quest.pak".into(),
                        "data/Quest/Quest.pak".into(),
                    ],
                    client_entry_names: vec!["quest.xml".into()],
                    client_record_tags: vec!["quest".into()],
                    server_static_data_rel: "quest_data/quest_data.xml".into(),
                    server_record_tags: vec!["quest".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.QuestsData".into(),
                    server_only_protected_fields: vec!["name_pt".into()],
                    compared_attributes: vec![
                        attr("minlevel_permitted", "minlevel_permitted", "int", "MEDIUM"),
                        attr("max_repeat_count", "max_repeat_count", "int", "MEDIUM"),
                        attr("race_permitted", "race_permitted", "race", "HIGH"),
                    ],
                },
                SemanticMappingRule {
                    domain: "quest_rewards".into(),
                    display_name: "Quest Rewards".into(),
                    category: DomainCategory::Quests,
                    client_pak_candidates: vec![
                        "data/europe/Quest/Quest.pak".into(),
                        "data/Quest/Quest.pak".into(),
                    ],
                    client_entry_names: vec!["quest.xml".into()],
                    client_record_tags: vec!["quest".into()],
                    server_static_data_rel: "quest_data/quest_data.xml".into(),
                    server_record_tags: vec!["quest".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.QuestsData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "quest_conditions".into(),
                    display_name: "Quest Conditions".into(),
                    category: DomainCategory::Quests,
                    client_pak_candidates: vec![
                        "data/europe/Quest/Quest.pak".into(),
                        "data/Quest/Quest.pak".into(),
                    ],
                    client_entry_names: vec!["quest.xml".into()],
                    client_record_tags: vec!["quest".into()],
                    server_static_data_rel: "quest_data/quest_data.xml".into(),
                    server_record_tags: vec!["quest".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.QuestsData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "quest_steps".into(),
                    display_name: "Quest Steps & Handlers".into(),
                    category: DomainCategory::Quests,
                    client_pak_candidates: vec![
                        "data/europe/Quest/Quest.pak".into(),
                        "data/Quest/Quest.pak".into(),
                    ],
                    client_entry_names: vec!["quest.xml".into()],
                    client_record_tags: vec!["quest".into()],
                    server_static_data_rel: "quest_script_data".into(),
                    server_record_tags: vec![
                        "report_to".into(),
                        "item_collecting".into(),
                        "monster_hunt".into(),
                        "report_to_many".into(),
                        "kill_in_world".into(),
                        "work_order".into(),
                        "xml_quest".into(),
                    ],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.XMLQuests".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "quest_npcs".into(),
                    display_name: "Quest NPCs".into(),
                    category: DomainCategory::Quests,
                    client_pak_candidates: vec![
                        "data/europe/Quest/Quest.pak".into(),
                        "data/Quest/Quest.pak".into(),
                    ],
                    client_entry_names: vec!["quest.xml".into()],
                    client_record_tags: vec!["quest".into()],
                    server_static_data_rel: "quest_script_data".into(),
                    server_record_tags: vec!["report_to".into(), "item_collecting".into(), "monster_hunt".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.questEngine.QuestEngine".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "quest_items".into(),
                    display_name: "Quest Items".into(),
                    category: DomainCategory::Quests,
                    client_pak_candidates: vec![
                        "data/europe/Quest/Quest.pak".into(),
                        "data/Quest/Quest.pak".into(),
                    ],
                    client_entry_names: vec!["quest.xml".into()],
                    client_record_tags: vec!["quest".into()],
                    server_static_data_rel: "quest_data/quest_data.xml".into(),
                    server_record_tags: vec!["collect_item".into(), "quest_work_item".into()],
                    server_id_attr: "item_id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.QuestsData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                // --- INSTANCES (segmented sub-domains per Section 3 & 6!) ---
                SemanticMappingRule {
                    domain: "instance_data".into(),
                    display_name: "Instance Data & Cooltimes".into(),
                    category: DomainCategory::Instances,
                    client_pak_candidates: vec![
                        "data/europe/World/World.pak".into(),
                        "data/world/world.pak".into(),
                    ],
                    client_entry_names: vec!["client_instance_cooltime.xml".into()],
                    client_record_tags: vec!["client_instance_cooltime".into()],
                    server_static_data_rel: "instance_cooltimes/instance_cooltimes.xml".into(),
                    server_record_tags: vec!["instance_cooltime".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.InstanceCooltimeData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "instance_spawns".into(),
                    display_name: "Instance Spawns".into(),
                    category: DomainCategory::Instances,
                    client_pak_candidates: vec!["data/world/world.pak".into()],
                    client_entry_names: vec!["WorldId.xml".into()],
                    client_record_tags: vec!["data".into()],
                    server_static_data_rel: "spawns/Instances".into(),
                    server_record_tags: vec!["spawn_map".into()],
                    server_id_attr: "map_id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.SpawnsData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "instance_conditions".into(),
                    display_name: "Instance Portals & Conditions".into(),
                    category: DomainCategory::Instances,
                    client_pak_candidates: vec![
                        "data/europe/World/World.pak".into(),
                        "data/world/world.pak".into(),
                    ],
                    client_entry_names: vec!["client_instance_init.xml".into()],
                    client_record_tags: vec!["client_instance_init".into(), "instance".into()],
                    server_static_data_rel: "portals/portal_template2.xml".into(),
                    server_record_tags: vec!["portal_use".into(), "portal_dialog".into()],
                    server_id_attr: "npc_id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.Portal2Data".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "instance_behaviors".into(),
                    display_name: "Instance Behaviors (Java Handlers)".into(),
                    category: DomainCategory::Instances,
                    client_pak_candidates: vec![
                        "data/europe/World/World.pak".into(),
                        "data/world/world.pak".into(),
                    ],
                    client_entry_names: vec!["client_instance_cooltime.xml".into()],
                    client_record_tags: vec!["client_instance_cooltime".into()],
                    server_static_data_rel: "instance_exit/instance_exit.xml".into(),
                    server_record_tags: vec!["instance_exit".into()],
                    server_id_attr: "instance_id".into(),
                    server_java_holder: "com.aionemu.gameserver.instance.InstanceEngine".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                // --- CLASSIC 5.0 EXTRA DOMAINS ---
                SemanticMappingRule {
                    domain: "gatherables".into(),
                    display_name: "Gatherables".into(),
                    category: DomainCategory::ClassicSystems,
                    client_pak_candidates: vec!["data/Gather/Gather.pak".into()],
                    client_entry_names: vec!["gather_src.xml".into()],
                    client_record_tags: vec!["gather_src".into()],
                    server_static_data_rel: "gatherables/gatherable_templates.xml".into(),
                    server_record_tags: vec!["gatherable_template".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.GatherableData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "recipes".into(),
                    display_name: "Recipes".into(),
                    category: DomainCategory::ClassicSystems,
                    client_pak_candidates: vec!["data/items/items.pak".into()],
                    client_entry_names: vec!["client_combine_recipe.xml".into()],
                    client_record_tags: vec!["combine_recipe".into()],
                    server_static_data_rel: "recipe/recipe_templates.xml".into(),
                    server_record_tags: vec!["recipe_template".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.RecipeData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "titles".into(),
                    display_name: "Titles".into(),
                    category: DomainCategory::ClassicSystems,
                    client_pak_candidates: vec!["data/PC/PC.pak".into()],
                    client_entry_names: vec!["client_titles.xml".into()],
                    client_record_tags: vec!["client_title".into()],
                    server_static_data_rel: "player_titles.xml".into(),
                    server_record_tags: vec!["title".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.TitleData".into(),
                    server_only_protected_fields: vec!["available".into()],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "pets".into(),
                    display_name: "Pets".into(),
                    category: DomainCategory::ClassicSystems,
                    client_pak_candidates: vec!["data/func_pet/func_pet.pak".into()],
                    client_entry_names: vec!["toypets.xml".into()],
                    client_record_tags: vec!["toypet".into()],
                    server_static_data_rel: "pets/pets.xml".into(),
                    server_record_tags: vec!["pet".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.PetData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "decomposable_items".into(),
                    display_name: "Decomposable Items".into(),
                    category: DomainCategory::ClassicSystems,
                    client_pak_candidates: vec![
                        "data/europe/Items/Items.pak".into(),
                        "data/items/items.pak".into(),
                    ],
                    client_entry_names: vec!["client_disassembly_item.xml".into()],
                    client_record_tags: vec!["disassembly_item".into(), "client_disassembly_item".into()],
                    server_static_data_rel: "decomposable_items/decomposable_items.xml".into(),
                    server_record_tags: vec!["decomposable".into()],
                    server_id_attr: "item_id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.DecomposableItemsData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "moros".into(),
                    display_name: "Moros (Classic 5.0)".into(),
                    category: DomainCategory::ClassicSystems,
                    client_pak_candidates: vec!["data/PC/PC.pak".into()],
                    client_entry_names: vec!["client_moros_setting.xml".into()],
                    client_record_tags: vec!["client_moros_setting".into(), "moros_setting".into()],
                    server_static_data_rel: "moros/moros.xml".into(),
                    server_record_tags: vec!["level".into(), "moros".into()],
                    server_id_attr: "level".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.MorosData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
                SemanticMappingRule {
                    domain: "storybook".into(),
                    display_name: "Storybook (Classic 5.0)".into(),
                    category: DomainCategory::ClassicSystems,
                    client_pak_candidates: vec!["data/PC/PC.pak".into()],
                    client_entry_names: vec!["client_storybook.xml".into()],
                    client_record_tags: vec!["client_storybook".into()],
                    server_static_data_rel: "storybook/storybook.xml".into(),
                    server_record_tags: vec!["storybook".into(), "book".into()],
                    server_id_attr: "id".into(),
                    server_java_holder: "com.aionemu.gameserver.dataholders.StorybookData".into(),
                    server_only_protected_fields: vec![],
                    compared_attributes: vec![],
                },
            ],
        }
    }

    pub fn rules(&self) -> &[SemanticMappingRule] {
        &self.rules
    }

    /// Standard audit entry point (backward-compatible signature) executing full v3 domain audit.
    pub fn audit(
        &self,
        client_root: &Path,
        emulator_root: &Path,
        region_tag: &str,
        task: Option<&TaskHandle>,
        cancel: Option<&TaskCancellation>,
    ) -> EgResult<StaticDataAuditReport> {
        self.audit_with_db(client_root, emulator_root, region_tag, None, task, cancel)
    }

    /// Full v3 audit combining:
    /// - 30 domain-segmented static data comparisons with multi-attribute property diffs,
    /// - Duplicate ID detection & `*_europe.xml` server override awareness,
    /// - Individual Quest audit (with `ScriptDLL64.dll` SQLite evidence),
    /// - Individual Instance audit (with `ScriptDLL64.dll` SQLite evidence),
    /// - Centralized Dependency Graph (broken references + duplicates),
    /// - Spawn Z-Height terrain audit (`land_map.h32`).
    pub fn audit_with_db(
        &self,
        client_root: &Path,
        emulator_root: &Path,
        region_tag: &str,
        db: Option<&Database>,
        task: Option<&TaskHandle>,
        cancel: Option<&TaskCancellation>,
    ) -> EgResult<StaticDataAuditReport> {
        let sd_root = emulator_root.join("data").join("static_data");
        let total_domains = self.rules.len();
        let mut domains = Vec::with_capacity(total_domains);
        let mut total_missing = 0usize;
        let mut total_server_only = 0usize;
        let mut total_divergent_records = 0usize;
        let mut total_property_diffs = 0usize;

        let mut known_npc_ids: HashSet<u32> = HashSet::new();
        let mut known_item_ids: HashSet<u32> = HashSet::new();
        let mut known_map_ids: HashSet<u32> = HashSet::new();
        let mut graph = DependencyGraph::new();

        for (idx, rule) in self.rules.iter().enumerate() {
            if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                return Err(EgError::Cancelled);
            }
            if let Some(t) = task {
                t.update(
                    format!("Auditando domínio [{}]", rule.display_name),
                    idx,
                    total_domains,
                    0,
                    0,
                    format!("Comparando {} ↔ {}...", rule.domain, rule.server_static_data_rel),
                );
            }

            let (client_src, client_records) = load_client_domain_records(client_root, rule);
            let server_path = resolve_server_path_with_region(&sd_root, &rule.server_static_data_rel, region_tag);
            let server_exists = server_path.exists();
            let (server_records, duplicate_ids) = if server_exists {
                load_server_domain_records(&server_path, &rule.server_record_tags, &rule.server_id_attr)
            } else {
                (BTreeMap::new(), Vec::new())
            };

            // Feed canonical nodes into centralized Dependency Graph & lookup sets
            match rule.domain.as_str() {
                "npcs" => {
                    for &id in server_records.keys() {
                        known_npc_ids.insert(id as u32);
                        graph.register_node(
                            NodeKey::numeric(EntityNodeKind::Npc, id),
                            format!("NPC {id}"),
                            &rule.server_static_data_rel,
                        );
                    }
                }
                "items" => {
                    for &id in server_records.keys() {
                        known_item_ids.insert(id as u32);
                        graph.register_node(
                            NodeKey::numeric(EntityNodeKind::Item, id),
                            format!("Item {id}"),
                            &rule.server_static_data_rel,
                        );
                    }
                }
                "maps" => {
                    for &id in server_records.keys() {
                        known_map_ids.insert(id as u32);
                        graph.register_node(
                            NodeKey::numeric(EntityNodeKind::Map, id),
                            format!("Map {id}"),
                            &rule.server_static_data_rel,
                        );
                    }
                }
                "teleports" => {
                    for (&loc_id, attrs) in &server_records {
                        let node = NodeKey::numeric(EntityNodeKind::TeleportLoc, loc_id);
                        graph.register_node(node.clone(), format!("Teleport {loc_id}"), "teleport_location.xml");
                        if let Some(mid) = attrs.get("mapid").and_then(|v| v.parse::<u64>().ok()) {
                            graph.add_edge(
                                node,
                                NodeKey::numeric(EntityNodeKind::Map, mid),
                                DependencyEdgeKind::TeleportsToMap,
                                "teleport_location.xml",
                            );
                        }
                    }
                }
                _ => {}
            }

            let client_id_set: BTreeSet<u64> = client_records.keys().copied().collect();
            let server_id_set: BTreeSet<u64> = server_records.keys().copied().collect();

            let matched = client_id_set.intersection(&server_id_set).count();
            let missing_in_server: Vec<u64> = client_id_set.difference(&server_id_set).copied().collect();
            let server_only: Vec<u64> = server_id_set.difference(&client_id_set).copied().collect();

            // Multi-attribute property comparison for matched IDs!
            let mut divergent_records_count = 0usize;
            let mut domain_prop_diffs = 0usize;
            let mut sample_divergent_records = Vec::new();
            if !rule.compared_attributes.is_empty() {
                for &id in client_id_set.intersection(&server_id_set) {
                    let Some(c_rec) = client_records.get(&id) else { continue };
                    let Some(s_attrs) = server_records.get(&id) else { continue };
                    let diffs = compare_record_attributes(c_rec, s_attrs, &rule.compared_attributes);
                    if !diffs.is_empty() {
                        divergent_records_count += 1;
                        domain_prop_diffs += diffs.len();
                        if sample_divergent_records.len() < 120 {
                            let name = s_attrs
                                .get("name_en")
                                .or_else(|| s_attrs.get("name"))
                                .cloned()
                                .or_else(|| c_rec.name.clone())
                                .unwrap_or_else(|| format!("#{id}"));
                            sample_divergent_records.push(DivergentRecord { id, name, diffs });
                        }
                    }
                }
            }

            let coverage = if client_id_set.is_empty() {
                if server_exists { 100.0 } else { 0.0 }
            } else {
                (matched as f64 / client_id_set.len() as f64) * 100.0
            };

            total_missing += missing_in_server.len();
            total_server_only += server_only.len();
            total_divergent_records += divergent_records_count;
            total_property_diffs += domain_prop_diffs;

            let mut recommendations = Vec::new();
            let mut contextual_actions = Vec::new();
            if !missing_in_server.is_empty() {
                let lbl = format!("Adicionar {} faltantes", rule.display_name);
                recommendations.push(format!(
                    "{} registro(s) presentes no cliente ausentes no servidor — usar '{}' no runtime gerado.",
                    missing_in_server.len(),
                    lbl
                ));
                contextual_actions.push(ContextualDomainAction {
                    action_id: format!("add_missing:{}", rule.domain),
                    label: lbl,
                    destructive: false,
                    affected_count: missing_in_server.len(),
                    description: format!(
                        "Reconstrói semanticamente {} registro(s) faltante(s) no runtime gerado com validação XSD.",
                        missing_in_server.len()
                    ),
                });
            }
            if divergent_records_count > 0 {
                let lbl = format!("Corrigir definições de {}", rule.display_name);
                recommendations.push(format!(
                    "{} registro(s) possuem {} divergência(s) de atributos em relação ao cliente.",
                    divergent_records_count, domain_prop_diffs
                ));
                contextual_actions.push(ContextualDomainAction {
                    action_id: format!("fix_divergent:{}", rule.domain),
                    label: lbl,
                    destructive: false,
                    affected_count: divergent_records_count,
                    description: format!(
                        "Sincroniza {} atributo(s) divergente(s) preservando campos compatíveis e exclusivos do servidor.",
                        domain_prop_diffs
                    ),
                });
            }
            if !server_only.is_empty() {
                let lbl = format!("Remover {} inexistentes no client", rule.display_name);
                contextual_actions.push(ContextualDomainAction {
                    action_id: format!("remove_surplus:{}", rule.domain),
                    label: lbl,
                    destructive: true,
                    affected_count: server_only.len(),
                    description: format!(
                        "Remove com análise de impacto {} registro(s) excedente(s) exclusivamente no runtime gerado.",
                        server_only.len()
                    ),
                });
            }

            let mut notes = Vec::new();
            if !rule.server_only_protected_fields.is_empty() {
                notes.push(format!(
                    "Campos exclusivos do servidor preservados: {}",
                    rule.server_only_protected_fields.join(", ")
                ));
            }
            if server_path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.contains("_europe"))
                .unwrap_or(false)
            {
                notes.push(format!(
                    "Override regional ativo (XmlMerger): carregando '{}'.",
                    server_path.display()
                ));
            }
            if !duplicate_ids.is_empty() {
                notes.push(format!(
                    "ATENÇÃO: {} ID(s) duplicado(s) detectado(s) no XML do servidor!",
                    duplicate_ids.len()
                ));
            }

            domains.push(StaticDataDomainAudit {
                domain: rule.domain.clone(),
                display_name: rule.display_name.clone(),
                category: rule.category,
                client_source_found: client_src,
                server_target_found: server_exists,
                server_target_path: server_path.display().to_string(),
                server_java_holder: rule.server_java_holder.clone(),
                client_record_count: client_id_set.len(),
                server_record_count: server_id_set.len(),
                matched_ids: matched,
                missing_in_server_count: missing_in_server.len(),
                server_only_custom_count: server_only.len(),
                divergent_records_count,
                total_property_diffs: domain_prop_diffs,
                duplicate_server_ids_count: duplicate_ids.len(),
                coverage_percent: (coverage * 100.0).round() / 100.0,
                sample_missing_ids: missing_in_server.into_iter().take(50).collect(),
                sample_server_only_ids: server_only.into_iter().take(50).collect(),
                sample_divergent_records,
                duplicate_ids: duplicate_ids.into_iter().take(50).collect(),
                recommendations,
                contextual_actions,
                post_fix_revalidated: None,
                notes,
            });
        }

        // Individual Quest Audit + Dependency Graph Edges
        let quest_audit =
            audit_all_quests(client_root, emulator_root, db, &known_npc_ids, &known_item_ids).ok();
        if let Some(ref qa) = quest_audit {
            for q in &qa.records {
                if q.exists_in_static_data {
                    let qnode = NodeKey::numeric(EntityNodeKind::Quest, q.quest_id as u64);
                    graph.register_node(qnode.clone(), &q.name_en, "quest_data.xml");
                    for &nid in &q.start_npc_ids {
                        graph.add_edge(
                            qnode.clone(),
                            NodeKey::numeric(EntityNodeKind::Npc, nid as u64),
                            DependencyEdgeKind::StartsAtNpc,
                            q.handler_path.as_deref().unwrap_or("quest_script_data"),
                        );
                    }
                    for &nid in &q.end_npc_ids {
                        graph.add_edge(
                            qnode.clone(),
                            NodeKey::numeric(EntityNodeKind::Npc, nid as u64),
                            DependencyEdgeKind::EndsAtNpc,
                            q.handler_path.as_deref().unwrap_or("quest_script_data"),
                        );
                    }
                    for &(iid, _) in &q.collect_items {
                        graph.add_edge(
                            qnode.clone(),
                            NodeKey::numeric(EntityNodeKind::Item, iid as u64),
                            DependencyEdgeKind::RequiresItem,
                            "quest_data.xml",
                        );
                    }
                    for &(iid, _) in q.reward_items.iter().chain(q.selectable_reward_items.iter()) {
                        graph.add_edge(
                            qnode.clone(),
                            NodeKey::numeric(EntityNodeKind::Item, iid as u64),
                            DependencyEdgeKind::RewardsItem,
                            "quest_data.xml",
                        );
                    }
                    for &pq in &q.prereq_quest_ids {
                        graph.add_edge(
                            qnode.clone(),
                            NodeKey::numeric(EntityNodeKind::Quest, pq as u64),
                            DependencyEdgeKind::RequiresQuest,
                            "quest_data.xml",
                        );
                    }
                }
            }
        }

        // Individual Instance Audit + Dependency Graph Edges
        let instance_audit = audit_all_instances(client_root, emulator_root, db).ok();
        if let Some(ref ia) = instance_audit {
            for inst in &ia.records {
                let inode = NodeKey::numeric(EntityNodeKind::Instance, inst.map_id as u64);
                graph.register_node(inode.clone(), &inst.name_en, "world_maps.xml");
                graph.add_edge(
                    inode.clone(),
                    NodeKey::numeric(EntityNodeKind::Map, inst.map_id as u64),
                    DependencyEdgeKind::InMap,
                    "world_maps.xml",
                );
                for &boss_id in &inst.boss_npc_ids {
                    graph.add_edge(
                        inode.clone(),
                        NodeKey::numeric(EntityNodeKind::Npc, boss_id as u64),
                        DependencyEdgeKind::InstanceBoss,
                        "spawns/Instances",
                    );
                }
                for &pnpc in &inst.entry_portal_npcs {
                    graph.add_edge(
                        inode.clone(),
                        NodeKey::numeric(EntityNodeKind::Npc, pnpc as u64),
                        DependencyEdgeKind::InstancePortal,
                        "portals/portal_template2.xml",
                    );
                }
            }
        }

        let dep_report = graph.build_report();

        // Spawn Z-height audit
        let spawn_terrain =
            audit_npc_spawns_against_client_terrain(client_root, emulator_root, task, cancel).ok();

        let domains_mapped = domains
            .iter()
            .filter(|d| d.client_source_found.is_some() && d.server_target_found)
            .count();

        if let Some(t) = task {
            t.update(
                "Auditoria granular v3 concluída",
                total_domains,
                total_domains,
                0,
                0,
                format!(
                    "{domains_mapped}/{total_domains} domínios | {total_missing} ausentes | {total_divergent_records} divergentes ({total_property_diffs} diffs) | {} refs quebradas",
                    dep_report.broken_references.len()
                ),
            );
        }

        Ok(StaticDataAuditReport {
            client_root: client_root.display().to_string(),
            emulator_root: emulator_root.display().to_string(),
            region_tag: region_tag.to_string(),
            analyzed_at: Utc::now(),
            total_domains,
            domains_mapped,
            total_missing_in_server: total_missing,
            total_server_only_custom: total_server_only,
            total_divergent_records,
            total_property_diffs,
            domains,
            spawn_terrain,
            quest_audit,
            instance_audit,
            dependency_graph: Some(dep_report),
        })
    }

    /// Contextual fix: adds missing items from client into the generated runtime's `item_templates.xml`
    /// using XSD-compliant semantic reconstruction (idempotent & strictly guarded inside `generated_root`).
    pub fn apply_add_missing_items_in_generated(
        &self,
        client_root: &Path,
        generated_root: &Path,
        gameserver_dir: &Path,
        limit: Option<usize>,
    ) -> EgResult<XmlMutationReport> {
        assert_not_protected_reference_path(generated_root)?;
        assert_not_protected_reference_path(gameserver_dir)?;
        let rule = self
            .rules
            .iter()
            .find(|r| r.domain == "items")
            .ok_or_else(|| EgError::Config("Regra de domínio 'items' ausente".into()))?;
        let (_, client_recs) = load_client_domain_records(client_root, rule);
        let item_xml_path = gameserver_dir
            .join("data")
            .join("static_data")
            .join("items")
            .join("item_templates.xml");
        let (server_recs, _) =
            load_server_domain_records(&item_xml_path, &["item_template".into()], "id");

        let mut to_add = Vec::new();
        for (&id, rec) in &client_recs {
            if !server_recs.contains_key(&id) {
                let xml = generate_item_template_xml_xsd(rec, rec.name.as_deref(), None);
                to_add.push((id.to_string(), xml));
                if let Some(lim) = limit {
                    if to_add.len() >= lim {
                        break;
                    }
                }
            }
        }
        insert_missing_xml_records_idempotent(
            generated_root,
            &item_xml_path,
            "item_templates",
            "item_template",
            "id",
            &to_add,
        )
    }

    /// Contextual fix: repairs divergent attributes for a domain inside `generated_root`,
    /// preserving all server-only protected fields and verifying idempotency.
    pub fn apply_fix_divergent_domain_in_generated(
        &self,
        client_root: &Path,
        generated_root: &Path,
        gameserver_dir: &Path,
        domain_name: &str,
        target_ids: Option<&[u64]>,
    ) -> EgResult<XmlMutationReport> {
        assert_not_protected_reference_path(generated_root)?;
        assert_not_protected_reference_path(gameserver_dir)?;
        let rule = self
            .rules
            .iter()
            .find(|r| r.domain == domain_name)
            .ok_or_else(|| EgError::Config(format!("Domínio desconhecido: {domain_name}")))?;
        let sd_root = gameserver_dir.join("data").join("static_data");
        let target_path = resolve_server_path_with_region(&sd_root, &rule.server_static_data_rel, "europe");
        if !target_path.is_file() {
            return Err(EgError::PathInvalid(format!(
                "Patch multi-atributo exige arquivo XML único, encontrado: {}",
                target_path.display()
            )));
        }
        let (_, client_recs) = load_client_domain_records(client_root, rule);
        let (server_recs, _) =
            load_server_domain_records(&target_path, &rule.server_record_tags, &rule.server_id_attr);

        let filter_set: Option<HashSet<u64>> = target_ids.map(|ids| ids.iter().copied().collect());
        let mut patches: HashMap<String, BTreeMap<String, String>> = HashMap::new();

        for (&id, c_rec) in &client_recs {
            if let Some(ref f) = filter_set {
                if !f.contains(&id) {
                    continue;
                }
            }
            let Some(s_attrs) = server_recs.get(&id) else {
                continue;
            };
            let diffs = compare_record_attributes(c_rec, s_attrs, &rule.compared_attributes);
            if !diffs.is_empty() {
                let mut attr_updates = BTreeMap::new();
                for d in diffs {
                    attr_updates.insert(d.property, d.client_value);
                }
                patches.insert(id.to_string(), attr_updates);
            }
        }

        let record_tag = rule
            .server_record_tags
            .first()
            .map(String::as_str)
            .unwrap_or("item_template");
        let id_attr = if rule.server_id_attr.is_empty() {
            "id"
        } else {
            rule.server_id_attr.as_str()
        };

        patch_xml_attributes_idempotent(
            generated_root,
            &target_path,
            record_tag,
            id_attr,
            &patches,
            &rule.server_only_protected_fields,
        )
    }
}

/// Verified Aion Classic 5.0 heading conversion (`mission_mission0.xml` Angles Z → server heading 0..119).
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

/// Backward-compatible wrapper using the fixed XSD-compliant `quality="..."` generator.
pub fn generate_item_template_xml(rec: &ClientXmlRecord, resolved_name_id: Option<u32>) -> String {
    generate_item_template_xml_xsd(rec, rec.name.as_deref(), resolved_name_id)
}

/// Computes `ItemMask.java` bitmask following verified Classic 5.0 rules.
pub fn compute_classic50_item_mask(fields: &HashMap<String, String>) -> u32 {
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

/// Resolves `static_data/<rel>` respecting `XmlMerger.java`'s regional `*_europe.xml` override!
fn resolve_server_path_with_region(sd_root: &Path, rel: &str, region_tag: &str) -> PathBuf {
    let base = sd_root.join(rel);
    if !region_tag.is_empty() && base.extension().map(|e| e.eq_ignore_ascii_case("xml")).unwrap_or(false) {
        if let Some(stem) = base.file_stem().and_then(|s| s.to_str()) {
            let regional = base.with_file_name(format!("{stem}_{region_tag}.xml"));
            if regional.is_file() {
                return regional;
            }
        }
    }
    base
}

fn compare_record_attributes(
    client_rec: &ClientXmlRecord,
    server_attrs: &HashMap<String, String>,
    specs: &[AttributeComparisonSpec],
) -> Vec<PropertyDiff> {
    let mut diffs = Vec::new();
    for spec in specs {
        let Some(server_raw) = server_attrs.get(&spec.server_attr.to_ascii_lowercase()) else {
            continue;
        };
        let client_val = match spec.normalizer.as_str() {
            "item_mask" => compute_classic50_item_mask(&client_rec.fields).to_string(),
            _ => {
                let Some(raw) = client_rec.fields.get(&spec.client_field) else {
                    continue;
                };
                if raw.trim().is_empty() {
                    continue;
                }
                match spec.normalizer.as_str() {
                    "int" => raw.trim().parse::<i64>().map(|v| v.to_string()).unwrap_or_else(|_| raw.trim().to_string()),
                    "quality" => map_client_quality_to_server(raw).to_string(),
                    "race" => map_client_race_to_server(raw).to_string(),
                    "item_type" => map_client_item_type_to_server(raw).to_string(),
                    "upper" => raw.trim().to_ascii_uppercase(),
                    "cooldown_ms" => {
                        let ms = raw.trim().parse::<u64>().unwrap_or(0);
                        convert_skill_cooldown(ms).to_string()
                    }
                    _ => raw.trim().to_string(),
                }
            }
        };

        let server_norm = match spec.normalizer.as_str() {
            "int" | "cooldown_ms" | "item_mask" => server_raw
                .trim()
                .parse::<i64>()
                .map(|v| v.to_string())
                .unwrap_or_else(|_| server_raw.trim().to_string()),
            "quality" | "race" | "item_type" | "upper" => {
                let up = server_raw.trim().to_ascii_uppercase();
                if spec.normalizer == "quality" && up == "LEGENDARY" {
                    "LEGEND".to_string()
                } else {
                    up
                }
            }
            _ => server_raw.trim().to_string(),
        };

        if client_val != server_norm {
            diffs.push(PropertyDiff {
                property: spec.server_attr.clone(),
                client_value: client_val,
                emulator_value: server_norm,
                severity: spec.severity.clone(),
                semantic_note: format!(
                    "Atributo '{}' (cliente '{}') divergente entre cliente e emulador.",
                    spec.server_attr, spec.client_field
                ),
            });
        }
    }
    diffs
}

fn load_client_domain_records(
    client_root: &Path,
    rule: &SemanticMappingRule,
) -> (Option<String>, BTreeMap<u64, ClientXmlRecord>) {
    let mut map = BTreeMap::new();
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
                                let id_opt = r.id.or_else(|| {
                                    r.fields
                                        .get("level")
                                        .or_else(|| r.fields.get("loc_id"))
                                        .or_else(|| r.fields.get("worldid"))
                                        .or_else(|| r.fields.get("map_id"))
                                        .and_then(|v| v.trim().parse::<u64>().ok())
                                });
                                if let Some(id) = id_opt {
                                    map.insert(id, r);
                                }
                            }
                            return (Some(format!("{rel_pak}::{}", entry.name)), map);
                        }
                    }
                }
            }
        }
    }
    (None, map)
}

fn load_server_domain_records(
    server_path: &Path,
    record_tags: &[String],
    preferred_id_attr: &str,
) -> (BTreeMap<u64, HashMap<String, String>>, Vec<u64>) {
    let mut records: BTreeMap<u64, HashMap<String, String>> = BTreeMap::new();
    let mut duplicate_ids: BTreeSet<u64> = BTreeSet::new();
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

    let tag_set: HashSet<String> = record_tags.iter().map(|t| t.to_ascii_lowercase()).collect();
    let pref_lower = preferred_id_attr.to_ascii_lowercase();

    for f in xml_files {
        let Ok(content) = std::fs::read_to_string(&f) else {
            continue;
        };
        let mut reader = Reader::from_str(&content);
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                    let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                    if tag_set.contains(&tag) {
                        let mut attrs: HashMap<String, String> = HashMap::new();
                        let mut found_id: Option<u64> = None;
                        for attr in e.attributes().flatten() {
                            let k = String::from_utf8_lossy(attr.key.as_ref()).to_ascii_lowercase();
                            if let Ok(v) = attr.unescape_value() {
                                let vs = v.into_owned();
                                if (!pref_lower.is_empty() && k == pref_lower)
                                    || (found_id.is_none()
                                        && matches!(
                                            k.as_str(),
                                            "id" | "npc_id"
                                                | "skill_id"
                                                | "skillid"
                                                | "loc_id"
                                                | "map_id"
                                                | "mapid"
                                                | "item_id"
                                                | "instance_id"
                                        ))
                                {
                                    if let Ok(num) = vs.trim().parse::<u64>() {
                                        found_id = Some(num);
                                    }
                                }
                                attrs.insert(k, vs);
                            }
                        }
                        if let Some(id) = found_id {
                            if records.insert(id, attrs).is_some() {
                                duplicate_ids.insert(id);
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
    (records, duplicate_ids.into_iter().collect())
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
    fn detects_multi_attribute_divergences_on_item_records() {
        let mut c_fields = HashMap::new();
        c_fields.insert("level".into(), "65".into());
        c_fields.insert("price".into(), "250000".into());
        c_fields.insert("quality".into(), "epic".into());
        c_fields.insert("race_permitted".into(), "pc_light".into());
        let c_rec = ClientXmlRecord {
            tag: "client_item".into(),
            id: Some(100000001),
            name: Some("test_sword".into()),
            desc: None,
            fields: c_fields,
        };
        let mut s_attrs = HashMap::new();
        s_attrs.insert("level".into(), "50".into());
        s_attrs.insert("price".into(), "100000".into());
        s_attrs.insert("quality".into(), "RARE".into());
        s_attrs.insert("race".into(), "PC_ALL".into());

        let eng = StaticDataEngine::classic_50_eu();
        let item_rule = eng.rules().iter().find(|r| r.domain == "items").unwrap();
        let diffs = compare_record_attributes(&c_rec, &s_attrs, &item_rule.compared_attributes);
        assert_eq!(diffs.len(), 4);
        assert!(diffs.iter().any(|d| d.property == "level" && d.client_value == "65" && d.emulator_value == "50"));
        assert!(diffs.iter().any(|d| d.property == "quality" && d.client_value == "EPIC" && d.emulator_value == "RARE"));
    }

    #[test]
    fn land_map_h32_column_major_two_triangle_interpolation_and_cutout_exclusion() {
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
        set_v(&mut bytes, 2, 2, 0.0, 0x3F);

        let terrain = LandMapTerrain::parse_h32(&bytes).expect("valid 3x3 h32");
        let z_ll = terrain.sample_z(0.5, 0.5).unwrap();
        assert!((z_ll - 101.5).abs() < 0.01);
        let z_ur = terrain.sample_z(1.5, 1.5).unwrap();
        assert!((z_ur - 106.5).abs() < 0.01);
        assert!(terrain.sample_z(3.0, 3.0).is_none());
    }
}
