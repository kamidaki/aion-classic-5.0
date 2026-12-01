use crate::theme;
use eg_core::{DiagnosticCertainty, DiffDecision};
use eg_correction_engine::{CorrectionProposal, SplitDiffTag};
use eg_diff_engine::{DiffItem, DiffLevel};
use eg_engine::PlatformEngine;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiffQuickFilter {
    #[default]
    All,
    Confirmed,
    Probable,
    SpawnsZ,
    AiProposals,
    Fixable,
}

#[derive(Default)]
pub struct DiffViewState {
    pub search: String,
    pub selected_id: Option<String>,
    pub quick_filter: DiffQuickFilter,
    pub note_draft: String,
    pub show_technical_drawer: bool,
    pub compile_after_apply: bool,
    pub confirm_explicit_write: bool,
    pub inline_proposal_item_id: Option<String>,
    pub inline_proposal: Option<CorrectionProposal>,
    pub inline_proposal_error: Option<String>,
    pub show_rollback_history: bool,
}

pub fn render(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    state: &mut DiffViewState,
    layman_mode: bool,
    on_navigate: &mut Option<crate::NavSection>,
) {
    let cfg = engine.current_config();
    let cache = engine.ui_cache_snapshot();

    // Header bar matching Nano Banana Central de DIFF
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("Central de DIFF & Correção Segura")
                    .size(18.0)
                    .strong()
                    .color(theme::TEXT_PRIMARY),
            );
            let sub = if layman_mode {
                "Entenda em linguagem clara o que diverge entre o Cliente e o Emulador, escolha os blocos e aplique com backup automático."
            } else {
                "Comparação semântica em 10 níveis com certeza epistêmica, fluxo C <-> CM <-> Service <-> SM, patching granular (hunk/linha/método) e rollback atômico SHA-256."
            };
            ui.label(egui::RichText::new(sub).size(11.5).color(theme::TEXT_SECONDARY));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::secondary_button(ui, "Recalcular DIFF").clicked() {
                engine.spawn_background(
                    "DIFF",
                    "Consolidando DIFF multi-nível".into(),
                    |eng, h| {
                        let rep = eng.run_diff_comparison(Some(&h))?;
                        Ok(format!(
                            "{} itens ({} confirmados, {} prováveis, {} aplicáveis)",
                            rep.total_items, rep.confirmed_count, rep.probable_count, rep.fixable_count
                        ))
                    },
                );
            }
            if theme::secondary_button(
                ui,
                if state.show_rollback_history {
                    "Ocultar Rollbacks"
                } else {
                    "Histórico & Rollback"
                },
            )
            .clicked()
            {
                state.show_rollback_history = !state.show_rollback_history;
            }
        });
    });
    ui.add_space(8.0);

    let (report_opt, proto_opt, batch_count, feedback) = engine
        .state
        .read()
        .map(|s| {
            (
                s.diff_report.clone(),
                s.protocol_report.clone(),
                s.batch_proposals.len(),
                s.last_correction_feedback.clone(),
            )
        })
        .unwrap_or((None, None, 0, None));

    if let Some((ok, ref msg)) = feedback {
        theme::accent_card_frame(if ok { theme::STATUS_OK } else { theme::STATUS_ERR }).show(ui, |ui| {
            ui.horizontal(|ui| {
                theme::badge(
                    ui,
                    if ok { "TRANSAÇÃO OK" } else { "AVISO / BLOQUEIO" },
                    if ok { theme::STATUS_OK } else { theme::STATUS_ERR },
                );
                ui.label(egui::RichText::new(msg).size(12.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Fechar").clicked() {
                        if let Ok(mut st) = engine.state.write() {
                            st.last_correction_feedback = None;
                        }
                    }
                });
            });
        });
        ui.add_space(6.0);
    }

    let Some(rep) = report_opt else {
        theme::card_frame().show(ui, |ui| {
            ui.label(
                egui::RichText::new("O pipeline progressivo está preparando os diagnósticos ou ainda não foi executado.")
                    .size(13.0)
                    .color(theme::TEXT_SECONDARY),
            );
            ui.add_space(6.0);
            if theme::primary_button(ui, "Iniciar Análise Progressiva Agora").clicked() {
                engine.start_progressive_pipeline(false);
            }
        });
        return;
    };

    // Compact Filter & Certainty Summary Strip
    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            filter_chip(
                ui,
                &format!("Todos ({})", rep.total_items),
                state.quick_filter == DiffQuickFilter::All,
                theme::ACCENT_CYAN,
                || state.quick_filter = DiffQuickFilter::All,
            );
            filter_chip(
                ui,
                &format!("Confirmados ({})", rep.confirmed_count),
                state.quick_filter == DiffQuickFilter::Confirmed,
                theme::STATUS_ERR,
                || state.quick_filter = DiffQuickFilter::Confirmed,
            );
            filter_chip(
                ui,
                &format!("Prováveis ({})", rep.probable_count),
                state.quick_filter == DiffQuickFilter::Probable,
                theme::STATUS_WARN,
                || state.quick_filter = DiffQuickFilter::Probable,
            );
            let spawn_cnt = rep
                .items
                .iter()
                .filter(|i| i.incompatibility_type == "NPC_SPAWN_Z_HEIGHT_ANOMALY")
                .count();
            filter_chip(
                ui,
                &format!("Spawns Z ({spawn_cnt})"),
                state.quick_filter == DiffQuickFilter::SpawnsZ,
                theme::ACCENT_SKY,
                || state.quick_filter = DiffQuickFilter::SpawnsZ,
            );
            let ai_cnt = rep
                .items
                .iter()
                .filter(|i| i.ai_proposal_id.is_some())
                .count();
            filter_chip(
                ui,
                &format!("Sugestões IA ({ai_cnt})"),
                state.quick_filter == DiffQuickFilter::AiProposals,
                theme::STATUS_INFO,
                || state.quick_filter = DiffQuickFilter::AiProposals,
            );
            filter_chip(
                ui,
                &format!("Aplicáveis ({})", rep.fixable_count),
                state.quick_filter == DiffQuickFilter::Fixable,
                theme::STATUS_OK,
                || state.quick_filter = DiffQuickFilter::Fixable,
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_sized(
                    [210.0, 24.0],
                    egui::TextEdit::singleline(&mut state.search)
                        .hint_text("Buscar pacote, arquivo, NPC..."),
                );
            });
        });
    });

    ui.add_space(8.0);

    // Filter items
    let q = state.search.to_ascii_lowercase();
    let filtered: Vec<&DiffItem> = rep
        .items
        .iter()
        .filter(|it| {
            let match_qf = match state.quick_filter {
                DiffQuickFilter::All => true,
                DiffQuickFilter::Confirmed => {
                    it.certainty == DiagnosticCertainty::ConfirmedIncompatible
                }
                DiffQuickFilter::Probable => it.certainty == DiagnosticCertainty::Probable,
                DiffQuickFilter::SpawnsZ => {
                    it.incompatibility_type == "NPC_SPAWN_Z_HEIGHT_ANOMALY"
                }
                DiffQuickFilter::AiProposals => it.ai_proposal_id.is_some(),
                DiffQuickFilter::Fixable => it.fix_hint.is_some(),
            };
            if !match_qf {
                return false;
            }
            q.is_empty()
                || it.incompatibility_type.to_ascii_lowercase().contains(&q)
                || it.layman_title.to_ascii_lowercase().contains(&q)
                || it.target_file.to_ascii_lowercase().contains(&q)
                || it.exact_location.to_ascii_lowercase().contains(&q)
        })
        .collect();

    // Ensure a default selection exists (prefer first fixable/confirmed item so right pane is immediately rich!)
    if state.selected_id.is_none()
        || !filtered
            .iter()
            .any(|i| Some(i.id.as_str()) == state.selected_id.as_deref())
    {
        if let Some(first_fix) = filtered
            .iter()
            .find(|i| i.fix_hint.is_some())
            .or_else(|| filtered.first())
        {
            state.selected_id = Some(first_fix.id.clone());
            state.note_draft = first_fix.operator_note.clone();
        }
    }

    let selected_item = state
        .selected_id
        .as_deref()
        .and_then(|id| filtered.iter().find(|i| i.id == id).copied())
        .or_else(|| filtered.first().copied());

    // Auto-build inline granular proposal whenever a fixable item is selected!
    if let Some(item) = selected_item {
        if state.inline_proposal_item_id.as_deref() != Some(item.id.as_str()) {
            state.inline_proposal_item_id = Some(item.id.clone());
            state.inline_proposal = None;
            state.inline_proposal_error = None;
            if item.fix_hint.is_some() {
                match engine.build_correction_for_diff(item) {
                    Ok(prop) => state.inline_proposal = Some(prop),
                    Err(e) => state.inline_proposal_error = Some(format!("{e}")),
                }
            }
        }
    }

    // 2-Column Nano Banana Split: Left = Diagnósticos Prioritários (40%) | Right = DIFF Granular & Correção Segura (60%)
    let avail_w = ui.available_width();
    let left_w = (avail_w * 0.39).clamp(320.0, 480.0);
    let right_w = (avail_w - left_w - 10.0).max(400.0);

    ui.horizontal_top(|ui| {
        // LEFT COLUMN — Diagnósticos Prioritários
        ui.allocate_ui_with_layout(
            egui::vec2(left_w, 560.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                theme::card_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Diagnósticos Prioritários")
                                .size(14.0)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            theme::badge(
                                ui,
                                &format!("{} exibidos", filtered.len()),
                                theme::ACCENT_CYAN,
                            );
                        });
                    });
                    ui.add_space(6.0);

                    egui::ScrollArea::vertical()
                        .id_salt("diff_priority_list")
                        .max_height(500.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for it in filtered.iter().take(250) {
                                let is_sel = state.selected_id.as_deref() == Some(it.id.as_str());
                                let card_fill = if is_sel {
                                    egui::Color32::from_rgb(19, 34, 58)
                                } else {
                                    theme::BG_CANVAS
                                };
                                let border = if is_sel {
                                    egui::Stroke::new(1.3, theme::ACCENT_CYAN)
                                } else {
                                    egui::Stroke::new(1.0, theme::BORDER_SUBTLE)
                                };

                                let resp = egui::Frame::new()
                                    .fill(card_fill)
                                    .stroke(border)
                                    .corner_radius(egui::CornerRadius::same(8))
                                    .inner_margin(egui::Margin::same(10))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal_wrapped(|ui| {
                                            theme::certainty_badge(ui, it.certainty, &it.severity);
                                            if it.fix_hint.is_some() {
                                                theme::badge(ui, "CORRIGÍVEL", theme::STATUS_OK);
                                            }
                                            if it.ai_proposal_id.is_some() {
                                                theme::badge(ui, "IA", theme::STATUS_INFO);
                                            }
                                            if it.decision != DiffDecision::Pending {
                                                theme::badge(
                                                    ui,
                                                    it.decision.as_str(),
                                                    theme::ACCENT_SKY,
                                                );
                                            }
                                        });
                                        ui.add_space(4.0);
                                        let headline = if layman_mode && !it.layman_title.is_empty() {
                                            &it.layman_title
                                        } else {
                                            &it.incompatibility_type
                                        };
                                        ui.label(
                                            egui::RichText::new(headline)
                                                .size(12.5)
                                                .strong()
                                                .color(theme::TEXT_PRIMARY),
                                        );
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} • {}",
                                                it.level.label_pt(),
                                                it.exact_location
                                            ))
                                            .size(10.8)
                                            .color(theme::TEXT_MUTED),
                                        );
                                    })
                                    .response
                                    .interact(egui::Sense::click());

                                if resp.clicked() {
                                    state.selected_id = Some(it.id.clone());
                                    state.note_draft = it.operator_note.clone();
                                }
                                ui.add_space(5.0);
                            }
                        });
                });
            },
        );

        ui.add_space(8.0);

        // RIGHT COLUMN — DIFF Granular & Correção Segura
        ui.allocate_ui_with_layout(
            egui::vec2(right_w, 560.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                theme::card_frame().show(ui, |ui| {
                    let Some(item) = selected_item else {
                        ui.label("Selecione um diagnóstico na coluna à esquerda para visualizar o DIFF granular.");
                        return;
                    };

                    // Item Header
                    ui.horizontal_wrapped(|ui| {
                        let title = if layman_mode && !item.layman_title.is_empty() {
                            &item.layman_title
                        } else {
                            &item.incompatibility_type
                        };
                        ui.label(
                            egui::RichText::new(title)
                                .size(15.0)
                                .strong()
                                .color(theme::ACCENT_CYAN),
                        );
                        theme::certainty_badge(ui, item.certainty, &item.severity);
                        if item.possible_intentional_custom {
                            theme::badge(ui, "POSSÍVEL CUSTOM", theme::STATUS_INFO);
                        }
                    });
                    ui.monospace(
                        egui::RichText::new(format!(
                            "{}  |  {}",
                            item.target_file, item.exact_location
                        ))
                        .size(10.8)
                        .color(theme::TEXT_MUTED),
                    );
                    ui.add_space(6.0);

                    // Layman vs Technical Summary Card
                    egui::Frame::new()
                        .fill(theme::BG_CANVAS)
                        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            if layman_mode {
                                ui.label(
                                    egui::RichText::new("O que foi encontrado (Explicação Simples)")
                                        .size(11.5)
                                        .strong()
                                        .color(theme::ACCENT_SKY),
                                );
                                ui.label(
                                    egui::RichText::new(&item.layman_summary)
                                        .size(12.2)
                                        .color(theme::TEXT_PRIMARY),
                                );
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        egui::RichText::new("Cliente:")
                                            .size(11.2)
                                            .strong()
                                            .color(theme::STATUS_OK),
                                    );
                                    ui.label(egui::RichText::new(&item.client_value).size(11.2));
                                    ui.label(
                                        egui::RichText::new("  vs  Emulador:")
                                            .size(11.2)
                                            .strong()
                                            .color(theme::STATUS_WARN),
                                    );
                                    ui.label(egui::RichText::new(&item.emulator_value).size(11.2));
                                });
                                ui.add_space(3.0);
                                ui.label(
                                    egui::RichText::new(format!("Como resolver: {}", item.layman_action))
                                        .size(11.5)
                                        .color(theme::STATUS_OK),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new(&item.technical_explanation)
                                        .size(12.0)
                                        .color(theme::TEXT_PRIMARY),
                                );
                                ui.add_space(4.0);
                                ui.monospace(
                                    egui::RichText::new(format!(
                                        "Cliente: {}  |  Emulador: {}  |  Nível: {}  |  Confiança: {}",
                                        item.client_value,
                                        item.emulator_value,
                                        item.level.as_str(),
                                        item.confidence.as_str()
                                    ))
                                    .size(11.0)
                                    .color(theme::ACCENT_SKY),
                                );
                            }

                            // Expandable Technical & Packet Flow Drawer
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .small_button(if state.show_technical_drawer {
                                        "[-] Ocultar Detalhes Técnicos & Fluxo de Pacote"
                                    } else {
                                        "[+] Ver Detalhes Técnicos, Evidências & Fluxo C <-> CM <-> Service <-> SM"
                                    })
                                    .clicked()
                                {
                                    state.show_technical_drawer = !state.show_technical_drawer;
                                }
                                if item.packet_flow_class.is_some()
                                    && ui.small_button("Abrir no Fluxo de Pacotes").clicked()
                                {
                                    *on_navigate = Some(crate::NavSection::PacketFlows);
                                }
                            });

                            if state.show_technical_drawer {
                                ui.separator();
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Técnico: {}",
                                        item.technical_explanation
                                    ))
                                    .size(11.2)
                                    .color(theme::TEXT_SECONDARY),
                                );
                                for ev in &item.evidences {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "• [{}] {} ({}): {}",
                                            ev.confidence.as_str(),
                                            ev.source,
                                            ev.location,
                                            ev.summary
                                        ))
                                        .size(10.8)
                                        .color(theme::TEXT_MUTED),
                                    );
                                }
                                // Inline Reconstructed Packet Flow Graph!
                                if let (Some(cls), Some(proto)) =
                                    (item.packet_flow_class.as_deref(), proto_opt.as_ref())
                                {
                                    if let Some(flow) = proto
                                        .reconstructed_flows
                                        .iter()
                                        .find(|f| f.server_class == cls)
                                    {
                                        ui.add_space(4.0);
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Fluxo Reconstruído: {} -> {} -> Serviços[{}] -> Respostas[{}]",
                                                flow.client_native_name
                                                    .as_deref()
                                                    .unwrap_or("Cliente"),
                                                flow.server_class,
                                                flow.services_called.join(", "),
                                                flow.response_sm_packets.join(", ")
                                            ))
                                            .size(11.0)
                                            .monospace()
                                            .color(theme::ACCENT_CYAN),
                                        );
                                        ui.label(
                                            egui::RichText::new(&flow.payload_note)
                                                .size(10.8)
                                                .color(theme::TEXT_SECONDARY),
                                        );
                                    }
                                }
                            }
                        });

                    ui.add_space(8.0);

                    // Granular Hunk / Line Diff Viewer (with checkboxes per hunk!)
                    if let Some(ref mut prop) = state.inline_proposal {
                        let selected_hunks = prop.hunks.iter().filter(|h| h.selected).count();
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new("DIFF Granular Selecionável")
                                    .size(13.0)
                                    .strong(),
                            );
                            theme::badge(
                                ui,
                                &format!("{selected_hunks}/{} blocos marcados", prop.hunks.len()),
                                theme::ACCENT_CYAN,
                            );
                            theme::badge(ui, &format!("+{}", prop.added_lines), theme::STATUS_OK);
                            theme::badge(ui, &format!("-{}", prop.removed_lines), theme::STATUS_ERR);
                            if ui.small_button("Marcar Todos").clicked() {
                                for h in &mut prop.hunks {
                                    h.selected = true;
                                }
                            }
                            if ui.small_button("Desmarcar").clicked() {
                                for h in &mut prop.hunks {
                                    h.selected = false;
                                }
                            }
                        });

                        ui.add_space(4.0);
                        theme::code_frame().show(ui, |ui| {
                            egui::ScrollArea::both()
                                .id_salt("granular_diff_hunks")
                                .max_height(132.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    for hunk in &mut prop.hunks {
                                        ui.horizontal(|ui| {
                                            ui.checkbox(&mut hunk.selected, "");
                                            theme::badge(ui, hunk.kind.label_pt(), theme::ACCENT_SKY);
                                            ui.label(
                                                egui::RichText::new(&hunk.label)
                                                    .size(11.5)
                                                    .strong()
                                                    .color(theme::TEXT_PRIMARY),
                                            );
                                            if !hunk.depends_on.is_empty() {
                                                theme::badge(
                                                    ui,
                                                    &format!("Requer: {}", hunk.depends_on.join(",")),
                                                    theme::STATUS_WARN,
                                                );
                                            }
                                        });
                                        for ln in hunk.line_ops.iter().take(40) {
                                            let (prefix, bg, fg) = match ln.tag {
                                                SplitDiffTag::Equal => (
                                                    " ",
                                                    egui::Color32::TRANSPARENT,
                                                    theme::TEXT_SECONDARY,
                                                ),
                                                SplitDiffTag::Delete => (
                                                    "-",
                                                    theme::DIFF_DEL_BG,
                                                    theme::DIFF_DEL_TEXT,
                                                ),
                                                SplitDiffTag::Insert => (
                                                    "+",
                                                    theme::DIFF_ADD_BG,
                                                    theme::DIFF_ADD_TEXT,
                                                ),
                                            };
                                            let lno = ln
                                                .old_line
                                                .map(|v| format!("{v:>4}"))
                                                .unwrap_or_else(|| "    ".into());
                                            let rno = ln
                                                .new_line
                                                .map(|v| format!("{v:>4}"))
                                                .unwrap_or_else(|| "    ".into());
                                            egui::Frame::new()
                                                .fill(bg)
                                                .inner_margin(egui::Margin::symmetric(6, 1))
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.monospace(
                                                        egui::RichText::new(format!(
                                                            "{lno} | {rno}  {prefix} {}",
                                                            ln.text
                                                        ))
                                                        .size(11.0)
                                                        .color(fg),
                                                    );
                                                });
                                        }
                                        ui.add_space(4.0);
                                    }
                                });
                        });

                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(
                                &mut state.confirm_explicit_write,
                                "Confirmo aplicar com backup SHA-256",
                            );
                            ui.checkbox(
                                &mut state.compile_after_apply,
                                "Validar Maven após aplicar",
                            );
                            if cfg.read_only_mode {
                                theme::badge(
                                    ui,
                                    "Somente Leitura Ativo (desative em Configurações)",
                                    theme::STATUS_WARN,
                                );
                            }
                        });

                        ui.add_space(4.0);
                        // Nano Banana Bottom CTA Bar!
                        ui.horizontal_wrapped(|ui| {
                            if theme::secondary_button(ui, "Simular (Dry-Run)").clicked() {
                                let prop_clone = prop.clone();
                                engine.spawn_background(
                                    "CORRECTION",
                                    format!("Dry-Run: {}", prop_clone.target_relative_path),
                                    move |eng, h| {
                                        h.update("Dry-Run", 0, 1, 0, 0, "Simulando patch granular sem alterar arquivos...");
                                        match eng.apply_correction(&prop_clone, true, false) {
                                            Ok(res) => {
                                                let msg = format!("Simulação aprovada ({}): {}", res.tx_id, res.summary);
                                                if let Ok(mut st) = eng.state.write() {
                                                    st.last_correction_feedback = Some((true, msg.clone()));
                                                }
                                                Ok(msg)
                                            }
                                            Err(e) => {
                                                if let Ok(mut st) = eng.state.write() {
                                                    st.last_correction_feedback = Some((false, format!("Simulação falhou: {e}")));
                                                }
                                                Err(e)
                                            }
                                        }
                                    },
                                );
                            }

                            let can_apply = state.confirm_explicit_write
                                && !cfg.read_only_mode
                                && selected_hunks > 0;
                            ui.add_enabled_ui(can_apply, |ui| {
                                if theme::primary_button(ui, "Aplicar Selecionadas").clicked() {
                                    let prop_clone = prop.clone();
                                    let compile = state.compile_after_apply;
                                    let diff_id = item.id.clone();
                                    let note = state.note_draft.clone();
                                    engine.spawn_background(
                                        "CORRECTION",
                                        format!("Aplicando patch granular em {}", prop_clone.target_relative_path),
                                        move |eng, h| {
                                            h.update("Patch", 0, 1, 0, 0, "Executando backup SHA-256 + aplicação atômica...");
                                            match eng.apply_correction(&prop_clone, false, compile) {
                                                Ok(res) => {
                                                    let _ = eng.set_diff_decision(&diff_id, DiffDecision::Fix, &note);
                                                    let msg = format!("Aplicado com sucesso ({}): {}", res.tx_id, res.summary);
                                                    if let Ok(mut st) = eng.state.write() {
                                                        st.last_correction_feedback = Some((true, msg.clone()));
                                                    }
                                                    Ok(msg)
                                                }
                                                Err(e) => {
                                                    if let Ok(mut st) = eng.state.write() {
                                                        st.last_correction_feedback = Some((false, format!("Falha ao aplicar: {e}")));
                                                    }
                                                    Err(e)
                                                }
                                            }
                                        },
                                    );
                                }
                            });

                            if theme::secondary_button(
                                ui,
                                &format!("+ Fila Lote ({batch_count})"),
                            )
                            .clicked()
                            {
                                let prop_clone = prop.clone();
                                if let Ok(mut st) = engine.state.write() {
                                    st.batch_proposals.retain(|p| {
                                        p.target_relative_path != prop_clone.target_relative_path
                                    });
                                    st.batch_proposals.push(prop_clone);
                                    st.last_correction_feedback = Some((
                                        true,
                                        format!(
                                            "Adicionado ao lote atômico multi-arquivo ({} arquivo(s) na fila).",
                                            st.batch_proposals.len()
                                        ),
                                    ));
                                }
                            }

                            if batch_count > 0 {
                                ui.add_enabled_ui(!cfg.read_only_mode && state.confirm_explicit_write, |ui| {
                                    if theme::primary_button(
                                        ui,
                                        &format!("Aplicar Lote ({batch_count} arq.)"),
                                    )
                                    .clicked()
                                    {
                                        let batch = engine
                                            .state
                                            .read()
                                            .ok()
                                            .map(|s| s.batch_proposals.clone())
                                            .unwrap_or_default();
                                        let compile = state.compile_after_apply;
                                        engine.spawn_background(
                                            "CORRECTION",
                                            format!("Lote Atômico ({} arquivos)", batch.len()),
                                            move |eng, h| {
                                                h.update("Batch", 0, 1, 0, 0, "Executando transação multi-arquivo 2-phase...");
                                                match eng.apply_batch_correction(
                                                    "Lote Atômico Multi-Arquivo",
                                                    &batch,
                                                    false,
                                                    compile,
                                                ) {
                                                    Ok(res) => {
                                                        let msg = format!("Lote aplicado ({}): {}", res.tx_id, res.summary);
                                                        if let Ok(mut st) = eng.state.write() {
                                                            st.batch_proposals.clear();
                                                            st.last_correction_feedback = Some((true, msg.clone()));
                                                        }
                                                        Ok(msg)
                                                    }
                                                    Err(e) => {
                                                        if let Ok(mut st) = eng.state.write() {
                                                            st.last_correction_feedback = Some((false, format!("Lote abortado/revertido: {e}")));
                                                        }
                                                        Err(e)
                                                    }
                                                }
                                            },
                                        );
                                    }
                                });
                            }

                            // Revert Last Applied Transaction button
                            if let Some(last_applied) = cache
                                .recent_corrections
                                .iter()
                                .find(|c| !c.simulated && !c.rolled_back)
                            {
                                if theme::danger_button(ui, "Reverter Última").clicked() {
                                    let tx = last_applied.tx_id.clone();
                                    engine.spawn_background(
                                        "CORRECTION",
                                        format!("Rollback {tx}"),
                                        move |eng, h| {
                                            h.update("Rollback", 0, 1, 0, 0, "Restaurando backup SHA-256...");
                                            match eng.rollback_correction(&tx) {
                                                Ok(m) => {
                                                    if let Ok(mut st) = eng.state.write() {
                                                        st.last_correction_feedback = Some((true, m.clone()));
                                                    }
                                                    Ok(m)
                                                }
                                                Err(e) => {
                                                    if let Ok(mut st) = eng.state.write() {
                                                        st.last_correction_feedback = Some((false, format!("Erro no rollback: {e}")));
                                                    }
                                                    Err(e)
                                                }
                                            }
                                        },
                                    );
                                }
                            }
                        });
                    } else if let Some(ref err) = state.inline_proposal_error {
                        theme::code_frame().show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(format!("Preview automático indisponível: {err}"))
                                    .size(11.5)
                                    .color(theme::STATUS_WARN),
                            );
                        });
                    } else {
                        theme::code_frame().show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(
                                    "Este diagnóstico é informativo ou exige especificação de campos (sem patch automático cego). Você pode decidir abaixo como classificá-lo:",
                                )
                                .size(11.5)
                                .color(theme::TEXT_SECONDARY),
                            );
                        });
                    }

                    // Decision Controls (Ignorar / Customização Intencional / Investigar Depois)
                    ui.add_space(6.0);
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new("Decisão:").size(11.5).color(theme::TEXT_SECONDARY));
                        if ui.small_button("Ignorar").clicked() {
                            let id = item.id.clone();
                            let note = state.note_draft.clone();
                            engine.spawn_silent(move |eng| {
                                let _ = eng.set_diff_decision(&id, DiffDecision::Ignore, &note);
                            });
                        }
                        if ui.small_button("Customização Intencional").clicked() {
                            let id = item.id.clone();
                            let note = state.note_draft.clone();
                            engine.spawn_silent(move |eng| {
                                let _ = eng.set_diff_decision(
                                    &id,
                                    DiffDecision::IntentionalCustom,
                                    &note,
                                );
                            });
                        }
                        if ui.small_button("Investigar Depois").clicked() {
                            let id = item.id.clone();
                            let note = state.note_draft.clone();
                            engine.spawn_silent(move |eng| {
                                let _ = eng.set_diff_decision(
                                    &id,
                                    DiffDecision::InvestigateLater,
                                    &note,
                                );
                            });
                        }
                        if item.level == DiffLevel::Opcode
                            && item.incompatibility_type.contains("MISSING")
                            && ui.small_button("Gerar Pacote no Fluxo").clicked()
                        {
                            *on_navigate = Some(crate::NavSection::PacketFlows);
                        }
                    });
                });
            },
        );
    });

    // Optional Rollback History Panel
    if state.show_rollback_history {
        ui.add_space(10.0);
        theme::card_frame().show(ui, |ui| {
            ui.label(
                egui::RichText::new("Transações & Rollback Transacional (SHA-256)")
                    .size(13.5)
                    .strong(),
            );
            ui.add_space(4.0);
            if cache.recent_corrections.is_empty() {
                ui.label(
                    egui::RichText::new("Nenhuma transação registrada ainda.")
                        .color(theme::TEXT_MUTED),
                );
            } else {
                for rec in cache.recent_corrections.iter().take(12) {
                    ui.horizontal_wrapped(|ui| {
                        ui.monospace(
                            egui::RichText::new(&rec.tx_id)
                                .size(11.0)
                                .color(theme::ACCENT_CYAN),
                        );
                        theme::badge(
                            ui,
                            &rec.status,
                            if rec.rolled_back {
                                theme::STATUS_WARN
                            } else if rec.simulated {
                                theme::STATUS_INFO
                            } else {
                                theme::STATUS_OK
                            },
                        );
                        ui.label(egui::RichText::new(&rec.summary).size(11.5));
                        if !rec.simulated
                            && !rec.rolled_back
                            && ui.small_button("Rollback").clicked()
                        {
                            let tx = rec.tx_id.clone();
                            engine.spawn_background(
                                "CORRECTION",
                                format!("Rollback {tx}"),
                                move |eng, _| eng.rollback_correction(&tx),
                            );
                        }
                    });
                }
            }
        });
    }
}

fn filter_chip(
    ui: &mut egui::Ui,
    label: &str,
    active: bool,
    color: egui::Color32,
    on_click: impl FnOnce(),
) {
    let fill = if active {
        egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 36)
    } else {
        theme::BG_CANVAS
    };
    let stroke = if active {
        egui::Stroke::new(1.2, color)
    } else {
        egui::Stroke::new(1.0, theme::BORDER_SUBTLE)
    };
    let txt_col = if active { color } else { theme::TEXT_SECONDARY };
    if ui
        .add(
            egui::Button::new(egui::RichText::new(label).size(11.5).strong().color(txt_col))
                .fill(fill)
                .stroke(stroke)
                .corner_radius(egui::CornerRadius::same(14)),
        )
        .clicked()
    {
        on_click();
    }
}
