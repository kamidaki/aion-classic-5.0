use crate::theme;
use eg_ai_engine::{AiRequest, AiTaskKind};
use eg_engine::PlatformEngine;

pub struct AiAssistantViewState {
    pub task_kind: AiTaskKind,
    pub prompt: String,
    pub evidence_context: String,
    pub bypass_cache: bool,
}

impl Default for AiAssistantViewState {
    fn default() -> Self {
        Self {
            task_kind: AiTaskKind::InterpretDiff,
            prompt: "Explique tecnicamente as divergências de opcodes identificadas e sugira a estratégia segura de correção.".into(),
            evidence_context: String::new(),
            bypass_cache: false,
        }
    }
}

pub fn render(ui: &mut egui::Ui, engine: &PlatformEngine, state: &mut AiAssistantViewState) {
    let health = engine.ai_health();
    ui.heading("AI Assistant — Integração Gemini AI (Assistida por Evidências Reais)");
    ui.add_space(6.0);

    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            theme::badge(
                ui,
                if health.configured { "GEMINI CONECTADO" } else { "MODO OFFLINE" },
                if health.configured { theme::STATUS_OK } else { theme::STATUS_INFO },
            );
            ui.monospace(format!(
                "Modelo: {} | Chave: {} | Custo hoje: ${:.4} / ${:.2}",
                health.model, health.masked_key, health.daily_cost_usd, health.max_daily_cost_usd
            ));
        });
    });

    ui.add_space(8.0);
    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label("Tipo de Tarefa:");
            egui::ComboBox::from_id_salt("ai_task_kind")
                .selected_text(state.task_kind.as_str())
                .show_ui(ui, |ui| {
                    for kind in [
                        AiTaskKind::InterpretDiff,
                        AiTaskKind::AnalyzeUnknownStructure,
                        AiTaskKind::ExplainBehavior,
                        AiTaskKind::SuggestImplementation,
                        AiTaskKind::GenerateJavaClass,
                        AiTaskKind::GeneratePacketCmSm,
                        AiTaskKind::GenerateNpcAi,
                        AiTaskKind::GenerateQuestScript,
                        AiTaskKind::ReviewCorrection,
                        AiTaskKind::AnalyzeCompileError,
                        AiTaskKind::SuggestArchitecture,
                    ] {
                        ui.selectable_value(&mut state.task_kind, kind, kind.as_str());
                    }
                });
            if ui.button("Anexar Evidências Atuais (Diff/Protocolo)").clicked() {
                if let Ok(st) = engine.state.lock() {
                    let mut ctx = String::new();
                    if let Some(ref p) = st.protocol_report {
                        ctx.push_str(&format!(
                            "ProtocolAudit: matched={}, mismatch={}, missing={}\n",
                            p.matched_count, p.mismatch_count, p.missing_in_emulator_count
                        ));
                    }
                    if let Some(ref d) = st.diff_report {
                        for it in d.items.iter().take(15) {
                            ctx.push_str(&format!(
                                "- [{}] {} @ {}: cli='{}' vs emu='{}'\n",
                                it.severity.as_str(),
                                it.incompatibility_type,
                                it.exact_location,
                                it.client_value,
                                it.emulator_value
                            ));
                        }
                    }
                    state.evidence_context = if ctx.is_empty() {
                        "Nenhuma auditoria executada ainda nesta sessão.".into()
                    } else {
                        ctx
                    };
                }
            }
            ui.checkbox(&mut state.bypass_cache, "Ignorar cache");
        });

        ui.add_space(6.0);
        ui.label("Solicitação:");
        ui.add_sized(
            [ui.available_width(), 64.0],
            egui::TextEdit::multiline(&mut state.prompt),
        );
        ui.label("Contexto de Evidências Reais:");
        ui.add_sized(
            [ui.available_width(), 80.0],
            egui::TextEdit::multiline(&mut state.evidence_context).font(egui::TextStyle::Monospace),
        );
        ui.add_space(6.0);
        if ui.button("Executar Assistente Gemini (Com Validação Pós-Geração)").clicked() {
            let req = AiRequest {
                task_kind: state.task_kind,
                prompt: state.prompt.clone(),
                evidence_context: state.evidence_context.clone(),
                bypass_cache: state.bypass_cache,
            };
            engine.spawn_background("AI", format!("Gemini: {}", req.task_kind.as_str()), move |eng, h| {
                let res = eng.run_ai_request(&req, Some(&h))?;
                Ok(format!(
                    "Resposta concluída (offline={}, cache={}, valid={})",
                    res.offline_fallback, res.cache_hit, res.validation.passed
                ))
            });
        }
    });

    if let Some(resp) = engine.state.lock().ok().and_then(|s| s.last_ai_response.clone()) {
        ui.add_space(10.0);
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &resp.model, theme::ACCENT_CYAN);
                theme::badge(
                    ui,
                    if resp.validation.passed { "VALIDAÇÃO OK" } else { "VALIDAÇÃO COM AVISOS" },
                    if resp.validation.passed { theme::STATUS_OK } else { theme::STATUS_WARN },
                );
                if resp.cache_hit {
                    theme::badge(ui, "CACHE HIT", theme::STATUS_INFO);
                }
                ui.monospace(format!(
                    "Tokens: {}/{} | Blocos Java/XML validados: {}/{}",
                    resp.prompt_tokens,
                    resp.completion_tokens,
                    resp.validation.java_blocks_checked,
                    resp.validation.xml_blocks_checked
                ));
            });
            for iss in &resp.validation.issues {
                ui.label(egui::RichText::new(iss).color(theme::STATUS_WARN));
            }
            ui.separator();
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                ui.monospace(&resp.content);
            });
        });
    }
}
