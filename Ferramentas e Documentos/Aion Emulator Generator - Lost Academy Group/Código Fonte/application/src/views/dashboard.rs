use crate::theme;
use eg_engine::PlatformEngine;

pub fn render(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    on_navigate: &mut Option<crate::NavSection>,
) {
    // 100% cache-backed reads — ZERO SQLite queries, ZERO filesystem checks, ZERO subprocesses per frame!
    let cfg = engine.current_config();
    let cache = engine.ui_cache_snapshot();
    let sessions = &cache.analysis_sessions;
    let re_sessions = &cache.re_sessions;
    let ops = &cache.recent_operations;
    let latest = sessions.first();
    let ghidra = &cache.ghidra_health;
    let ai = &cache.ai_health;
    let tc = &cache.toolchain;

    let (client_ver, build_status, diff_total, fixable_total, gen_files, total_files_analyzed, missing_files) =
        engine
            .state
            .read()
            .map(|st| {
                let cv = st
                    .client_report
                    .as_ref()
                    .map(|c| c.detected_version.clone())
                    .unwrap_or_else(|| {
                        latest
                            .map(|s| s.client_version.clone())
                            .unwrap_or_else(|| "Aguardando análise".into())
                    });
                let bs = match &st.last_build_result {
                    Some(b) if b.success => format!("OK ({} ms)", b.duration_ms),
                    Some(b) => format!("FALHA (exit {})", b.exit_code),
                    None => {
                        if tc.ready_for_java25_maven {
                            "Java 25 + Maven Prontos".into()
                        } else {
                            "Toolchain Pendente".into()
                        }
                    }
                };
                let dt = st
                    .diff_report
                    .as_ref()
                    .map(|d| d.total_items)
                    .unwrap_or_else(|| latest.map(|s| s.divergences_found).unwrap_or(0));
                let ft = st
                    .diff_report
                    .as_ref()
                    .map(|d| d.fixable_count)
                    .unwrap_or_else(|| latest.map(|s| s.corrections_available).unwrap_or(0));
                let gf = st
                    .last_generation
                    .as_ref()
                    .map(|g| g.total_files_created)
                    .unwrap_or_else(|| sessions.iter().map(|s| s.components_generated).sum());

                let cf = st
                    .client_report
                    .as_ref()
                    .map(|c| c.total_files_scanned)
                    .unwrap_or(0);
                let ef = st
                    .emulator_report
                    .as_ref()
                    .map(|e| {
                        e.metrics.core_java_files
                            + e.metrics.handler_java_files
                            + e.static_data.total_xml_files
                    })
                    .unwrap_or(0);
                let total_files = if cf + ef > 0 {
                    cf + ef
                } else {
                    latest.map(|s| s.files_analyzed).unwrap_or(0)
                };
                let missing = st
                    .emulator_report
                    .as_ref()
                    .map(|e| e.static_data.missing_imports.len())
                    .unwrap_or_else(|| latest.map(|s| s.missing_files).unwrap_or(0));

                (cv, bs, dt, ft, gf, total_files, missing)
            })
            .unwrap_or_else(|_| ("—".into(), "—".into(), 0, 0, 0, 0, 0));

    ui.horizontal(|ui| {
        ui.heading("Dashboard — Plataforma de Engenharia de Emuladores");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Gerar Novo Emulador").clicked() {
                *on_navigate = Some(crate::NavSection::EmulatorGenerator);
            }
            if ui.button("Executar Auditoria Completa").clicked() {
                engine.spawn_background(
                    "AUDIT",
                    "Auditoria Completa (Cliente + Emulador + Protocolo + Diff)".into(),
                    |eng, h| {
                        let _ = eng.run_client_analysis(false, Some(&h))?;
                        let _ = eng.run_emulator_analysis(Some(&h))?;
                        let _ = eng.run_protocol_audit(Some(&h))?;
                        let diff = eng.run_diff_comparison(Some(&h))?;
                        Ok(format!(
                            "Auditoria completa finalizada: {} divergências mapeadas",
                            diff.total_items
                        ))
                    },
                );
            }
            if ui.button("Atualizar Painel").clicked() {
                engine.refresh_cache_async();
            }
        });
    });
    ui.label(
        egui::RichText::new("Indicadores 100% reais derivados do cliente, emulador e banco SQLite local (atualização assíncrona).")
            .size(12.0)
            .color(theme::TEXT_SECONDARY),
    );
    ui.add_space(10.0);

    ui.columns(5, |cols| {
        metric_card(&mut cols[0], "Arquivos Analisados", &total_files_analyzed.to_string(), theme::ACCENT_CYAN);
        metric_card(&mut cols[1], "Divergências", &diff_total.to_string(), theme::STATUS_WARN);
        metric_card(&mut cols[2], "Arquivos Ausentes", &missing_files.to_string(), theme::STATUS_ERR);
        metric_card(&mut cols[3], "Correções Disponíveis", &fixable_total.to_string(), theme::ACCENT_SKY);
        metric_card(&mut cols[4], "Componentes Gerados", &gen_files.to_string(), theme::STATUS_OK);
    });

    ui.add_space(12.0);
    ui.columns(2, |cols| {
        theme::card_frame().show(&mut cols[0], |ui| {
            ui.label(egui::RichText::new("Estado do Ambiente Configurado").strong().size(13.5));
            ui.add_space(6.0);
            egui::Grid::new("dash_env_info").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                ui.label(egui::RichText::new("Cliente:").color(theme::TEXT_SECONDARY));
                ui.monospace(&cfg.paths.client_path);
                ui.end_row();

                ui.label(egui::RichText::new("Emulador:").color(theme::TEXT_SECONDARY));
                ui.monospace(&cfg.paths.emulator_path);
                ui.end_row();

                ui.label(egui::RichText::new("Versão Identificada:").color(theme::TEXT_SECONDARY));
                ui.label(egui::RichText::new(&client_ver).strong().color(theme::ACCENT_CYAN));
                ui.end_row();

                ui.label(egui::RichText::new("Última Análise:").color(theme::TEXT_SECONDARY));
                ui.monospace(
                    latest
                        .map(|s| format!("{} ({})", s.started_at.format("%Y-%m-%d %H:%M:%S UTC"), s.kind))
                        .unwrap_or_else(|| "Nenhuma sessão executada".into()),
                );
                ui.end_row();

                ui.label(egui::RichText::new("Estado Compilação:").color(theme::TEXT_SECONDARY));
                ui.monospace(&build_status);
                ui.end_row();
            });
        });

        theme::card_frame().show(&mut cols[1], |ui| {
            ui.label(egui::RichText::new("Integrações & Subsistemas").strong().size(13.5));
            ui.add_space(6.0);
            egui::Grid::new("dash_integ_info").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                ui.label(egui::RichText::new("Ghidra:").color(theme::TEXT_SECONDARY));
                ui.horizontal(|ui| {
                    theme::badge(
                        ui,
                        if ghidra.installed { &ghidra.version } else { "INDISPONÍVEL" },
                        if ghidra.installed { theme::STATUS_OK } else { theme::STATUS_WARN },
                    );
                    ui.label(
                        egui::RichText::new(if ghidra.managed_standalone { "Gerenciado" } else { "Local" })
                            .size(11.0)
                            .color(theme::TEXT_MUTED),
                    );
                });
                ui.end_row();

                ui.label(egui::RichText::new("Gemini AI:").color(theme::TEXT_SECONDARY));
                ui.horizontal(|ui| {
                    theme::badge(
                        ui,
                        if ai.configured { &ai.model } else { "MODO OFFLINE" },
                        if ai.configured { theme::STATUS_OK } else { theme::STATUS_INFO },
                    );
                    ui.monospace(egui::RichText::new(format!("${:.4} hoje", ai.daily_cost_usd)).size(11.0));
                });
                ui.end_row();

                ui.label(egui::RichText::new("Sessões RE Salvas:").color(theme::TEXT_SECONDARY));
                ui.monospace(re_sessions.len().to_string());
                ui.end_row();

                ui.label(egui::RichText::new("Segurança:").color(theme::TEXT_SECONDARY));
                ui.monospace(format!(
                    "ReadOnly={} | DryRun={} | ClientOK={} | EmuOK={}",
                    cfg.read_only_mode,
                    cfg.simulation_mode,
                    cache.client_path_exists,
                    cache.emulator_path_exists,
                ));
                ui.end_row();
            });
        });
    });

    ui.add_space(12.0);
    theme::card_frame().show(ui, |ui| {
        ui.label(egui::RichText::new("Últimas Operações Registradas").strong().size(13.5));
        ui.add_space(6.0);
        if ops.is_empty() {
            ui.label(egui::RichText::new("Nenhuma operação registrada ainda.").color(theme::TEXT_MUTED));
        } else {
            for op in ops.iter().take(15) {
                ui.horizontal_wrapped(|ui| {
                    ui.monospace(
                        egui::RichText::new(op.created_at.format("%Y-%m-%d %H:%M:%S").to_string())
                            .size(11.0)
                            .color(theme::TEXT_MUTED),
                    );
                    theme::badge(ui, &op.category, theme::ACCENT_SKY);
                    theme::badge(
                        ui,
                        &op.status,
                        if op.status == "OK" || op.status == "APPLIED" {
                            theme::STATUS_OK
                        } else if op.status == "DRY_RUN" {
                            theme::STATUS_INFO
                        } else {
                            theme::STATUS_WARN
                        },
                    );
                    ui.label(egui::RichText::new(&op.action).strong().size(12.0));
                    ui.label(egui::RichText::new(&op.details).size(11.5).color(theme::TEXT_SECONDARY));
                });
            }
        }
    });
}

fn metric_card(ui: &mut egui::Ui, title: &str, value: &str, color: egui::Color32) {
    theme::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(egui::RichText::new(title).size(11.0).color(theme::TEXT_SECONDARY));
        ui.add_space(4.0);
        ui.label(egui::RichText::new(value).size(22.0).monospace().strong().color(color));
    });
}
