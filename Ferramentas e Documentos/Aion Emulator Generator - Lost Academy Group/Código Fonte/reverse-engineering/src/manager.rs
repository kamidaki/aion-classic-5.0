use crate::script_template::EXTRACT_AION_METADATA_JAVA;
use eg_core::{AppPaths, EgError, EgResult};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhidraHealthStatus {
    pub installed: bool,
    pub managed_standalone: bool,
    pub version: String,
    pub ghidra_home: Option<String>,
    pub headless_executable: Option<String>,
    pub jdk_home: Option<String>,
    pub scripts_dir: String,
    pub projects_dir: String,
    pub license_present: bool,
    pub notes: Vec<String>,
}

pub struct GhidraManager {
    pub ghidra_dist_dir: PathBuf,
    pub scripts_dir: PathBuf,
    pub projects_dir: PathBuf,
}

impl GhidraManager {
    pub fn from_app_paths(paths: &AppPaths) -> Self {
        Self {
            ghidra_dist_dir: paths.ghidra_dist_dir.clone(),
            scripts_dir: paths.ghidra_scripts_dir.clone(),
            projects_dir: paths.ghidra_projects_dir.clone(),
        }
    }

    /// Ensures the Ghidra scripts directory exists and contains the up-to-date `ExtractAionMetadata.java`.
    pub fn ensure_scripts_deployed(&self) -> EgResult<PathBuf> {
        std::fs::create_dir_all(&self.scripts_dir)
            .map_err(|e| EgError::io(&self.scripts_dir, e))?;
        std::fs::create_dir_all(&self.projects_dir)
            .map_err(|e| EgError::io(&self.projects_dir, e))?;

        let script_path = self.scripts_dir.join("ExtractAionMetadata.java");
        let needs_write = match std::fs::read_to_string(&script_path) {
            Ok(existing) => existing != EXTRACT_AION_METADATA_JAVA,
            Err(_) => true,
        };
        if needs_write {
            std::fs::write(&script_path, EXTRACT_AION_METADATA_JAVA)
                .map_err(|e| EgError::io(&script_path, e))?;
        }
        Ok(script_path)
    }

    /// Inspects managed Ghidra inside `Produto Compilado/ghidra/dist/` first, falling back to
    /// configured environment/tool locations only when managed copy hasn't been packaged yet.
    pub fn check_health(&self) -> GhidraHealthStatus {
        let _ = self.ensure_scripts_deployed();
        let mut notes = Vec::new();

        let managed_root = self.ghidra_dist_dir.join("dist");
        let managed_headless = managed_root.join("support").join("analyzeHeadless.bat");

        let (ghidra_home, headless_exe, managed_standalone) = if managed_headless.is_file() {
            (Some(managed_root.clone()), Some(managed_headless), true)
        } else {
            // Check GHIDRA_INSTALL_DIR or standard C:\tools\ghidra_12.1.4_PUBLIC
            let fallback_roots = [
                std::env::var("GHIDRA_INSTALL_DIR").ok().map(PathBuf::from),
                Some(PathBuf::from(r"C:\tools\ghidra_12.1.4_PUBLIC")),
            ];
            let mut found = (None, None, false);
            for cand in fallback_roots.into_iter().flatten() {
                let hl = cand.join("support").join("analyzeHeadless.bat");
                if hl.is_file() {
                    notes.push(format!(
                        "Usando Ghidra local em '{}' (execute o empacotamento para copiar para Produto Compilado/ghidra/dist).",
                        cand.display()
                    ));
                    found = (Some(cand), Some(hl), false);
                    break;
                }
            }
            found
        };

        let version = ghidra_home
            .as_deref()
            .and_then(read_ghidra_version)
            .unwrap_or_else(|| "não detectado".to_string());

        let license_present = ghidra_home
            .as_deref()
            .map(|h| h.join("LICENSE").is_file() || h.join("licenses").is_dir())
            .unwrap_or(false);

        let jdk_home = self.find_compatible_jdk();
        if jdk_home.is_none() {
            notes.push(
                "JDK 21/25 não localizado para o Ghidra; verifique Produto Compilado/ghidra/jdk ou C:\\Program Files\\Java."
                    .to_string(),
            );
        }

        GhidraHealthStatus {
            installed: headless_exe.is_some() && jdk_home.is_some(),
            managed_standalone,
            version,
            ghidra_home: ghidra_home.map(|p| p.display().to_string()),
            headless_executable: headless_exe.map(|p| p.display().to_string()),
            jdk_home: jdk_home.map(|p| p.display().to_string()),
            scripts_dir: self.scripts_dir.display().to_string(),
            projects_dir: self.projects_dir.display().to_string(),
            license_present,
            notes,
        }
    }

    /// Locates a bundled JDK inside `Produto Compilado/ghidra/jdk/` first, then JDK 21/25 on the host.
    pub fn find_compatible_jdk(&self) -> Option<PathBuf> {
        let managed_jdk = self.ghidra_dist_dir.join("jdk");
        if managed_jdk.join("bin").join("java.exe").is_file() {
            return Some(managed_jdk);
        }

        let candidates = [
            PathBuf::from(r"C:\Program Files\Java\jdk-21"),
            PathBuf::from(r"C:\Program Files\Java\jdk-25.0.2"),
            PathBuf::from(r"C:\Program Files\Java\jdk-23"),
        ];
        for c in candidates {
            if c.join("bin").join("java.exe").is_file() {
                return Some(c);
            }
        }
        if let Ok(jh) = std::env::var("JAVA_HOME") {
            let p = PathBuf::from(jh);
            if p.join("bin").join("java.exe").is_file() {
                return Some(p);
            }
        }
        None
    }
}

fn read_ghidra_version(ghidra_home: &Path) -> Option<String> {
    let props = ghidra_home.join("Ghidra").join("application.properties");
    let text = std::fs::read_to_string(props).ok()?;
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("application.version=") {
            return Some(v.trim().to_string());
        }
    }
    None
}
