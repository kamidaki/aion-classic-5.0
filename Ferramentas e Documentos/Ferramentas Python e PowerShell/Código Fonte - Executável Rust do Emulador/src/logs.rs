use chrono::Local;
use parking_lot::{Mutex, RwLock};
use serde::Serialize;
use std::borrow::Cow;
use std::collections::{HashMap, VecDeque};
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender, TryRecvError};
use std::sync::Arc;
use std::time::SystemTime;

const MAX_MEMORY_LOG_ENTRIES: usize = 500;
const LOG_WRITER_QUEUE_CAPACITY: usize = 4096;

#[derive(Debug, Clone, Serialize)]
pub struct LogEntry {
    pub id: u64,
    pub timestamp: String,
    pub server: String,
    pub level: String,
    pub message: String,
}

struct DiskLogEvent {
    server: String,
    date_str: String,
    line: String,
}

#[derive(Clone)]
pub struct LogCenter {
    entries: Arc<Mutex<VecDeque<LogEntry>>>,
    next_id: Arc<AtomicU64>,
    retention_days: u32,
    server_dirs: Arc<RwLock<HashMap<String, PathBuf>>>,
    default_dir: PathBuf,
    writer_tx: SyncSender<DiskLogEvent>,
}

fn strip_ansi(input: &str) -> Cow<'_, str> {
    if !input.as_bytes().contains(&0x1b) {
        return Cow::Borrowed(input);
    }

    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if matches!(chars.peek(), Some('[')) {
                chars.next();
                for seq in chars.by_ref() {
                    if ('@'..='~').contains(&seq) {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(c);
    }
    Cow::Owned(out)
}

pub fn clean_log_line(raw: &str) -> (String, String) {
    let unescaped = strip_ansi(raw);
    let mut trimmed = unescaped.trim();
    if trimmed.is_empty() {
        return ("INFO".to_string(), String::new());
    }

    let mut level = "INFO";

    // 1. Strip leading ISO date or HH:mm:ss timestamp
    if trimmed.len() >= 8 {
        let b = trimmed.as_bytes();
        if b[2] == b':'
            && b[5] == b':'
            && b[0].is_ascii_digit()
            && b[1].is_ascii_digit()
            && b[3].is_ascii_digit()
            && b[4].is_ascii_digit()
        {
            trimmed = trimmed[8..].trim_start();
            if trimmed.starts_with('.') || trimmed.starts_with(',') {
                if let Some(idx) = trimmed.find(' ') {
                    trimmed = trimmed[idx..].trim_start();
                }
            }
        } else if trimmed.len() >= 19 && b[4] == b'-' && b[7] == b'-' {
            if let Some(idx) = trimmed.find(' ') {
                trimmed = trimmed[idx..].trim_start();
            }
        }
    }

    // 2. Detect leading log level without allocating an uppercased copy of the entire line
    let prefix_len = trimmed.len().min(8);
    let prefix_ascii = &trimmed.as_bytes()[..prefix_len];
    if prefix_ascii.len() >= 7 && prefix_ascii[..7].eq_ignore_ascii_case(b"WARNING") {
        level = "WARN";
        trimmed = trimmed[7..].trim_start();
    } else if prefix_ascii.len() >= 5 && prefix_ascii[..5].eq_ignore_ascii_case(b"ERROR") {
        level = "ERROR";
        trimmed = trimmed[5..].trim_start();
    } else if prefix_ascii.len() >= 5 && prefix_ascii[..5].eq_ignore_ascii_case(b"FATAL") {
        level = "ERROR";
        trimmed = trimmed[5..].trim_start();
    } else if prefix_ascii.len() >= 5 && prefix_ascii[..5].eq_ignore_ascii_case(b"DEBUG") {
        level = "DEBUG";
        trimmed = trimmed[5..].trim_start();
    } else if prefix_ascii.len() >= 5 && prefix_ascii[..5].eq_ignore_ascii_case(b"TRACE") {
        level = "DEBUG";
        trimmed = trimmed[5..].trim_start();
    } else if prefix_ascii.len() >= 4 && prefix_ascii[..4].eq_ignore_ascii_case(b"INFO") {
        level = "INFO";
        trimmed = trimmed[4..].trim_start();
    } else if prefix_ascii.len() >= 4 && prefix_ascii[..4].eq_ignore_ascii_case(b"WARN") {
        level = "WARN";
        trimmed = trimmed[4..].trim_start();
    }

    // 3. Skip thread indicator e.g. [main] or [pool-1-thread-1]
    if trimmed.starts_with('[') {
        if let Some(end_bracket) = trimmed.find(']') {
            let inside = &trimmed[1..end_bracket];
            if inside.eq_ignore_ascii_case("main")
                || inside.contains("thread")
                || inside.contains("pool")
                || inside.contains("Dispatcher")
            {
                trimmed = trimmed[end_bracket + 1..].trim_start();
            }
        }
    }

    // 4. Strip logger package prefix if followed by " - "
    if let Some(dash_idx) = trimmed.find(" - ") {
        let prefix = &trimmed[..dash_idx];
        if prefix.contains("com.")
            || prefix.contains("org.")
            || prefix.contains("ch.qos")
            || prefix.contains('.')
            || prefix.contains("Config")
            || prefix.contains("Service")
        {
            trimmed = trimmed[dash_idx + 3..].trim_start();
        } else if dash_idx == 0 {
            trimmed = trimmed[3..].trim_start();
        }
    } else if trimmed.starts_with("- ") {
        trimmed = trimmed[2..].trim_start();
    }

    // 5. Fallback severity detection from line keywords
    if level == "INFO" {
        if unescaped.contains("ERROR")
            || unescaped.contains("Exception")
            || unescaped.contains("Error")
            || unescaped.contains("Falha")
            || unescaped.contains("Fatal")
        {
            level = "ERROR";
        } else if unescaped.contains("WARN") || unescaped.contains("Aviso") {
            level = "WARN";
        } else if unescaped.contains("DEBUG") {
            level = "DEBUG";
        }
    }

    let final_msg = if trimmed.is_empty() {
        unescaped.trim().to_string()
    } else {
        trimmed.to_string()
    };
    (level.to_string(), final_msg)
}

impl LogCenter {
    pub fn new(retention_days: u32, login_path: &str, game_path: &str, chat_path: &str) -> Self {
        let login_dir = PathBuf::from(login_path);
        let game_dir = PathBuf::from(game_path);
        let chat_dir = PathBuf::from(chat_path);
        let launcher_dir = PathBuf::from("logs");

        let _ = fs::create_dir_all(&login_dir);
        let _ = fs::create_dir_all(&game_dir);
        let _ = fs::create_dir_all(&chat_dir);
        let _ = fs::create_dir_all(&launcher_dir);

        let mut dir_map = HashMap::new();
        dir_map.insert("login".to_string(), login_dir);
        dir_map.insert("game".to_string(), game_dir.clone());
        dir_map.insert("gameforge".to_string(), game_dir);
        dir_map.insert("chat".to_string(), chat_dir);
        dir_map.insert("launcher".to_string(), launcher_dir.clone());

        let server_dirs = Arc::new(RwLock::new(dir_map));
        let (writer_tx, writer_rx) = mpsc::sync_channel::<DiskLogEvent>(LOG_WRITER_QUEUE_CAPACITY);

        // Single dedicated buffered disk writer thread: avoids open/write/close per log line
        // and flushes cleanly whenever the queue drains (0 syscall storms during Java startup).
        let dirs_for_writer = server_dirs.clone();
        let default_for_writer = launcher_dir.clone();
        let _ = std::thread::Builder::new()
            .name("aion-log-writer".to_string())
            .spawn(move || {
                let mut open_writers: HashMap<String, (String, BufWriter<File>)> = HashMap::new();

                let write_event = |ev: DiskLogEvent,
                                   writers: &mut HashMap<String, (String, BufWriter<File>)>| {
                    let needs_reopen = match writers.get(&ev.server) {
                        Some((d, _)) => d != &ev.date_str,
                        None => true,
                    };

                    if needs_reopen {
                        if let Some((_, mut old)) = writers.remove(&ev.server) {
                            let _ = old.flush();
                        }
                        let dir = {
                            let map = dirs_for_writer.read();
                            map.get(&ev.server)
                                .cloned()
                                .unwrap_or_else(|| default_for_writer.clone())
                        };
                        let _ = fs::create_dir_all(&dir);
                        let file_path = dir.join(format!("{}.log", ev.date_str));
                        if let Ok(file) = OpenOptions::new().create(true).append(true).open(file_path)
                        {
                            writers.insert(
                                ev.server.clone(),
                                (ev.date_str.clone(), BufWriter::with_capacity(8192, file)),
                            );
                        }
                    }

                    if let Some((_, w)) = writers.get_mut(&ev.server) {
                        let _ = w.write_all(ev.line.as_bytes());
                    }
                };

                while let Ok(first_ev) = writer_rx.recv() {
                    write_event(first_ev, &mut open_writers);

                    // Drain any queued burst before flushing once
                    let mut drained = 0usize;
                    while drained < 256 {
                        match writer_rx.try_recv() {
                            Ok(ev) => {
                                write_event(ev, &mut open_writers);
                                drained += 1;
                            }
                            Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => break,
                        }
                    }

                    for (_, w) in open_writers.values_mut() {
                        let _ = w.flush();
                    }
                }

                for (_, w) in open_writers.values_mut() {
                    let _ = w.flush();
                }
            });

        Self {
            entries: Arc::new(Mutex::new(VecDeque::with_capacity(MAX_MEMORY_LOG_ENTRIES + 16))),
            next_id: Arc::new(AtomicU64::new(1)),
            retention_days,
            server_dirs,
            default_dir: launcher_dir,
            writer_tx,
        }
    }

    /// Registers or updates the log directory for a server key (e.g. `remake` -> `GameServer-Remake/log`).
    pub fn register_server_dir(&self, server_key: &str, dir: PathBuf) {
        let mut map = self.server_dirs.write();
        map.insert(server_key.to_string(), dir);
    }

    pub fn push(&self, server: &str, raw_line: &str) {
        let (level, clean_message) = clean_log_line(raw_line);
        if clean_message.trim().is_empty() {
            return;
        }

        let now_local = Local::now();
        let timestamp = now_local.format("%Y-%m-%d %H:%M:%S").to_string();
        let date_str = now_local.format("%Y-%m-%d").to_string();
        let entry_id = self.next_id.fetch_add(1, Ordering::Relaxed);

        let disk_line = format!(
            "[{}] {} - {}: {}\n",
            timestamp,
            server.to_uppercase(),
            level,
            clean_message
        );

        let entry = LogEntry {
            id: entry_id,
            timestamp,
            server: server.to_string(),
            level,
            message: clean_message,
        };

        {
            let mut entries = self.entries.lock();
            if entries.len() >= MAX_MEMORY_LOG_ENTRIES {
                entries.pop_front();
            }
            entries.push_back(entry);
        }

        // Non-blocking enqueue to buffered disk writer (never stalls server stdout/stderr readers)
        let _ = self.writer_tx.try_send(DiskLogEvent {
            server: server.to_string(),
            date_str,
            line: disk_line,
        });
    }

    pub fn get_recent_entries(
        &self,
        limit: usize,
        filter_server: Option<&str>,
        filter_level: Option<&str>,
    ) -> Vec<LogEntry> {
        let entries = self.entries.lock();
        entries
            .iter()
            .filter(|e| {
                if let Some(srv) = filter_server {
                    if srv != "all" && e.server != srv {
                        return false;
                    }
                }
                if let Some(lvl) = filter_level {
                    if lvl != "all" && e.level != lvl {
                        return false;
                    }
                }
                true
            })
            .rev()
            .take(limit)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    }

    /// Incremental fetch: returns only entries with `id > since_id` (capped at `limit`).
    pub fn get_entries_since(
        &self,
        since_id: u64,
        limit: usize,
        filter_server: Option<&str>,
        filter_level: Option<&str>,
    ) -> Vec<LogEntry> {
        let entries = self.entries.lock();
        if let Some(last) = entries.back() {
            if last.id <= since_id {
                return Vec::new();
            }
        } else {
            return Vec::new();
        }

        entries
            .iter()
            .filter(|e| {
                if e.id <= since_id {
                    return false;
                }
                if let Some(srv) = filter_server {
                    if srv != "all" && e.server != srv {
                        return false;
                    }
                }
                if let Some(lvl) = filter_level {
                    if lvl != "all" && e.level != lvl {
                        return false;
                    }
                }
                true
            })
            .rev()
            .take(limit)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    }

    pub fn cleanup_old_logs(&self) {
        let max_age_secs = (self.retention_days as u64) * 86400;
        let now = SystemTime::now();

        let mut dirs: Vec<PathBuf> = self.server_dirs.read().values().cloned().collect();
        dirs.push(self.default_dir.clone());
        dirs.sort();
        dirs.dedup();

        for dir in dirs {
            if let Ok(entries) = fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|s| s.to_str()) == Some("log") {
                        if let Ok(meta) = entry.metadata() {
                            if let Ok(modified) = meta.modified() {
                                if let Ok(age) = now.duration_since(modified) {
                                    if age.as_secs() > max_age_secs {
                                        let _ = fs::remove_file(&path);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incremental_log_fetch_returns_only_new_entries() {
        let dir = std::env::temp_dir().join(format!("aion_logs_test_{}", std::process::id()));
        let dir_str = dir.to_string_lossy().to_string();
        let lc = LogCenter::new(7, &dir_str, &dir_str, &dir_str);

        lc.push("launcher", "Primeira mensagem");
        lc.push("gameforge", "Segunda mensagem");

        let all = lc.get_recent_entries(50, None, None);
        assert_eq!(all.len(), 2);
        let last_id = all.last().unwrap().id;

        // Nothing new -> empty vector (0 DOM work)
        assert!(lc.get_entries_since(last_id, 50, None, None).is_empty());

        lc.push("remake", "Terceira mensagem");
        let delta = lc.get_entries_since(last_id, 50, None, None);
        assert_eq!(delta.len(), 1);
        assert_eq!(delta[0].server, "remake");

        let _ = fs::remove_dir_all(&dir);
    }
}
