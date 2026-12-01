use crate::theme;
use crate::views::AsyncFilePicker;
use eg_emulator_generator::GeneratorRequest;
use eg_engine::PlatformEngine;
use std::path::{Path, PathBuf};

pub struct EmulatorGeneratorViewState {
    pub request: GeneratorRequest,
    pub output_dir_str: String,
    pub use_classic_50_base: bool,
    pub detected_base_root: Option<PathBuf>,
    pub picker: AsyncFilePicker,
}

impl EmulatorGeneratorViewState {
    pub fn from_engine(engine: &PlatformEngine) -> Self {
        let cfg = engine.current_config();
        let out = PathBuf::from(&cfg.paths.generator_output_path);
        let base = GeneratorRequest::discover_classic_50_base_root(Path::new(&cfg.paths.emulator_path));
        let mut req = GeneratorRequest::default_java25(out.clone());
        req.version_profile = engine.active_version_profile();
        req.classic_50_base_root = base.clone();
        Self {
            request: req,
            output_dir_str: out.display().to_string(),
            use_classic_50_base: base.is_some(),
            detected_base_root: base,
            picker: AsyncFilePicker::default(),
        }
    }
}

pub fn render(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    state: &mut EmulatorGeneratorViewState,
    layman_mode: bool,
    on_navigate: &mut Option<crate::NavSection>,
) {
    if let Some((tag, picked)) = state.picker.poll() {
        if tag == "gen_dest" {
            state.output_dir_str = picked.display().to_string();
        }
    }

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("Gerar Emulador — Template Oficial Classic 5.0 (Java 25)")
                    .size(18.0)
                    .strong(),
            );
            let sub = if layman_mode {
                "Cria um novo servidor completo e compilável reutilizando commons, login-server e chat-server reais do Classic 5.0 e adaptando o game-server para a versão do cliente."
            } else {
                "Template multi-módulo Maven (com.aionemu:aion-server:5.0.0) • Reuso direto de commons/login-server/chat-server • game-server src/ ligado a BasePacket/BaseServerPacket + Crypt + AionPacketHandlerFactory."
            };
            ui.label(egui::RichText::new(sub).size(11.5).color(theme::TEXT_SECONDARY));
        });
    });
    ui.add_space(8.0);

    // Classic 5.0 Base Template Banner
    theme::accent_card_frame(if state.detected_base_root.is_some() {
        theme::STATUS_OK
    } else {
        theme::STATUS_WARN
    })
    .show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            theme::badge(
                ui,
                if state.detected_base_root.is_some() {
                    "TEMPLATE OFICIAL CLASSIC 5.0 DETECTADO"
                } else {
                    "MODO STANDALONE (BASE CLASSIC 5.0 NÃO LOCALIZADA)"
                },
                if state.detected_base_root.is_some() {
                    theme::STATUS_OK
                } else {
                    theme::STATUS_WARN
                },
            );
            if let Some(ref base) = state.detected_base_root {
                ui.monospace(egui::RichText::new(base.display().to_string()).size(11.0));
                ui.checkbox(
                    &mut state.use_classic_50_base,
                    "Reutilizar commons / login-server / chat-server reais (Recomendado)",
                );
            }
        });
    });

    ui.add_space(8.0);
    theme::card_frame().show(ui, |ui| {
        egui::Grid::new("gen_cfg_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label("Nome do Projeto:");
                ui.text_edit_singleline(&mut state.request.project_name);
                ui.end_row();

                ui.label("Versão Alvo / Runtime:");
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut state.request.version);
                    theme::badge(ui, &state.request.language, theme::ACCENT_CYAN);
                    theme::badge(
                        ui,
                        &state.request.version_profile.display_name,
                        theme::STATUS_OK,
                    );
                });
                ui.end_row();

                ui.label("Diretório de Destino:");
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [(ui.available_width() - 130.0).max(200.0), 24.0],
                        egui::TextEdit::singleline(&mut state.output_dir_str)
                            .font(egui::TextStyle::Monospace),
                    );
                    if ui
                        .add_enabled(!state.picker.is_busy(), egui::Button::new("Selecionar..."))
                        .clicked()
                    {
                        state.picker.pick_folder("gen_dest", ui.ctx().clone());
                    }
                });
                ui.end_row();
            });

        ui.add_space(8.0);
        ui.label(egui::RichText::new("Módulos & Subsistemas:").strong());
        let c = &mut state.request.components;
        ui.columns(4, |cols| {
            cols[0].checkbox(&mut c.game_server, "Game Server (Adaptado)");
            cols[0].checkbox(&mut c.login_server, "Login Server (Real 5.0)");
            cols[0].checkbox(&mut c.chat_server, "Chat Server (Real 5.0)");
            cols[0].checkbox(&mut c.network_protocol, "Network & Crypt");

            cols[1].checkbox(&mut c.cm_sm_packets, "Pacotes CM & SM");
            cols[1].checkbox(&mut c.npc_system, "NPC System");
            cols[1].checkbox(&mut c.quest_system, "Quest System");
            cols[1].checkbox(&mut c.instance_system, "Instance System");

            cols[2].checkbox(&mut c.ai_system, "AI System");
            cols[2].checkbox(&mut c.combat_system, "Combat System");
            cols[2].checkbox(&mut c.player_system, "Player System");
            cols[2].checkbox(&mut c.world_system, "World System");

            cols[3].checkbox(&mut c.database_system, "Database System");
            cols[3].checkbox(&mut c.config_system, "Configuration System");
            cols[3].checkbox(&mut c.event_system, "Event System");
            cols[3].checkbox(&mut c.tests_and_docs, "Build Scripts & Manifesto");
        });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::primary_button(ui, "GERAR NOVO EMULADOR CLASSIC 5.0").clicked() {
                let mut req = state.request.clone();
                req.output_dir = PathBuf::from(state.output_dir_str.trim());
                req.classic_50_base_root = if state.use_classic_50_base {
                    state.detected_base_root.clone()
                } else {
                    Some(PathBuf::from("__force_standalone__"))
                };
                engine.spawn_background(
                    "GENERATOR",
                    format!("Gerar Emulador '{}'", req.project_name),
                    move |eng, h| {
                        let rep = eng.generate_emulator(&req, Some(&h))?;
                        Ok(format!(
                            "Emulador gerado (classic50={}): {} itens em {}",
                            rep.used_classic_50_base_template,
                            rep.total_files_created,
                            rep.project_root
                        ))
                    },
                );
            }
        });
    });

    let gen_opt = engine
        .state
        .read()
        .ok()
        .and_then(|s| s.last_generation.clone());
    if let Some(rep) = gen_opt {
        ui.add_space(10.0);
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Último Emulador Gerado").strong().size(13.5));
                if rep.used_classic_50_base_template {
                    theme::badge(ui, "BASE CLASSIC 5.0 REUTILIZADA", theme::STATUS_OK);
                }
                theme::badge(
                    ui,
                    &format!("Módulos: {}", rep.modules_created.join(", ")),
                    theme::ACCENT_CYAN,
                );
                if theme::primary_button(ui, "Compilar com Maven Java 25").clicked() {
                    let proj = PathBuf::from(&rep.project_root);
                    engine.spawn_background(
                        "BUILD",
                        format!("Maven Compile: {}", proj.display()),
                        move |eng, h| {
                            h.update("Maven", 0, 1, 0, 0, "Compilando projeto gerado em segundo plano...");
                            let b = eng.run_maven_build(&proj, &["compile", "test-compile"], Some(&h))?;
                            if b.success {
                                Ok(format!("Compilação Java 25 aprovada em {} ms!", b.duration_ms))
                            } else {
                                Err(eg_core::EgError::Integration {
                                    tool: "Maven".into(),
                                    message: format!("Falha exit {}: {}", b.exit_code, b.compiler_errors.join(" | ")),
                                })
                            }
                        },
                    );
                    *on_navigate = Some(crate::NavSection::BuildCompilation);
                }
            });
            ui.monospace(&rep.project_root);
            ui.add_space(4.0);
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                for f in &rep.files {
                    let col = match f.provenance.as_str() {
                        "CLASSIC_50_BASE_REUSE" | "OBSERVED_EVIDENCE" => theme::STATUS_OK,
                        "AI_VALIDATED_STAGED" => theme::STATUS_INFO,
                        "INFERRED" => theme::STATUS_WARN,
                        _ => theme::ACCENT_SKY,
                    };
                    ui.horizontal_wrapped(|ui| {
                        theme::badge(ui, &f.provenance, col);
                        ui.monospace(egui::RichText::new(&f.relative_path).size(11.0));
                        ui.label(
                            egui::RichText::new(&f.evidence_note)
                                .size(11.0)
                                .color(theme::TEXT_SECONDARY),
                        );
                    });
                }
            });
        });
    }
}
