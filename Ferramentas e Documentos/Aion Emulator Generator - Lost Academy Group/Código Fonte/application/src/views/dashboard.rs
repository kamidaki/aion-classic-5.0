use crate::theme;
use eg_core::StageStatus;
use eg_engine::PlatformEngine;

pub fn render(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    layman_mode: bool,
    on_navigate: &mut Option<crate::NavSection>,
) {
    let cfg = engine.current_config();
    let cache = engine.ui_cache_snapshot();
    let pipe = engine.pipeline_snapshot();
    let ops = &cache.recent_operations;
    let ghidra = &cache.ghidra_health;
    let ai = &cache.ai_health;
    let tc = &cache.toolchain;

    let (
        client_ver,
        files_total,
        confirmed_cnt,
        probable_cnt,
        flows_cnt,
        ai_staged_cnt,
        z_anom_cnt,
    ) = engine
        .state
        .read()
        .map(|st| {
            let cv = st
                .client_report
                .as_ref()
                .map(|c| c.detected_version.clone())
                .unwrap_or_else(|| "Aguardando etapa Cliente".into());
            let cf = st.client_report.as_ref().map(|c| c.total_files_scanned).unwrap_or(0);
            let ef = st
                .emulator_report
                .as_ref()
                .map(|e| {
                    e.metrics.core_java_files
                        + e.metrics.handler_java_files
                        + e.static_data.total_xml_files
                })
                .unwrap_or(0);
            let conf = st.diff_report.as_ref().map(|d| d.confirmed_count).unwrap_or(0);
            let prob = st.diff_report.as_ref().map(|d| d.probable_count).unwrap_or(0);
            let flows = st
                .protocol_report
                .as_ref()
                .map(|p| p.reconstructed_flows.len())
                .unwrap_or(0);
            let ai_cnt = st.staged_ai_proposals.len();
            let z_cnt = st
                .static_data_report
                .as_ref()
                .and_then(|s| s.spawn_terrain.as_ref())
                .map(|t| t.anomalies.len())
                .unwrap_or(0);
            (cv, cf + ef, conf, prob, flows, ai_cnt, z_cnt)
        })
        .unwrap_or_else(|_| ("—".into(), 0, 0, 0, 0, 0, 0));

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("Painel de Engenharia & Pipeline Progressivo")
                    .size(18.0)
                    .strong(),
            );
            let sub = if layman_mode {
                "Acompanhe o progresso automático da análise sem precisar ler logs técnicos. Clique em qualquer etapa para ver os detalhes."
            } else {
                "Orquestração DAG em 8 etapas com cache SHA-256 em SQLite WAL, reconstrução de pacotes, terreno Z-height e agente autônomo Gemini."
            };
            ui.label(egui::RichText::new(sub).size(11.5).color(theme::TEXT_SECONDARY));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::primary_button(ui, "Abrir Central de DIFF").clicked() {
                *on_navigate = Some(crate::NavSection::CentralDiff);
            }
            if theme::secondary_button(ui, "Gerar Emulador 5.0").clicked() {
                *on_navigate = Some(crate::NavSection::EmulatorGenerator);
            }
            if theme::secondary_button(ui, "Forçar Reanálise Completa").clicked() {
                engine.start_progressive_pipeline(true);
            }
        });
    });
    ui.add_space(10.0);

    // 5 Real Evidence KPI Cards
    ui.columns(5, |cols| {
        theme::metric_card(
            &mut cols[0],
            "Arquivos Analisados",
            &files_total.to_string(),
            &client_ver,
            theme::ACCENT_CYAN,
        );
        theme::metric_card(
            &mut cols[1],
            "Confirmados (Ação Real)",
            &confirmed_cnt.to_string(),
            "Zero falsos positivos",
            if confirmed_cnt > 0 { theme::STATUS_ERR } else { theme::STATUS_OK },
        );
        theme::metric_card(
            &mut cols[2],
            "Prováveis (Revisar)",
            &probable_cnt.to_string(),
            &format!("{z_anom_cnt} anomalias Z terreno"),
            theme::STATUS_WARN,
        );
        theme::metric_card(
            &mut cols[3],
            "Fluxos de Pacotes",
            &flows_cnt.to_string(),
            "C ↔ CM ↔ Service ↔ SM",
            theme::ACCENT_SKY,
        );
        theme::metric_card(
            &mut cols[4],
            "Propostas IA (Staging)",
            &ai_staged_cnt.to_string(),
            if ai.configured { &ai.model } else { "Modo Offline" },
            theme::STATUS_INFO,
        );
    });

    ui.add_space(12.0);

    // Detailed 8-Stage Progressive Pipeline Breakdown Card
    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Etapas do Pipeline Progressivo Automático (8 Fases com Checkpoint SQLite)")
                    .size(13.8)
                    .strong(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if pipe.running {
                    if pipe.paused {
                        if theme::primary_button(ui, "Retomar").clicked() {
                            engine.resume_pipeline();
                        }
                    } else if theme::secondary_button(ui, "Pausar").clicked() {
                        engine.pause_pipeline();
                    }
                    if theme::danger_button(ui, "Cancelar").clicked() {
                        engine.cancel_pipeline();
                    }
                } else if theme::secondary_button(ui, "Executar / Retomar Pipeline").clicked() {
                    engine.start_progressive_pipeline(false);
                }
            });
        });
        ui.add_space(6.0);

        for (idx, st) in pipe.stages.iter().enumerate() {
            let (st_label, st_col) = match st.status {
                StageStatus::Completed => ("CONCLUÍDO", theme::STATUS_OK),
                StageStatus::CachedReused => ("CACHE SHA-256", theme::STATUS_OK),
                StageStatus::Running => ("EM EXECUÇÃO", theme::ACCENT_CYAN),
                StageStatus::Degraded => ("DEGRADADO", theme::STATUS_WARN),
                StageStatus::Paused => ("PAUSADO", theme::STATUS_WARN),
                StageStatus::Failed => ("FALHOU", theme::STATUS_ERR),
                StageStatus::Skipped => ("PULADO", theme::TEXT_MUTED),
                StageStatus::Pending => ("PENDENTE", theme::TEXT_MUTED),
            };
            egui::Frame::new()
                .fill(theme::BG_CANVAS)
                .stroke(egui::Stroke::new(
                    if st.status == StageStatus::Running { 1.2 } else { 1.0 },
                    if st.status == StageStatus::Running {
                        theme::ACCENT_CYAN
                    } else {
                        theme::BORDER_SUBTLE
                    },
                ))
                .corner_radius(egui::CornerRadius::same(7))
                .inner_margin(egui::Margin::symmetric(10, 7))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.monospace(
                            egui::RichText::new(format!("{}.", idx + 1))
                                .strong()
                                .color(theme::ACCENT_CYAN),
                        );
                        ui.label(
                            egui::RichText::new(st.stage.label_pt())
                                .size(12.2)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        );
                        theme::badge(ui, st_label, st_col);
                        if st.total > 0 {
                            ui.monospace(
                                egui::RichText::new(format!("{}/{}", st.processed, st.total))
                                    .size(11.0)
                                    .color(theme::ACCENT_SKY),
                            );
                        }
                        if st.duration_ms > 0 {
                            ui.monospace(
                                egui::RichText::new(format!("{} ms", st.duration_ms))
                                    .size(10.5)
                                    .color(theme::TEXT_MUTED),
                            );
                        }
                        ui.label(
                            egui::RichText::new(&st.summary)
                                .size(11.5)
                                .color(theme::TEXT_SECONDARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !pipe.running && ui.small_button("Reexecutar daqui").clicked() {
                                engine.start_progressive_pipeline_from(false, Some(st.stage));
                            }
                        });
                    });
                    if st.status == StageStatus::Running && !st.current_item.is_empty() {
                        ui.label(
                            egui::RichText::new(format!("Processando agora: {}", st.current_item))
                                .size(10.8)
                                .monospace()
                                .color(theme::ACCENT_CYAN),
                        );
                    }
                    if let Some(ref deg) = st.degradation_reason {
                        ui.label(
                            egui::RichText::new(format!("Aviso honesto: {deg}"))
                                .size(10.8)
                                .color(theme::STATUS_WARN),
                        );
                    }
                });
            ui.add_space(4.0);
        }
    });

    ui.add_space(12.0);
    ui.columns(2, |cols| {
        theme::card_frame().show(&mut cols[0], |ui| {
            ui.label(egui::RichText::new("Ambiente & Integrações").strong().size(13.5));
            ui.add_space(6.0);
            egui::Grid::new("dash_env_v2").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                ui.label(egui::RichText::new("Cliente:").color(theme::TEXT_SECONDARY));
                ui.monospace(&cfg.paths.client_path);
                ui.end_row();
                ui.label(egui::RichText::new("Emulador:").color(theme::TEXT_SECONDARY));
                ui.monospace(&cfg.paths.emulator_path);
                ui.end_row();
                ui.label(egui::RichText::new("Ghidra:").color(theme::TEXT_SECONDARY));
                ui.horizontal(|ui| {
                    theme::badge(
                        ui,
                        if ghidra.installed { &ghidra.version } else { "INDISPONÍVEL" },
                        if ghidra.installed { theme::STATUS_OK } else { theme::STATUS_WARN },
                    );
                });
                ui.end_row();
                ui.label(egui::RichText::new("Java 25 + Maven:").color(theme::TEXT_SECONDARY));
                theme::badge(
                    ui,
                    if tc.ready_for_java25_maven { "PRONTO" } else { "PENDENTE" },
                    if tc.ready_for_java25_maven { theme::STATUS_OK } else { theme::STATUS_WARN },
                );
                ui.end_row();
                ui.label(egui::RichText::new("Agente Gemini AI:").color(theme::TEXT_SECONDARY));
                ui.horizontal(|ui| {
                    theme::badge(
                        ui,
                        if ai.configured { "ONLINE" } else { "OFFLINE" },
                        if ai.configured { theme::STATUS_OK } else { theme::STATUS_INFO },
                    );
                    ui.monospace(
                        egui::RichText::new(format!(
                            "chamadas {}/{} • ${:.4}/${:.2}",
                            ai.daily_calls_used,
                            ai.max_daily_calls,
                            ai.daily_cost_usd,
                            ai.max_daily_cost_usd
                        ))
                        .size(10.8),
                    );
                });
                ui.end_row();
            });
        });

        theme::card_frame().show(&mut cols[1], |ui| {
            ui.label(egui::RichText::new("Últimas Operações Auditadas").strong().size(13.5));
            ui.add_space(6.0);
            if ops.is_empty() {
                ui.label(egui::RichText::new("Nenhuma operação registrada ainda.").color(theme::TEXT_MUTED));
            } else {
                egui::ScrollArea::vertical().max_height(155.0).show(ui, |ui| {
                    for op in ops.iter().take(10) {
                        ui.horizontal_wrapped(|ui| {
                            ui.monospace(
                                egui::RichText::new(op.created_at.format("%H:%M:%S").to_string())
                                    .size(10.5)
                                    .color(theme::TEXT_MUTED),
                            );
                            theme::badge(ui, &op.category, theme::ACCENT_SKY);
                            ui.label(egui::RichText::new(&op.action).strong().size(11.5));
                            ui.label(
                                egui::RichText::new(&op.details)
                                    .size(11.0)
                                    .color(theme::TEXT_SECONDARY),
                            );
                        });
                    }
                });
            }
        });
    });
}
