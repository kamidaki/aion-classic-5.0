use crate::binary_formats::{PeInspection, inspect_pe_bytes};
use crate::bxml::{decode_bxml_to_xml_string, is_bxml};
use crate::pak::PakArchive;
use crate::registry::{ArtifactKind, ParserRegistry};
use crate::xml_text::{
    ClientStringTable, ClientXmlRecord, decode_xml_bytes_to_utf8, extract_xml_records,
    parse_string_table_xml,
};
use chrono::{DateTime, Utc};
use eg_core::{EgError, EgResult, TaskCancellation, TaskHandle, sha256_file, validate_existing_dir};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientBinaryInfo {
    pub relative_path: String,
    pub full_path: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub pe: PeInspection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientLocaleSummary {
    pub code: String,
    pub path: String,
    pub pak_count: usize,
    pub string_entries_loaded: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientFileEntry {
    pub relative_path: String,
    pub size_bytes: u64,
    pub format_id: String,
    pub kind: ArtifactKind,
    pub valid: bool,
    pub pak_internal_count: usize,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientEntitySummary {
    pub domain: String,
    pub id: u64,
    pub name: String,
    pub desc_key: Option<String>,
    pub resolved_name_id: Option<u32>,
    pub resolved_title: Option<String>,
    pub source_archive: String,
    pub source_entry: String,
    pub key_fields: HashMap<String, String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClientDomainCounts {
    pub items: usize,
    pub npcs: usize,
    pub skills: usize,
    pub quests: usize,
    pub worlds: usize,
    pub gatherables: usize,
    pub recipes: usize,
    pub titles: usize,
    pub pets: usize,
    pub strings: usize,
    pub ui_files: usize,
    pub pak_archives: usize,
    pub pak_internal_files: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientAnalysisReport {
    pub client_root: String,
    pub country_code: Option<u32>,
    pub region_tag: String,
    pub detected_version: String,
    pub analyzed_at: DateTime<Utc>,
    pub total_files_scanned: usize,
    pub total_bytes: u64,
    pub format_histogram: BTreeMap<String, usize>,
    pub binaries: Vec<ClientBinaryInfo>,
    pub locales: Vec<ClientLocaleSummary>,
    pub files: Vec<ClientFileEntry>,
    pub domain_counts: ClientDomainCounts,
    pub sampled_entities: Vec<ClientEntitySummary>,
    pub data_catalog_entries: Vec<String>,
    pub warnings: Vec<String>,
}

pub struct ClientAnalyzer {
    registry: ParserRegistry,
    max_threads: usize,
}

impl ClientAnalyzer {
    pub fn new(max_threads: usize) -> Self {
        Self {
            registry: ParserRegistry::with_builtin_parsers(),
            max_threads: max_threads.clamp(1, 32),
        }
    }

    pub fn registry(&self) -> &ParserRegistry {
        &self.registry
    }

    pub fn registry_mut(&mut self) -> &mut ParserRegistry {
        &mut self.registry
    }

    /// Recursively analyzes any Aion client directory: detects binaries (`Game.dll`, `Aion.bin`, etc.),
    /// `cc.ini`, `DATA/` + `L10N/*`, parses `.pak` archives & BXML/XML catalogs, resolves client strings,
    /// and returns a structured report completely independent of the GUI.
    pub fn analyze(
        &self,
        client_root: &Path,
        extract_entities: bool,
        task: Option<&TaskHandle>,
        cancel: Option<&TaskCancellation>,
    ) -> EgResult<ClientAnalysisReport> {
        let root = validate_existing_dir(client_root)?;
        let mut warnings = Vec::new();

        // 1. Read cc.ini if present
        let country_code = read_country_code(&root);
        let region_tag = match country_code {
            Some(1) => "usa",
            Some(2) => "europe",
            Some(4) => "japan",
            Some(5) => "china",
            Some(6) => "taiwan",
            Some(7) => "russia",
            _ => "default",
        }
        .to_string();

        if let Some(t) = task {
            t.update("Indexando diretórios do cliente", 0, 0, 0, 0, "Percorrendo arquivos...");
        }

        // 2. Collect relevant files (focus on bin32, bin64, data, l10n, levels, root config — skip huge Textures/Sounds raw blobs if needed while still counting)
        let mut all_paths: Vec<PathBuf> = Vec::new();
        for entry in WalkDir::new(&root)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                return Err(EgError::Cancelled);
            }
            if entry.file_type().is_file() {
                all_paths.push(entry.into_path());
            }
        }

        let total_files = all_paths.len();
        if let Some(t) = task {
            t.update(
                "Classificando arquivos e cabeçalhos",
                0,
                total_files,
                0,
                0,
                format!("{total_files} arquivos encontrados"),
            );
        }

        // 3. Inspect files in parallel using a bounded rayon pool
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(self.max_threads)
            .build()
            .map_err(|e| EgError::Config(format!("Falha ao iniciar pool paralelo: {e}")))?;

        let inspected: Vec<(ClientFileEntry, Option<ClientBinaryInfo>, Vec<String>, usize)> =
            pool.install(|| {
                all_paths
                    .par_iter()
                    .filter_map(|p| {
                        if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                            return None;
                        }
                        Some(self.inspect_single_file(&root, p))
                    })
                    .collect()
            });

        if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
            return Err(EgError::Cancelled);
        }

        let mut files = Vec::with_capacity(inspected.len());
        let mut binaries = Vec::new();
        let mut format_histogram: BTreeMap<String, usize> = BTreeMap::new();
        let mut domain_counts = ClientDomainCounts::default();
        let mut data_catalog_entries = Vec::new();
        let mut total_bytes = 0u64;

        for (entry, maybe_bin, pak_catalog, ui_hits) in inspected {
            total_bytes = total_bytes.saturating_add(entry.size_bytes);
            *format_histogram.entry(entry.format_id.clone()).or_insert(0) += 1;
            if entry.kind == ArtifactKind::AionPak {
                domain_counts.pak_archives += 1;
                domain_counts.pak_internal_files += entry.pak_internal_count;
            }
            domain_counts.ui_files += ui_hits;
            data_catalog_entries.extend(pak_catalog);
            if let Some(b) = maybe_bin {
                binaries.push(b);
            }
            files.push(entry);
        }

        binaries.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
        files.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

        // 4. Inspect L10N locales dynamically (ENG, ENU, DEU, FRA, BRA, etc.)
        let mut string_table = ClientStringTable::default();
        let locales = discover_locales(&root, extract_entities, &mut string_table, &mut warnings);
        domain_counts.strings = string_table.len();

        // 5. Deep domain entity sampling directly from client DATA/ PAKs (respecting regional precedence e.g. data/europe/)
        let mut sampled_entities = Vec::new();
        if extract_entities {
            if let Some(t) = task {
                t.update(
                    "Extraindo catálogos DATA/ (Items, NPCs, Skills, Quests, Worlds)",
                    total_files / 2,
                    total_files,
                    0,
                    warnings.len(),
                    "Lendo PAKs e BXMLs nativamente em Rust...",
                );
            }
            extract_core_client_catalogs(
                &root,
                &region_tag,
                &string_table,
                &mut domain_counts,
                &mut sampled_entities,
                &mut warnings,
                cancel,
            )?;
        }

        let detected_version = detect_client_version(&root, country_code, &binaries);

        if let Some(t) = task {
            t.update(
                "Análise do cliente concluída",
                total_files,
                total_files,
                0,
                warnings.len(),
                format!(
                    "{total_files} arquivos, {} PAKs ({} internos), {} binários",
                    domain_counts.pak_archives,
                    domain_counts.pak_internal_files,
                    binaries.len()
                ),
            );
        }

        Ok(ClientAnalysisReport {
            client_root: root.display().to_string(),
            country_code,
            region_tag,
            detected_version,
            analyzed_at: Utc::now(),
            total_files_scanned: files.len(),
            total_bytes,
            format_histogram,
            binaries,
            locales,
            files,
            domain_counts,
            sampled_entities,
            data_catalog_entries,
            warnings,
        })
    }

    fn inspect_single_file(
        &self,
        root: &Path,
        path: &Path,
    ) -> (ClientFileEntry, Option<ClientBinaryInfo>, Vec<String>, usize) {
        let rel = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let rel_lower = rel.to_ascii_lowercase();
        let size_bytes = path.metadata().map(|m| m.len()).unwrap_or(0);

        let mut head = [0u8; 64];
        let head_len = File::open(path)
            .and_then(|mut f| f.read(&mut head))
            .unwrap_or(0);

        let mut pak_catalog = Vec::new();
        let mut ui_hits = 0usize;
        let mut maybe_bin = None;

        // Specialized fast path for large .pak files (avoid reading 300MB into memory!)
        let is_pak_ext = rel_lower.ends_with(".pak");
        if is_pak_ext {
            match PakArchive::open(path) {
                Ok(pak) => {
                    let count = pak.entries.len();
                    if rel_lower.starts_with("data/") || rel_lower.starts_with("l10n/") {
                        for e in &pak.entries {
                            let el = e.name.to_ascii_lowercase();
                            if el.ends_with(".xml") || el.ends_with(".csv") || el.ends_with(".html")
                            {
                                if rel_lower.contains("/ui/") || el.contains("ui_") {
                                    ui_hits += 1;
                                }
                                if pak_catalog.len() < 4000 {
                                    pak_catalog.push(format!("{rel}::{}", e.name));
                                }
                            }
                        }
                    }
                    return (
                        ClientFileEntry {
                            relative_path: rel,
                            size_bytes,
                            format_id: "aion_pak".into(),
                            kind: ArtifactKind::AionPak,
                            valid: true,
                            pak_internal_count: count,
                            summary: format!("{:?} ({count} arquivos)", pak.kind),
                        },
                        None,
                        pak_catalog,
                        ui_hits,
                    );
                }
                Err(e) => {
                    return (
                        ClientFileEntry {
                            relative_path: rel,
                            size_bytes,
                            format_id: "aion_pak".into(),
                            kind: ArtifactKind::UnknownBinary,
                            valid: false,
                            pak_internal_count: 0,
                            summary: format!("PAK inválido/corrompido: {e}"),
                        },
                        None,
                        pak_catalog,
                        0,
                    );
                }
            }
        }

        // Deep PE inspection for key binaries (`game.dll`, `aion.bin`, `cry*.dll`, `gameforge*.dll`)
        let is_primary_bin = head_len >= 2
            && &head[0..2] == b"MZ"
            && (rel_lower.starts_with("bin64/") || rel_lower.starts_with("bin32/"))
            && (rel_lower.ends_with("game.dll")
                || rel_lower.ends_with("aion.bin")
                || rel_lower.contains("crysystem.dll")
                || rel_lower.contains("gameforge"));

        if is_primary_bin {
            if let Ok(bytes) = std::fs::read(path) {
                if let Ok(pe) = inspect_pe_bytes(&bytes) {
                    let sha256 = sha256_file(path).unwrap_or_default();
                    let summary = format!(
                        "PE {} ({} seções, entropia {:.2}, protegido={})",
                        pe.architecture,
                        pe.sections.len(),
                        pe.file_entropy,
                        pe.packed_or_protected
                    );
                    maybe_bin = Some(ClientBinaryInfo {
                        relative_path: rel.clone(),
                        full_path: path.display().to_string(),
                        size_bytes,
                        sha256,
                        pe,
                    });
                    return (
                        ClientFileEntry {
                            relative_path: rel,
                            size_bytes,
                            format_id: "pe_binary".into(),
                            kind: ArtifactKind::PeBinary,
                            valid: true,
                            pak_internal_count: 0,
                            summary,
                        },
                        maybe_bin,
                        pak_catalog,
                        0,
                    );
                }
            }
        }

        // For regular files <= 4 MiB, run full registered parser; for larger non-PAK files, parse header sample
        let sample = if size_bytes <= 4 * 1024 * 1024 {
            std::fs::read(path).unwrap_or_else(|_| head[..head_len].to_vec())
        } else {
            head[..head_len].to_vec()
        };

        let parsed = self.registry.identify_and_parse(path, &sample);
        if rel_lower.starts_with("data/") && matches!(parsed.kind, ArtifactKind::XmlText | ArtifactKind::AionBxml) {
            pak_catalog.push(rel.clone());
        }

        (
            ClientFileEntry {
                relative_path: rel,
                size_bytes,
                format_id: parsed.format_id,
                kind: parsed.kind,
                valid: parsed.valid,
                pak_internal_count: 0,
                summary: parsed.summary,
            },
            maybe_bin,
            pak_catalog,
            ui_hits,
        )
    }
}

fn read_country_code(root: &Path) -> Option<u32> {
    let cc_path = root.join("cc.ini");
    let content = std::fs::read_to_string(cc_path).ok()?;
    for line in content.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("cc") {
            let digits: String = rest.chars().filter(|c| c.is_ascii_digit()).collect();
            if let Ok(v) = digits.parse::<u32>() {
                return Some(v);
            }
        }
    }
    None
}

fn detect_client_version(
    root: &Path,
    country_code: Option<u32>,
    binaries: &[ClientBinaryInfo],
) -> String {
    let has_bin64 = binaries.iter().any(|b| b.relative_path.to_ascii_lowercase().starts_with("bin64/"));
    let has_europe = root.join("data").join("europe").is_dir();
    let has_moros = root.join("data").join("PC").is_dir();
    let region = match country_code {
        Some(2) => "EU (cc=2)",
        Some(1) => "NA (cc=1)",
        Some(c) => return format!("Aion Client (cc={c}, 64-bit={has_bin64})"),
        None => "Genérico",
    };
    if has_bin64 && has_europe && has_moros {
        format!("Aion Classic 5.0 {region}")
    } else if has_bin64 {
        format!("Aion 64-bit {region}")
    } else {
        format!("Aion Client {region}")
    }
}

fn discover_locales(
    root: &Path,
    load_strings: bool,
    string_table: &mut ClientStringTable,
    warnings: &mut Vec<String>,
) -> Vec<ClientLocaleSummary> {
    let mut out = Vec::new();
    let l10n_dir = if root.join("L10N").is_dir() {
        root.join("L10N")
    } else if root.join("l10n").is_dir() {
        root.join("l10n")
    } else {
        return out;
    };

    let Ok(entries) = std::fs::read_dir(&l10n_dir) else {
        return out;
    };

    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();

    // Prioritize ENG / ENU first for string table resolution
    dirs.sort_by_key(|p| {
        let code = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_uppercase();
        match code.as_str() {
            "ENG" => 0,
            "ENU" => 1,
            _ => 2,
        }
    });

    let mut loaded_primary_strings = false;
    for dir in dirs {
        let code = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("UNK")
            .to_ascii_uppercase();
        let pak_count = WalkDir::new(&dir)
            .into_iter()
            .flatten()
            .filter(|e| {
                e.file_type().is_file()
                    && e.path()
                        .extension()
                        .and_then(|x| x.to_str())
                        .map(|x| x.eq_ignore_ascii_case("pak"))
                        .unwrap_or(false)
            })
            .count();

        let mut strings_loaded = 0usize;
        if load_strings && !loaded_primary_strings {
            // Try L10N/<CODE>/Data/Data.pak or data.pak for client_strings_*.xml
            let candidates = [
                dir.join("Data").join("Data.pak"),
                dir.join("data").join("data.pak"),
            ];
            for cand in candidates {
                if cand.is_file() {
                    if let Ok(pak) = PakArchive::open(&cand) {
                        for entry in &pak.entries {
                            let el = entry.name.to_ascii_lowercase();
                            if el.contains("client_strings_") && el.ends_with(".xml") {
                                match pak.read_entry(&cand, entry) {
                                    Ok(raw) => {
                                        let xml = if is_bxml(&raw) {
                                            decode_bxml_to_xml_string(&raw).ok()
                                        } else {
                                            decode_xml_bytes_to_utf8(&raw).ok()
                                        };
                                        if let Some(txt) = xml {
                                            if let Ok(n) = parse_string_table_xml(&txt, string_table) {
                                                strings_loaded += n;
                                            }
                                        }
                                    }
                                    Err(e) => warnings.push(format!(
                                        "Falha ao ler '{}' em {}: {e}",
                                        entry.name,
                                        cand.display()
                                    )),
                                }
                            }
                        }
                        if strings_loaded > 0 {
                            loaded_primary_strings = true;
                        }
                    }
                    break;
                }
            }
        }

        out.push(ClientLocaleSummary {
            code,
            path: dir.display().to_string(),
            pak_count,
            string_entries_loaded: strings_loaded,
        });
    }
    out
}

/// Reads an XML file (plain or BXML) from a client `.pak` archive, returning UTF-8 XML text.
pub fn read_xml_from_pak(pak_path: &Path, entry_name: &str) -> EgResult<Option<String>> {
    if !pak_path.is_file() {
        return Ok(None);
    }
    let pak = PakArchive::open(pak_path)?;
    let Some(entry) = pak.find_entry_ci(entry_name) else {
        return Ok(None);
    };
    let raw = pak.read_entry(pak_path, entry)?;
    if is_bxml(&raw) {
        Ok(Some(decode_bxml_to_xml_string(&raw)?))
    } else {
        Ok(Some(decode_xml_bytes_to_utf8(&raw)?))
    }
}

fn extract_core_client_catalogs(
    root: &Path,
    region_tag: &str,
    strings: &ClientStringTable,
    counts: &mut ClientDomainCounts,
    samples: &mut Vec<ClientEntitySummary>,
    warnings: &mut Vec<String>,
    cancel: Option<&TaskCancellation>,
) -> EgResult<()> {
    struct CatalogSpec<'a> {
        domain: &'a str,
        pak_candidates: Vec<PathBuf>,
        entry_names: &'a [&'a str],
        record_tags: &'a [&'a str],
        sample_limit: usize,
    }

    let data_dir = root.join("data");
    let specs = vec![
        CatalogSpec {
            domain: "items",
            pak_candidates: vec![
                data_dir.join(region_tag).join("Items").join("Items.pak"),
                data_dir.join(region_tag).join("items").join("items.pak"),
                data_dir.join("items").join("items.pak"),
            ],
            entry_names: &["client_items.xml", "client_items_etc.xml", "client_items_armor.xml", "client_items_weapon.xml"],
            record_tags: &["client_item"],
            sample_limit: 80,
        },
        CatalogSpec {
            domain: "npcs",
            pak_candidates: vec![
                data_dir.join(region_tag).join("Npcs").join("Npcs.pak"),
                data_dir.join("npcs").join("npcs.pak"),
            ],
            entry_names: &["client_npcs.xml", "client_npcs_npc.xml", "client_npcs_monster.xml"],
            record_tags: &["npc_client"],
            sample_limit: 80,
        },
        CatalogSpec {
            domain: "skills",
            pak_candidates: vec![data_dir.join("skills").join("skills.pak")],
            entry_names: &["client_skills.xml"],
            record_tags: &["skill_base_client"],
            sample_limit: 80,
        },
        CatalogSpec {
            domain: "quests",
            pak_candidates: vec![
                data_dir.join(region_tag).join("Quest").join("Quest.pak"),
                data_dir.join("Quest").join("Quest.pak"),
            ],
            entry_names: &["quest.xml"],
            record_tags: &["quest"],
            sample_limit: 80,
        },
        CatalogSpec {
            domain: "worlds",
            pak_candidates: vec![data_dir.join("world").join("world.pak")],
            entry_names: &["WorldId.xml"],
            record_tags: &["data"],
            sample_limit: 120,
        },
        CatalogSpec {
            domain: "gatherables",
            pak_candidates: vec![data_dir.join("Gather").join("Gather.pak")],
            entry_names: &["gather_src.xml"],
            record_tags: &["gather_src"],
            sample_limit: 40,
        },
        CatalogSpec {
            domain: "recipes",
            pak_candidates: vec![data_dir.join("items").join("items.pak")],
            entry_names: &["client_combine_recipe.xml"],
            record_tags: &["combine_recipe"],
            sample_limit: 40,
        },
        CatalogSpec {
            domain: "titles",
            pak_candidates: vec![data_dir.join("PC").join("PC.pak")],
            entry_names: &["client_titles.xml"],
            record_tags: &["client_title"],
            sample_limit: 40,
        },
        CatalogSpec {
            domain: "pets",
            pak_candidates: vec![data_dir.join("func_pet").join("func_pet.pak")],
            entry_names: &["toypets.xml"],
            record_tags: &["toypet"],
            sample_limit: 40,
        },
    ];

    for spec in specs {
        if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
            return Err(EgError::Cancelled);
        }
        let mut total_for_domain = 0usize;
        let mut domain_samples = 0usize;

        for pak_path in &spec.pak_candidates {
            if !pak_path.is_file() {
                continue;
            }
            let Ok(pak) = PakArchive::open(pak_path) else {
                continue;
            };
            let mut matched_any = false;
            for entry_name in spec.entry_names {
                if let Some(entry) = pak.find_entry_ci(entry_name) {
                    matched_any = true;
                    match pak.read_entry(pak_path, entry) {
                        Ok(raw) => {
                            let xml_res = if is_bxml(&raw) {
                                decode_bxml_to_xml_string(&raw)
                            } else {
                                decode_xml_bytes_to_utf8(&raw)
                            };
                            match xml_res {
                                Ok(xml) => {
                                    if let Ok(recs) =
                                        extract_xml_records(&xml, spec.record_tags, 250_000)
                                    {
                                        total_for_domain += recs.len();
                                        push_samples(
                                            spec.domain,
                                            &recs,
                                            strings,
                                            &pak_path.display().to_string(),
                                            &entry.name,
                                            spec.sample_limit,
                                            &mut domain_samples,
                                            samples,
                                        );
                                    }
                                }
                                Err(e) => warnings.push(format!(
                                    "Falha ao decodificar XML '{}' em {}: {e}",
                                    entry.name,
                                    pak_path.display()
                                )),
                            }
                        }
                        Err(e) => warnings.push(format!(
                            "Falha ao extrair '{}' em {}: {e}",
                            entry.name,
                            pak_path.display()
                        )),
                    }
                }
            }
            if matched_any {
                break; // Regional precedence satisfied
            }
        }

        match spec.domain {
            "items" => counts.items = total_for_domain,
            "npcs" => counts.npcs = total_for_domain,
            "skills" => counts.skills = total_for_domain,
            "quests" => counts.quests = total_for_domain,
            "worlds" => counts.worlds = total_for_domain,
            "gatherables" => counts.gatherables = total_for_domain,
            "recipes" => counts.recipes = total_for_domain,
            "titles" => counts.titles = total_for_domain,
            "pets" => counts.pets = total_for_domain,
            _ => {}
        }
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn push_samples(
    domain: &str,
    recs: &[ClientXmlRecord],
    strings: &ClientStringTable,
    archive: &str,
    entry: &str,
    limit: usize,
    current_count: &mut usize,
    out: &mut Vec<ClientEntitySummary>,
) {
    for r in recs {
        if *current_count >= limit {
            break;
        }
        let Some(id) = r.id else {
            continue;
        };
        let resolved = r.desc.as_deref().and_then(|d| strings.resolve_desc(d));
        let mut key_fields = HashMap::new();
        for k in [
            "level",
            "quality",
            "weapon_type",
            "armor_type",
            "equipment_slots",
            "npc_function_type",
            "activation_attribute",
            "delay_time",
            "casting_delay",
            "minlevel_permitted",
            "max_user",
        ] {
            if let Some(v) = r.fields.get(k) {
                key_fields.insert(k.to_string(), v.clone());
            }
        }
        out.push(ClientEntitySummary {
            domain: domain.to_string(),
            id,
            name: r.name.clone().unwrap_or_else(|| format!("{domain}_{id}")),
            desc_key: r.desc.clone(),
            resolved_name_id: resolved.map(|e| e.id),
            resolved_title: resolved.map(|e| e.body.clone()),
            source_archive: archive.to_string(),
            source_entry: entry.to_string(),
            key_fields,
        });
        *current_count += 1;
    }
}
