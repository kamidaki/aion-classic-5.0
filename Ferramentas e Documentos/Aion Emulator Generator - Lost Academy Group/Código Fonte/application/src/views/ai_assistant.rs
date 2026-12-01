use crate::theme;
use eg_ai_engine::{AiRequest, AiTaskKind};
use eg_core::StagedProposalStatus;
use eg_engine::PlatformEngine;

pub struct AiAssistantViewState {
    pub task_kind: AiTaskKind,
    pub prompt: String,
    pub evidence_context: String,
    pub bypass_cache: bool,
    pub max_auto_calls: usize,
}

impl Default for AiAssistantViewState {
    fn default() -> Self {
        Self {
            task_kind: AiTaskKind::InterpretDiff,
            prompt: "Explique em linguagem clara as divergências prioritárias encontradas e sugira o patch mais seguro para Java 25.".into(),
            evidence_context: String::new(),
            bypass_cache: false,
            max_auto_calls: 2,
        }
    }
}

pub fn render(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    state: &mut AiAssistantViewState,
    layman_mode: bool,
    on_navigate: &mut Option<crate::NavSection>,
) {
    let cache = engine.ui_cache_snapshot();
    let health = &cache.ai_health;
    let (test_status, staged_proposals, last_auto_rep, last_resp) = engine
        .state
        .read()
        .map(|s| {
            (
                s.last_ai_test_status.clone(),
                s.staged_ai_proposals.clone(),
                s.last_autonomous_ai_report.clone(),
                s.last_ai_response.clone(),
            )
        })
        .unwrap_or((None, Vec::new(), None, None));

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("Agente Autônomo Gemini AI & Staging Isolado")
                .size(18.0)
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let max_c = state.max_auto_calls;
            if theme::primary_button(ui, "Executar Agente Autônomo Agora").clicked() {
                engine.spawn_background(
                    "AI_AGENT",
                    "Agente Autônomo Gemini (Gatilhos Prioritários)".into(),
                    move |eng, h| {
                        let rep = eng.run_autonomous_ai_now(max_c, Some(&h))?;
                        Ok(format!(
                            "Agente concluiu: {} gatilhos, {} novas propostas, {} cache, ${:.5}",
                            rep.triggers_evaluated,
                            rep.proposals_generated_live,
                            rep.proposals_reused_from_cache,
                            rep.total_cost_usd
                        ))
                    },
                );
            }
            if theme::secondary_button(ui, "Testar Conexão").clicked() {
                engine.spawn_background(
                    "AI",
                    "Verificando conectividade live com Gemini API".into(),
                    |eng, h| {
                        h.update("Gemini", 0, 1, 0, 0, "Consultando endpoint Gemini...");
                        eng.test_gemini_connection(Some(&h))
                    },
                );
            }
        });
    });
    let sub = if layman_mode {
        "O Agente Gemini atua automaticamente em segundo plano sobre problemas reais, gera propostas em uma pasta isolada e nunca altera seu servidor sem sua aprovação."
    } else {
        "Gatilhos internos do pipeline (Stage 7) • Budget diário pessimista SQLite • Scrub de segredos • Validação AST Java 25 + XML + blocklist de APIs perigosas em runtime/ai_staging/."
    };
    ui.label(egui::RichText::new(sub).size(11.5).color(theme::TEXT_SECONDARY));
    ui.add_space(8.0);

    // Health & Budget Card
    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            theme::badge(
                ui,
                if health.configured { "GEMINI ONLINE" } else { "MODO OFFLINE" },
                if health.configured { theme::STATUS_OK } else { theme::STATUS_INFO },
            );
            theme::badge(
                ui,
                if health.autonomous_enabled { "AGENTE AUTÔNOMO ATIVO" } else { "AUTÔNOMO DESATIVADO" },
                if health.autonomous_enabled { theme::ACCENT_CYAN } else { theme::TEXT_MUTED },
            );
            ui.monospace(format!(
                "Modelo: {} | Chave: {} | Chamadas hoje: {}/{} | Custo: ${:.4}/${:.2}",
                health.model,
                health.masked_key,
                health.daily_calls_used,
                health.max_daily_calls,
                health.daily_cost_usd,
                health.max_daily_cost_usd
            ));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(egui::DragValue::new(&mut state.max_auto_calls).range(1..=10).prefix("Lote: "));
                if ui.small_button("Recarregar .env").clicked() {
                    engine.reload_env_and_refresh_async();
                }
            });
        });
        if let Some((ok, ref msg)) = test_status {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(msg)
                    .size(11.5)
                    .color(if ok { theme::STATUS_OK } else { theme::STATUS_ERR }),
            );
        }
        if let Some(ref rep) = last_auto_rep {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(format!(
                    "Última rodada autônoma: {} gatilhos avaliados • {} novas • {} cache • {} falhas validação • custo ${:.5}",
                    rep.triggers_evaluated,
                    rep.proposals_generated_live,
                    rep.proposals_reused_from_cache,
                    rep.proposals_failed_validation,
                    rep.total_cost_usd
                ))
                .size(11.2)
                .color(theme::ACCENT_SKY),
            );
        }
    });

    ui.add_space(10.0);

    // Staged Autonomous Proposals Card (runtime/ai_staging/)
    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(format!(
                    "Propostas Autônomas em Staging Isolado ({})",
                    staged_proposals.len()
                ))
                .size(14.0)
                .strong(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Abrir na Central de DIFF").clicked() {
                    *on_navigate = Some(crate::NavSection::CentralDiff);
                }
            });
        });
        ui.add_space(6.0);

        if staged_proposals.is_empty() {
            ui.label(
                egui::RichText::new("Nenhuma proposta em staging ainda. Clique em 'Executar Agente Autônomo Agora' ou aguarde a etapa 5 do pipeline automático.")
                    .size(12.0)
                    .color(theme::TEXT_MUTED),
            );
        } else {
            egui::ScrollArea::vertical()
                .id_salt("ai_staged_list")
                .max_height(240.0)
                .show(ui, |ui| {
                    for p in &staged_proposals {
                        let st_col = match p.status {
                            StagedProposalStatus::ValidatedReady => theme::STATUS_OK,
                            StagedProposalStatus::ValidationWarnings => theme::STATUS_WARN,
                            StagedProposalStatus::ValidationFailed => theme::STATUS_ERR,
                            StagedProposalStatus::ApprovedApplied => theme::ACCENT_CYAN,
                            _ => theme::TEXT_MUTED,
                        };
                        egui::Frame::new()
                            .fill(theme::BG_CANVAS)
                            .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                            .corner_radius(egui::CornerRadius::same(8))
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    theme::badge(ui, p.status.as_str(), st_col);
                                    theme::badge(ui, p.trigger_kind.label_pt(), theme::ACCENT_SKY);
                                    ui.label(
                                        egui::RichText::new(&p.title)
                                            .strong()
                                            .size(12.5)
                                            .color(theme::TEXT_PRIMARY),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.small_button("Rejeitar").clicked() {
                                                let pid = p.proposal_id.clone();
                                                engine.spawn_silent(move |eng| {
                                                    let _ = eng.update_staged_ai_status(
                                                        &pid,
                                                        StagedProposalStatus::Rejected,
                                                    );
                                                });
                                            }
                                            if ui.small_button("Ver no DIFF").clicked() {
                                                *on_navigate = Some(crate::NavSection::CentralDiff);
                                            }
                                        },
                                    );
                                });
                                ui.monospace(
                                    egui::RichText::new(format!(
                                        "Alvo: {}  |  Staging: {}  |  ${:.5}",
                                        p.target_relative_path,
                                        p.staging_file_path,
                                        p.estimated_cost_usd
                                    ))
                                    .size(10.5)
                                    .color(theme::TEXT_MUTED),
                                );
                                let clean_text = if layman_mode {
                                    p.layman_explanation.trim().trim_start_matches('`').trim()
                                } else {
                                    p.technical_rationale.trim().trim_start_matches('`').trim()
                                };
                                ui.label(
                                    egui::RichText::new(clean_text)
                                        .size(11.5)
                                        .color(theme::TEXT_SECONDARY),
                                );
                                if !p.validation_issues.is_empty() {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Validação: {}",
                                            p.validation_issues.join(" | ")
                                        ))
                                        .size(10.8)
                                        .color(theme::STATUS_WARN),
                                    );
                                }
                            });
                        ui.add_space(5.0);
                    }
                });
        }
    });

    ui.add_space(10.0);

    // On-Demand Interactive Assistant Card
    theme::card_frame().show(ui, |ui| {
        ui.label(
            egui::RichText::new("Consulta Sob Demanda (Assistida por Evidências Reais)")
                .strong()
                .size(13.5),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label("Tarefa:");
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
                        AiTaskKind::ReviewCorrection,
                        AiTaskKind::AnalyzeCompileError,
                    ] {
                        ui.selectable_value(&mut state.task_kind, kind, kind.as_str());
                    }
                });
            if theme::secondary_button(ui, "Anexar Evidências Atuais").clicked() {
                if let Ok(st) = engine.state.read() {
                    let mut ctx = String::new();
                    if let Some(ref p) = st.protocol_report {
                        ctx.push_str(&format!(
                            "Protocolo: matched={}, mismatch={}, missing={}, payload_err={}\n",
                            p.matched_count,
                            p.mismatch_count,
                            p.missing_in_emulator_count,
                            p.payload_mismatch_count
                        ));
                    }
                    if let Some(ref d) = st.diff_report {
                        for it in d.items.iter().take(12) {
                            ctx.push_str(&format!(
                                "- [{}] {} @ {}: cli='{}' vs emu='{}'\n",
                                it.certainty.as_str(),
                                it.incompatibility_type,
                                it.exact_location,
                                it.client_value,
                                it.emulator_value
                            ));
                        }
                    }
                    state.evidence_context = if ctx.is_empty() {
                        "Execute o pipeline progressivo para anexar evidências.".into()
                    } else {
                        ctx
                    };
                }
            }
            ui.checkbox(&mut state.bypass_cache, "Ignorar cache");
        });
        ui.add_space(4.0);
        ui.add_sized(
            [ui.available_width(), 52.0],
            egui::TextEdit::multiline(&mut state.prompt),
        );
        ui.add_sized(
            [ui.available_width(), 56.0],
            egui::TextEdit::multiline(&mut state.evidence_context)
                .hint_text("Evidências reais (PCAP / AST / Ghidra)...")
                .font(egui::TextStyle::Monospace),
        );
        ui.add_space(4.0);
        if theme::secondary_button(ui, "Enviar Consulta ao Gemini").clicked() {
            let req = AiRequest {
                task_kind: state.task_kind,
                prompt: state.prompt.clone(),
                evidence_context: state.evidence_context.clone(),
                bypass_cache: state.bypass_cache,
            };
            engine.spawn_background(
                "AI",
                format!("Gemini: {}", req.task_kind.as_str()),
                move |eng, h| {
                    h.update("Gemini", 0, 1, 0, 0, "Consultando Gemini API...");
                    let res = eng.run_ai_request(&req, Some(&h))?;
                    Ok(format!(
                        "Concluído (tokens={}/{}, valid={})",
                        res.prompt_tokens, res.completion_tokens, res.validation.passed
                    ))
                },
            );
        }

        if let Some(resp) = last_resp {
            ui.add_space(8.0);
            theme::code_frame().show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                    ui.monospace(egui::RichText::new(&resp.content).size(11.0));
                });
            });
        }
    });
}
