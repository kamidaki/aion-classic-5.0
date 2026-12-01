use crate::theme;
use eg_correction_engine::SplitDiffTag;
use eg_engine::PlatformEngine;

#[derive(Default)]
pub struct CorrectionCenterState {
    pub compile_after_apply: bool,
    pub confirm_explicit_write: bool,
}

pub fn render(ui: &mut egui::Ui, engine: &PlatformEngine, state: &mut CorrectionCenterState) {
    let cfg = engine.current_config();
    let cache = engine.ui_cache_snapshot();

    ui.heading("Correction Center — Diff Visual Lado a Lado, Simulação & Rollback Transacional");
    ui.add_space(6.0);

    let (proposal_opt, last_exec, feedback) = engine
        .state
        .read()
        .map(|s| {
            (
                s.active_proposal.clone(),
                s.last_correction.clone(),
                s.last_correction_feedback.clone(),
            )
        })
        .unwrap_or((None, None, None));

    if let Some((ok, ref msg)) = feedback {
        theme::badge(ui, msg, if ok { theme::STATUS_OK } else { theme::STATUS_ERR });
        ui.add_space(6.0);
    }

    if let Some(prop) = proposal_opt {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(&prop.title)
                        .strong()
                        .size(14.0)
                        .color(theme::ACCENT_CYAN),
                );
                theme::badge(ui, &format!("+{}", prop.added_lines), theme::STATUS_OK);
                theme::badge(ui, &format!("-{}", prop.removed_lines), theme::STATUS_ERR);
                ui.monospace(&prop.target_relative_path);
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if !prop.imports_added.is_empty() {
                    theme::badge(
                        ui,
                        &format!("Imports +{}", prop.imports_added.len()),
                        theme::ACCENT_SKY,
                    );
                }
                if !prop.classes_added.is_empty() {
                    theme::badge(
                        ui,
                        &format!("Classes +{}", prop.classes_added.len()),
                        theme::STATUS_OK,
                    );
                }
                if !prop.methods_added.is_empty() {
                    theme::badge(
                        ui,
                        &format!("Métodos +{}", prop.methods_added.len()),
                        theme::STATUS_INFO,
                    );
                }
                if !prop.side_effects.is_empty() {
                    ui.label(
                        egui::RichText::new(format!(
                            "Efeitos colaterais: {}",
                            prop.side_effects.join(" | ")
                        ))
                        .size(11.0)
                        .color(theme::STATUS_WARN),
                    );
                }
            });

            ui.add_space(6.0);
            egui::Frame::new()
                .fill(theme::BG_CODE)
                .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    egui::ScrollArea::both().max_height(300.0).show(ui, |ui| {
                        for ln in prop.diff_lines.iter().take(400) {
                            let (prefix, col) = match ln.tag {
                                SplitDiffTag::Equal => (" ", theme::TEXT_SECONDARY),
                                SplitDiffTag::Delete => ("-", theme::STATUS_ERR),
                                SplitDiffTag::Insert => ("+", theme::STATUS_OK),
                            };
                            let lno = ln
                                .old_line
                                .map(|v| format!("{v:>4}"))
                                .unwrap_or_else(|| "    ".into());
                            let rno = ln
                                .new_line
                                .map(|v| format!("{v:>4}"))
                                .unwrap_or_else(|| "    ".into());
                            ui.monospace(
                                egui::RichText::new(format!("{lno} | {rno} {prefix} {}", ln.text))
                                    .size(11.0)
                                    .color(col),
                            );
                        }
                    });
                });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(
                    &mut state.compile_after_apply,
                    "Validar compilação Maven Java 25 após aplicar",
                );
                ui.checkbox(
                    &mut state.confirm_explicit_write,
                    "Confirmo explicitamente criar backup e aplicar alteração",
                );
            });
            ui.horizontal(|ui| {
                if ui.button("Simular (Dry-Run — 0 alterações)").clicked() {
                    let prop_clone = prop.clone();
                    engine.spawn_background(
                        "CORRECTION",
                        format!("Dry-Run: {}", prop_clone.target_relative_path),
                        move |eng, h| {
                            h.update("Dry-Run", 0, 1, 0, 0, "Validando correção em modo simulação...");
                            match eng.apply_correction(&prop_clone, true, false) {
                                Ok(res) => {
                                    let msg = format!("Simulação OK ({}): {}", res.tx_id, res.summary);
                                    if let Ok(mut st) = eng.state.write() {
                                        st.last_correction_feedback = Some((true, msg.clone()));
                                    }
                                    Ok(msg)
                                }
                                Err(e) => {
                                    if let Ok(mut st) = eng.state.write() {
                                        st.last_correction_feedback =
                                            Some((false, format!("Simulação falhou: {e}")));
                                    }
                                    Err(e)
                                }
                            }
                        },
                    );
                }
                let can_apply = state.confirm_explicit_write && !cfg.read_only_mode;
                if ui
                    .add_enabled(
                        can_apply,
                        egui::Button::new("Aplicar Transacionalmente (Com Backup)"),
                    )
                    .clicked()
                {
                    let prop_clone = prop.clone();
                    let compile_check = state.compile_after_apply;
                    engine.spawn_background(
                        "CORRECTION",
                        format!("Aplicar: {}", prop_clone.target_relative_path),
                        move |eng, h| {
                            h.update(
                                "Correction",
                                0,
                                1,
                                0,
                                0,
                                "Executando pipeline transacional com backup SHA-256...",
                            );
                            match eng.apply_correction(&prop_clone, false, compile_check) {
                                Ok(res) => {
                                    let msg = format!("Aplicado ({}): {}", res.tx_id, res.summary);
                                    if let Ok(mut st) = eng.state.write() {
                                        st.last_correction_feedback = Some((true, msg.clone()));
                                    }
                                    Ok(msg)
                                }
                                Err(e) => {
                                    if let Ok(mut st) = eng.state.write() {
                                        st.last_correction_feedback =
                                            Some((false, format!("Erro na aplicação: {e}")));
                                    }
                                    Err(e)
                                }
                            }
                        },
                    );
                }
                if cfg.read_only_mode {
                    theme::badge(
                        ui,
                        "SOMENTE LEITURA ATIVO (desative em Configurações para aplicar)",
                        theme::STATUS_WARN,
                    );
                }
            });
        });
    } else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Nenhuma proposta aberta. Selecione uma divergência em 'Compatibility & Diff' (ACEITAR CORREÇÃO) ou gere um pacote no 'Protocol Analyzer'.");
        });
    }

    if let Some(exec) = last_exec {
        ui.add_space(8.0);
        theme::card_frame().show(ui, |ui| {
            ui.label(egui::RichText::new(format!("Pipeline Transacional — {}", exec.tx_id)).strong());
            ui.horizontal_wrapped(|ui| {
                for st in &exec.steps {
                    theme::badge(
                        ui,
                        &format!("{}. {}", st.step_number, st.name),
                        if st.ok {
                            theme::STATUS_OK
                        } else {
                            theme::STATUS_ERR
                        },
                    );
                }
            });
        });
    }

    ui.add_space(10.0);
    theme::card_frame().show(ui, |ui| {
        ui.label(egui::RichText::new("Histórico de Correções & Rollback").strong().size(13.5));
        let history = &cache.recent_corrections;
        if history.is_empty() {
            ui.label(
                egui::RichText::new("Nenhuma transação registrada ainda.").color(theme::TEXT_MUTED),
            );
        } else {
            for rec in history {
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
                        let tx_id = rec.tx_id.clone();
                        engine.spawn_background(
                            "CORRECTION",
                            format!("Rollback {tx_id}"),
                            move |eng, h| {
                                h.update("Rollback", 0, 1, 0, 0, "Restaurando backup SHA-256...");
                                match eng.rollback_correction(&tx_id) {
                                    Ok(m) => {
                                        if let Ok(mut st) = eng.state.write() {
                                            st.last_correction_feedback = Some((true, m.clone()));
                                        }
                                        Ok(m)
                                    }
                                    Err(e) => {
                                        if let Ok(mut st) = eng.state.write() {
                                            st.last_correction_feedback =
                                                Some((false, format!("Erro no rollback: {e}")));
                                        }
                                        Err(e)
                                    }
                                }
                            },
                        );
                    }
                });
            }
        }
    });
}
