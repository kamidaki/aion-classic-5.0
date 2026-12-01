pub mod error;
pub mod logging;
pub mod models;
pub mod paths;
pub mod security;
pub mod tasks;

pub use error::{EgError, EgResult};
pub use logging::{AppLogger, LogEntry, LogLevel};
pub use models::*;
pub use paths::AppPaths;
pub use security::{
    ensure_within_root, mask_secret, redact_secrets, sha256_bytes, sha256_file,
    validate_existing_dir, validate_existing_file,
};
pub use tasks::{
    TaskCancellation, TaskEvent, TaskHandle, TaskManager, TaskProgress, TaskRecord, TaskStatus,
};
