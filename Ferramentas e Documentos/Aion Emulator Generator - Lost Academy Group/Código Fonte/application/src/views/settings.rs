use crate::theme;
use eg_core::{
    AppConfig, ClientProfile, CompatibilityProfile, EmulatorProfile, GameVersionProfile,
};
use eg_engine::PlatformEngine;
use std::path::Path;

pub struct SettingsViewState {
    pub draft_config: AppConfig,
    pub client_profiles: Vec<ClientProfile>,
    pub emulator_profiles: Vec<EmulatorProfile>,
    pub version_profiles: Vec<GameVersionProfile>,
    pub compat_profiles: Vec<CompatibilityProfile>,
    pub new_client_name: String,
    pub new_emulator_name: String,
    pub banner: Option<(bool, String)>,
}

impl SettingsViewState {
    pub fn load(engine: &PlatformEngine) -> Self {
        Self {
            draft_config: engine.current_config(),
            client_profiles: engine.db.list_profiles("client").unwrap_or_default(),
            emulator_profiles: engine.db.list_profiles("emulator").unwrap_or_default(),
            version_profiles: engine.db.list_profiles("version").unwrap_or_default(),
            compat_profiles: engine.db.list_profiles("compatibility").unwrap_or_default(),
            new_client_name: String::new(),
            new_emulator_name: String::new(),
            banner: None,
        }
    }

    pub fn reload_profiles(&mut self, engine: &PlatformEngine) {
        self.client_profiles = engine.db.list_profiles("client").unwrap_or_default();
        self.emulator_profiles = engine.db.list_profiles("emulator").unwrap_or_default();
        self.version_profiles = engine.db.list_profiles("version").unwrap_or_default();
        self.compat_profiles = engine.db.list_profiles("compatibility").unwrap_or_default();
    }
}

pub fn render(ui: &mut egui::Ui, engine: &PlatformEngine, state: &mut SettingsViewState) {
    ui.heading("Configurações — Diretórios, Perfis e Parâmetros de Execução");
    ui.add_space(6.0);

    if let Some((ok, ref msg)) = state.banner {
        theme::badge(ui, msg, if ok { theme::STATUS_OK } else { theme::STATUS_ERR });
        ui.add_space(6.0);
    }

    theme::card_frame().show(ui, |ui| {
        ui.label(egui::RichText::new("Diretórios Configuráveis").strong().size(13.5));
        ui.add_space(6.0);
        path_row(ui, "Cliente do Jogo:", &mut state.draft_config.paths.client_path, true);
        path_row(ui, "Raiz do Emulador:", &mut state.draft_config.paths.emulator_path, true);
        path_row(ui, "Saída das Análises:", &mut state.draft_config.paths.analysis_output_path, false);
        path_row(ui, "Saída de Geração:", &mut state.draft_config.paths.generator_output_path, false);
        path_row(ui, "Ferramentas Externas:", &mut state.draft_config.paths.external_tools_path, false);

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut state.draft_config.read_only_mode, "Modo Somente Leitura (bloqueia gravação direta)");
            ui.checkbox(&mut state.draft_config.simulation_mode, "Modo Simulação (Dry-Run por padrão)");
            ui.label("Limite de threads:");
            ui.add(egui::DragValue::new(&mut state.draft_config.max_worker_threads).range(1..=32));
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Salvar Configuração").clicked() {
                match engine.save_config(state.draft_config.clone()) {
                    Ok(()) => state.banner = Some((true, "Configuração persistida no SQLite com sucesso.".into())),
                    Err(e) => state.banner = Some((false, format!("Erro salvando configuração: {e}"))),
                }
            }
            if ui.button("Validar Diretórios").clicked() {
                let c_ok = Path::new(&state.draft_config.paths.client_path).is_dir();
                let e_ok = Path::new(&state.draft_config.paths.emulator_path).is_dir();
                state.banner = Some((
                    c_ok && e_ok,
                    format!(
                        "Cliente: {} | Emulador: {}",
                        if c_ok { "Válido" } else { "Não encontrado" },
                        if e_ok { "Válido" } else { "Não encontrado" }
                    ),
                ));
            }
        });
    });

    ui.add_space(10.0);
    ui.columns(2, |cols| {
        theme::card_frame().show(&mut cols[0], |ui| {
            ui.label(egui::RichText::new("Client Profiles Salvos").strong());
            ui.add_space(4.0);
            for p in &state.client_profiles {
                ui.horizontal(|ui| {
                    if ui.selectable_label(state.draft_config.active_client_profile_id == p.id, &p.name).clicked() {
                        state.draft_config.active_client_profile_id = p.id.clone();
                        state.draft_config.paths.client_path = p.root_path.clone();
                    }
                    theme::badge(ui, &p.detected_version, theme::ACCENT_CYAN);
                });
                ui.label(egui::RichText::new(&p.root_path).monospace().size(10.5).color(theme::TEXT_MUTED));
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut state.new_client_name).hint_text("Nome do novo Client Profile"));
                if ui.button("Salvar Perfil").clicked() && !state.new_client_name.trim().is_empty() {
                    let mut p = ClientProfile::default_gameforge_50(&state.draft_config.paths.client_path);
                    p.id = format!("client-{}", uuid::Uuid::new_v4().simple());
                    p.name = state.new_client_name.trim().to_string();
                    if engine.db.upsert_profile("client", &p.id, &p.name, &p).is_ok() {
                        state.new_client_name.clear();
                        state.reload_profiles(engine);
                    }
                }
            });
        });

        theme::card_frame().show(&mut cols[1], |ui| {
            ui.label(egui::RichText::new("Emulator Profiles Salvos").strong());
            ui.add_space(4.0);
            for p in &state.emulator_profiles {
                ui.horizontal(|ui| {
                    if ui.selectable_label(state.draft_config.active_emulator_profile_id == p.id, &p.name).clicked() {
                        state.draft_config.active_emulator_profile_id = p.id.clone();
                        state.draft_config.paths.emulator_path = p.root_path.clone();
                    }
                    theme::badge(ui, &p.target_runtime, theme::STATUS_OK);
                });
                ui.label(egui::RichText::new(&p.root_path).monospace().size(10.5).color(theme::TEXT_MUTED));
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut state.new_emulator_name).hint_text("Nome do novo Emulator Profile"));
                if ui.button("Salvar Perfil").clicked() && !state.new_emulator_name.trim().is_empty() {
                    let mut p = EmulatorProfile::default_gameforge_gs(&state.draft_config.paths.emulator_path);
                    p.id = format!("emu-{}", uuid::Uuid::new_v4().simple());
                    p.name = state.new_emulator_name.trim().to_string();
                    if engine.db.upsert_profile("emulator", &p.id, &p.name, &p).is_ok() {
                        state.new_emulator_name.clear();
                        state.reload_profiles(engine);
                    }
                }
            });
        });
    });

    ui.add_space(10.0);
    theme::card_frame().show(ui, |ui| {
        let ai = engine.ai_health();
        ui.label(egui::RichText::new("Configuração Gemini AI (Segredo somente via .env)").strong());
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label("Modelo:");
            ui.text_edit_singleline(&mut state.draft_config.gemini.model);
            ui.label("Timeout (s):");
            ui.add(egui::DragValue::new(&mut state.draft_config.gemini.timeout_seconds).range(5..=300));
            ui.label("Teto diário (USD):");
            ui.add(egui::DragValue::new(&mut state.draft_config.gemini.max_daily_cost_usd).speed(0.1).range(0.0..=100.0));
            ui.checkbox(&mut state.draft_config.gemini.cache_enabled, "Cache de respostas");
        });
        ui.label(
            egui::RichText::new(format!(
                "Chave ativa (.env): {} | Custo estimado hoje: ${:.4} | Perfis de Versão: {} | Compatibilidade: {}",
                ai.masked_key,
                ai.daily_cost_usd,
                state.version_profiles.len(),
                state.compat_profiles.len()
            ))
            .size(11.5)
            .color(theme::TEXT_SECONDARY),
        );
    });
}

fn path_row(ui: &mut egui::Ui, label: &str, value: &mut String, must_exist: bool) {
    ui.horizontal(|ui| {
        ui.add_sized([155.0, 22.0], egui::Label::new(label));
        let edit_w = (ui.available_width() - 180.0).max(160.0);
        ui.add_sized(
            [edit_w, 22.0],
            egui::TextEdit::singleline(value).font(egui::TextStyle::Monospace),
        );
        if ui.button("Selecionar...").clicked() {
            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                *value = dir.display().to_string();
            }
        }
        if must_exist {
            let ok = Path::new(value.as_str()).is_dir();
            theme::badge(ui, if ok { "OK" } else { "AUSENTE" }, if ok { theme::STATUS_OK } else { theme::STATUS_ERR });
        }
    });
}
