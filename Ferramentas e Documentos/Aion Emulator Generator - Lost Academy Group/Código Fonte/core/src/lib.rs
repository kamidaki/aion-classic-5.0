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
    PROTECTED_REFERENCE_ROOTS, assert_not_protected_reference_path,
    assert_not_protected_with_extra, compute_tree_fingerprint, ensure_within_root,
    ensure_writable_generated_path, find_violated_protected_root, is_protected_reference_path,
    mask_secret, redact_secrets, safe_copy_file_to_generated, safe_create_dir_all,
    safe_remove_dir_all, safe_remove_file, safe_rename, safe_write_bytes, safe_write_string,
    sha256_bytes, sha256_file, validate_existing_dir, validate_existing_file,
};
pub use tasks::{
    TaskCancellation, TaskEvent, TaskHandle, TaskManager, TaskProgress, TaskRecord, TaskStatus,
};
