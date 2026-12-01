use crate::theme;
use crate::views::AsyncFilePicker;
use eg_engine::PlatformEngine;
use eg_reverse_engineering::GhidraRunOptions;
use std::path::PathBuf;

pub struct ReverseEngineeringViewState {
    pub selected_binary: String,
    pub run_headless: bool,
    pub force_reanalyze: bool,
    pub skip_packed: bool,
    pub timeout_seconds: u64,
    pub selected_fn_idx: usize,
    pub picker: AsyncFilePicker,
}

impl Default for ReverseEngineeringViewState {
    fn default() -> Self {
        Self {
            selected_binary: r"D:\GameForge\aionclassic\bin64\TextEngine.dll".to_string(),
            run_headless: true,
            force_reanalyze: false,
            skip_packed: true,
            timeout_seconds: 180,
            selected_fn_idx: 0,
            picker: AsyncFilePicker::default(),
        }
    }
}

pub fn render(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    state: &mut ReverseEngineeringViewState,
    layman_mode: bool,
) {
    if let Some((tag, picked)) = state.picker.poll() {
        if tag == "re_binary" {
            state.selected_binary = picked.display().to_string();
        }
    }

    let cache = engine.ui_cache_snapshot();
    let cfg = engine.current_config();
    let health = &cache.ghidra_health;

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("Ghidra Reversa — DecompInterface C, Call Graphs & Auditoria PE")
                    .size(18.0)
                    .strong(),
            );
            let sub = if layman_mode {
                "Analisa os arquivos executáveis do cliente em segundo plano (sem janelas CMD), identificando binários protegidos e descompilando funções C."
            } else {
                "ExtractAionMetadata.java v2: DecompInterface com limites triplos (10s/fn, 80 fns, 90s cap), grafo de chamadas, structs e fast-path para PE empacotado."
            };
            ui.label(egui::RichText::new(sub).size(11.5).color(theme::TEXT_SECONDARY));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::secondary_button(ui, "Revalidar Ghidra").clicked() {
                engine.refresh_cache_async();
            }
        });
    });
    ui.add_space(6.0);

    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            theme::badge(
                ui,
                if health.installed { "GHIDRA 12.1.4 PRONTO" } else { "GHIDRA PENDENTE" },
                if health.installed { theme::STATUS_OK } else { theme::STATUS_WARN },
            );
            ui.monospace(format!(
                "Versão: {} | Standalone: {} | Script v2: ExtractAionMetadata.java",
                health.version, health.managed_standalone
            ));
        });
        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("Atalhos do Cliente:").size(11.5).color(theme::TEXT_SECONDARY));
            for dll in ["TextEngine.dll", "Game.dll", "CrySystem.dll"] {
                let p = PathBuf::from(&cfg.paths.client_path).join("bin64").join(dll);
                if ui.small_button(dll).clicked() {
                    state.selected_binary = p.display().to_string();
                }
            }
        });

        ui.horizontal(|ui| {
            ui.add_sized(
                [(ui.available_width() - 290.0).max(200.0), 24.0],
                egui::TextEdit::singleline(&mut state.selected_binary)
                    .font(egui::TextStyle::Monospace),
            );
            if ui
                .add_enabled(!state.picker.is_busy(), egui::Button::new("Selecionar..."))
                .clicked()
            {
                state.picker.pick_file(
                    "re_binary",
                    "PE Binaries",
                    &["dll", "bin", "exe"],
                    ui.ctx().clone(),
                );
            }
            if theme::primary_button(ui, "Analisar Binário").clicked() {
                let target = PathBuf::from(state.selected_binary.trim());
                let opts = GhidraRunOptions {
                    run_ghidra_headless: state.run_headless,
                    force_reanalyze: state.force_reanalyze,
                    analysis_timeout_seconds: state.timeout_seconds,
                    max_java_memory_mb: 4096,
                    skip_headless_if_packed: state.skip_packed,
                };
                engine.spawn_background(
                    "GHIDRA",
                    format!("Ghidra v2: {}", target.display()),
                    move |eng, h| {
                        let rep = eng.run_reverse_engineering(&target, &opts, Some(&h))?;
                        Ok(format!(
                            "RE concluída ({}): funcs={}, decompiled={}, call_edges={}, packed={}",
                            rep.binary_name,
                            rep.total_functions,
                            rep.decompiled_functions.len(),
                            rep.call_edges.len(),
                            rep.pe.packed_or_protected
                        ))
                    },
                );
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(
                &mut state.run_headless,
                "Executar Ghidra Headless v2 (Decompiler C + Call Graph, 0 CMD)",
            );
            ui.checkbox(&mut state.skip_packed, "Pular Headless se PE empacotado");
            ui.checkbox(&mut state.force_reanalyze, "Ignorar cache SHA-256");
        });
    });

    ui.add_space(10.0);
    let reports = engine
        .state
        .read()
        .ok()
        .map(|s| s.re_reports.clone())
        .unwrap_or_default();

    if reports.is_empty() {
        theme::card_frame().show(ui, |ui| {
            ui.label("Nenhum binário analisado ainda. Selecione TextEngine.dll (desempacotada) ou Game.dll e clique em 'Analisar Binário'.");
        });
        return;
    }

    for rep in reports.iter().rev() {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(&rep.binary_name)
                        .strong()
                        .size(14.5)
                        .color(theme::ACCENT_CYAN),
                );
                theme::badge(ui, &rep.pe.architecture, theme::ACCENT_SKY);
                if rep.cache_hit {
                    theme::badge(ui, "CACHE SHA-256", theme::STATUS_OK);
                }
                if rep.ghidra_executed {
                    theme::badge(ui, "GHIDRA V2 EXECUTADO", theme::STATUS_OK);
                }
                if rep.pe.packed_or_protected {
                    theme::badge(ui, "EMPACOTADO / PROTEGIDO", theme::STATUS_WARN);
                } else {
                    theme::badge(ui, "DESEMPACOTADO", theme::STATUS_OK);
                }
                ui.monospace(format!(
                    "Entropia={:.2} | Funcs={} | Decompiled={} | CallEdges={} | Structs={} | Flows={}",
                    rep.pe.file_entropy,
                    rep.total_functions,
                    rep.decompiled_functions.len(),
                    rep.call_edges.len(),
                    rep.structs.len(),
                    rep.packet_flows.len()
                ));
            });

            if let Some(ref lim) = rep.packed_limitation {
                ui.add_space(4.0);
                egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(245, 158, 11, 20))
                    .stroke(egui::Stroke::new(1.0, theme::STATUS_WARN))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(lim).size(11.5).color(theme::STATUS_WARN));
                    });
            }

            if !rep.decompiled_functions.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(format!(
                        "Funções Descompiladas pelo Ghidra DecompInterface ({})",
                        rep.decompiled_functions.len()
                    ))
                    .strong()
                    .size(12.5),
                );
                let idx = state.selected_fn_idx.min(rep.decompiled_functions.len() - 1);
                ui.horizontal_wrapped(|ui| {
                    for (i, df) in rep.decompiled_functions.iter().take(12).enumerate() {
                        if ui.selectable_label(i == idx, &df.name).clicked() {
                            state.selected_fn_idx = i;
                        }
                    }
                });
                let df = &rep.decompiled_functions[idx];
                ui.monospace(
                    egui::RichText::new(format!(
                        "{} @ {} | Callers: [{}] | Callees: [{}]",
                        df.signature,
                        df.address,
                        df.callers.iter().take(5).cloned().collect::<Vec<_>>().join(", "),
                        df.callees.iter().take(5).cloned().collect::<Vec<_>>().join(", ")
                    ))
                    .size(10.8)
                    .color(theme::ACCENT_SKY),
                );
                theme::code_frame().show(ui, |ui| {
                    egui::ScrollArea::both()
                        .id_salt(format!("re_pseudo_{}", rep.binary_sha256))
                        .max_height(210.0)
                        .show(ui, |ui| {
                            ui.monospace(egui::RichText::new(&df.c_pseudocode).size(11.0));
                        });
                });
            }
        });
        ui.add_space(8.0);
    }
}
