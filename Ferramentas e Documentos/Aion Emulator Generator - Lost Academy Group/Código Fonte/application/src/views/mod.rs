pub mod ai_assistant;
pub mod build_and_history;
pub mod client_analyzer;
pub mod correction_center;
pub mod dashboard;
pub mod diff_view;
pub mod emulator_analyzer;
pub mod emulator_generator;
pub mod protocol_view;
pub mod reverse_engineering;
pub mod settings;
pub mod static_data_view;

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};

/// Non-blocking native folder/file dialog helper.
/// Spawns `rfd::FileDialog` on a background OS thread so the egui UI loop,
/// menus, and progress updates remain 100% responsive while the dialog is open.
pub struct AsyncFilePicker {
    tx: Sender<(String, PathBuf)>,
    rx: Receiver<(String, PathBuf)>,
    pending_tag: Option<String>,
}

impl Default for AsyncFilePicker {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx,
            pending_tag: None,
        }
    }
}

impl AsyncFilePicker {
    pub fn pick_folder(&mut self, tag: impl Into<String>, ctx: egui::Context) {
        if self.pending_tag.is_some() {
            return;
        }
        let tag_s = tag.into();
        self.pending_tag = Some(tag_s.clone());
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let picked = rfd::FileDialog::new().pick_folder();
            if let Some(path) = picked {
                let _ = tx.send((tag_s, path));
            } else {
                let _ = tx.send((String::new(), PathBuf::new()));
            }
            ctx.request_repaint();
        });
    }

    pub fn pick_file(
        &mut self,
        tag: impl Into<String>,
        filter_name: &'static str,
        extensions: &'static [&'static str],
        ctx: egui::Context,
    ) {
        if self.pending_tag.is_some() {
            return;
        }
        let tag_s = tag.into();
        self.pending_tag = Some(tag_s.clone());
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let picked = rfd::FileDialog::new()
                .add_filter(filter_name, extensions)
                .pick_file();
            if let Some(path) = picked {
                let _ = tx.send((tag_s, path));
            } else {
                let _ = tx.send((String::new(), PathBuf::new()));
            }
            ctx.request_repaint();
        });
    }

    /// Polls for a completed file/folder selection without blocking.
    pub fn poll(&mut self) -> Option<(String, PathBuf)> {
        while let Ok((tag, path)) = self.rx.try_recv() {
            self.pending_tag = None;
            if !tag.is_empty() && !path.as_os_str().is_empty() {
                return Some((tag, path));
            }
        }
        None
    }

    pub fn is_busy(&self) -> bool {
        self.pending_tag.is_some()
    }
}
