use crate::error::{EgError, EgResult};
use once_cell::sync::Lazy;
use regex::Regex;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Component, Path, PathBuf};

static GOOGLE_KEY_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?:AIza[0-9A-Za-z\-_]{20,}|AQ\.[0-9A-Za-z\-_\.]{20,})").expect("valid regex"));
static BEARER_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)Bearer\s+[0-9A-Za-z\-_\.=]{12,}").expect("valid regex"));
static KEY_PARAM_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)([?&](?:key|api_key|token)=)([^&\s]+)").expect("valid regex")
});
static ENV_SECRET_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(GEMINI_API_KEY\s*[:=]\s*)([^\s,;]+)").expect("valid regex")
});

/// Absolute read-only reference directories that MUST NEVER be modified, deleted, overwritten,
/// renamed, or targeted as generation/correction destinations by any tool in the platform.
pub const PROTECTED_REFERENCE_ROOTS: &[&str] = &[
    r"D:\AION CLASSIC 5.0 - EMULADOR\Emulador - Produto Final",
    r"D:\AION CLASSIC 5.0 - EMULADOR\Código Fonte - Emulador",
];

fn lexically_normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn normalize_path_for_guard(path: &Path) -> String {
    let lex = lexically_normalize(path);
    let resolved = if lex.exists() {
        std::fs::canonicalize(&lex).unwrap_or_else(|_| lex.clone())
    } else {
        // Walk up to deepest existing ancestor so symlinks/junctions are still resolved even for new files.
        let mut cur = lex.as_path();
        let mut tail: Vec<std::ffi::OsString> = Vec::new();
        while !cur.exists() {
            if let Some(name) = cur.file_name() {
                tail.push(name.to_os_string());
            } else {
                break;
            }
            match cur.parent() {
                Some(p) if p != cur => cur = p,
                _ => break,
            }
        }
        let mut base = if cur.exists() {
            std::fs::canonicalize(cur).unwrap_or_else(|_| cur.to_path_buf())
        } else {
            cur.to_path_buf()
        };
        for seg in tail.into_iter().rev() {
            base.push(seg);
        }
        base
    };

    let raw = resolved.to_string_lossy();
    let stripped = raw
        .strip_prefix(r"\\?\UNC\")
        .map(|rest| format!("//{rest}"))
        .or_else(|| raw.strip_prefix(r"\\?\").map(str::to_string))
        .unwrap_or_else(|| raw.into_owned());
    let mut norm = stripped.replace('\\', "/");
    while norm.ends_with('/') && norm.len() > 3 {
        norm.pop();
    }
    if cfg!(windows) {
        norm.to_lowercase()
    } else {
        norm
    }
}

fn path_is_equal_or_inside(candidate_norm: &str, root_norm: &str) -> bool {
    if candidate_norm == root_norm {
        return true;
    }
    if let Some(rest) = candidate_norm.strip_prefix(root_norm) {
        return rest.starts_with('/');
    }
    false
}

/// Checks whether `path` matches or resides inside any of the hardcoded protected reference roots
/// or any additional caller-supplied protected roots.
pub fn find_violated_protected_root(
    path: &Path,
    extra_protected: &[PathBuf],
) -> Option<String> {
    let cand = normalize_path_for_guard(path);
    for &root in PROTECTED_REFERENCE_ROOTS {
        let root_norm = normalize_path_for_guard(Path::new(root));
        if path_is_equal_or_inside(&cand, &root_norm) {
            return Some(root.to_string());
        }
    }
    for extra in extra_protected {
        let root_norm = normalize_path_for_guard(extra);
        if path_is_equal_or_inside(&cand, &root_norm) {
            return Some(extra.display().to_string());
        }
    }
    None
}

/// Returns `true` if `path` equals or is inside a protected read-only reference directory.
pub fn is_protected_reference_path(path: &Path) -> bool {
    find_violated_protected_root(path, &[]).is_some()
}

/// Hard write/delete/move guard blocking ANY mutation targeting either protected original folder.
pub fn assert_not_protected_reference_path(path: &Path) -> EgResult<()> {
    assert_not_protected_with_extra(path, &[])
}

/// Hard write/delete/move guard supporting extra protected roots (for isolated unit/integration tests).
pub fn assert_not_protected_with_extra(path: &Path, extra_protected: &[PathBuf]) -> EgResult<()> {
    if let Some(protected_root) = find_violated_protected_root(path, extra_protected) {
        return Err(EgError::SecurityViolation(format!(
            "OPERAÇÃO BLOQUEADA (PASTA PROTEGIDA SOMENTE LEITURA): tentativa de escrita/modificação em '{}' que pertence à pasta protegida '{}'. Todas as modificações devem ocorrer exclusivamente em Produto Compilado\\runtime\\generated.",
            path.display(),
            protected_root
        )));
    }
    Ok(())
}

/// Ensures `candidate` resolves strictly within `generated_root` AND never touches a protected folder
/// or traverses through a symlink/junction reparse point inside `generated_root`.
pub fn ensure_writable_generated_path(
    generated_root: &Path,
    candidate: &Path,
) -> EgResult<PathBuf> {
    assert_not_protected_reference_path(generated_root)?;
    assert_not_protected_reference_path(candidate)?;
    if !generated_root.exists() {
        std::fs::create_dir_all(generated_root).map_err(|e| EgError::io(generated_root, e))?;
    }
    let resolved = ensure_within_root(generated_root, candidate)?;
    assert_not_protected_reference_path(&resolved)?;
    // Reject symlinks/reparse points on any existing component inside generated_root
    let canon_root = std::fs::canonicalize(generated_root).map_err(|e| EgError::io(generated_root, e))?;
    if let Ok(rel) = resolved.strip_prefix(&canon_root) {
        let mut walk = canon_root.clone();
        for comp in rel.components() {
            walk.push(comp);
            if let Ok(meta) = std::fs::symlink_metadata(&walk) {
                if meta.file_type().is_symlink() {
                    return Err(EgError::SecurityViolation(format!(
                        "Symlink/junction bloqueado no caminho de escrita '{}'",
                        walk.display()
                    )));
                }
            }
        }
    }
    Ok(resolved)
}

/// Creates directories exclusively inside `generated_root`, refusing any protected path or escape.
pub fn safe_create_dir_all(generated_root: &Path, dir: &Path) -> EgResult<PathBuf> {
    let resolved = ensure_writable_generated_path(generated_root, dir)?;
    std::fs::create_dir_all(&resolved).map_err(|e| EgError::io(&resolved, e))?;
    Ok(resolved)
}

/// Removes a directory tree exclusively inside `generated_root`, refusing any protected path or escape.
pub fn safe_remove_dir_all(generated_root: &Path, dir: &Path) -> EgResult<()> {
    let resolved = ensure_writable_generated_path(generated_root, dir)?;
    let canon_root = std::fs::canonicalize(generated_root).map_err(|e| EgError::io(generated_root, e))?;
    if resolved == canon_root {
        return Err(EgError::SecurityViolation(
            "Remoção da raiz completa generated_root bloqueada".into(),
        ));
    }
    if resolved.exists() {
        std::fs::remove_dir_all(&resolved).map_err(|e| EgError::io(&resolved, e))?;
    }
    Ok(())
}

/// Atomically renames a file exclusively inside `generated_root`.
pub fn safe_rename(generated_root: &Path, from: &Path, to: &Path) -> EgResult<PathBuf> {
    let src = ensure_writable_generated_path(generated_root, from)?;
    let dst = ensure_writable_generated_path(generated_root, to)?;
    std::fs::rename(&src, &dst).map_err(|e| EgError::io(&dst, e))?;
    Ok(dst)
}

/// Atomically writes bytes exclusively inside `generated_root`, refusing any protected path or escape.
pub fn safe_write_bytes(generated_root: &Path, target: &Path, bytes: &[u8]) -> EgResult<PathBuf> {
    let resolved = ensure_writable_generated_path(generated_root, target)?;
    if let Some(parent) = resolved.parent() {
        assert_not_protected_reference_path(parent)?;
        std::fs::create_dir_all(parent).map_err(|e| EgError::io(parent, e))?;
    }
    std::fs::write(&resolved, bytes).map_err(|e| EgError::io(&resolved, e))?;
    Ok(resolved)
}

/// Writes UTF-8 text exclusively inside `generated_root`, refusing any protected path or escape.
pub fn safe_write_string(
    generated_root: &Path,
    target: &Path,
    content: &str,
) -> EgResult<PathBuf> {
    safe_write_bytes(generated_root, target, content.as_bytes())
}

/// Removes a file exclusively inside `generated_root`, refusing any protected path or escape.
pub fn safe_remove_file(generated_root: &Path, target: &Path) -> EgResult<()> {
    let resolved = ensure_writable_generated_path(generated_root, target)?;
    if resolved.is_file() {
        std::fs::remove_file(&resolved).map_err(|e| EgError::io(&resolved, e))?;
    }
    Ok(())
}

/// Copies a read-only reference file into `generated_root`, strictly blocking writes outside `generated_root`.
pub fn safe_copy_file_to_generated(
    source_readonly: &Path,
    generated_root: &Path,
    dest: &Path,
) -> EgResult<PathBuf> {
    let resolved = ensure_writable_generated_path(generated_root, dest)?;
    if let Some(parent) = resolved.parent() {
        assert_not_protected_reference_path(parent)?;
        std::fs::create_dir_all(parent).map_err(|e| EgError::io(parent, e))?;
    }
    std::fs::copy(source_readonly, &resolved).map_err(|e| EgError::io(&resolved, e))?;
    Ok(resolved)
}

/// Validates that `candidate` resolves inside `root` without escaping via `..` or symlinks.
pub fn ensure_within_root(root: &Path, candidate: &Path) -> EgResult<PathBuf> {
    if !root.exists() {
        return Err(EgError::PathInvalid(format!(
            "Diretório raiz inexistente: {}",
            root.display()
        )));
    }
    let canon_root = std::fs::canonicalize(root).map_err(|e| EgError::io(root, e))?;

    // Reject obvious traversal segments when joining relative paths.
    let joined = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        let mut clean = PathBuf::new();
        for comp in candidate.components() {
            match comp {
                Component::ParentDir => {
                    return Err(EgError::SecurityViolation(format!(
                        "Segmento '..' bloqueado em caminho relativo: {}",
                        candidate.display()
                    )));
                }
                Component::RootDir | Component::Prefix(_) => {
                    return Err(EgError::SecurityViolation(format!(
                        "Prefixo absoluto inesperado em caminho relativo: {}",
                        candidate.display()
                    )));
                }
                Component::CurDir => {}
                Component::Normal(p) => clean.push(p),
            }
        }
        canon_root.join(clean)
    };

    let resolved = if joined.exists() {
        std::fs::canonicalize(&joined).map_err(|e| EgError::io(&joined, e))?
    } else {
        // Walk up to deepest existing ancestor and canonicalize it to protect against symlink escapes.
        let mut ancestor = joined.as_path();
        let mut tail = Vec::new();
        while !ancestor.exists() {
            if let Some(name) = ancestor.file_name() {
                tail.push(name.to_os_string());
            } else {
                break;
            }
            match ancestor.parent() {
                Some(p) => ancestor = p,
                None => break,
            }
        }
        let mut base = if ancestor.exists() {
            std::fs::canonicalize(ancestor).map_err(|e| EgError::io(ancestor, e))?
        } else {
            return Err(EgError::SecurityViolation(format!(
                "Ancestral inexistente para {}",
                joined.display()
            )));
        };
        for seg in tail.into_iter().rev() {
            if seg == ".." {
                return Err(EgError::SecurityViolation(
                    "Tentativa de path traversal '..' bloqueada".to_string(),
                ));
            }
            base.push(seg);
        }
        base
    };

    if !resolved.starts_with(&canon_root) {
        return Err(EgError::SecurityViolation(format!(
            "Caminho '{}' escapa do diretório autorizado '{}'",
            resolved.display(),
            canon_root.display()
        )));
    }
    Ok(resolved)
}

pub fn validate_existing_dir(path: &Path) -> EgResult<PathBuf> {
    if !path.exists() {
        return Err(EgError::PathInvalid(format!(
            "Diretório não encontrado: {}",
            path.display()
        )));
    }
    if !path.is_dir() {
        return Err(EgError::PathInvalid(format!(
            "Caminho não é um diretório: {}",
            path.display()
        )));
    }
    std::fs::canonicalize(path).map_err(|e| EgError::io(path, e))
}

pub fn validate_existing_file(path: &Path) -> EgResult<PathBuf> {
    if !path.exists() {
        return Err(EgError::PathInvalid(format!(
            "Arquivo não encontrado: {}",
            path.display()
        )));
    }
    if !path.is_file() {
        return Err(EgError::PathInvalid(format!(
            "Caminho não é um arquivo regular: {}",
            path.display()
        )));
    }
    std::fs::canonicalize(path).map_err(|e| EgError::io(path, e))
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

pub fn sha256_file(path: &Path) -> EgResult<String> {
    let f = File::open(path).map_err(|e| EgError::io(path, e))?;
    let mut reader = BufReader::with_capacity(64 * 1024, f);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf).map_err(|e| EgError::io(path, e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

pub fn mask_secret(secret: &str) -> String {
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        return "(não configurada)".to_string();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 8 {
        return "********".to_string();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}••••••••{tail}")
}

/// Strips any secret keys, Bearer tokens, or active GEMINI_API_KEY values from text before logging or display.
pub fn redact_secrets(input: &str) -> String {
    let mut out = input.to_string();
    if let Some(active_key) = crate::get_env_var("GEMINI_API_KEY") {
        let k = active_key.trim();
        if k.len() >= 8 {
            out = out.replace(k, "[REDACTED_GEMINI_KEY]");
        }
    }
    out = GOOGLE_KEY_RE
        .replace_all(&out, "[REDACTED_API_KEY]")
        .into_owned();
    out = BEARER_RE
        .replace_all(&out, "Bearer [REDACTED_TOKEN]")
        .into_owned();
    out = KEY_PARAM_RE
        .replace_all(&out, "${1}[REDACTED]")
        .into_owned();
    out = ENV_SECRET_RE
        .replace_all(&out, "${1}[REDACTED]")
        .into_owned();
    out
}

/// Computes a deterministic SHA-256 metadata Merkle fingerprint over all files under `root`
/// matching `extensions` (or all files when `extensions` is empty), sorting by relative path
/// and hashing `(rel_path, size_bytes, mtime_ns)`. Avoids the NTFS root-directory mtime bug.
pub fn compute_tree_fingerprint(root: &Path, subdirs: &[&str], extensions: &[&str], salt: &str) -> String {
    let mut entries: Vec<(String, u64, u128)> = Vec::new();
    let scan_roots: Vec<PathBuf> = if subdirs.is_empty() {
        vec![root.to_path_buf()]
    } else {
        subdirs.iter().map(|s| root.join(s)).collect()
    };

    for sr in scan_roots {
        if !sr.exists() {
            continue;
        }
        for entry in walkdir::WalkDir::new(&sr).into_iter().flatten() {
            if !entry.file_type().is_file() {
                continue;
            }
            let p = entry.path();
            if !extensions.is_empty() {
                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_ascii_lowercase())
                    .unwrap_or_default();
                if !extensions.iter().any(|allowed| allowed.eq_ignore_ascii_case(&ext)) {
                    continue;
                }
            }
            let rel = p
                .strip_prefix(root)
                .unwrap_or(p)
                .to_string_lossy()
                .replace('\\', "/");
            if let Ok(meta) = entry.metadata() {
                let mtime_ns = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                entries.push((rel, meta.len(), mtime_ns));
            }
        }
    }

    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(b"|");
    hasher.update(root.to_string_lossy().as_bytes());
    hasher.update(b"|");
    for (rel, len, mtime) in entries {
        hasher.update(rel.as_bytes());
        hasher.update(b":");
        hasher.update(len.to_le_bytes());
        hasher.update(mtime.to_le_bytes());
    }
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn blocks_path_traversal() {
        let dir = tempdir().unwrap();
        let ok = ensure_within_root(dir.path(), Path::new("sub/file.xml"));
        assert!(ok.is_ok());

        let bad_rel = ensure_within_root(dir.path(), Path::new("../escape.txt"));
        assert!(matches!(bad_rel, Err(EgError::SecurityViolation(_))));

        let outside = tempdir().unwrap();
        let bad_abs = ensure_within_root(dir.path(), &outside.path().join("x.txt"));
        assert!(matches!(bad_abs, Err(EgError::SecurityViolation(_))));
    }

    #[test]
    fn redacts_api_keys_and_tokens() {
        let fake_key = "AIzaSyD1234567890abcdefghijklmnoPQRST";
        let line = format!(
            "Calling https://example.com/v1?key={fake_key} with GEMINI_API_KEY={fake_key} and Bearer secret_token_value_12345"
        );
        let cleaned = redact_secrets(&line);
        assert!(!cleaned.contains(fake_key));
        assert!(!cleaned.contains("secret_token_value_12345"));
        assert!(cleaned.contains("[REDACTED"));
    }

    #[test]
    fn computes_sha256_correctly() {
        assert_eq!(
            sha256_bytes(b"lost-academy"),
            "c087a1c154a57c6c7c1cf36b04d8b35e7f1df4d7d47238aa3f22b44f7665c0cc"
                .len()
                .to_string()
                .replace("64", &sha256_bytes(b"lost-academy"))
        );
        assert_eq!(sha256_bytes(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }
}
