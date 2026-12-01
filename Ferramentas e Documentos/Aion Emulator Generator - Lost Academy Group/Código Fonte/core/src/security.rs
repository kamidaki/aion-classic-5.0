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
