use crate::security::redact_secrets;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: DateTime<Utc>,
    pub level: LogLevel,
    pub category: String,
    pub message: String,
}

#[derive(Clone)]
pub struct AppLogger {
    inner: Arc<Mutex<LoggerInner>>,
}

struct LoggerInner {
    entries: VecDeque<LogEntry>,
    max_entries: usize,
    file_path: Option<PathBuf>,
    file: Option<File>,
}

impl AppLogger {
    pub fn new(file_path: Option<PathBuf>, max_entries: usize) -> Self {
        let file = file_path.as_ref().and_then(|p| {
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            OpenOptions::new().create(true).append(true).open(p).ok()
        });
        Self {
            inner: Arc::new(Mutex::new(LoggerInner {
                entries: VecDeque::with_capacity(max_entries.min(4096)),
                max_entries: max_entries.max(64),
                file_path,
                file,
            })),
        }
    }

    pub fn log(&self, level: LogLevel, category: impl Into<String>, message: impl AsRef<str>) {
        let safe_msg = redact_secrets(message.as_ref());
        let entry = LogEntry {
            timestamp: Utc::now(),
            level,
            category: category.into(),
            message: safe_msg,
        };

        if let Ok(mut guard) = self.inner.lock() {
            if let Some(ref mut f) = guard.file {
                if let Ok(line) = serde_json::to_string(&entry) {
                    let _ = writeln!(f, "{line}");
                }
            }
            if guard.entries.len() >= guard.max_entries {
                guard.entries.pop_front();
            }
            guard.entries.push_back(entry);
        }
    }

    pub fn info(&self, category: &str, msg: impl AsRef<str>) {
        self.log(LogLevel::Info, category, msg);
    }

    pub fn warn(&self, category: &str, msg: impl AsRef<str>) {
        self.log(LogLevel::Warn, category, msg);
    }

    pub fn error(&self, category: &str, msg: impl AsRef<str>) {
        self.log(LogLevel::Error, category, msg);
    }

    pub fn debug(&self, category: &str, msg: impl AsRef<str>) {
        self.log(LogLevel::Debug, category, msg);
    }

    pub fn recent(&self, limit: usize) -> Vec<LogEntry> {
        if let Ok(guard) = self.inner.lock() {
            let len = guard.entries.len();
            let skip = len.saturating_sub(limit);
            guard.entries.iter().skip(skip).cloned().collect()
        } else {
            Vec::new()
        }
    }

    pub fn file_path(&self) -> Option<PathBuf> {
        self.inner.lock().ok().and_then(|g| g.file_path.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn logger_never_persists_secrets() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("audit.jsonl");
        let logger = AppLogger::new(Some(path.clone()), 100);
        let secret = "AIzaSySecretKeyValue1234567890abcdef";
        logger.info("AI", format!("Using key {secret}"));
        let entries = logger.recent(10);
        assert_eq!(entries.len(), 1);
        assert!(!entries[0].message.contains(secret));
        let disk = std::fs::read_to_string(&path).unwrap();
        assert!(!disk.contains(secret));
    }
}
