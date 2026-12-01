use crate::theme;
use crate::views::AsyncFilePicker;
use eg_engine::PlatformEngine;
use eg_reverse_engineering::GhidraRunOptions;
use std::path::PathBuf;

pub struct ReverseEngineeringViewState {
    pub selected_binary: String,
    pub run_headless: bool,
    pub force_reanalyze: bool,
    pub timeout_seconds: u64,
    pub picker: AsyncFilePicker,
}

impl Default for ReverseEngineeringViewState {
    fn default() -> Self {
        Self {
            selected_binary: r"D:\GameForge\aionclassic\bin64\Game.dll".to_string(),
            run_headless: false,
            force_reanalyze: false,
            timeout_seconds: 300,
            picker: AsyncFilePicker::default(),
        }
    }
}

pub fn render(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    state: &mut ReverseEngineeringViewState,
) {
    if let Some((tag, picked)) = state.picker.poll() {
        if tag == "re_binary" {
            state.selected_binary = picked.display().to_string();
        }
    }

    // 100% cache-backed — ZERO filesystem reads per frame!
    let cache = engine.ui_cache_snapshot();
    let health = &cache.ghidra_health;

    ui.horizontal(|ui| {
        ui.heading("Reverse Engineering — Gerenciamento Ghidra & Análise de Binários");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Revalidar Ghidra").clicked() {
                engine.refresh_cache_async();
            }
        });
    });
    ui.add_space(6.0);

    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            theme::badge(
                ui,
                if health.installed {
                    "GHIDRA PRONTO"
                } else {
                    "GHIDRA PENDENTE"
                },
                if health.installed {
                    theme::STATUS_OK
                } else {
                    theme::STATUS_WARN
                },
            );
            ui.monospace(format!(
                "Versão: {} | Standalone: {} | Licença: {}",
                health.version, health.managed_standalone, health.license_present
            ));
        });
        ui.label(
            egui::RichText::new(format!(
                "Scripts: {} | Projetos controlados: {}",
                health.scripts_dir, health.projects_dir
            ))
            .monospace()
            .size(10.5)
            .color(theme::TEXT_MUTED),
        );
        for note in &health.notes {
            ui.label(egui::RichText::new(note).size(11.0).color(theme::STATUS_WARN));
        }
    });

    ui.add_space(8.0);
    theme::card_frame().show(ui, |ui| {
        ui.label(
            egui::RichText::new(
                "Alvo Binário (Game.dll, Aion.bin, CrySystem.dll ou Dump Desempacotado)",
            )
            .strong(),
        );
        ui.horizontal(|ui| {
            ui.add_sized(
                [(ui.available_width() - 260.0).max(200.0), 22.0],
                egui::TextEdit::singleline(&mut state.selected_binary)
                    .font(egui::TextStyle::Monospace),
            );
            if ui
                .add_enabled(
                    !state.picker.is_busy(),
                    egui::Button::new("Selecionar Binário..."),
                )
                .clicked()
            {
                state.picker.pick_file(
                    "re_binary",
                    "PE Binaries",
                    &["dll", "bin", "exe"],
                    ui.ctx().clone(),
                );
            }
            if ui.button("Analisar Binário").clicked() {
                let target = PathBuf::from(state.selected_binary.trim());
                let opts = GhidraRunOptions {
                    run_ghidra_headless: state.run_headless,
                    force_reanalyze: state.force_reanalyze,
                    analysis_timeout_seconds: state.timeout_seconds,
                    max_java_memory_mb: 4096,
                };
                engine.spawn_background(
                    "GHIDRA",
                    format!("Engenharia Reversa: {}", target.display()),
                    move |eng, h| {
                        let rep = eng.run_reverse_engineering(&target, &opts, Some(&h))?;
                        Ok(format!(
                            "RE concluída (cache_hit={}, packed={}, funcs={}, opcodes={})",
                            rep.cache_hit,
                            rep.pe.packed_or_protected,
                            rep.total_functions,
                            rep.opcode_candidates.len()
                        ))
                    },
                );
            }
        });
        ui.horizontal(|ui| {
            ui.checkbox(
                &mut state.run_headless,
                "Executar Ghidra Headless em segundo plano (sem CMD)",
            );
            ui.checkbox(&mut state.force_reanalyze, "Ignorar cache SHA-256");
            ui.label("Timeout (s):");
            ui.add(egui::DragValue::new(&mut state.timeout_seconds).range(60..=3600));
        });
    });

    ui.add_space(10.0);
    let reports = engine
        .state
        .read()
        .ok()
        .map(|s| s.re_reports.clone())
        .unwrap_or_default();

    for rep in reports.iter().rev() {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(&rep.binary_name).strong().size(14.0));
                theme::badge(ui, &rep.pe.architecture, theme::ACCENT_CYAN);
                if rep.cache_hit {
                    theme::badge(ui, "CACHE SHA-256 HIT", theme::STATUS_OK);
                }
                if rep.pe.packed_or_protected {
                    theme::badge(ui, "PACKED / PROTECTED PE", theme::STATUS_WARN);
                }
                ui.monospace(format!(
                    "Funcs={} | Syms={} | Strings={} | XRefs={} | Structs={} | Opcodes={}",
                    rep.total_functions,
                    rep.total_symbols,
                    rep.total_strings,
                    rep.xrefs.len(),
                    rep.structs.len(),
                    rep.opcode_candidates.len()
                ));
            });
            for w in &rep.warnings {
                ui.label(egui::RichText::new(w).size(11.5).color(theme::STATUS_WARN));
            }
            if let Some(ref md) = rep.report_markdown_path {
                ui.monospace(
                    egui::RichText::new(format!("Relatório: {md}"))
                        .size(10.5)
                        .color(theme::TEXT_MUTED),
                );
            }
        });
        ui.add_space(6.0);
    }
}
