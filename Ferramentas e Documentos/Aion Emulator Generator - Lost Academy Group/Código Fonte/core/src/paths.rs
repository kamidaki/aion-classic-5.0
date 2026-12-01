use crate::error::{EgError, EgResult};
use std::path::{Path, PathBuf};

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
    pub analysis_output_dir: PathBuf,
    pub generator_output_dir: PathBuf,
    pub ghidra_dist_dir: PathBuf,
    pub ghidra_scripts_dir: PathBuf,
    pub ghidra_projects_dir: PathBuf,
    pub templates_dir: PathBuf,
    pub resources_dir: PathBuf,
    pub config_dir: PathBuf,
    pub env_file_path: Option<PathBuf>,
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

        let env_file_path = Self::find_env_file(&app_base_dir, &exe_dir);
        if let Some(ref env_path) = env_file_path {
            let _ = dotenvy::from_path(env_path);
        }

        let runtime_dir = app_base_dir.join("runtime");
        let database_path = runtime_dir.join("aion_emulator_generator.sqlite");
        let logs_dir = runtime_dir.join("logs");
        let backups_dir = runtime_dir.join("backups");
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
            analysis_output_dir,
            generator_output_dir,
            ghidra_dist_dir,
            ghidra_scripts_dir,
            ghidra_projects_dir,
            templates_dir,
            resources_dir,
            config_dir,
            env_file_path,
            standalone_mode,
        })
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

    fn find_env_file(app_base: &Path, exe_dir: &Path) -> Option<PathBuf> {
        let candidates = [
            app_base.join(".env"),
            exe_dir.join(".env"),
            app_base.parent().map(|p| p.join(".env")).unwrap_or_default(),
        ];
        for c in candidates {
            if c.is_file() {
                return Some(c);
            }
        }
        None
    }
}
