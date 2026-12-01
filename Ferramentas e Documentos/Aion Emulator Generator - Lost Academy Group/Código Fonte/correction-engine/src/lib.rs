use chrono::{DateTime, Utc};
use eg_core::{
    AppLogger, EgError, EgResult, assert_not_protected_reference_path, ensure_within_root,
    sha256_bytes, sha256_file,
};
use eg_database::{CorrectionHistoryRecord, Database};
use eg_emulator_analyzer::parse_java_source;
use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use similar::{ChangeTag, TextDiff};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SplitDiffTag {
    Equal,
    Delete,
    Insert,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitDiffLine {
    pub tag: SplitDiffTag,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub text: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum DiffHunkKind {
    Line,
    Field,
    Method,
    Class,
    WholeFile,
}

impl DiffHunkKind {
    pub fn label_pt(&self) -> &'static str {
        match self {
            Self::Line => "Linha",
            Self::Field => "Campo / Atributo",
            Self::Method => "Método",
            Self::Class => "Classe / Import",
            Self::WholeFile => "Arquivo Novo",
        }
    }
}

/// Individually selectable diff hunk enabling granular Line / Field / Method / Class patching.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffHunk {
    pub hunk_id: String,
    pub kind: DiffHunkKind,
    pub label: String,
    /// 0-based start line index in original content lines.
    pub old_start: usize,
    pub old_lines: Vec<String>,
    pub new_lines: Vec<String>,
    pub line_ops: Vec<SplitDiffLine>,
    pub selected: bool,
    #[serde(default)]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub method_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionProposal {
    pub proposal_id: String,
    pub title: String,
    pub target_relative_path: String,
    pub file_existed: bool,
    pub original_sha256: Option<String>,
    pub original_content: String,
    pub proposed_content: String,
    pub diff_lines: Vec<SplitDiffLine>,
    #[serde(default)]
    pub hunks: Vec<DiffHunk>,
    pub added_lines: usize,
    pub removed_lines: usize,
    pub imports_added: Vec<String>,
    pub classes_added: Vec<String>,
    pub methods_added: Vec<String>,
    pub methods_modified: Vec<String>,
    pub dependencies_needed: Vec<String>,
    pub side_effects: Vec<String>,
    pub expected_result: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub tx_id: String,
    pub target_absolute_path: String,
    pub target_relative_path: String,
    pub file_existed: bool,
    pub original_sha256: Option<String>,
    #[serde(default)]
    pub post_apply_sha256: Option<String>,
    pub backup_file_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum BatchTxPhase {
    Prepared,
    Applying,
    Committed,
    RolledBack,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchFileManifestEntry {
    pub target_absolute_path: String,
    pub target_relative_path: String,
    pub file_existed: bool,
    pub original_sha256: Option<String>,
    pub post_apply_sha256: Option<String>,
    pub backup_file_name: Option<String>,
    pub selected_hunk_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchBackupManifest {
    pub batch_tx_id: String,
    pub title: String,
    pub phase: BatchTxPhase,
    pub files: Vec<BatchFileManifestEntry>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStepStatus {
    pub step_number: u8,
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionExecutionResult {
    pub tx_id: String,
    pub simulated: bool,
    pub applied: bool,
    pub backup_dir: String,
    pub steps: Vec<PipelineStepStatus>,
    pub summary: String,
    #[serde(default)]
    pub files_touched: Vec<String>,
}

pub struct CorrectionEngine {
    backups_root: PathBuf,
    db: Database,
    logger: AppLogger,
}

impl CorrectionEngine {
    pub fn new(backups_root: PathBuf, db: Database, logger: AppLogger) -> Self {
        Self {
            backups_root,
            db,
            logger,
        }
    }

    /// Generates a full reviewable correction proposal with side-by-side line diff,
    /// individually selectable granular `DiffHunk`s (Line/Field/Method/Class/WholeFile),
    /// structural impact analysis (imports/classes/methods), and side-effect notes.
    pub fn build_proposal(
        &self,
        emulator_root: &Path,
        target_relative_path: &str,
        title: impl Into<String>,
        proposed_content: String,
        dependencies_needed: Vec<String>,
        side_effects: Vec<String>,
        expected_result: impl Into<String>,
    ) -> EgResult<CorrectionProposal> {
        let safe_target = ensure_within_root(emulator_root, Path::new(target_relative_path))?;
        let file_existed = safe_target.is_file();
        let original_content = if file_existed {
            std::fs::read_to_string(&safe_target).map_err(|e| EgError::io(&safe_target, e))?
        } else {
            String::new()
        };
        let original_sha256 = if file_existed {
            Some(sha256_bytes(original_content.as_bytes()))
        } else {
            None
        };

        let (diff_lines, added_lines, removed_lines) =
            compute_split_diff(&original_content, &proposed_content);

        let mut imports_added = Vec::new();
        let mut classes_added = Vec::new();
        let mut methods_added = Vec::new();
        let mut methods_modified = Vec::new();
        let mut method_ranges: Vec<(String, usize, usize)> = Vec::new();

        if target_relative_path.to_ascii_lowercase().ends_with(".java") {
            let old_ast = if file_existed {
                parse_java_source(target_relative_path, &original_content).ok()
            } else {
                None
            };
            if let Ok(new_ast) = parse_java_source(target_relative_path, &proposed_content) {
                let old_imports: HashSet<&str> = old_ast
                    .as_ref()
                    .map(|a| a.imports.iter().map(String::as_str).collect())
                    .unwrap_or_default();
                for imp in &new_ast.imports {
                    if !old_imports.contains(imp.as_str()) {
                        imports_added.push(imp.clone());
                    }
                }
                let old_types: HashSet<&str> = old_ast
                    .as_ref()
                    .map(|a| a.types.iter().map(|t| t.name.as_str()).collect())
                    .unwrap_or_default();
                let old_methods: HashSet<String> = old_ast
                    .as_ref()
                    .map(|a| {
                        a.types
                            .iter()
                            .flat_map(|t| {
                                t.methods
                                    .iter()
                                    .map(move |m| format!("{}.{}", t.name, m.name))
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                if let Some(ref oa) = old_ast {
                    for ty in &oa.types {
                        for m in &ty.methods {
                            method_ranges.push((
                                format!("{}.{}", ty.name, m.name),
                                m.start_line,
                                m.end_line,
                            ));
                        }
                    }
                }

                for ty in &new_ast.types {
                    if !old_types.contains(ty.name.as_str()) {
                        classes_added.push(ty.name.clone());
                    }
                    for m in &ty.methods {
                        let key = format!("{}.{}", ty.name, m.name);
                        if !old_methods.contains(&key) {
                            methods_added.push(key);
                        } else if added_lines > 0 || removed_lines > 0 {
                            methods_modified.push(key);
                        }
                    }
                }
            }
        }

        let hunks = build_granular_hunks(
            &original_content,
            &proposed_content,
            file_existed,
            target_relative_path,
            &method_ranges,
        );

        Ok(CorrectionProposal {
            proposal_id: format!("prop-{}", Uuid::new_v4().simple()),
            title: title.into(),
            target_relative_path: target_relative_path.replace('\\', "/"),
            file_existed,
            original_sha256,
            original_content,
            proposed_content,
            diff_lines,
            hunks,
            added_lines,
            removed_lines,
            imports_added,
            classes_added,
            methods_added,
            methods_modified,
            dependencies_needed,
            side_effects,
            expected_result: expected_result.into(),
        })
    }

    /// Executes a single-file correction (respecting selected granular `hunks` if any are present).
    pub fn execute_correction(
        &self,
        emulator_root: &Path,
        proposal: &CorrectionProposal,
        simulation_mode: bool,
        run_compile_check: bool,
    ) -> EgResult<CorrectionExecutionResult> {
        self.execute_batch_correction(
            emulator_root,
            &proposal.title,
            std::slice::from_ref(proposal),
            simulation_mode,
            run_compile_check,
        )
    }

    /// Executes a **multi-file atomic 2-phase write-ahead batch correction** with granular hunk selection:
    /// 1. Validates every target path (`ensure_within_root`), SHA-256 staleness, selected hunks composition,
    ///    and Java 25 AST / XML structural integrity BEFORE writing any file.
    /// 2. Copies every original file to `backups/<batch_tx_id>/` and persists `manifest.json` (`Prepared`).
    /// 3. In simulation mode, stops cleanly leaving the workspace 100% untouched.
    /// 4. Writes every file via same-directory sibling temp file + atomic `rename`; records `post_apply_sha256`.
    /// 5. On ANY mid-batch error or failed Maven `test-compile`, automatically rolls back ALL files in the batch!
    pub fn execute_batch_correction(
        &self,
        emulator_root: &Path,
        batch_title: &str,
        proposals: &[CorrectionProposal],
        simulation_mode: bool,
        run_compile_check: bool,
    ) -> EgResult<CorrectionExecutionResult> {
        if proposals.is_empty() {
            return Err(EgError::Correction(
                "Nenhuma proposta fornecida para o lote de correção.".into(),
            ));
        }

        let tx_id = format!("tx-{}", Uuid::new_v4().simple());
        let backup_dir = self.backups_root.join(&tx_id);
        std::fs::create_dir_all(&backup_dir).map_err(|e| EgError::io(&backup_dir, e))?;

        let mut steps = Vec::new();

        struct PreparedTarget {
            target_abs: PathBuf,
            rel_path: String,
            file_existed: bool,
            original_sha256: Option<String>,
            final_content: String,
            final_sha256: String,
            backup_file_name: Option<String>,
            selected_hunk_ids: Vec<String>,
        }

        let mut prepared: Vec<PreparedTarget> = Vec::with_capacity(proposals.len());
        let mut seen_targets: HashSet<PathBuf> = HashSet::new();

        // Phase 1: Validate every file, compose granular selected hunks, back up originals, validate AST/XML
        for (idx, proposal) in proposals.iter().enumerate() {
            let target_abs =
                ensure_within_root(emulator_root, Path::new(&proposal.target_relative_path))?;
            if !simulation_mode {
                assert_not_protected_reference_path(emulator_root)?;
                assert_not_protected_reference_path(&target_abs)?;
            }
            if !seen_targets.insert(target_abs.clone()) {
                return Err(EgError::Correction(format!(
                    "Arquivo alvo duplicado no mesmo lote atômico: '{}'",
                    proposal.target_relative_path
                )));
            }

            let current_exists = target_abs.is_file();
            let current_sha = if current_exists {
                Some(sha256_file(&target_abs)?)
            } else {
                None
            };

            // Staleness guard
            if proposal.file_existed != current_exists || proposal.original_sha256 != current_sha {
                return Err(EgError::Correction(format!(
                    "Contexto divergente em '{}': arquivo alvo foi modificado externamente após o preview.",
                    proposal.target_relative_path
                )));
            }

            // Compose final content from selected granular hunks (or whole proposed content when no hunks)
            let (final_content, selected_hunk_ids) = if !proposal.hunks.is_empty() {
                let ids: Vec<String> = proposal
                    .hunks
                    .iter()
                    .filter(|h| h.selected)
                    .map(|h| h.hunk_id.clone())
                    .collect();
                let composed = if !proposal.file_existed
                    && proposal.hunks.len() == 1
                    && proposal.hunks[0].kind == DiffHunkKind::WholeFile
                    && proposal.hunks[0].selected
                {
                    proposal.proposed_content.clone()
                } else {
                    compose_selected_content(&proposal.original_content, &proposal.hunks)?
                };
                (composed, ids)
            } else {
                (proposal.proposed_content.clone(), vec!["whole-file".into()])
            };

            // Structural AST / XML validation BEFORE touching disk
            if let Err(err_msg) =
                validate_staged_content(&proposal.target_relative_path, &final_content)
            {
                return Err(EgError::Correction(format!(
                    "Validação estrutural rejeitou '{}': {err_msg}",
                    proposal.target_relative_path
                )));
            }

            // Backup original file
            let backup_file_name = if current_exists {
                let fname = format!("file_{idx:03}.bak");
                std::fs::copy(&target_abs, backup_dir.join(&fname))
                    .map_err(|e| EgError::io(&target_abs, e))?;
                Some(fname)
            } else {
                None
            };

            // Stage preview file in backup_dir
            let stage_path = backup_dir.join(format!("staged_{idx:03}.tmp"));
            std::fs::write(&stage_path, final_content.as_bytes())
                .map_err(|e| EgError::io(&stage_path, e))?;
            let final_sha256 = sha256_bytes(final_content.as_bytes());
            let disk_sha = sha256_file(&stage_path)?;
            if disk_sha != final_sha256 {
                return Err(EgError::Correction(format!(
                    "Falha de integridade SHA-256 no staging de '{}'",
                    proposal.target_relative_path
                )));
            }

            prepared.push(PreparedTarget {
                target_abs,
                rel_path: proposal.target_relative_path.clone(),
                file_existed: current_exists,
                original_sha256: current_sha,
                final_content,
                final_sha256,
                backup_file_name,
                selected_hunk_ids,
            });
        }

        let mut manifest = BatchBackupManifest {
            batch_tx_id: tx_id.clone(),
            title: batch_title.to_string(),
            phase: BatchTxPhase::Prepared,
            files: prepared
                .iter()
                .map(|p| BatchFileManifestEntry {
                    target_absolute_path: p.target_abs.display().to_string(),
                    target_relative_path: p.rel_path.clone(),
                    file_existed: p.file_existed,
                    original_sha256: p.original_sha256.clone(),
                    post_apply_sha256: None,
                    backup_file_name: p.backup_file_name.clone(),
                    selected_hunk_ids: p.selected_hunk_ids.clone(),
                })
                .collect(),
            created_at: Utc::now(),
        };
        write_batch_manifest(&backup_dir, &manifest)?;

        steps.push(PipelineStepStatus {
            step_number: 1,
            name: "Backup & Manifesto Write-Ahead".into(),
            ok: true,
            detail: format!(
                "{} arquivo(s) salvos em {} (fase Prepared)",
                prepared.len(),
                backup_dir.display()
            ),
        });
        steps.push(PipelineStepStatus {
            step_number: 2,
            name: "Validação de Contexto, Hunks & AST/XML".into(),
            ok: true,
            detail: format!(
                "SHA-256 original, seleção granular e sintaxe Java 25 / XML aprovados para {} arquivo(s).",
                prepared.len()
            ),
        });

        let files_touched: Vec<String> = prepared.iter().map(|p| p.rel_path.clone()).collect();
        let total_hunks: usize = prepared.iter().map(|p| p.selected_hunk_ids.len()).sum();

        let applied = if simulation_mode {
            steps.push(PipelineStepStatus {
                step_number: 3,
                name: "Simulação (Dry-Run)".into(),
                ok: true,
                detail: format!(
                    "Dry-run concluído para {} arquivo(s) ({} hunk(s)): projeto original 100% intacto.",
                    prepared.len(),
                    total_hunks
                ),
            });
            false
        } else {
            // Phase 2: Atomic per-file same-dir temp swap with mid-batch auto-rollback on error
            manifest.phase = BatchTxPhase::Applying;
            write_batch_manifest(&backup_dir, &manifest)?;

            let mut applied_count = 0usize;
            for (idx, p) in prepared.iter().enumerate() {
                let write_res: EgResult<()> = (|| {
                    if let Some(parent) = p.target_abs.parent() {
                        std::fs::create_dir_all(parent).map_err(|e| EgError::io(parent, e))?;
                    }
                    let file_name = p
                        .target_abs
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "target".into());
                    let sibling_tmp = p.target_abs.with_file_name(format!(
                        ".{file_name}.egtmp_{}_{idx:03}",
                        &tx_id[..8]
                    ));
                    std::fs::write(&sibling_tmp, p.final_content.as_bytes())
                        .map_err(|e| EgError::io(&sibling_tmp, e))?;
                    std::fs::rename(&sibling_tmp, &p.target_abs).map_err(|e| {
                        let _ = std::fs::remove_file(&sibling_tmp);
                        EgError::io(&p.target_abs, e)
                    })?;
                    Ok(())
                })();

                if let Err(err) = write_res {
                    // Roll back every file already written in this batch!
                    let _ = restore_batch_entries(
                        &manifest.files[..applied_count],
                        &backup_dir,
                        true,
                    );
                    manifest.phase = BatchTxPhase::RolledBack;
                    let _ = write_batch_manifest(&backup_dir, &manifest);
                    return Err(EgError::Correction(format!(
                        "Erro ao gravar '{}' (lote revertido atomicamente): {err}",
                        p.rel_path
                    )));
                }
                manifest.files[idx].post_apply_sha256 = Some(p.final_sha256.clone());
                applied_count += 1;
            }

            // Optional Maven Java 25 compile verification — auto-rollbacks entire batch if compile fails!
            if run_compile_check && emulator_root.join("pom.xml").is_file() {
                let build = eg_integrations::run_maven_goal(emulator_root, &["test-compile"]);
                match build {
                    Ok(res) if res.success => {
                        steps.push(PipelineStepStatus {
                            step_number: 3,
                            name: "Compilação Maven Java 25".into(),
                            ok: true,
                            detail: format!("Compilação aprovada em {} ms", res.duration_ms),
                        });
                    }
                    Ok(res) => {
                        let _ = restore_batch_entries(&manifest.files, &backup_dir, true);
                        manifest.phase = BatchTxPhase::RolledBack;
                        let _ = write_batch_manifest(&backup_dir, &manifest);
                        return Err(EgError::Correction(format!(
                            "Compilação Maven falhou após aplicação; lote inteiro revertido automaticamente. Erros: {}",
                            res.compiler_errors.join(" | ")
                        )));
                    }
                    Err(e) => {
                        let _ = restore_batch_entries(&manifest.files, &backup_dir, true);
                        manifest.phase = BatchTxPhase::RolledBack;
                        let _ = write_batch_manifest(&backup_dir, &manifest);
                        return Err(EgError::Correction(format!(
                            "Erro executando Maven; lote revertido automaticamente: {e}"
                        )));
                    }
                }
            }

            manifest.phase = BatchTxPhase::Committed;
            write_batch_manifest(&backup_dir, &manifest)?;
            steps.push(PipelineStepStatus {
                step_number: 4,
                name: "Aplicação Atômica Concluída".into(),
                ok: true,
                detail: format!(
                    "{} arquivo(s) atualizados ({} hunk(s) aplicados, SHA-256 pós-aplicação registrado).",
                    prepared.len(),
                    total_hunks
                ),
            });
            true
        };

        let summary = format!(
            "{} ({} arquivo(s), {} hunk(s), simulado={})",
            batch_title,
            prepared.len(),
            total_hunks,
            simulation_mode
        );
        self.db.record_correction(&CorrectionHistoryRecord {
            tx_id: tx_id.clone(),
            target_path: files_touched.join("; "),
            backup_path: backup_dir.display().to_string(),
            action: batch_title.to_string(),
            simulated: simulation_mode,
            rolled_back: false,
            status: if simulation_mode {
                "SIMULATED".into()
            } else {
                "APPLIED".into()
            },
            summary: summary.clone(),
            created_at: Utc::now(),
        })?;
        let _ = self.db.record_operation(
            "CORRECTION",
            batch_title,
            if simulation_mode { "DRY_RUN" } else { "APPLIED" },
            &summary,
        );
        self.logger.info("CORRECTION", &summary);

        Ok(CorrectionExecutionResult {
            tx_id,
            simulated: simulation_mode,
            applied,
            backup_dir: backup_dir.display().to_string(),
            steps,
            summary,
            files_touched,
        })
    }

    /// Performs safe transactional rollback (supporting both v2 multi-file `BatchBackupManifest`
    /// and legacy single-file `BackupManifest`), verifying `post_apply_sha256` before restoring so
    /// manual edits made after the patch are never silently overwritten!
    pub fn rollback(&self, tx_id: &str) -> EgResult<String> {
        self.rollback_with_options(tx_id, false)
    }

    pub fn rollback_with_options(&self, tx_id: &str, force_overwrite: bool) -> EgResult<String> {
        let backup_dir = self.backups_root.join(tx_id);
        let manifest_path = backup_dir.join("manifest.json");
        if !manifest_path.is_file() {
            return Err(EgError::Correction(format!(
                "Manifesto de backup não encontrado para transação '{tx_id}'"
            )));
        }
        let raw = std::fs::read_to_string(&manifest_path)
            .map_err(|e| EgError::io(&manifest_path, e))?;

        if let Ok(mut batch) = serde_json::from_str::<BatchBackupManifest>(&raw) {
            for f in &batch.files {
                assert_not_protected_reference_path(Path::new(&f.target_absolute_path))?;
            }
            restore_batch_entries(&batch.files, &backup_dir, force_overwrite)?;
            batch.phase = BatchTxPhase::RolledBack;
            write_batch_manifest(&backup_dir, &batch)?;

            let targets: Vec<String> = batch
                .files
                .iter()
                .map(|f| f.target_relative_path.clone())
                .collect();
            self.db.record_correction(&CorrectionHistoryRecord {
                tx_id: tx_id.to_string(),
                target_path: targets.join("; "),
                backup_path: backup_dir.display().to_string(),
                action: "ROLLBACK".into(),
                simulated: false,
                rolled_back: true,
                status: "ROLLED_BACK".into(),
                summary: format!("Rollback atômico restaurado para {} arquivo(s)", batch.files.len()),
                created_at: Utc::now(),
            })?;
            let _ = self.db.record_operation(
                "CORRECTION",
                "ROLLBACK",
                "OK",
                &format!(
                    "Transação {tx_id} ({} arquivo(s)) revertida com integridade SHA-256 confirmada",
                    batch.files.len()
                ),
            );
            self.logger
                .info("CORRECTION", format!("Rollback concluído para transação {tx_id}"));
            return Ok(format!(
                "Rollback da transação {tx_id} ({} arquivo(s)) concluído com SHA-256 verificado.",
                batch.files.len()
            ));
        }

        // Legacy single-file manifest fallback
        let manifest: BackupManifest = serde_json::from_str(&raw)?;
        let entry = BatchFileManifestEntry {
            target_absolute_path: manifest.target_absolute_path.clone(),
            target_relative_path: manifest.target_relative_path.clone(),
            file_existed: manifest.file_existed,
            original_sha256: manifest.original_sha256.clone(),
            post_apply_sha256: manifest.post_apply_sha256.clone(),
            backup_file_name: manifest.backup_file_name.clone(),
            selected_hunk_ids: vec![],
        };
        restore_batch_entries(&[entry], &backup_dir, force_overwrite)?;
        self.db.record_correction(&CorrectionHistoryRecord {
            tx_id: tx_id.to_string(),
            target_path: manifest.target_absolute_path.clone(),
            backup_path: backup_dir.display().to_string(),
            action: "ROLLBACK".into(),
            simulated: false,
            rolled_back: true,
            status: "ROLLED_BACK".into(),
            summary: format!("Rollback restaurado para {}", manifest.target_relative_path),
            created_at: Utc::now(),
        })?;
        Ok(format!(
            "Rollback da transação {tx_id} concluído com sucesso."
        ))
    }
}

fn write_batch_manifest(backup_dir: &Path, manifest: &BatchBackupManifest) -> EgResult<()> {
    let p = backup_dir.join("manifest.json");
    let tmp = backup_dir.join("manifest.json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(manifest)?)
        .map_err(|e| EgError::io(&tmp, e))?;
    std::fs::rename(&tmp, &p).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        EgError::io(&p, e)
    })?;
    Ok(())
}

fn restore_batch_entries(
    entries: &[BatchFileManifestEntry],
    backup_dir: &Path,
    force_overwrite: bool,
) -> EgResult<()> {
    // 1. Pre-check EVERY entry for external post-apply edits before restoring anything!
    if !force_overwrite {
        for entry in entries {
            let target = PathBuf::from(&entry.target_absolute_path);
            if let Some(ref expected_post) = entry.post_apply_sha256 {
                if !target.is_file() {
                    return Err(EgError::Correction(format!(
                        "Rollback bloqueado por segurança: '{}' foi removido externamente após a aplicação.",
                        entry.target_relative_path
                    )));
                }
                let current_sha = sha256_file(&target)?;
                if &current_sha != expected_post {
                    return Err(EgError::Correction(format!(
                        "Rollback bloqueado por segurança: '{}' foi editado manualmente após a aplicação (SHA-256 divergente).",
                        entry.target_relative_path
                    )));
                }
            }
        }
    }

    // 2. Restore each entry via same-dir temp swap and verify original SHA-256
    for (idx, entry) in entries.iter().enumerate() {
        let target = PathBuf::from(&entry.target_absolute_path);
        if entry.file_existed {
            let bak_name = entry.backup_file_name.as_deref().unwrap_or("original.bak");
            let bak_path = backup_dir.join(bak_name);
            let file_name = target
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "restore".into());
            let sibling_tmp = target.with_file_name(format!(".{file_name}.egrollback_{idx:03}"));
            std::fs::copy(&bak_path, &sibling_tmp).map_err(|e| EgError::io(&sibling_tmp, e))?;
            std::fs::rename(&sibling_tmp, &target).map_err(|e| {
                let _ = std::fs::remove_file(&sibling_tmp);
                EgError::io(&target, e)
            })?;
            if let Some(ref expected) = entry.original_sha256 {
                let restored_sha = sha256_file(&target)?;
                if &restored_sha != expected {
                    return Err(EgError::Correction(format!(
                        "SHA-256 após rollback de '{}' divergiu do backup original!",
                        entry.target_relative_path
                    )));
                }
            }
        } else if target.exists() {
            std::fs::remove_file(&target).map_err(|e| EgError::io(&target, e))?;
        }
    }
    Ok(())
}

/// Composes final file content from `original` applying ONLY the selected `DiffHunk`s,
/// preserving exact UTF-8 BOM, CRLF/LF line endings, and trailing newline semantics.
pub fn compose_selected_content(original: &str, hunks: &[DiffHunk]) -> EgResult<String> {
    let selected_ids: HashSet<&str> = hunks
        .iter()
        .filter(|h| h.selected)
        .map(|h| h.hunk_id.as_str())
        .collect();

    if selected_ids.is_empty() {
        return Err(EgError::Correction(
            "Nenhum bloco (hunk) foi selecionado para aplicação.".into(),
        ));
    }

    // Validate dependency closure
    let id_to_label: HashMap<&str, &str> = hunks
        .iter()
        .map(|h| (h.hunk_id.as_str(), h.label.as_str()))
        .collect();
    for h in hunks.iter().filter(|h| h.selected) {
        for dep in &h.depends_on {
            if !selected_ids.contains(dep.as_str()) {
                let dep_lbl = id_to_label.get(dep.as_str()).copied().unwrap_or(dep.as_str());
                return Err(EgError::Correction(format!(
                    "O bloco selecionado '{}' depende de '{}' ({}), que está desmarcado.",
                    h.label, dep_lbl, dep
                )));
            }
        }
    }

    // Detect BOM, CRLF/LF, and trailing newline
    let has_bom = original.starts_with('\u{FEFF}');
    let body = original.strip_prefix('\u{FEFF}').unwrap_or(original);
    let eol = if body.contains("\r\n") { "\r\n" } else { "\n" };
    let had_trailing_nl = body.ends_with('\n');

    let mut lines: Vec<String> = if body.is_empty() {
        Vec::new()
    } else {
        body.lines().map(|l| l.to_string()).collect()
    };

    let mut chosen: Vec<&DiffHunk> = hunks.iter().filter(|h| h.selected).collect();
    chosen.sort_by_key(|h| h.old_start);

    // Reject overlapping ranges and verify exact context matches
    let mut prev_end = 0usize;
    for (idx, h) in chosen.iter().enumerate() {
        if idx > 0 && h.old_start < prev_end {
            return Err(EgError::Correction(format!(
                "Blocos selecionados sobrepostos próximo à linha {}.",
                h.old_start + 1
            )));
        }
        let end = h.old_start + h.old_lines.len();
        if end > lines.len() {
            return Err(EgError::Correction(format!(
                "Bloco '{}' (linhas {}..{}) excede o tamanho atual do arquivo ({} linhas).",
                h.label,
                h.old_start + 1,
                end,
                lines.len()
            )));
        }
        if lines[h.old_start..end] != h.old_lines[..] {
            return Err(EgError::Correction(format!(
                "Bloco '{}' não corresponde exatamente às linhas originais na posição {}.",
                h.label,
                h.old_start + 1
            )));
        }
        prev_end = end;
    }

    // Apply bottom-to-top (descending old_start) so earlier indices stay exact!
    for h in chosen.into_iter().rev() {
        let end = h.old_start + h.old_lines.len();
        lines.splice(h.old_start..end, h.new_lines.iter().cloned());
    }

    let mut out = String::new();
    if has_bom {
        out.push('\u{FEFF}');
    }
    out.push_str(&lines.join(eol));
    if (had_trailing_nl || body.is_empty()) && !lines.is_empty() {
        out.push_str(eol);
    }
    Ok(out)
}

fn build_granular_hunks(
    old: &str,
    new: &str,
    file_existed: bool,
    target_rel_path: &str,
    method_ranges: &[(String, usize, usize)],
) -> Vec<DiffHunk> {
    if !file_existed {
        let new_body = new.strip_prefix('\u{FEFF}').unwrap_or(new);
        let new_lines: Vec<String> = new_body.lines().map(|l| l.to_string()).collect();
        let line_ops: Vec<SplitDiffLine> = new_lines
            .iter()
            .enumerate()
            .map(|(i, l)| SplitDiffLine {
                tag: SplitDiffTag::Insert,
                old_line: None,
                new_line: Some(i + 1),
                text: l.clone(),
            })
            .collect();
        return vec![DiffHunk {
            hunk_id: "hunk-001".into(),
            kind: DiffHunkKind::WholeFile,
            label: format!("Criar arquivo completo ({} linhas)", new_lines.len()),
            old_start: 0,
            old_lines: vec![],
            new_lines,
            line_ops,
            selected: true,
            depends_on: vec![],
            method_name: None,
        }];
    }

    let old_body = old.strip_prefix('\u{FEFF}').unwrap_or(old);
    let new_body = new.strip_prefix('\u{FEFF}').unwrap_or(new);
    let old_vec: Vec<String> = old_body.lines().map(|l| l.to_string()).collect();
    let new_vec: Vec<String> = new_body.lines().map(|l| l.to_string()).collect();
    let old_refs: Vec<&str> = old_vec.iter().map(String::as_str).collect();
    let new_refs: Vec<&str> = new_vec.iter().map(String::as_str).collect();

    let diff = TextDiff::from_slices(&old_refs, &new_refs);
    let mut hunks = Vec::new();
    let mut import_hunk_ids: Vec<String> = Vec::new();
    let is_xml = target_rel_path.to_ascii_lowercase().ends_with(".xml");

    for (h_idx, group) in diff.grouped_ops(0).into_iter().enumerate() {
        if group.is_empty() {
            continue;
        }
        let first_old = group.first().map(|op| op.old_range().start).unwrap_or(0);
        let last_old = group.last().map(|op| op.old_range().end).unwrap_or(first_old);
        let first_new = group.first().map(|op| op.new_range().start).unwrap_or(0);
        let last_new = group.last().map(|op| op.new_range().end).unwrap_or(first_new);

        let old_lines = old_vec[first_old..last_old].to_vec();
        let new_lines = new_vec[first_new..last_new].to_vec();
        let mut line_ops = Vec::new();
        for op in &group {
            for change in diff.iter_changes(op) {
                let tag = match change.tag() {
                    ChangeTag::Equal => SplitDiffTag::Equal,
                    ChangeTag::Delete => SplitDiffTag::Delete,
                    ChangeTag::Insert => SplitDiffTag::Insert,
                };
                line_ops.push(SplitDiffLine {
                    tag,
                    old_line: change.old_index().map(|i| i + 1),
                    new_line: change.new_index().map(|i| i + 1),
                    text: change.value().to_string(),
                });
            }
        }

        let hunk_id = format!("hunk-{:03}", h_idx + 1);
        let line_1based = first_old + 1;
        let is_import_hunk = new_lines
            .iter()
            .chain(old_lines.iter())
            .any(|l| l.trim_start().starts_with("import "));

        let method_hit = method_ranges
            .iter()
            .find(|(_, s, e)| line_1based >= *s && line_1based <= *e)
            .map(|(name, _, _)| name.clone());

        let (kind, label) = if is_import_hunk {
            import_hunk_ids.push(hunk_id.clone());
            (
                DiffHunkKind::Class,
                format!("Import / Declaração (L{line_1based})"),
            )
        } else if let Some(ref mname) = method_hit {
            (
                DiffHunkKind::Method,
                format!("Método {mname} (L{line_1based})"),
            )
        } else if is_xml || new_lines.iter().any(|l| l.contains("z=\"") || l.contains("addPacket")) {
            (
                DiffHunkKind::Field,
                format!(
                    "Campo / Registro (L{}, -{} / +{})",
                    line_1based,
                    old_lines.len(),
                    new_lines.len()
                ),
            )
        } else if old_lines.len() <= 2 && new_lines.len() <= 2 {
            (DiffHunkKind::Line, format!("Linha L{line_1based}"))
        } else {
            (
                DiffHunkKind::Class,
                format!("Bloco L{}..L{}", line_1based, last_old.max(line_1based)),
            )
        };

        hunks.push(DiffHunk {
            hunk_id,
            kind,
            label,
            old_start: first_old,
            old_lines,
            new_lines,
            line_ops,
            selected: true,
            depends_on: Vec::new(),
            method_name: method_hit,
        });
    }

    // If a Java proposal added imports, link method hunks to depend on the added import hunks
    // only when the method references an imported simple class name.
    if !import_hunk_ids.is_empty() {
        let mut import_simple_names: Vec<(String, String)> = Vec::new();
        for h in &hunks {
            if import_hunk_ids.contains(&h.hunk_id) {
                for l in &h.new_lines {
                    let t = l.trim();
                    if let Some(rest) = t.strip_prefix("import ") {
                        let fqn = rest.trim_end_matches(';').trim();
                        if let Some(simple) = fqn.rsplit('.').next() {
                            if simple != "*" {
                                import_simple_names.push((h.hunk_id.clone(), simple.to_string()));
                            }
                        }
                    }
                }
            }
        }
        for h in &mut hunks {
            if import_hunk_ids.contains(&h.hunk_id) {
                continue;
            }
            let joined = h.new_lines.join("\n");
            for (imp_id, simple) in &import_simple_names {
                if joined.contains(simple.as_str()) && !h.depends_on.contains(imp_id) {
                    h.depends_on.push(imp_id.clone());
                }
            }
        }
    }

    hunks
}

pub fn compute_split_diff(old: &str, new: &str) -> (Vec<SplitDiffLine>, usize, usize) {
    let diff = TextDiff::from_lines(old, new);
    let mut lines = Vec::new();
    let mut added = 0usize;
    let mut removed = 0usize;
    let mut old_ln = 1usize;
    let mut new_ln = 1usize;

    for change in diff.iter_all_changes() {
        let text = change
            .to_string_lossy()
            .trim_end_matches(['\r', '\n'])
            .to_string();
        match change.tag() {
            ChangeTag::Equal => {
                lines.push(SplitDiffLine {
                    tag: SplitDiffTag::Equal,
                    old_line: Some(old_ln),
                    new_line: Some(new_ln),
                    text,
                });
                old_ln += 1;
                new_ln += 1;
            }
            ChangeTag::Delete => {
                removed += 1;
                lines.push(SplitDiffLine {
                    tag: SplitDiffTag::Delete,
                    old_line: Some(old_ln),
                    new_line: None,
                    text,
                });
                old_ln += 1;
            }
            ChangeTag::Insert => {
                added += 1;
                lines.push(SplitDiffLine {
                    tag: SplitDiffTag::Insert,
                    old_line: None,
                    new_line: Some(new_ln),
                    text,
                });
                new_ln += 1;
            }
        }
    }
    (lines, added, removed)
}

fn validate_staged_content(rel_path: &str, content: &str) -> Result<(), String> {
    let lower = rel_path.to_ascii_lowercase();
    if lower.ends_with(".java") {
        let ast = parse_java_source(rel_path, content).map_err(|e| e.to_string())?;
        if ast.syntax_error_count > 0 {
            return Err(format!(
                "Código Java proposto contém {} erro(s) sintático(s) detectado(s) pelo tree-sitter-java",
                ast.syntax_error_count
            ));
        }
    } else if lower.ends_with(".xml") {
        let mut reader = Reader::from_str(content);
        let mut buf = Vec::new();
        let mut depth = 0i32;
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(_)) => depth += 1,
                Ok(Event::End(_)) => {
                    depth -= 1;
                    if depth < 0 {
                        return Err("Tag de fechamento XML desbalanceada".into());
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => return Err(format!("XML malformado: {e}")),
                _ => {}
            }
            buf.clear();
        }
        if depth != 0 {
            return Err("XML proposto possui tags não fechadas".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn transactional_dry_run_apply_and_exact_rollback() {
        let dir = tempdir().unwrap();
        let emu_root = dir.path().join("emu");
        std::fs::create_dir_all(&emu_root).unwrap();
        let target = emu_root.join("Sample.java");
        let original = "package demo;\npublic class Sample {\n    int opcode = 8;\n}\n";
        std::fs::write(&target, original).unwrap();

        let db = Database::open(&dir.path().join("db.sqlite")).unwrap();
        let logger = AppLogger::new(None, 50);
        let engine = CorrectionEngine::new(dir.path().join("backups"), db, logger);

        let proposed = "package demo;\npublic class Sample {\n    int opcode = 24;\n}\n";
        let prop = engine
            .build_proposal(
                &emu_root,
                "Sample.java",
                "Corrigir opcode",
                proposed.to_string(),
                vec![],
                vec!["Altera mapeamento do pacote".into()],
                "Opcode 24 aplicado",
            )
            .unwrap();
        assert_eq!(prop.added_lines, 1);
        assert_eq!(prop.removed_lines, 1);
        assert_eq!(prop.hunks.len(), 1);

        // 1. Dry-run MUST NOT touch original file!
        let sim = engine
            .execute_correction(&emu_root, &prop, true, false)
            .unwrap();
        assert!(sim.simulated);
        assert!(!sim.applied);
        assert_eq!(std::fs::read_to_string(&target).unwrap(), original);

        // 2. Real apply modifies target atomically and saves backup
        let applied = engine
            .execute_correction(&emu_root, &prop, false, false)
            .unwrap();
        assert!(applied.applied);
        assert_eq!(std::fs::read_to_string(&target).unwrap(), proposed);

        // 3. Rollback restores exact original content & SHA-256
        engine.rollback(&applied.tx_id).unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), original);
    }

    #[test]
    fn granular_hunk_selection_preserves_crlf_bom_and_multi_file_atomic_rollback() {
        let dir = tempdir().unwrap();
        let emu_root = dir.path().join("emu");
        std::fs::create_dir_all(&emu_root).unwrap();

        // File 1 with UTF-8 BOM + CRLF + two independent methods (two hunks!)
        let f1_orig = "\u{FEFF}package demo;\r\npublic class Multi {\r\n    void a() {\r\n        int x = 1;\r\n    }\r\n    void b() {\r\n        int y = 2;\r\n    }\r\n}\r\n";
        let f1_prop = "\u{FEFF}package demo;\r\npublic class Multi {\r\n    void a() {\r\n        int x = 100;\r\n    }\r\n    void b() {\r\n        int y = 200;\r\n    }\r\n}\r\n";
        std::fs::write(emu_root.join("Multi.java"), f1_orig).unwrap();

        // File 2 XML spawn Z update
        let f2_orig = "<spawns>\n    <spot x=\"10.0\" y=\"20.0\" z=\"50.000\" h=\"0\"/>\n</spawns>\n";
        let f2_prop = "<spawns>\n    <spot x=\"10.0\" y=\"20.0\" z=\"102.500\" h=\"0\"/>\n</spawns>\n";
        std::fs::write(emu_root.join("spawns.xml"), f2_orig).unwrap();

        let db = Database::open(&dir.path().join("db.sqlite")).unwrap();
        let engine = CorrectionEngine::new(dir.path().join("backups"), db, AppLogger::new(None, 20));

        let mut p1 = engine
            .build_proposal(&emu_root, "Multi.java", "Patch Multi", f1_prop.into(), vec![], vec![], "ok")
            .unwrap();
        assert_eq!(p1.hunks.len(), 2);
        // Deselect hunk 2 -> apply ONLY method a()!
        p1.hunks[1].selected = false;

        let p2 = engine
            .build_proposal(&emu_root, "spawns.xml", "Patch Spawn Z", f2_prop.into(), vec![], vec![], "ok")
            .unwrap();

        let res = engine
            .execute_batch_correction(&emu_root, "Lote Granular 2 arquivos", &[p1, p2], false, false)
            .unwrap();
        assert!(res.applied);
        assert_eq!(res.files_touched.len(), 2);

        let f1_after = std::fs::read_to_string(emu_root.join("Multi.java")).unwrap();
        assert!(f1_after.starts_with('\u{FEFF}'));
        assert!(f1_after.contains("\r\n"));
        assert!(f1_after.contains("int x = 100;"), "selected hunk 1 must apply");
        assert!(f1_after.contains("int y = 2;"), "unselected hunk 2 must remain original");

        let f2_after = std::fs::read_to_string(emu_root.join("spawns.xml")).unwrap();
        assert!(f2_after.contains("z=\"102.500\""));

        // External edit guard: editing f2 manually blocks non-forced rollback!
        std::fs::write(emu_root.join("spawns.xml"), "<spawns><!-- manual edit --></spawns>\n").unwrap();
        assert!(engine.rollback(&res.tx_id).is_err());

        // Forced rollback restores BOTH files to exact byte-for-byte original (including BOM + CRLF)!
        engine.rollback_with_options(&res.tx_id, true).unwrap();
        assert_eq!(std::fs::read_to_string(emu_root.join("Multi.java")).unwrap(), f1_orig);
        assert_eq!(std::fs::read_to_string(emu_root.join("spawns.xml")).unwrap(), f2_orig);
    }

    #[test]
    fn rejects_malformed_java_before_touching_target() {
        let dir = tempdir().unwrap();
        let emu_root = dir.path().join("emu");
        std::fs::create_dir_all(&emu_root).unwrap();
        let target = emu_root.join("Broken.java");
        std::fs::write(&target, "public class Broken {}\n").unwrap();

        let db = Database::open(&dir.path().join("db.sqlite")).unwrap();
        let engine = CorrectionEngine::new(dir.path().join("backups"), db, AppLogger::new(None, 20));
        let prop = engine
            .build_proposal(
                &emu_root,
                "Broken.java",
                "Invalid syntax",
                "public class Broken { void x( {{{ ".into(),
                vec![],
                vec![],
                "Should reject",
            )
            .unwrap();
        let res = engine.execute_correction(&emu_root, &prop, false, false);
        assert!(res.is_err());
        assert_eq!(
            std::fs::read_to_string(&target).unwrap(),
            "public class Broken {}\n"
        );
    }
}
