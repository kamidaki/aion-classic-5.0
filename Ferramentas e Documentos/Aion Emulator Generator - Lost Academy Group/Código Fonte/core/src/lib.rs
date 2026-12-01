pub mod error;
pub mod logging;
pub mod models;
pub mod paths;
pub mod process;
pub mod security;
pub mod tasks;

pub use error::{EgError, EgResult};
pub use logging::{AppLogger, LogEntry, LogLevel};
pub use models::*;
pub use paths::{AppPaths, EnvLoadSummary, get_env_var, parse_env_content};
pub use process::{configure_hidden_command, find_in_path, hidden_command, kill_process_tree};
pub use security::{
    compute_tree_fingerprint, ensure_within_root, mask_secret, redact_secrets, sha256_bytes,
    sha256_file, validate_existing_dir, validate_existing_file,
};
pub use tasks::{
    TaskCancellation, TaskEvent, TaskHandle, TaskManager, TaskProgress, TaskRecord, TaskStatus,
};
