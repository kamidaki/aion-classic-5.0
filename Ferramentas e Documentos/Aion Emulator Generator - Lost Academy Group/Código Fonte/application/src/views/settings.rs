use crate::theme;
use crate::views::AsyncFilePicker;
use eg_core::{
    AppConfig, ClientProfile, CompatibilityProfile, EmulatorProfile, GameVersionProfile,
};
use eg_engine::PlatformEngine;
use std::path::Path;
use std::sync::{Arc, RwLock};

#[derive(Default)]
struct ProfileCache {
    client_profiles: Vec<ClientProfile>,
    emulator_profiles: Vec<EmulatorProfile>,
    version_profiles: Vec<GameVersionProfile>,
    compat_profiles: Vec<CompatibilityProfile>,
}

pub struct SettingsViewState {
    pub draft_config: AppConfig,
    profiles: Arc<RwLock<ProfileCache>>,
    pub new_client_name: String,
    pub new_emulator_name: String,
    pub picker: AsyncFilePicker,
    // Memoized path checks so editing text never stats the disk on every frame
    last_checked_client: String,
    client_dir_ok: bool,
    last_checked_emulator: String,
    emulator_dir_ok: bool,
}

impl SettingsViewState {
    pub fn load(engine: &PlatformEngine) -> Self {
        let cfg = engine.current_config();
        let cache = engine.ui_cache_snapshot();
        let profiles = Arc::new(RwLock::new(ProfileCache {
            client_profiles: engine.db.list_profiles("client").unwrap_or_default(),
            emulator_profiles: engine.db.list_profiles("emulator").unwrap_or_default(),
            version_profiles: engine.db.list_profiles("version").unwrap_or_default(),
            compat_profiles: engine.db.list_profiles("compatibility").unwrap_or_default(),
        }));
        Self {
            last_checked_client: cfg.paths.client_path.clone(),
            client_dir_ok: cache.client_path_exists,
            last_checked_emulator: cfg.paths.emulator_path.clone(),
            emulator_dir_ok: cache.emulator_path_exists,
            draft_config: cfg,
            profiles,
            new_client_name: String::new(),
            new_emulator_name: String::new(),
            picker: AsyncFilePicker::default(),
        }
    }

    pub fn reload_profiles_async(&self, engine: &PlatformEngine) {
        let profiles = self.profiles.clone();
        engine.spawn_silent(move |eng| {
            let fresh = ProfileCache {
                client_profiles: eng.db.list_profiles("client").unwrap_or_default(),
                emulator_profiles: eng.db.list_profiles("emulator").unwrap_or_default(),
                version_profiles: eng.db.list_profiles("version").unwrap_or_default(),
                compat_profiles: eng.db.list_profiles("compatibility").unwrap_or_default(),
            };
            if let Ok(mut g) = profiles.write() {
                *g = fresh;
            }
        });
    }
}

pub fn render(ui: &mut egui::Ui, engine: &PlatformEngine, state: &mut SettingsViewState) {
    if let Some((tag, picked)) = state.picker.poll() {
        let s = picked.display().to_string();
        match tag.as_str() {
            "client" => state.draft_config.paths.client_path = s,
            "emulator" => state.draft_config.paths.emulator_path = s,
            "analysis_out" => state.draft_config.paths.analysis_output_path = s,
            "gen_out" => state.draft_config.paths.generator_output_path = s,
            "ext_tools" => state.draft_config.paths.external_tools_path = s,
            _ => {}
        }
    }

    let cache = engine.ui_cache_snapshot();
    // Sync memoized badges if config matches engine cache
    if state.draft_config.paths.client_path == state.last_checked_client {
        // Keep current cached boolean (ZERO disk stat per frame)
    } else {
        state.last_checked_client = state.draft_config.paths.client_path.clone();
        state.client_dir_ok = Path::new(&state.last_checked_client).is_dir();
    }
    if state.draft_config.paths.emulator_path != state.last_checked_emulator {
        state.last_checked_emulator = state.draft_config.paths.emulator_path.clone();
        state.emulator_dir_ok = Path::new(&state.last_checked_emulator).is_dir();
    }

    let banner = engine
        .state
        .read()
        .ok()
        .and_then(|s| s.last_settings_banner.clone());

    ui.heading("Configurações — Diretórios, Perfis e Parâmetros de Execução");
    ui.add_space(6.0);

    if let Some((ok, ref msg)) = banner {
        theme::badge(ui, msg, if ok { theme::STATUS_OK } else { theme::STATUS_ERR });
        ui.add_space(6.0);
    }

    let ctx = ui.ctx().clone();
    let picker_busy = state.picker.is_busy();

    theme::card_frame().show(ui, |ui| {
        ui.label(egui::RichText::new("Diretórios Configuráveis").strong().size(13.5));
        ui.add_space(6.0);
        if path_row(
            ui,
            "Cliente do Jogo:",
            &mut state.draft_config.paths.client_path,
            Some(state.client_dir_ok),
            picker_busy,
        ) {
            state.picker.pick_folder("client", ctx.clone());
        }
        if path_row(
            ui,
            "Raiz do Emulador:",
            &mut state.draft_config.paths.emulator_path,
            Some(state.emulator_dir_ok),
            picker_busy,
        ) {
            state.picker.pick_folder("emulator", ctx.clone());
        }
        if path_row(
            ui,
            "Saída das Análises:",
            &mut state.draft_config.paths.analysis_output_path,
            None,
            picker_busy,
        ) {
            state.picker.pick_folder("analysis_out", ctx.clone());
        }
        if path_row(
            ui,
            "Saída de Geração:",
            &mut state.draft_config.paths.generator_output_path,
            None,
            picker_busy,
        ) {
            state.picker.pick_folder("gen_out", ctx.clone());
        }
        if path_row(
            ui,
            "Ferramentas Externas:",
            &mut state.draft_config.paths.external_tools_path,
            None,
            picker_busy,
        ) {
            state.picker.pick_folder("ext_tools", ctx);
        }

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(
                &mut state.draft_config.read_only_mode,
                "Modo Somente Leitura (bloqueia gravação direta)",
            );
            ui.checkbox(
                &mut state.draft_config.simulation_mode,
                "Modo Simulação (Dry-Run por padrão)",
            );
            ui.checkbox(
                &mut state.draft_config.auto_run_pipeline_on_startup,
                "Análise progressiva automática ao abrir",
            );
            ui.checkbox(
                &mut state.draft_config.layman_mode_default,
                "Iniciar em Modo Acessível (linguagem clara)",
            );
            ui.label("Limite de threads:");
            ui.add(egui::DragValue::new(&mut state.draft_config.max_worker_threads).range(1..=32));
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Salvar Configuração").clicked() {
                let cfg_to_save = state.draft_config.clone();
                engine.spawn_silent(move |eng| {
                    let msg = match eng.save_config(cfg_to_save) {
                        Ok(()) => (true, "Configuração persistida no SQLite com sucesso.".to_string()),
                        Err(e) => (false, format!("Erro salvando configuração: {e}")),
                    };
                    if let Ok(mut st) = eng.state.write() {
                        st.last_settings_banner = Some(msg);
                    }
                });
            }
            if ui.button("Validar Diretórios").clicked() {
                let client_p = state.draft_config.paths.client_path.clone();
                let emu_p = state.draft_config.paths.emulator_path.clone();
                engine.spawn_silent(move |eng| {
                    let c_ok = Path::new(&client_p).is_dir();
                    let e_ok = Path::new(&emu_p).is_dir();
                    if let Ok(mut st) = eng.state.write() {
                        st.last_settings_banner = Some((
                            c_ok && e_ok,
                            format!(
                                "Cliente: {} | Emulador: {}",
                                if c_ok { "Válido" } else { "Não encontrado" },
                                if e_ok { "Válido" } else { "Não encontrado" }
                            ),
                        ));
                    }
                    eng.refresh_cache_sync();
                });
            }
        });
    });

    let (client_profiles, emulator_profiles, version_count, compat_count) = state
        .profiles
        .read()
        .map(|p| {
            (
                p.client_profiles.clone(),
                p.emulator_profiles.clone(),
                p.version_profiles.len(),
                p.compat_profiles.len(),
            )
        })
        .unwrap_or_default();

    ui.add_space(10.0);
    ui.columns(2, |cols| {
        theme::card_frame().show(&mut cols[0], |ui| {
            ui.label(egui::RichText::new("Client Profiles Salvos").strong());
            ui.add_space(4.0);
            for p in &client_profiles {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(state.draft_config.active_client_profile_id == p.id, &p.name)
                        .clicked()
                    {
                        state.draft_config.active_client_profile_id = p.id.clone();
                        state.draft_config.paths.client_path = p.root_path.clone();
                    }
                    theme::badge(ui, &p.detected_version, theme::ACCENT_CYAN);
                });
                ui.label(
                    egui::RichText::new(&p.root_path)
                        .monospace()
                        .size(10.5)
                        .color(theme::TEXT_MUTED),
                );
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.new_client_name)
                        .hint_text("Nome do novo Client Profile"),
                );
                if ui.button("Salvar Perfil").clicked() && !state.new_client_name.trim().is_empty() {
                    let mut p =
                        ClientProfile::default_gameforge_50(&state.draft_config.paths.client_path);
                    p.id = format!("client-{}", uuid::Uuid::new_v4().simple());
                    p.name = state.new_client_name.trim().to_string();
                    state.new_client_name.clear();
                    let profiles = state.profiles.clone();
                    engine.spawn_silent(move |eng| {
                        let _ = eng.db.upsert_profile("client", &p.id, &p.name, &p);
                        if let Ok(mut g) = profiles.write() {
                            g.client_profiles = eng.db.list_profiles("client").unwrap_or_default();
                        }
                    });
                }
            });
        });

        theme::card_frame().show(&mut cols[1], |ui| {
            ui.label(egui::RichText::new("Emulator Profiles Salvos").strong());
            ui.add_space(4.0);
            for p in &emulator_profiles {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(
                            state.draft_config.active_emulator_profile_id == p.id,
                            &p.name,
                        )
                        .clicked()
                    {
                        state.draft_config.active_emulator_profile_id = p.id.clone();
                        state.draft_config.paths.emulator_path = p.root_path.clone();
                    }
                    theme::badge(ui, &p.target_runtime, theme::STATUS_OK);
                });
                ui.label(
                    egui::RichText::new(&p.root_path)
                        .monospace()
                        .size(10.5)
                        .color(theme::TEXT_MUTED),
                );
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.new_emulator_name)
                        .hint_text("Nome do novo Emulator Profile"),
                );
                if ui.button("Salvar Perfil").clicked() && !state.new_emulator_name.trim().is_empty()
                {
                    let mut p = EmulatorProfile::default_gameforge_gs(
                        &state.draft_config.paths.emulator_path,
                    );
                    p.id = format!("emu-{}", uuid::Uuid::new_v4().simple());
                    p.name = state.new_emulator_name.trim().to_string();
                    state.new_emulator_name.clear();
                    let profiles = state.profiles.clone();
                    engine.spawn_silent(move |eng| {
                        let _ = eng.db.upsert_profile("emulator", &p.id, &p.name, &p);
                        if let Ok(mut g) = profiles.write() {
                            g.emulator_profiles =
                                eng.db.list_profiles("emulator").unwrap_or_default();
                        }
                    });
                }
            });
        });
    });

    ui.add_space(10.0);
    theme::card_frame().show(ui, |ui| {
        let ai = &cache.ai_health;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Configuração Gemini AI (Segredo somente via .env)").strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Recarregar .env").clicked() {
                    engine.reload_env_and_refresh_async();
                }
            });
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label("Modelo:");
            ui.text_edit_singleline(&mut state.draft_config.gemini.model);
            ui.label("Timeout (s):");
            ui.add(
                egui::DragValue::new(&mut state.draft_config.gemini.timeout_seconds).range(5..=300),
            );
            ui.label("Teto diário (USD):");
            ui.add(
                egui::DragValue::new(&mut state.draft_config.gemini.max_daily_cost_usd)
                    .speed(0.1)
                    .range(0.0..=100.0),
            );
            ui.checkbox(
                &mut state.draft_config.gemini.cache_enabled,
                "Cache de respostas",
            );
            ui.checkbox(
                &mut state.draft_config.gemini.autonomous_agent_enabled,
                "Agente autônomo no pipeline",
            );
            ui.label("Máx. chamadas/dia:");
            ui.add(
                egui::DragValue::new(&mut state.draft_config.gemini.autonomous_max_daily_calls)
                    .range(0..=50),
            );
        });
        ui.label(
            egui::RichText::new(format!(
                "Arquivo .env: {} ({} variáveis) | Chave ativa: {} | Custo hoje: ${:.4} | Perfis Versão: {} | Compat: {}",
                cache
                    .env_file_loaded
                    .as_deref()
                    .unwrap_or("(nenhum .env encontrado)"),
                cache.env_vars_loaded,
                ai.masked_key,
                ai.daily_cost_usd,
                version_count,
                compat_count
            ))
            .size(11.5)
            .color(theme::TEXT_SECONDARY),
        );
    });

    // Silence unused method warning when reload_profiles_async is useful for future profile deletion
    let _ = SettingsViewState::reload_profiles_async;
}

fn path_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    dir_ok: Option<bool>,
    picker_busy: bool,
) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.add_sized([155.0, 22.0], egui::Label::new(label));
        let edit_w = (ui.available_width() - 180.0).max(160.0);
        ui.add_sized(
            [edit_w, 22.0],
            egui::TextEdit::singleline(value).font(egui::TextStyle::Monospace),
        );
        if ui
            .add_enabled(!picker_busy, egui::Button::new("Selecionar..."))
            .clicked()
        {
            clicked = true;
        }
        if let Some(ok) = dir_ok {
            theme::badge(
                ui,
                if ok { "OK" } else { "AUSENTE" },
                if ok {
                    theme::STATUS_OK
                } else {
                    theme::STATUS_ERR
                },
            );
        }
    });
    clicked
}
