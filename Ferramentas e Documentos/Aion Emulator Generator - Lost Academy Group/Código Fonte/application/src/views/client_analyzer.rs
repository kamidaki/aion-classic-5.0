use crate::theme;
use eg_engine::PlatformEngine;

#[derive(Default)]
pub struct ClientAnalyzerViewState {
    pub extract_entities: bool,
    pub filter: String,
}

pub fn render(ui: &mut egui::Ui, engine: &PlatformEngine, state: &mut ClientAnalyzerViewState) {
    ui.horizontal(|ui| {
        ui.heading("Client Analyzer — Engine Nativa Rust (PAK / BXML / XML / L10N / PE)");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let extract = state.extract_entities;
            if ui.button("Executar Análise do Cliente").clicked() {
                engine.spawn_background(
                    "CLIENT",
                    if extract {
                        "Análise Profunda do Cliente (com catálogos DATA/)".into()
                    } else {
                        "Indexação Estrutural do Cliente".into()
                    },
                    move |eng, h| {
                        let rep = eng.run_client_analysis(extract, Some(&h))?;
                        Ok(format!(
                            "{} arquivos analisados, {} PAKs ({} internos), {} binários",
                            rep.total_files_scanned,
                            rep.domain_counts.pak_archives,
                            rep.domain_counts.pak_internal_files,
                            rep.binaries.len()
                        ))
                    },
                );
            }
            ui.checkbox(
                &mut state.extract_entities,
                "Extrair catálogos DATA/ + L10N Strings",
            );
        });
    });
    ui.add_space(8.0);

    let report_opt = engine.state.read().ok().and_then(|s| s.client_report.clone());
    let Some(rep) = report_opt else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Nenhuma análise de cliente em memória. Clique em 'Executar Análise do Cliente' para iniciar sob demanda (zero execução automática ao abrir).");
        });
        return;
    };

    ui.columns(4, |cols| {
        small_stat(&mut cols[0], "Versão Detectada", &rep.detected_version, theme::ACCENT_CYAN);
        small_stat(&mut cols[1], "Arquivos / PAKs", &format!("{} / {}", rep.total_files_scanned, rep.domain_counts.pak_archives), theme::STATUS_OK);
        small_stat(&mut cols[2], "Internos em PAK", &rep.domain_counts.pak_internal_files.to_string(), theme::ACCENT_SKY);
        small_stat(&mut cols[3], "Localizações / Strings", &format!("{} / {}", rep.locales.len(), rep.domain_counts.strings), theme::STATUS_INFO);
    });

    ui.add_space(10.0);
    theme::card_frame().show(ui, |ui| {
        ui.label(egui::RichText::new("Contagem de Entidades Extraídas (DATA/)").strong());
        ui.horizontal_wrapped(|ui| {
            for (k, v) in [
                ("Items", rep.domain_counts.items),
                ("NPCs", rep.domain_counts.npcs),
                ("Skills", rep.domain_counts.skills),
                ("Quests", rep.domain_counts.quests),
                ("Worlds", rep.domain_counts.worlds),
                ("Gatherables", rep.domain_counts.gatherables),
                ("Recipes", rep.domain_counts.recipes),
                ("Titles", rep.domain_counts.titles),
                ("Pets", rep.domain_counts.pets),
                ("UI XML", rep.domain_counts.ui_files),
            ] {
                theme::badge(ui, &format!("{k}: {v}"), theme::ACCENT_CYAN);
            }
        });
    });

    ui.add_space(10.0);
    theme::card_frame().show(ui, |ui| {
        ui.label(egui::RichText::new("Binários Principais Detectados (PE32 / PE32+)").strong());
        ui.add_space(4.0);
        for b in &rep.binaries {
            ui.horizontal_wrapped(|ui| {
                ui.monospace(egui::RichText::new(&b.relative_path).strong());
                theme::badge(ui, &b.pe.architecture, theme::ACCENT_SKY);
                theme::badge(
                    ui,
                    if b.pe.packed_or_protected { "PROTEGIDO/PACKED" } else { "DESEMPACOTADO" },
                    if b.pe.packed_or_protected { theme::STATUS_WARN } else { theme::STATUS_OK },
                );
                ui.monospace(
                    egui::RichText::new(format!(
                        "SHA256={}.. | {:.2} MB | Entropia={:.2}",
                        &b.sha256[..12.min(b.sha256.len())],
                        b.size_bytes as f64 / 1_048_576.0,
                        b.pe.file_entropy
                    ))
                    .size(11.0)
                    .color(theme::TEXT_SECONDARY),
                );
            });
        }
    });

    ui.add_space(10.0);
    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Inventário de Arquivos & Formatos").strong());
            ui.add(egui::TextEdit::singleline(&mut state.filter).hint_text("Filtrar caminho ou formato..."));
        });
        ui.add_space(4.0);
        let q = state.filter.to_ascii_lowercase();
        egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
            for f in rep
                .files
                .iter()
                .filter(|f| {
                    q.is_empty()
                        || f.relative_path.to_ascii_lowercase().contains(&q)
                        || f.format_id.to_ascii_lowercase().contains(&q)
                })
                .take(300)
            {
                ui.horizontal(|ui| {
                    theme::badge(ui, &f.format_id, if f.valid { theme::ACCENT_CYAN } else { theme::STATUS_ERR });
                    ui.monospace(egui::RichText::new(&f.relative_path).size(11.5));
                    ui.label(egui::RichText::new(&f.summary).size(11.0).color(theme::TEXT_SECONDARY));
                });
            }
        });
    });
}

fn small_stat(ui: &mut egui::Ui, label: &str, value: &str, color: egui::Color32) {
    theme::card_frame().show(ui, |ui| {
        ui.label(egui::RichText::new(label).size(11.0).color(theme::TEXT_SECONDARY));
        ui.label(egui::RichText::new(value).size(16.0).strong().color(color));
    });
}
