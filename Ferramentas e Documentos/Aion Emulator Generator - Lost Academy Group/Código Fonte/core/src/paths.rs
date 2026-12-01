use crate::error::{EgError, EgResult};
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

/// Thread-safe in-process environment overlay loaded from `.env` files.
/// Avoids calling `unsafe { std::env::set_var(...) }` across worker threads in Rust 2024
/// while supporting live `.env` reloading at runtime.
static ENV_STORE: Lazy<RwLock<HashMap<String, String>>> =
    Lazy::new(|| RwLock::new(HashMap::new()));

#[derive(Debug, Clone, Default)]
pub struct EnvLoadSummary {
    pub loaded_files: Vec<PathBuf>,
    pub loaded_keys: usize,
    pub skipped_lines: usize,
}

/// Reads an environment variable cleanly and thread-safely:
/// 1. Prefers the live `.env` overlay (`ENV_STORE`) when non-empty (so reloading `.env` in the GUI
///    takes effect immediately without restarting the application).
/// 2. Falls back to the process OS environment (`std::env::var`).
pub fn get_env_var(key: &str) -> Option<String> {
    if let Ok(guard) = ENV_STORE.read() {
        if let Some(val) = guard.get(key) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    std::env::var(key)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Fault-tolerant, Windows-friendly `.env` parser.
/// Unlike strict POSIX `dotenvy`, unquoted Windows paths containing spaces and backslashes
/// (e.g. `EMULATOR_PATH=D:\AION CLASSIC 5.0 - EMULADOR\...`) are parsed cleanly without
/// aborting subsequent entries such as `GEMINI_API_KEY`.
pub fn parse_env_content(content: &str) -> (HashMap<String, String>, usize) {
    let mut vars = HashMap::new();
    let mut skipped = 0usize;

    // Strip UTF-8 BOM if present at start of file
    let cleaned = content.strip_prefix('\u{FEFF}').unwrap_or(content);

    for raw_line in cleaned.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").map(str::trim_start).unwrap_or(line);
        let Some((raw_key, raw_val)) = line.split_once('=') else {
            skipped += 1;
            continue;
        };
        let key = raw_key.trim();
        if key.is_empty()
            || !key
                .chars()
                .enumerate()
                .all(|(i, c)| (i == 0 && (c.is_ascii_alphabetic() || c == '_')) || (i > 0 && (c.is_ascii_alphanumeric() || c == '_')))
        {
            skipped += 1;
            continue;
        }

        let val = parse_env_value(raw_val);
        vars.insert(key.to_string(), val);
    }

    (vars, skipped)
}

fn parse_env_value(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        let inner = &trimmed[1..trimmed.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.peek().copied() {
                    Some('"') => {
                        chars.next();
                        out.push('"');
                    }
                    Some('n') => {
                        chars.next();
                        out.push('\n');
                    }
                    Some('r') => {
                        chars.next();
                        out.push('\r');
                    }
                    Some('t') => {
                        chars.next();
                        out.push('\t');
                    }
                    Some('\\') => {
                        chars.next();
                        out.push('\\');
                    }
                    // Preserve Windows path backslashes inside double quotes like "D:\AION\..."
                    _ => out.push('\\'),
                }
            } else {
                out.push(c);
            }
        }
        return out;
    }
    if trimmed.len() >= 2 && trimmed.starts_with('\'') && trimmed.ends_with('\'') {
        return trimmed[1..trimmed.len() - 1].to_string();
    }

    // Unquoted value: preserve internal spaces & Windows backslashes.
    // Only treat `#` as an inline comment when preceded by whitespace (` #...`).
    let mut end_idx = trimmed.len();
    let bytes = trimmed.as_bytes();
    for i in 1..bytes.len() {
        if bytes[i] == b'#' && bytes[i - 1].is_ascii_whitespace() {
            end_idx = i;
            break;
        }
    }
    trimmed[..end_idx].trim().to_string()
}

/// Loads `.env` candidates into the thread-safe `ENV_STORE`.
/// Higher-priority candidates take precedence, while missing or empty keys are filled
/// from lower-priority fallback `.env` files (e.g., `Produto Compilado/.env` + root `../.env`).
pub fn load_env_candidates(candidates: &[PathBuf]) -> EnvLoadSummary {
    let mut merged: HashMap<String, String> = HashMap::new();
    let mut summary = EnvLoadSummary::default();
    let mut seen_canonical: Vec<PathBuf> = Vec::new();

    for cand in candidates {
        if !cand.is_file() {
            continue;
        }
        let canon = std::fs::canonicalize(cand).unwrap_or_else(|_| cand.clone());
        if seen_canonical.contains(&canon) {
            continue;
        }
        seen_canonical.push(canon);

        if let Ok(bytes) = std::fs::read(cand) {
            let content = String::from_utf8_lossy(&bytes);
            let (parsed, skipped) = parse_env_content(&content);
            summary.skipped_lines += skipped;
            summary.loaded_files.push(cand.clone());
            for (k, v) in parsed {
                let should_insert = match merged.get(&k) {
                    None => true,
                    Some(existing) => existing.trim().is_empty() && !v.trim().is_empty(),
                };
                if should_insert {
                    merged.insert(k, v);
                }
            }
        }
    }

    summary.loaded_keys = merged.values().filter(|v| !v.trim().is_empty()).count();
    if let Ok(mut guard) = ENV_STORE.write() {
        *guard = merged;
    }
    summary
}

/// Resolves runtime, distribution, template, Ghidra, and configuration directories
/// identically whether running as a standalone release executable inside `Produto Compilado/`
/// or via `cargo run` inside `Código Fonte/`.
#[derive(Debug, Clone)]
pub struct AppPaths {
    pub app_base_dir: PathBuf,
    pub runtime_dir: PathBuf,
    pub database_path: PathBuf,
    pub logs_dir: PathBuf,
    pub backups_dir: PathBuf,
    pub ai_staging_dir: PathBuf,
    pub analysis_output_dir: PathBuf,
    pub generator_output_dir: PathBuf,
    pub ghidra_dist_dir: PathBuf,
    pub ghidra_scripts_dir: PathBuf,
    pub ghidra_projects_dir: PathBuf,
    pub templates_dir: PathBuf,
    pub resources_dir: PathBuf,
    pub config_dir: PathBuf,
    pub env_file_path: Option<PathBuf>,
    pub env_search_candidates: Vec<PathBuf>,
    pub env_vars_loaded: usize,
    pub standalone_mode: bool,
}

impl AppPaths {
    pub fn discover() -> EgResult<Self> {
        let exe_path = std::env::current_exe().map_err(EgError::IoPlain)?;
        let exe_dir = exe_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));

        // Standalone detection: if resources/ or config/ or templates/ sits right next to the .exe
        // (i.e., inside `Produto Compilado/`), operate 100% independently of any source tree!
        let looks_standalone = exe_dir.join("resources").is_dir()
            || exe_dir.join("templates").is_dir()
            || exe_dir.join("ghidra").is_dir();

        let (app_base_dir, standalone_mode) = if looks_standalone {
            (exe_dir.clone(), true)
        } else {
            // Development run (e.g., Código Fonte/target/debug/*.exe): locate Produto Compilado sibling
            let candidate = Self::find_project_root(&exe_dir)
                .or_else(|| {
                    std::env::current_dir()
                        .ok()
                        .and_then(|d| Self::find_project_root(&d))
                })
                .map(|root| root.join("Produto Compilado"))
                .unwrap_or_else(|| exe_dir.clone());
            (candidate, false)
        };

        let env_search_candidates = Self::build_env_candidates(&app_base_dir, &exe_dir);
        let env_summary = load_env_candidates(&env_search_candidates);
        let env_file_path = env_summary.loaded_files.first().cloned();

        let runtime_dir = app_base_dir.join("runtime");
        let database_path = runtime_dir.join("aion_emulator_generator.sqlite");
        let logs_dir = runtime_dir.join("logs");
        let backups_dir = runtime_dir.join("backups");
        let ai_staging_dir = runtime_dir.join("ai_staging");
        let analysis_output_dir = runtime_dir.join("analyses");
        let generator_output_dir = runtime_dir.join("generated");
        let ghidra_dist_dir = app_base_dir.join("ghidra");
        let ghidra_scripts_dir = ghidra_dist_dir.join("scripts");
        let ghidra_projects_dir = runtime_dir.join("ghidra_projects");
        let templates_dir = app_base_dir.join("templates");
        let resources_dir = app_base_dir.join("resources");
        let config_dir = app_base_dir.join("config");

        for dir in [
            &runtime_dir,
            &logs_dir,
            &backups_dir,
            &ai_staging_dir,
            &analysis_output_dir,
            &generator_output_dir,
            &ghidra_scripts_dir,
            &ghidra_projects_dir,
            &templates_dir,
            &resources_dir,
            &config_dir,
        ] {
            std::fs::create_dir_all(dir).map_err(|e| EgError::io(dir, e))?;
        }

        Ok(Self {
            app_base_dir,
            runtime_dir,
            database_path,
            logs_dir,
            backups_dir,
            ai_staging_dir,
            analysis_output_dir,
            generator_output_dir,
            ghidra_dist_dir,
            ghidra_scripts_dir,
            ghidra_projects_dir,
            templates_dir,
            resources_dir,
            config_dir,
            env_file_path,
            env_search_candidates,
            env_vars_loaded: env_summary.loaded_keys,
            standalone_mode,
        })
    }

    /// Re-reads `.env` files cleanly from disk at runtime into the thread-safe `ENV_STORE`.
    pub fn reload_env(&self) -> EnvLoadSummary {
        load_env_candidates(&self.env_search_candidates)
    }

    fn find_project_root(start: &Path) -> Option<PathBuf> {
        let mut cur = Some(start);
        while let Some(dir) = cur {
            if dir.join("Produto Compilado").is_dir() && dir.join("Código Fonte").is_dir() {
                return Some(dir.to_path_buf());
            }
            cur = dir.parent();
        }
        None
    }

    fn build_env_candidates(app_base: &Path, exe_dir: &Path) -> Vec<PathBuf> {
        let mut out = vec![app_base.join(".env"), exe_dir.join(".env")];
        if let Some(parent) = app_base.parent() {
            out.push(parent.join(".env"));
        }
        if let Ok(cwd) = std::env::current_dir() {
            out.push(cwd.join(".env"));
            if let Some(p) = cwd.parent() {
                out.push(p.join(".env"));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_unquoted_windows_paths_with_spaces_and_loads_gemini_key() {
        let sample = "\u{FEFF}# Configuracao local\n\
            CLIENT_PATH=D:\\GameForge\\aionclassic\n\
            EMULATOR_PATH=D:\\AION CLASSIC 5.0 - EMULADOR\\Código Fonte - Emulador\\game-server-gameforge\n\
            ANALYSIS_OUTPUT_PATH=\n\
            MALFORMED_LINE_WITHOUT_EQUALS\n\
            export GEMINI_API_KEY=AIzaSyExampleKey1234567890abcdefghijk\n\
            GEMINI_MODEL=gemini-2.5-flash # comentario inline\n\
            QUOTED_PATH=\"D:\\AION CLASSIC 5.0\\Subdir\"\n";

        let (vars, skipped) = parse_env_content(sample);
        assert_eq!(skipped, 1);
        assert_eq!(
            vars.get("CLIENT_PATH").map(String::as_str),
            Some(r"D:\GameForge\aionclassic")
        );
        assert_eq!(
            vars.get("EMULATOR_PATH").map(String::as_str),
            Some(r"D:\AION CLASSIC 5.0 - EMULADOR\Código Fonte - Emulador\game-server-gameforge")
        );
        assert_eq!(
            vars.get("GEMINI_API_KEY").map(String::as_str),
            Some("AIzaSyExampleKey1234567890abcdefghijk")
        );
        assert_eq!(
            vars.get("GEMINI_MODEL").map(String::as_str),
            Some("gemini-2.5-flash")
        );
        assert_eq!(
            vars.get("QUOTED_PATH").map(String::as_str),
            Some(r"D:\AION CLASSIC 5.0\Subdir")
        );
    }
}
