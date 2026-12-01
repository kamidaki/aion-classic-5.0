use crate::engine::{GhidraRunOptions, ReverseEngineeringEngine, ReverseEngineeringReport};
use crate::rtti_indexer::{RttiIndexSummary, index_pe64_msvc_rtti};
use chrono::Utc;
use eg_core::{AppLogger, AppPaths, EgResult, TaskCancellation, TaskHandle, sha256_file};
use eg_database::{Database, ReDllInventoryRecord, ReEvidenceRecord};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReverseEngineeringIndexReport {
    pub client_bin_dir: String,
    pub dlls_inspected: usize,
    pub unpacked_dlls: usize,
    pub packed_dlls: usize,
    pub total_rtti_classes: usize,
    pub distinct_quest_ids_indexed: usize,
    pub distinct_instance_prefixes_indexed: usize,
    pub total_evidence_rows_persisted: usize,
    pub ghidra_reports_ingested: usize,
    pub dll_inventory: Vec<ReDllInventoryRecord>,
    pub limitations: Vec<String>,
}

/// Persistent Reverse Engineering Evidence Index combining:
/// 1. Fast offline PE64 MSVC RTTI + VTable indexing across unpacked client DLLs (notably `ScriptDLL64.dll`),
/// 2. Optional Ghidra 12.1.4 headless extraction (`ExtractAionMetadata.java` v3) on unpacked DLLs,
/// 3. Honest boundary documentation for packed/protected binaries (`Game.dll`, `CrySystem.dll`) without
///    attempting any DRM circumvention or fabricating binary evidence.
pub struct ReverseEngineeringEvidenceIndex<'a> {
    paths: &'a AppPaths,
    db: &'a Database,
    logger: &'a AppLogger,
}

impl<'a> ReverseEngineeringEvidenceIndex<'a> {
    pub fn new(paths: &'a AppPaths, db: &'a Database, logger: &'a AppLogger) -> Self {
        Self { paths, db, logger }
    }

    /// Priority client DLLs covering Aion Classic 5.0 scripting, entity, movie, physics, text, and core engine.
    pub fn candidate_dll_names() -> &'static [&'static str] {
        &[
            "ScriptDLL64.dll",
            "TextEngine.dll",
            "CryScriptSystem.dll",
            "CryEntitySystem.dll",
            "CryMovie.dll",
            "Cry3DEngine.dll",
            "CryPhysics.dll",
            "Game.dll",
            "CrySystem.dll",
        ]
    }

    /// Indexes client DLLs into SQLite (`re_dll_inventory` + `re_evidence_index`), optionally running
    /// Ghidra Headless on small/medium unpacked DLLs (`run_ghidra_on_unpacked`).
    pub fn build_or_refresh_index(
        &self,
        client_root: &Path,
        instance_cname_to_map_id: &HashMap<String, u32>,
        run_ghidra_on_unpacked: bool,
        task: Option<&TaskHandle>,
        cancel: Option<&TaskCancellation>,
    ) -> EgResult<ReverseEngineeringIndexReport> {
        let bin_dir = if client_root.join("bin64").is_dir() {
            client_root.join("bin64")
        } else {
            client_root.join("bin32")
        };

        let mut dll_inventory = Vec::new();
        let mut limitations = Vec::new();
        let mut total_rtti_classes = 0usize;
        let mut total_evidence_rows = 0usize;
        let mut distinct_quest_ids = 0usize;
        let mut distinct_instance_prefixes = 0usize;
        let mut ghidra_reports_ingested = 0usize;

        let candidates: Vec<PathBuf> = Self::candidate_dll_names()
            .iter()
            .map(|name| bin_dir.join(name))
            .filter(|p| p.is_file())
            .collect();

        let re_engine = ReverseEngineeringEngine::new(
            self.paths,
            self.db.clone(),
            self.logger.clone(),
        );

        for (idx, dll_path) in candidates.iter().enumerate() {
            if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
                break;
            }
            let dll_name = dll_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "unknown.dll".into());
            if let Some(t) = task {
                t.update(
                    format!("Indexando evidências RE: {dll_name}"),
                    idx,
                    candidates.len().max(1),
                    0,
                    0,
                    format!("Analisando PE64/RTTI em {}", dll_path.display()),
                );
            }

            let sha256 = sha256_file(dll_path)?;
            let file_size = std::fs::metadata(dll_path).map(|m| m.len()).unwrap_or(0);
            let (pe, rtti) = index_pe64_msvc_rtti(dll_path)?;
            let now = Utc::now();

            let mut evidence_rows: Vec<ReEvidenceRecord> = Vec::new();
            let mut ghidra_status = if pe.packed_or_protected {
                limitations.push(format!(
                    "{dll_name} (SHA256 {}…, entropia {:.2}) está empacotada/protegida em disco ({}). Análise estática limitada ao cabeçalho PE; evidências internas não foram fabricadas.",
                    &sha256[..12],
                    pe.file_entropy,
                    pe.protection_reasons.join("; ")
                ));
                "SKIPPED_PACKED".to_string()
            } else {
                "INDEXED_PE_RTTI".to_string()
            };

            if !pe.packed_or_protected {
                total_rtti_classes += rtti.total_rtti_classes;
                if rtti.distinct_quest_ids > distinct_quest_ids {
                    distinct_quest_ids = rtti.distinct_quest_ids;
                }
                if rtti.distinct_instance_prefixes > distinct_instance_prefixes {
                    distinct_instance_prefixes = rtti.distinct_instance_prefixes;
                }
                collect_rtti_evidence_rows(
                    &rtti,
                    &sha256,
                    instance_cname_to_map_id,
                    &mut evidence_rows,
                );

                // Optional Ghidra Headless on fast unpacked DLLs (<= 1.5 MB) to keep budget bounded
                if run_ghidra_on_unpacked && file_size <= 1_500_000 {
                    let opts = GhidraRunOptions {
                        run_ghidra_headless: true,
                        force_reanalyze: false,
                        analysis_timeout_seconds: 180,
                        max_java_memory_mb: 4096,
                        skip_headless_if_packed: true,
                    };
                    match re_engine.analyze_binary(
                        "classic-50-eu",
                        dll_path,
                        &opts,
                        task,
                        cancel,
                    ) {
                        Ok(rep) => {
                            if rep.ghidra_executed {
                                ghidra_status = format!(
                                    "GHIDRA_OK ({} funcs, {} decomp)",
                                    rep.total_functions,
                                    rep.decompiled_functions.len()
                                );
                                ghidra_reports_ingested += 1;
                                ingest_ghidra_report_evidence(&rep, &mut evidence_rows);
                            }
                        }
                        Err(e) => {
                            ghidra_status = format!("GHIDRA_WARN ({e})");
                        }
                    }
                } else if !pe.packed_or_protected && file_size > 1_500_000 {
                    // Check if a cached Ghidra report already exists in SQLite
                    let opts = GhidraRunOptions {
                        run_ghidra_headless: false,
                        ..Default::default()
                    };
                    if let Ok(rep) =
                        re_engine.analyze_binary("classic-50-eu", dll_path, &opts, None, None)
                    {
                        if rep.cache_hit && rep.ghidra_executed {
                            ghidra_status = format!(
                                "GHIDRA_CACHED ({} funcs, {} decomp)",
                                rep.total_functions,
                                rep.decompiled_functions.len()
                            );
                            ghidra_reports_ingested += 1;
                            ingest_ghidra_report_evidence(&rep, &mut evidence_rows);
                        }
                    }
                }
            }

            if !evidence_rows.is_empty() {
                total_evidence_rows += self
                    .db
                    .replace_re_evidence_for_dll(&sha256, &evidence_rows)?;
            }

            let notes = if pe.packed_or_protected {
                pe.protection_reasons.join(" | ")
            } else if rtti.total_rtti_classes > 0 {
                format!(
                    "{} classes RTTI MSVC ({} quest classes em {} Quest IDs; {} instance classes em {} prefixos; {} vtables primárias resolvidas)",
                    rtti.total_rtti_classes,
                    rtti.total_quest_classes,
                    rtti.distinct_quest_ids,
                    rtti.total_instance_classes,
                    rtti.distinct_instance_prefixes,
                    rtti.primary_vtables_resolved
                )
            } else {
                format!(
                    "DLL PE64 desempacotada (entropia {:.2}, {} seções)",
                    pe.file_entropy,
                    pe.sections.len()
                )
            };

            let inv = ReDllInventoryRecord {
                sha256: sha256.clone(),
                dll_name: dll_name.clone(),
                dll_path: dll_path.display().to_string(),
                file_size,
                entropy: pe.file_entropy,
                packed: pe.packed_or_protected,
                rtti_class_count: rtti.total_rtti_classes,
                quest_class_count: rtti.total_quest_classes,
                instance_class_count: rtti.total_instance_classes,
                ghidra_status,
                notes,
                updated_at: now,
            };
            self.db.upsert_re_dll_inventory(&inv)?;
            dll_inventory.push(inv);
        }

        let unpacked_dlls = dll_inventory.iter().filter(|d| !d.packed).count();
        let packed_dlls = dll_inventory.iter().filter(|d| d.packed).count();

        self.logger.info(
            "RE_INDEX",
            format!(
                "Índice RE persistido: {} DLLs ({} desempacotadas, {} protegidas), {} classes RTTI, {} Quest IDs, {} prefixos de instância, {} evidências",
                dll_inventory.len(),
                unpacked_dlls,
                packed_dlls,
                total_rtti_classes,
                distinct_quest_ids,
                distinct_instance_prefixes,
                total_evidence_rows
            ),
        );

        Ok(ReverseEngineeringIndexReport {
            client_bin_dir: bin_dir.display().to_string(),
            dlls_inspected: dll_inventory.len(),
            unpacked_dlls,
            packed_dlls,
            total_rtti_classes,
            distinct_quest_ids_indexed: distinct_quest_ids,
            distinct_instance_prefixes_indexed: distinct_instance_prefixes,
            total_evidence_rows_persisted: total_evidence_rows,
            ghidra_reports_ingested,
            dll_inventory,
            limitations,
        })
    }
}

fn collect_rtti_evidence_rows(
    rtti: &RttiIndexSummary,
    dll_sha256: &str,
    instance_cname_to_map_id: &HashMap<String, u32>,
    out: &mut Vec<ReEvidenceRecord>,
) {
    let now = Utc::now();
    for (&qid, classes) in &rtti.quest_evidence {
        for c in classes {
            let role = if c.is_area_trigger {
                "AREA_TRIGGER"
            } else {
                c.npc_or_role.as_str()
            };
            let snippet = format!(
                "RTTI class={} | role={} | vtable={} | unique_methods=[{}]",
                c.full_symbol,
                role,
                c.vtable_va.as_deref().unwrap_or("unresolved"),
                c.unique_method_vas.join(", ")
            );
            out.push(ReEvidenceRecord {
                id: 0,
                entity_kind: "QUEST".into(),
                entity_id: qid as u64,
                dll_name: rtti.dll_name.clone(),
                dll_sha256: dll_sha256.to_string(),
                symbol_name: c.full_symbol.clone(),
                address: c
                    .vtable_va
                    .clone()
                    .unwrap_or_else(|| format!("rva:0x{:x}", c.type_desc_rva)),
                evidence_kind: "RTTI_CLASS".into(),
                certainty: if c.vtable_va.is_some() {
                    "DIRECT".into()
                } else {
                    "INDIRECT".into()
                },
                snippet,
                updated_at: now,
            });
        }
    }

    for (prefix, classes) in &rtti.instance_evidence {
        let lower_pref = prefix.to_ascii_lowercase();
        // Match prefix against world_maps cName -> map_id (exact or starts_with)
        let matched_map_ids: Vec<u32> = instance_cname_to_map_id
            .iter()
            .filter(|(cname, _)| {
                let lc = cname.to_ascii_lowercase();
                lc == lower_pref || lc.starts_with(&lower_pref) || lower_pref.starts_with(&lc)
            })
            .map(|(_, &mid)| mid)
            .collect();

        let targets: Vec<u64> = if matched_map_ids.is_empty() {
            vec![0] // indexed by symbol prefix even when map_id mapping is not yet resolved
        } else {
            matched_map_ids.into_iter().map(|m| m as u64).collect()
        };

        for &map_id in &targets {
            for c in classes.iter().take(40) {
                let snippet = format!(
                    "Instance prefix={} | role={} | class={} | vtable={} | unique_methods=[{}]",
                    prefix,
                    c.role_tag,
                    c.full_symbol,
                    c.vtable_va.as_deref().unwrap_or("unresolved"),
                    c.unique_method_vas.join(", ")
                );
                out.push(ReEvidenceRecord {
                    id: 0,
                    entity_kind: "INSTANCE".into(),
                    entity_id: map_id,
                    dll_name: rtti.dll_name.clone(),
                    dll_sha256: dll_sha256.to_string(),
                    symbol_name: c.full_symbol.clone(),
                    address: c
                        .vtable_va
                        .clone()
                        .unwrap_or_else(|| format!("rva:0x{:x}", c.type_desc_rva)),
                    evidence_kind: "RTTI_CLASS".into(),
                    certainty: if map_id > 0 && c.vtable_va.is_some() {
                        "DIRECT".into()
                    } else {
                        "INDIRECT".into()
                    },
                    snippet,
                    updated_at: now,
                });
            }
        }
    }
}

fn ingest_ghidra_report_evidence(rep: &ReverseEngineeringReport, out: &mut Vec<ReEvidenceRecord>) {
    let now = Utc::now();
    for decomp in &rep.decompiled_functions {
        let lower_name = decomp.name.to_ascii_lowercase();
        let kind = if lower_name.contains("quest") {
            "QUEST"
        } else if lower_name.contains("instance") || lower_name.contains("dungeon") {
            "INSTANCE"
        } else {
            "PROTOCOL"
        };
        let snippet = if decomp.c_pseudocode.len() > 600 {
            format!("{}…", &decomp.c_pseudocode[..600])
        } else {
            decomp.c_pseudocode.clone()
        };
        out.push(ReEvidenceRecord {
            id: 0,
            entity_kind: kind.into(),
            entity_id: 0,
            dll_name: rep.binary_name.clone(),
            dll_sha256: rep.binary_sha256.clone(),
            symbol_name: decomp.name.clone(),
            address: decomp.address.clone(),
            evidence_kind: "GHIDRA_PSEUDOCODE".into(),
            certainty: "DIRECT".into(),
            snippet,
            updated_at: now,
        });
    }
}
