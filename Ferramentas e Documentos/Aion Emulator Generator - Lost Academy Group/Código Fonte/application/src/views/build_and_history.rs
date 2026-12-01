use crate::theme;
use eg_core::LogLevel;
use eg_engine::PlatformEngine;
use std::path::PathBuf;

pub struct BuildViewState {
    pub target_dir: String,
}

impl BuildViewState {
    pub fn from_engine(engine: &PlatformEngine) -> Self {
        Self {
            target_dir: engine.current_config().paths.emulator_path,
        }
    }
}

pub fn render_build(ui: &mut egui::Ui, engine: &PlatformEngine, state: &mut BuildViewState) {
    let tc = engine.toolchain_status();
    ui.heading("Build & Compilation — Toolchain Java 25 & Apache Maven");
    ui.add_space(6.0);

    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            theme::badge(
                ui,
                if tc.ready_for_java25_maven { "JAVA 25 + MAVEN PRONTOS" } else { "TOOLCHAIN INCOMPLETA" },
                if tc.ready_for_java25_maven { theme::STATUS_OK } else { theme::STATUS_ERR },
            );
            ui.monospace(format!(
                "JDK 25: {} | Maven: {}",
                tc.jdk25_home.as_deref().unwrap_or("não encontrado"),
                tc.maven_path.as_deref().unwrap_or("não encontrado")
            ));
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Projeto Maven:");
            ui.add_sized(
                [(ui.available_width() - 280.0).max(200.0), 22.0],
                egui::TextEdit::singleline(&mut state.target_dir).font(egui::TextStyle::Monospace),
            );
            if ui.button("Selecionar...").clicked() {
                if let Some(d) = rfd::FileDialog::new().pick_folder() {
                    state.target_dir = d.display().to_string();
                }
            }
            if ui.button("mvn compile").clicked() {
                let p = PathBuf::from(state.target_dir.trim());
                engine.spawn_background("BUILD", format!("mvn compile ({})", p.display()), move |eng, _| {
                    let r = eng.run_maven_build(&p, &["compile"])?;
                    Ok(format!("Maven exit={} em {} ms", r.exit_code, r.duration_ms))
                });
            }
            if ui.button("mvn test-compile").clicked() {
                let p = PathBuf::from(state.target_dir.trim());
                engine.spawn_background("BUILD", format!("mvn test-compile ({})", p.display()), move |eng, _| {
                    let r = eng.run_maven_build(&p, &["test-compile"])?;
                    Ok(format!("Maven exit={} em {} ms", r.exit_code, r.duration_ms))
                });
            }
        });
    });

    if let Some(res) = engine.state.lock().ok().and_then(|s| s.last_build_result.clone()) {
        ui.add_space(10.0);
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                theme::badge(
                    ui,
                    if res.success { "COMPILAÇÃO OK" } else { "COMPILAÇÃO FALHOU" },
                    if res.success { theme::STATUS_OK } else { theme::STATUS_ERR },
                );
                ui.monospace(format!("{} | {} ms | JDK={}", res.command_summary, res.duration_ms, res.jdk_used));
            });
            if !res.compiler_errors.is_empty() {
                ui.add_space(4.0);
                for err in &res.compiler_errors {
                    ui.monospace(egui::RichText::new(err).size(11.0).color(theme::STATUS_ERR));
                }
            }
            ui.separator();
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                ui.monospace(egui::RichText::new(&res.stdout).size(10.5));
            });
        });
    }
}

pub fn render_history(ui: &mut egui::Ui, engine: &PlatformEngine) {
    ui.heading("History — Sessões de Análise, Engenharia Reversa e Operações");
    ui.add_space(8.0);

    let sessions = engine.db.list_analysis_sessions(40).unwrap_or_default();
    let re_sessions = engine.db.list_re_sessions(30).unwrap_or_default();

    theme::card_frame().show(ui, |ui| {
        ui.label(egui::RichText::new("Sessões de Análise").strong());
        if sessions.is_empty() {
            ui.label(egui::RichText::new("Nenhuma sessão registrada.").color(theme::TEXT_MUTED));
        } else {
            for s in sessions {
                ui.horizontal_wrapped(|ui| {
                    ui.monospace(egui::RichText::new(s.started_at.format("%Y-%m-%d %H:%M:%S").to_string()).size(11.0));
                    theme::badge(ui, &s.kind, theme::ACCENT_CYAN);
                    theme::badge(ui, &s.status, theme::STATUS_OK);
                    ui.label(format!(
                        "arquivos={} | divergências={} | gerados={} | tools=[{}]",
                        s.files_analyzed,
                        s.divergences_found,
                        s.components_generated,
                        s.tools_used.join(", ")
                    ));
                });
            }
        }
    });

    ui.add_space(8.0);
    theme::card_frame().show(ui, |ui| {
        ui.label(egui::RichText::new("Sessões de Engenharia Reversa (Ghidra)").strong());
        if re_sessions.is_empty() {
            ui.label(egui::RichText::new("Nenhuma sessão RE registrada.").color(theme::TEXT_MUTED));
        } else {
            for r in re_sessions {
                ui.horizontal_wrapped(|ui| {
                    ui.monospace(egui::RichText::new(&r.binary_path).size(11.0));
                    theme::badge(ui, &r.architecture, theme::ACCENT_SKY);
                    ui.monospace(format!(
                        "SHA={}.. | funcs={} | syms={} | opcodes={} | packed={}",
                        &r.binary_sha256[..10.min(r.binary_sha256.len())],
                        r.functions_count,
                        r.symbols_count,
                        r.opcodes_extracted,
                        r.packed_detected
                    ));
                });
            }
        }
    });
}

pub fn render_logs(ui: &mut egui::Ui, engine: &PlatformEngine, filter: &mut String) {
    ui.horizontal(|ui| {
        ui.heading("Logs — Auditoria Estruturada (Segredos Mascarados)");
        ui.add(egui::TextEdit::singleline(filter).hint_text("Filtrar categoria ou mensagem..."));
    });
    ui.add_space(6.0);

    let q = filter.to_ascii_lowercase();
    let entries = engine.logger.recent(400);
    theme::card_frame().show(ui, |ui| {
        egui::ScrollArea::vertical().max_height(500.0).show(ui, |ui| {
            for e in entries.iter().rev() {
                if !q.is_empty()
                    && !e.category.to_ascii_lowercase().contains(&q)
                    && !e.message.to_ascii_lowercase().contains(&q)
                {
                    continue;
                }
                let col = match e.level {
                    LogLevel::Error => theme::STATUS_ERR,
                    LogLevel::Warn => theme::STATUS_WARN,
                    LogLevel::Info => theme::TEXT_PRIMARY,
                    LogLevel::Debug => theme::TEXT_MUTED,
                };
                ui.horizontal_wrapped(|ui| {
                    ui.monospace(
                        egui::RichText::new(format!(
                            "[{}] [{}] [{}]",
                            e.timestamp.format("%H:%M:%S"),
                            e.level.as_str(),
                            e.category
                        ))
                        .size(11.0)
                        .color(theme::ACCENT_SKY),
                    );
                    ui.monospace(egui::RichText::new(&e.message).size(11.5).color(col));
                });
            }
        });
    });
}

pub fn render_documentation(ui: &mut egui::Ui, engine: &PlatformEngine, selected_doc: &mut String) {
    ui.heading("Documentation — Guias Técnicos Integrados");
    ui.add_space(6.0);

    let project_root = engine
        .paths
        .app_base_dir
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| engine.paths.app_base_dir.clone());
    let refs_dir = project_root
        .join("Documentos-Ferramentas-Utilidades")
        .join("Referencias");

    let docs = [
        ("README.md", project_root.join("README.md")),
        ("ARCHITECTURE.md", project_root.join("ARCHITECTURE.md")),
        ("ROADMAP.md", project_root.join("ROADMAP.md")),
        ("REVERSE_ENGINEERING.md", refs_dir.join("REVERSE_ENGINEERING.md")),
        ("CLIENT_ANALYSIS.md", refs_dir.join("CLIENT_ANALYSIS.md")),
        ("EMULATOR_ANALYSIS.md", refs_dir.join("EMULATOR_ANALYSIS.md")),
        ("DIFF_ENGINE.md", refs_dir.join("DIFF_ENGINE.md")),
        ("CORRECTION_ENGINE.md", refs_dir.join("CORRECTION_ENGINE.md")),
        ("EMULATOR_GENERATOR.md", refs_dir.join("EMULATOR_GENERATOR.md")),
        ("AI_INTEGRATION.md", refs_dir.join("AI_INTEGRATION.md")),
        ("BUILD.md", refs_dir.join("BUILD.md")),
        ("TESTING.md", refs_dir.join("TESTING.md")),
    ];

    ui.horizontal_wrapped(|ui| {
        for (label, _) in &docs {
            if ui.selectable_label(selected_doc == label, *label).clicked() {
                *selected_doc = (*label).to_string();
            }
        }
    });
    ui.add_space(6.0);

    let chosen = docs
        .iter()
        .find(|(l, _)| l == selected_doc)
        .map(|(_, p)| p.clone())
        .unwrap_or_else(|| project_root.join("README.md"));

    theme::card_frame().show(ui, |ui| {
        let content = std::fs::read_to_string(&chosen)
            .unwrap_or_else(|_| format!("Documento '{}' ainda não disponível em {}.", selected_doc, chosen.display()));
        egui::ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
            ui.monospace(egui::RichText::new(content).size(11.5));
        });
    });
}
