use crate::theme;
use eg_core::{DiffDecision, Severity};
use eg_diff_engine::DiffLevel;
use eg_engine::PlatformEngine;

#[derive(Default)]
pub struct DiffViewState {
    pub search: String,
    pub selected_id: Option<String>,
    pub filter_severity: Option<Severity>,
    pub filter_level: Option<DiffLevel>,
    pub note_draft: String,
}

pub fn render(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    state: &mut DiffViewState,
    on_navigate: &mut Option<crate::NavSection>,
) {
    ui.horizontal(|ui| {
        ui.heading("Compatibility & Diff — Comparação Semântica em 10 Níveis");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Executar Comparação Cliente vs Emulador").clicked() {
                engine.spawn_background("DIFF", "Comparação Semântica Cliente ↔ Emulador".into(), |eng, h| {
                    let rep = eng.run_diff_comparison(Some(&h))?;
                    Ok(format!(
                        "{} divergências (CRIT={}, HIGH={}, MED={}, FIXABLE={})",
                        rep.total_items, rep.critical_count, rep.high_count, rep.medium_count, rep.fixable_count
                    ))
                });
            }
        });
    });
    ui.add_space(6.0);

    let report_opt = engine.state.read().ok().and_then(|s| s.diff_report.clone());
    let Some(rep) = report_opt else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Execute a comparação para visualizar divergências em 10 níveis com evidências, severidade e geração de correções.");
        });
        return;
    };

    ui.horizontal_wrapped(|ui| {
        theme::badge(ui, &format!("CRITICAL: {}", rep.critical_count), theme::STATUS_ERR);
        theme::badge(ui, &format!("HIGH: {}", rep.high_count), theme::STATUS_WARN);
        theme::badge(ui, &format!("MEDIUM: {}", rep.medium_count), theme::ACCENT_SKY);
        theme::badge(ui, &format!("LOW: {}", rep.low_count), theme::TEXT_SECONDARY);
        theme::badge(ui, &format!("INFO/CUSTOM: {}", rep.informational_count), theme::STATUS_INFO);
        ui.add(egui::TextEdit::singleline(&mut state.search).hint_text("Filtrar divergência..."));
        if ui.small_button("Todas").clicked() {
            state.filter_severity = None;
            state.filter_level = None;
        }
        if ui.small_button("Críticas/Altas").clicked() {
            state.filter_severity = Some(Severity::Critical);
        }
        if ui.small_button("Opcodes").clicked() {
            state.filter_level = Some(DiffLevel::Opcode);
        }
    });

    ui.add_space(8.0);
    let q = state.search.to_ascii_lowercase();
    let filtered: Vec<_> = rep
        .items
        .iter()
        .filter(|it| {
            if let Some(ref s) = state.filter_severity {
                if &it.severity != s && !(s == &Severity::Critical && it.severity == Severity::High) {
                    return false;
                }
            }
            if let Some(ref l) = state.filter_level {
                if &it.level != l {
                    return false;
                }
            }
            q.is_empty()
                || it.incompatibility_type.to_ascii_lowercase().contains(&q)
                || it.target_file.to_ascii_lowercase().contains(&q)
                || it.exact_location.to_ascii_lowercase().contains(&q)
        })
        .cloned()
        .collect();

    ui.columns(2, |cols| {
        theme::card_frame().show(&mut cols[0], |ui| {
            ui.label(egui::RichText::new(format!("Divergências ({})", filtered.len())).strong());
            egui::ScrollArea::vertical().max_height(460.0).show(ui, |ui| {
                for it in filtered.iter().take(300) {
                    let selected = state.selected_id.as_deref() == Some(it.id.as_str());
                    let sev_col = match it.severity {
                        Severity::Critical => theme::STATUS_ERR,
                        Severity::High => theme::STATUS_WARN,
                        Severity::Medium => theme::ACCENT_SKY,
                        Severity::Low => theme::TEXT_SECONDARY,
                        Severity::Informational => theme::STATUS_INFO,
                    };
                    let resp = ui.selectable_label(
                        selected,
                        format!(
                            "[{}] [{}] {} — {}",
                            it.severity.as_str(),
                            it.level.as_str(),
                            it.incompatibility_type,
                            it.exact_location
                        ),
                    );
                    if resp.clicked() {
                        state.selected_id = Some(it.id.clone());
                        state.note_draft = it.operator_note.clone();
                    }
                    ui.horizontal(|ui| {
                        theme::badge(ui, it.decision.as_str(), sev_col);
                        if it.possible_intentional_custom {
                            theme::badge(ui, "POSSÍVEL CUSTOM", theme::STATUS_INFO);
                        }
                        if it.fix_hint.is_some() {
                            theme::badge(ui, "AUTO-FIX", theme::STATUS_OK);
                        }
                    });
                    ui.add_space(3.0);
                }
            });
        });

        theme::card_frame().show(&mut cols[1], |ui| {
            let active = state
                .selected_id
                .as_deref()
                .and_then(|id| rep.items.iter().find(|i| i.id == id))
                .or_else(|| filtered.first());
            let Some(item) = active else {
                ui.label("Selecione uma divergência à esquerda para inspecionar evidências e gerar correção.");
                return;
            };

            ui.label(egui::RichText::new(&item.incompatibility_type).strong().size(14.0).color(theme::ACCENT_CYAN));
            ui.monospace(format!("ID: {} | Nível: {} | Confiança: {}", item.id, item.level.as_str(), item.confidence.as_str()));
            ui.separator();

            egui::Grid::new("diff_detail_grid").num_columns(2).spacing([10.0, 4.0]).show(ui, |ui| {
                ui.label("Origem:"); ui.monospace(&item.source_file); ui.end_row();
                ui.label("Destino:"); ui.monospace(&item.target_file); ui.end_row();
                ui.label("Local Exato:"); ui.monospace(&item.exact_location); ui.end_row();
                ui.label("Cliente:"); ui.label(egui::RichText::new(&item.client_value).color(theme::STATUS_OK)); ui.end_row();
                ui.label("Emulador:"); ui.label(egui::RichText::new(&item.emulator_value).color(theme::STATUS_WARN)); ui.end_row();
            });

            ui.add_space(6.0);
            ui.label(egui::RichText::new("Explicação Técnica:").strong());
            ui.label(&item.technical_explanation);
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Correção Recomendada:").strong());
            ui.label(egui::RichText::new(&item.recommended_fix).color(theme::ACCENT_SKY));

            ui.add_space(6.0);
            ui.label(egui::RichText::new("Evidências:").strong());
            for ev in &item.evidences {
                ui.label(
                    egui::RichText::new(format!("• [{}] {} ({}): {}", ev.confidence.as_str(), ev.source, ev.location, ev.summary))
                        .size(11.0)
                        .color(theme::TEXT_SECONDARY),
                );
            }

            ui.separator();
            ui.horizontal_wrapped(|ui| {
                let _ = &on_navigate;
                if ui.button("ACEITAR CORREÇÃO (Abrir Preview)").clicked() {
                    let item_clone = item.clone();
                    let note_clone = state.note_draft.clone();
                    engine.spawn_background(
                        "CORRECTION",
                        format!("Preparando preview de correção: {}", item_clone.exact_location),
                        move |eng, h| {
                            h.update("Preview", 0, 1, 0, 0, "Gerando diff lado a lado em segundo plano...");
                            let prop = eng.build_correction_for_diff(&item_clone)?;
                            let _ = eng.set_diff_decision(&item_clone.id, DiffDecision::Fix, &note_clone);
                            if let Ok(mut st) = eng.state.write() {
                                st.open_correction_center_requested = true;
                            }
                            Ok(format!("Proposta '{}' pronta para revisão no Correction Center", prop.title))
                        },
                    );
                }
                if ui.button("Ignorar").clicked() {
                    let id = item.id.clone();
                    let note = state.note_draft.clone();
                    engine.spawn_silent(move |eng| {
                        let _ = eng.set_diff_decision(&id, DiffDecision::Ignore, &note);
                    });
                }
                if ui.button("Customização Intencional").clicked() {
                    let id = item.id.clone();
                    let note = state.note_draft.clone();
                    engine.spawn_silent(move |eng| {
                        let _ = eng.set_diff_decision(&id, DiffDecision::IntentionalCustom, &note);
                    });
                }
                if ui.button("Investigar Depois").clicked() {
                    let id = item.id.clone();
                    let note = state.note_draft.clone();
                    engine.spawn_silent(move |eng| {
                        let _ = eng.set_diff_decision(&id, DiffDecision::InvestigateLater, &note);
                    });
                }
            });
        });
    });
}
