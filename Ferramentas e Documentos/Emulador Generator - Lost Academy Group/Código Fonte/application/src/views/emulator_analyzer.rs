use crate::theme;
use eg_engine::PlatformEngine;

#[derive(Default)]
pub struct EmulatorAnalyzerViewState {
    pub issue_filter: String,
}

pub fn render(ui: &mut egui::Ui, engine: &PlatformEngine, state: &mut EmulatorAnalyzerViewState) {
    ui.horizontal(|ui| {
        ui.heading("Emulator Analyzer — Auditoria AST Java 25 (tree-sitter-java)");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Auditar Emulador Agora").clicked() {
                engine.spawn_background("EMULATOR", "Auditoria AST Java 25 do Emulador".into(), |eng, h| {
                    let rep = eng.run_emulator_analysis(Some(&h))?;
                    Ok(format!(
                        "Java {} | {} classes | {} CM | {} SM | {} achados",
                        rep.maven.java_release,
                        rep.metrics.total_classes,
                        rep.metrics.registered_cm_opcodes,
                        rep.metrics.registered_sm_opcodes,
                        rep.issues.len()
                    ))
                });
            }
        });
    });
    ui.add_space(8.0);

    let report_opt = engine.state.lock().ok().and_then(|s| s.emulator_report.clone());
    let Some(rep) = report_opt else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Execute a auditoria do emulador para inspecionar pacotes Java 25, classes, métodos, handlers (AI/Quest/Instance), CM/SM e static_data.");
        });
        return;
    };

    ui.columns(5, |cols| {
        stat(&mut cols[0], "Maven / Java", &format!("Java {} ({})", rep.maven.java_release, rep.maven.version), theme::ACCENT_CYAN);
        stat(&mut cols[1], "Classes / Métodos", &format!("{} / {}", rep.metrics.total_classes, rep.metrics.total_methods), theme::STATUS_OK);
        stat(&mut cols[2], "CM / SM Opcodes", &format!("{} / {}", rep.metrics.registered_cm_opcodes, rep.metrics.registered_sm_opcodes), theme::ACCENT_SKY);
        stat(&mut cols[3], "Handlers (AI/Q/Inst)", &format!("{}/{}/{}", rep.metrics.ai_handlers, rep.metrics.quest_handlers, rep.metrics.instance_handlers), theme::STATUS_INFO);
        stat(&mut cols[4], "Achados Semânticos", &rep.issues.len().to_string(), theme::STATUS_WARN);
    });

    ui.add_space(10.0);
    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Achados Semânticos e Estruturais (AST)").strong());
            ui.add(egui::TextEdit::singleline(&mut state.issue_filter).hint_text("Filtrar arquivo, símbolo ou tipo..."));
        });
        ui.add_space(4.0);
        let q = state.issue_filter.to_ascii_lowercase();
        egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
            for iss in rep
                .issues
                .iter()
                .filter(|i| {
                    q.is_empty()
                        || i.file.to_ascii_lowercase().contains(&q)
                        || i.symbol.to_ascii_lowercase().contains(&q)
                        || i.message.to_ascii_lowercase().contains(&q)
                })
                .take(250)
            {
                let col = match iss.severity {
                    eg_core::Severity::Critical | eg_core::Severity::High => theme::STATUS_ERR,
                    eg_core::Severity::Medium => theme::STATUS_WARN,
                    _ => theme::STATUS_INFO,
                };
                ui.horizontal_wrapped(|ui| {
                    theme::badge(ui, iss.severity.as_str(), col);
                    ui.monospace(egui::RichText::new(format!("{}:{}", iss.file, iss.line)).size(11.0).color(theme::ACCENT_SKY));
                    ui.label(egui::RichText::new(&iss.message).size(11.5));
                });
            }
        });
    });
}

fn stat(ui: &mut egui::Ui, label: &str, value: &str, color: egui::Color32) {
    theme::card_frame().show(ui, |ui| {
        ui.label(egui::RichText::new(label).size(11.0).color(theme::TEXT_SECONDARY));
        ui.label(egui::RichText::new(value).size(16.0).strong().color(color));
    });
}
