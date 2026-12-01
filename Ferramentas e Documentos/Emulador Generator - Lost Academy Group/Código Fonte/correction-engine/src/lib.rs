use chrono::{DateTime, Utc};
use eg_core::{
    AppLogger, EgError, EgResult, ensure_within_root, sha256_bytes, sha256_file,
};
use eg_database::{CorrectionHistoryRecord, Database};
use eg_emulator_analyzer::parse_java_source;
use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use similar::{ChangeTag, TextDiff};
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
    pub backup_file_name: Option<String>,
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

        if target_relative_path.to_ascii_lowercase().ends_with(".java") {
            let old_ast = if file_existed {
                parse_java_source(target_relative_path, &original_content).ok()
            } else {
                None
            };
            if let Ok(new_ast) = parse_java_source(target_relative_path, &proposed_content) {
                let old_imports: std::collections::HashSet<&str> = old_ast
                    .as_ref()
                    .map(|a| a.imports.iter().map(String::as_str).collect())
                    .unwrap_or_default();
                for imp in &new_ast.imports {
                    if !old_imports.contains(imp.as_str()) {
                        imports_added.push(imp.clone());
                    }
                }
                let old_types: std::collections::HashSet<&str> = old_ast
                    .as_ref()
                    .map(|a| a.types.iter().map(|t| t.name.as_str()).collect())
                    .unwrap_or_default();
                let old_methods: std::collections::HashSet<String> = old_ast
                    .as_ref()
                    .map(|a| {
                        a.types
                            .iter()
                            .flat_map(|t| t.methods.iter().map(move |m| format!("{}.{}", t.name, m.name)))
                            .collect()
                    })
                    .unwrap_or_default();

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

        Ok(CorrectionProposal {
            proposal_id: format!("prop-{}", Uuid::new_v4().simple()),
            title: title.into(),
            target_relative_path: target_relative_path.replace('\\', "/"),
            file_existed,
            original_sha256,
            original_content,
            proposed_content,
            diff_lines,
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

    /// Executes the 10-step transactional correction pipeline:
    /// 1. Backup  2. Context Validation  3. Generate  4. Stage Temp  5. Structural Validation
    /// 6. Optional Maven Compile  7. Integrity Check  8. Apply (or Dry-Run cleanup)  9. Audit History  10. Rollback-ready.
    pub fn execute_correction(
        &self,
        emulator_root: &Path,
        proposal: &CorrectionProposal,
        simulation_mode: bool,
        run_compile_check: bool,
    ) -> EgResult<CorrectionExecutionResult> {
        let tx_id = format!("tx-{}", Uuid::new_v4().simple());
        let mut steps = Vec::new();

        // Security guard: target MUST remain strictly inside emulator_root
        let target_abs =
            ensure_within_root(emulator_root, Path::new(&proposal.target_relative_path))?;

        // Step 1: Backup (always created before any write; in simulation mode records virtual backup manifest)
        let backup_dir = self.backups_root.join(&tx_id);
        std::fs::create_dir_all(&backup_dir).map_err(|e| EgError::io(&backup_dir, e))?;

        let mut backup_file_name = None;
        let current_exists = target_abs.is_file();
        let current_sha = if current_exists {
            Some(sha256_file(&target_abs)?)
        } else {
            None
        };

        if current_exists {
            let fname = "original.bak".to_string();
            std::fs::copy(&target_abs, backup_dir.join(&fname))
                .map_err(|e| EgError::io(&target_abs, e))?;
            backup_file_name = Some(fname);
        }

        let manifest = BackupManifest {
            tx_id: tx_id.clone(),
            target_absolute_path: target_abs.display().to_string(),
            target_relative_path: proposal.target_relative_path.clone(),
            file_existed: current_exists,
            original_sha256: current_sha.clone(),
            backup_file_name,
            created_at: Utc::now(),
        };
        std::fs::write(
            backup_dir.join("manifest.json"),
            serde_json::to_string_pretty(&manifest)?,
        )
        .map_err(|e| EgError::io(&backup_dir, e))?;
        steps.push(PipelineStepStatus {
            step_number: 1,
            name: "Backup".into(),
            ok: true,
            detail: format!("Backup seguro salvo em {}", backup_dir.display()),
        });

        // Step 2: Validate context (reject if file modified externally after proposal generation)
        if proposal.file_existed != current_exists || proposal.original_sha256 != current_sha {
            steps.push(PipelineStepStatus {
                step_number: 2,
                name: "Validação de Contexto".into(),
                ok: false,
                detail: "Arquivo alterado externamente desde a geração do preview; abortado por segurança.".into(),
            });
            return Err(EgError::Correction(
                "Contexto divergente: arquivo alvo foi modificado externamente após o preview."
                    .into(),
            ));
        }
        steps.push(PipelineStepStatus {
            step_number: 2,
            name: "Validação de Contexto".into(),
            ok: true,
            detail: "SHA-256 original confirmado sem conflitos.".into(),
        });

        // Step 3: Content generation confirmed
        let proposed_sha = sha256_bytes(proposal.proposed_content.as_bytes());
        steps.push(PipelineStepStatus {
            step_number: 3,
            name: "Geração da Correção".into(),
            ok: true,
            detail: format!(
                "+{} / -{} linhas (SHA-256 {})",
                proposal.added_lines,
                proposal.removed_lines,
                &proposed_sha[..12]
            ),
        });

        // Step 4: Stage to temporary file
        let stage_path = backup_dir.join("staged_target.tmp");
        std::fs::write(&stage_path, proposal.proposed_content.as_bytes())
            .map_err(|e| EgError::io(&stage_path, e))?;
        steps.push(PipelineStepStatus {
            step_number: 4,
            name: "Staging Temporário".into(),
            ok: true,
            detail: format!("Gravado em {}", stage_path.display()),
        });

        // Step 5: Structural validation (Java 25 AST or XML well-formedness)
        let validation_res =
            validate_staged_content(&proposal.target_relative_path, &proposal.proposed_content);
        if let Err(err_msg) = validation_res {
            let _ = std::fs::remove_file(&stage_path);
            steps.push(PipelineStepStatus {
                step_number: 5,
                name: "Validação Estrutural".into(),
                ok: false,
                detail: err_msg.clone(),
            });
            return Err(EgError::Correction(format!(
                "Validação estrutural rejeitou a correção: {err_msg}"
            )));
        }
        steps.push(PipelineStepStatus {
            step_number: 5,
            name: "Validação Estrutural".into(),
            ok: true,
            detail: "Sintaxe/estrutura validada (AST Java 25 / XML bem-formado).".into(),
        });

        // Step 6 & 7: Integrity + Apply or Simulation
        let staged_sha = sha256_file(&stage_path)?;
        if staged_sha != proposed_sha {
            return Err(EgError::Correction(
                "Falha de integridade SHA-256 no arquivo temporário.".into(),
            ));
        }
        steps.push(PipelineStepStatus {
            step_number: 7,
            name: "Integridade SHA-256".into(),
            ok: true,
            detail: format!("Digest validado: {}", &staged_sha[..16]),
        });

        let applied = if simulation_mode {
            steps.push(PipelineStepStatus {
                step_number: 8,
                name: "Simulação (Dry-Run)".into(),
                ok: true,
                detail: "Modo simulação ativo: projeto original mantido 100% intacto.".into(),
            });
            false
        } else {
            if let Some(parent) = target_abs.parent() {
                std::fs::create_dir_all(parent).map_err(|e| EgError::io(parent, e))?;
            }
            // Write atomically via sibling temp + rename
            let sibling_tmp = target_abs.with_extension(format!("egtmp_{}", &tx_id[..8]));
            std::fs::write(&sibling_tmp, proposal.proposed_content.as_bytes())
                .map_err(|e| EgError::io(&sibling_tmp, e))?;
            std::fs::rename(&sibling_tmp, &target_abs).map_err(|e| {
                let _ = std::fs::remove_file(&sibling_tmp);
                EgError::io(&target_abs, e)
            })?;

            // Optional Step 6: Compilation verification — auto-rollback if compile breaks!
            if run_compile_check && emulator_root.join("pom.xml").is_file() {
                let build = eg_integrations::run_maven_goal(emulator_root, &["test-compile"]);
                match build {
                    Ok(res) if res.success => {
                        steps.push(PipelineStepStatus {
                            step_number: 6,
                            name: "Compilação Maven Java 25".into(),
                            ok: true,
                            detail: format!("Compilação aprovada em {} ms", res.duration_ms),
                        });
                    }
                    Ok(res) => {
                        let _ = self.restore_from_manifest(&manifest, &backup_dir);
                        return Err(EgError::Correction(format!(
                            "Compilação Maven falhou após aplicação; rollback automático concluído. Erros: {}",
                            res.compiler_errors.join(" | ")
                        )));
                    }
                    Err(e) => {
                        let _ = self.restore_from_manifest(&manifest, &backup_dir);
                        return Err(EgError::Correction(format!(
                            "Erro executando Maven; rollback automático concluído: {e}"
                        )));
                    }
                }
            } else {
                steps.push(PipelineStepStatus {
                    step_number: 6,
                    name: "Compilação".into(),
                    ok: true,
                    detail: "Compilação externa opcional ignorada nesta transação.".into(),
                });
            }

            steps.push(PipelineStepStatus {
                step_number: 8,
                name: "Aplicação Definitiva".into(),
                ok: true,
                detail: format!("Alteração aplicada em {}", target_abs.display()),
            });
            true
        };

        // Step 9: Persist history in SQLite
        let summary = format!(
            "{} (+{} / -{} linhas, simulado={})",
            proposal.title, proposal.added_lines, proposal.removed_lines, simulation_mode
        );
        self.db.record_correction(&CorrectionHistoryRecord {
            tx_id: tx_id.clone(),
            target_path: target_abs.display().to_string(),
            backup_path: backup_dir.display().to_string(),
            action: proposal.title.clone(),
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
            &proposal.title,
            if simulation_mode { "DRY_RUN" } else { "APPLIED" },
            &summary,
        );
        self.logger.info("CORRECTION", &summary);

        steps.push(PipelineStepStatus {
            step_number: 9,
            name: "Registro de Histórico".into(),
            ok: true,
            detail: format!("Transação {tx_id} registrada no SQLite (rollback pronto)."),
        });

        Ok(CorrectionExecutionResult {
            tx_id,
            simulated: simulation_mode,
            applied,
            backup_dir: backup_dir.display().to_string(),
            steps,
            summary,
        })
    }

    /// Step 10: Performs exact transactional rollback from backup manifest and verifies SHA-256.
    pub fn rollback(&self, tx_id: &str) -> EgResult<String> {
        let backup_dir = self.backups_root.join(tx_id);
        let manifest_path = backup_dir.join("manifest.json");
        if !manifest_path.is_file() {
            return Err(EgError::Correction(format!(
                "Manifesto de backup não encontrado para transação '{tx_id}'"
            )));
        }
        let raw = std::fs::read_to_string(&manifest_path)
            .map_err(|e| EgError::io(&manifest_path, e))?;
        let manifest: BackupManifest = serde_json::from_str(&raw)?;
        self.restore_from_manifest(&manifest, &backup_dir)?;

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
        let _ = self.db.record_operation(
            "CORRECTION",
            "ROLLBACK",
            "OK",
            &format!("Transação {tx_id} revertida com integridade SHA-256 confirmada"),
        );
        self.logger.info(
            "CORRECTION",
            format!("Rollback concluído para transação {tx_id}"),
        );
        Ok(format!(
            "Rollback da transação {tx_id} concluído com sucesso."
        ))
    }

    fn restore_from_manifest(&self, manifest: &BackupManifest, backup_dir: &Path) -> EgResult<()> {
        let target = PathBuf::from(&manifest.target_absolute_path);
        if manifest.file_existed {
            let bak_name = manifest.backup_file_name.as_deref().unwrap_or("original.bak");
            let bak_path = backup_dir.join(bak_name);
            std::fs::copy(&bak_path, &target).map_err(|e| EgError::io(&target, e))?;
            if let Some(ref expected) = manifest.original_sha256 {
                let restored_sha = sha256_file(&target)?;
                if &restored_sha != expected {
                    return Err(EgError::Correction(
                        "SHA-256 após rollback divergiu do backup original!".into(),
                    ));
                }
            }
        } else if target.exists() {
            std::fs::remove_file(&target).map_err(|e| EgError::io(&target, e))?;
        }
        Ok(())
    }
}

pub fn compute_split_diff(old: &str, new: &str) -> (Vec<SplitDiffLine>, usize, usize) {
    let diff = TextDiff::from_lines(old, new);
    let mut lines = Vec::new();
    let mut added = 0usize;
    let mut removed = 0usize;
    let mut old_ln = 1usize;
    let mut new_ln = 1usize;

    for change in diff.iter_all_changes() {
        let text = change.to_string_lossy().trim_end_matches(['\r', '\n']).to_string();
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
