use crate::theme;
use eg_engine::PlatformEngine;

#[derive(Default)]
pub struct EmulatorAnalyzerViewState {
    pub issue_filter: String,
}

pub fn render(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    state: &mut EmulatorAnalyzerViewState,
    layman_mode: bool,
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("Análise do Emulador — AST Java 25 & Dispatcher Ativo")
                    .size(18.0)
                    .strong(),
            );
            let sub = if layman_mode {
                "Verifica automaticamente todas as classes Java, pacotes registrados, handlers de IA/Quests e integridade estrutural do servidor."
            } else {
                "tree-sitter-java (Java 25 + JEP 513 + @interface/record) • Detecção automática de AionPacketHandlerFactory (wire) e herança ServerPacketsOpcodes."
            };
            ui.label(egui::RichText::new(sub).size(11.5).color(theme::TEXT_SECONDARY));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::primary_button(ui, "Auditar Emulador Agora").clicked() {
                engine.spawn_background(
                    "EMULATOR",
                    "Auditoria AST Java 25 do Emulador".into(),
                    |eng, h| {
                        let rep = eng.run_emulator_analysis(Some(&h))?;
                        Ok(format!(
                            "Java {} | {} classes | {} CM | {} SM | {} achados",
                            rep.maven.java_release,
                            rep.metrics.total_classes,
                            rep.metrics.registered_cm_opcodes,
                            rep.metrics.registered_sm_opcodes,
                            rep.issues.len()
                        ))
                    },
                );
            }
        });
    });
    ui.add_space(8.0);

    let report_opt = engine.state.read().ok().and_then(|s| s.emulator_report.clone());
    let Some(rep) = report_opt else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Aguardando etapa 3 do pipeline automático ou clique em 'Auditar Emulador Agora'.");
        });
        return;
    };

    ui.columns(5, |cols| {
        theme::metric_card(
            &mut cols[0],
            "Maven / Java",
            &format!("Java {}", rep.maven.java_release),
            &rep.maven.version,
            theme::ACCENT_CYAN,
        );
        theme::metric_card(
            &mut cols[1],
            "Classes / Métodos",
            &rep.metrics.total_classes.to_string(),
            &format!("{} métodos | {} JEP 513", rep.metrics.total_methods, rep.metrics.jep513_flexible_constructors),
            theme::STATUS_OK,
        );
        theme::metric_card(
            &mut cols[2],
            "CM / SM Ativos",
            &format!("{} / {}", rep.metrics.registered_cm_opcodes, rep.metrics.registered_sm_opcodes),
            &format!("{} perfis IO", rep.packet_profiles.len()),
            theme::ACCENT_SKY,
        );
        theme::metric_card(
            &mut cols[3],
            "Handlers (AI/Q/Inst)",
            &format!("{}/{}/{}", rep.metrics.ai_handlers, rep.metrics.quest_handlers, rep.metrics.instance_handlers),
            "Anotações verificadas",
            theme::STATUS_INFO,
        );
        theme::metric_card(
            &mut cols[4],
            "Achados AST Reais",
            &rep.issues.len().to_string(),
            &format!("{} colisões opcode", rep.opcode_collisions.len()),
            if rep.issues.is_empty() { theme::STATUS_OK } else { theme::STATUS_WARN },
        );
    });

    ui.add_space(8.0);
    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            theme::badge(ui, "DISPATCHER ATIVO", theme::STATUS_OK);
            ui.monospace(&rep.active_client_dispatcher);
        });
    });

    ui.add_space(8.0);
    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Achados Semânticos & Estruturais (Com Certeza Epistêmica)").strong());
            ui.add(egui::TextEdit::singleline(&mut state.issue_filter).hint_text("Filtrar arquivo, símbolo ou tipo..."));
        });
        ui.add_space(4.0);
        let q = state.issue_filter.to_ascii_lowercase();
        egui::ScrollArea::vertical().max_height(330.0).show(ui, |ui| {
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
                ui.horizontal_wrapped(|ui| {
                    theme::certainty_badge(ui, iss.certainty, &iss.severity);
                    ui.monospace(
                        egui::RichText::new(format!("{}:{}", iss.file, iss.line))
                            .size(11.0)
                            .color(theme::ACCENT_SKY),
                    );
                    ui.label(egui::RichText::new(&iss.message).size(11.5));
                });
            }
        });
    });
}
