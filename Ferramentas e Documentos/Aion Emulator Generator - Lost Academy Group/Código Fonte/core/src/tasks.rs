use chrono::{DateTime, Utc};
use crossbeam_channel::{Receiver, Sender, unbounded};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Running => "RUNNING",
            Self::Completed => "COMPLETED",
            Self::Failed => "FAILED",
            Self::Cancelled => "CANCELLED",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskProgress {
    pub task_id: String,
    pub title: String,
    pub stage: String,
    pub processed: usize,
    pub total: usize,
    pub errors: usize,
    pub warnings: usize,
    pub elapsed_ms: u64,
    pub status: TaskStatus,
    pub message: String,
}

impl TaskProgress {
    pub fn pending(&self) -> usize {
        self.total.saturating_sub(self.processed)
    }

    pub fn fraction(&self) -> f32 {
        if self.total == 0 {
            if self.status == TaskStatus::Completed {
                1.0
            } else {
                0.0
            }
        } else {
            (self.processed as f32 / self.total as f32).clamp(0.0, 1.0)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRecord {
    pub id: String,
    pub title: String,
    pub category: String,
    pub status: TaskStatus,
    pub progress: TaskProgress,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub enum TaskEvent {
    Started(TaskRecord),
    Progress(TaskProgress),
    Finished {
        task_id: String,
        status: TaskStatus,
        message: String,
        elapsed_ms: u64,
    },
}

#[derive(Clone, Default)]
pub struct TaskCancellation {
    flag: Arc<AtomicBool>,
}

impl TaskCancellation {
    pub fn new() -> Self {
        Self {
            flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

#[derive(Clone)]
pub struct TaskHandle {
    pub id: String,
    pub title: String,
    pub cancellation: TaskCancellation,
    started_instant: Instant,
    manager: TaskManager,
}

impl TaskHandle {
    pub fn is_cancelled(&self) -> bool {
        self.cancellation.is_cancelled()
    }

    pub fn update(
        &self,
        stage: impl Into<String>,
        processed: usize,
        total: usize,
        errors: usize,
        warnings: usize,
        message: impl Into<String>,
    ) {
        let prog = TaskProgress {
            task_id: self.id.clone(),
            title: self.title.clone(),
            stage: stage.into(),
            processed,
            total,
            errors,
            warnings,
            elapsed_ms: self.started_instant.elapsed().as_millis() as u64,
            status: if self.is_cancelled() {
                TaskStatus::Cancelled
            } else {
                TaskStatus::Running
            },
            message: message.into(),
        };
        self.manager.publish_progress(prog);
    }

    pub fn finish(&self, status: TaskStatus, message: impl Into<String>) {
        let elapsed_ms = self.started_instant.elapsed().as_millis() as u64;
        self.manager
            .publish_finished(&self.id, status, message.into(), elapsed_ms);
    }
}

#[derive(Clone)]
pub struct TaskManager {
    inner: Arc<Mutex<TaskManagerInner>>,
    tx: Sender<TaskEvent>,
    rx: Receiver<TaskEvent>,
    repaint_hook: Arc<Mutex<Option<Arc<dyn Fn() + Send + Sync>>>>,
    last_progress_notify: Arc<Mutex<Option<Instant>>>,
}

struct TaskManagerInner {
    tasks: HashMap<String, TaskRecord>,
    cancellations: HashMap<String, TaskCancellation>,
    history_order: Vec<String>,
}

impl Default for TaskManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskManager {
    pub fn new() -> Self {
        let (tx, rx) = unbounded();
        Self {
            inner: Arc::new(Mutex::new(TaskManagerInner {
                tasks: HashMap::new(),
                cancellations: HashMap::new(),
                history_order: Vec::new(),
            })),
            tx,
            rx,
            repaint_hook: Arc::new(Mutex::new(None)),
            last_progress_notify: Arc::new(Mutex::new(None)),
        }
    }

    /// Registers an optional GUI wakeup callback (e.g. `egui::Context::request_repaint`),
    /// ensuring strictly event-driven updates with 0% CPU usage when idle.
    pub fn set_repaint_hook(&self, hook: Arc<dyn Fn() + Send + Sync>) {
        if let Ok(mut g) = self.repaint_hook.lock() {
            *g = Some(hook);
        }
    }

    /// Immediately wakes up the GUI (event-driven repaint).
    pub fn notify_ui(&self) {
        if let Ok(g) = self.repaint_hook.lock() {
            if let Some(ref f) = *g {
                f();
            }
        }
    }

    /// Throttled GUI wakeup (~20 Hz max) for high-frequency progress updates.
    fn notify_ui_throttled(&self) {
        let should_notify = if let Ok(mut last) = self.last_progress_notify.lock() {
            let now = Instant::now();
            match *last {
                Some(prev) if now.duration_since(prev).as_millis() < 50 => false,
                _ => {
                    *last = Some(now);
                    true
                }
            }
        } else {
            true
        };
        if should_notify {
            self.notify_ui();
        }
    }

    pub fn start_task(&self, category: impl Into<String>, title: impl Into<String>) -> TaskHandle {
        let id = format!("task-{}", Uuid::new_v4().simple());
        let title_s = title.into();
        let cancel = TaskCancellation::new();
        let progress = TaskProgress {
            task_id: id.clone(),
            title: title_s.clone(),
            stage: "Inicializando".to_string(),
            processed: 0,
            total: 0,
            errors: 0,
            warnings: 0,
            elapsed_ms: 0,
            status: TaskStatus::Running,
            message: "Tarefa iniciada".to_string(),
        };
        let record = TaskRecord {
            id: id.clone(),
            title: title_s.clone(),
            category: category.into(),
            status: TaskStatus::Running,
            progress,
            started_at: Utc::now(),
            finished_at: None,
        };
        if let Ok(mut guard) = self.inner.lock() {
            guard.tasks.insert(id.clone(), record.clone());
            guard.cancellations.insert(id.clone(), cancel.clone());
            guard.history_order.push(id.clone());
        }
        let _ = self.tx.send(TaskEvent::Started(record));
        self.notify_ui();

        TaskHandle {
            id,
            title: title_s,
            cancellation: cancel,
            started_instant: Instant::now(),
            manager: self.clone(),
        }
    }

    fn publish_progress(&self, progress: TaskProgress) {
        if let Ok(mut guard) = self.inner.lock() {
            if let Some(rec) = guard.tasks.get_mut(&progress.task_id) {
                rec.status = progress.status;
                rec.progress = progress.clone();
            }
        }
        let _ = self.tx.send(TaskEvent::Progress(progress));
        self.notify_ui_throttled();
    }

    fn publish_finished(&self, task_id: &str, status: TaskStatus, message: String, elapsed_ms: u64) {
        if let Ok(mut guard) = self.inner.lock() {
            if let Some(rec) = guard.tasks.get_mut(task_id) {
                rec.status = status;
                rec.progress.status = status;
                rec.progress.elapsed_ms = elapsed_ms;
                rec.progress.message = message.clone();
                rec.finished_at = Some(Utc::now());
            }
        }
        let _ = self.tx.send(TaskEvent::Finished {
            task_id: task_id.to_string(),
            status,
            message,
            elapsed_ms,
        });
        self.notify_ui();
    }

    pub fn cancel_task(&self, task_id: &str) -> bool {
        if let Ok(guard) = self.inner.lock() {
            if let Some(c) = guard.cancellations.get(task_id) {
                c.cancel();
                return true;
            }
        }
        false
    }

    pub fn cancel_all_active(&self) {
        if let Ok(guard) = self.inner.lock() {
            for (id, rec) in &guard.tasks {
                if rec.status == TaskStatus::Running {
                    if let Some(c) = guard.cancellations.get(id) {
                        c.cancel();
                    }
                }
            }
        }
    }

    pub fn drain_events(&self) -> Vec<TaskEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.rx.try_recv() {
            out.push(ev);
        }
        out
    }

    pub fn snapshot(&self) -> Vec<TaskRecord> {
        if let Ok(guard) = self.inner.lock() {
            guard
                .history_order
                .iter()
                .rev()
                .filter_map(|id| guard.tasks.get(id).cloned())
                .collect()
        } else {
            Vec::new()
        }
    }

    pub fn active_task(&self) -> Option<TaskRecord> {
        self.snapshot()
            .into_iter()
            .find(|r| r.status == TaskStatus::Running)
    }

    pub fn active_tasks(&self) -> Vec<TaskRecord> {
        self.snapshot()
            .into_iter()
            .filter(|r| r.status == TaskStatus::Running)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_lifecycle_and_cancellation() {
        let tm = TaskManager::new();
        let h = tm.start_task("TEST", "Scan Demo");
        assert!(!h.is_cancelled());
        h.update("Parsing", 5, 10, 0, 1, "Halfway");
        assert!(tm.cancel_task(&h.id));
        assert!(h.is_cancelled());
        h.finish(TaskStatus::Cancelled, "Cancelled by user");
        let events = tm.drain_events();
        assert_eq!(events.len(), 3);
        assert!(tm.active_task().is_none());
    }
}
