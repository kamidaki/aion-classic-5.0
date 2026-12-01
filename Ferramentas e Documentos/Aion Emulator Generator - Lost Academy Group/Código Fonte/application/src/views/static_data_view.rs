use crate::theme;
use eg_engine::PlatformEngine;

pub fn render(ui: &mut egui::Ui, engine: &PlatformEngine) {
    ui.horizontal(|ui| {
        ui.heading("Static Data Analyzer — Mapeamento Semântico DATA/ ↔ static_data/");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Auditar Static Data").clicked() {
                engine.spawn_background("STATIC_DATA", "Mapeamento Semântico DATA/ ↔ static_data/".into(), |eng, h| {
                    let rep = eng.run_static_data_audit(Some(&h))?;
                    Ok(format!(
                        "{}/{} domínios mapeados | {} IDs ausentes | {} exclusivos do servidor",
                        rep.domains_mapped,
                        rep.total_domains,
                        rep.total_missing_in_server,
                        rep.total_server_only_custom
                    ))
                });
            }
        });
    });
    ui.add_space(8.0);

    let report_opt = engine.state.read().ok().and_then(|s| s.static_data_report.clone());
    let Some(rep) = report_opt else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Clique em 'Auditar Static Data' para extrair IDs diretamente dos PAKs/BXMLs do cliente (com precedência regional data/europe/) e comparar contra data/static_data/ do servidor.");
        });
        return;
    };

    for dom in &rep.domains {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(dom.domain.to_uppercase()).strong().size(13.5).color(theme::ACCENT_CYAN));
                theme::badge(
                    ui,
                    &format!("Cobertura {:.1}%", dom.coverage_percent),
                    if dom.coverage_percent >= 95.0 {
                        theme::STATUS_OK
                    } else if dom.coverage_percent >= 70.0 {
                        theme::STATUS_WARN
                    } else {
                        theme::STATUS_ERR
                    },
                );
                ui.monospace(format!(
                    "Cliente={} | Servidor={} | Match={} | Ausentes={} | Custom={}",
                    dom.client_record_count,
                    dom.server_record_count,
                    dom.matched_ids,
                    dom.missing_in_server_count,
                    dom.server_only_custom_count
                ));
            });
            ui.label(
                egui::RichText::new(format!(
                    "Cliente: {}  →  Servidor: {} ({})",
                    dom.client_source_found.as_deref().unwrap_or("não encontrado"),
                    dom.server_target_path,
                    dom.server_java_holder
                ))
                .monospace()
                .size(10.5)
                .color(theme::TEXT_MUTED),
            );
            if !dom.sample_missing_ids.is_empty() {
                let s: String = dom
                    .sample_missing_ids
                    .iter()
                    .take(12)
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                ui.label(egui::RichText::new(format!("Amostra IDs ausentes no servidor: {s}")).size(11.0).color(theme::STATUS_WARN));
            }
            for n in &dom.notes {
                ui.label(egui::RichText::new(n).size(11.0).color(theme::TEXT_SECONDARY));
            }
        });
        ui.add_space(6.0);
    }
}
