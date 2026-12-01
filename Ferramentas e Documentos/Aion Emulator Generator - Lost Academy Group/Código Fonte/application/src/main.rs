#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;
mod theme;
mod views;

use clap::Parser;
use eg_core::{PipelineStageId, StageStatus, UiStageGroup};
use eg_engine::PlatformEngine;
use std::path::PathBuf;
use std::sync::Arc;

const BRAND_LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

#[derive(Parser, Debug)]
#[command(
    name = "aion_emulator_generator",
    about = "Aion Emulator Generator - Lost Academy Group"
)]
struct CliArgs {
    /// Executa em modo linha de comando (sem abrir interface gráfica)
    #[arg(long)]
    cli: bool,

    /// Abre a interface gráfica real, aguarda dados do pipeline e captura 13 screenshots PNG reais no diretório indicado
    #[arg(long)]
    capture_screenshots: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<cli::CliCommand>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavSection {
    Dashboard,
    ClientAnalyzer,
    EmulatorAnalyzer,
    ReverseEngineering,
    PacketFlows,
    StaticDataAnalyzer,
    AiAssistant,
    CentralDiff,
    EmulatorGenerator,
    BuildCompilation,
    Settings,
    HistoryAndLogs,
}

impl NavSection {
    const GROUPS: [(&'static str, &'static [NavSection]); 4] = [
        (
            "VISÃO GERAL",
            &[
                Self::Dashboard,
                Self::ClientAnalyzer,
                Self::EmulatorAnalyzer,
            ],
        ),
        (
            "ENGENHARIA",
            &[
                Self::ReverseEngineering,
                Self::PacketFlows,
                Self::StaticDataAnalyzer,
                Self::AiAssistant,
            ],
        ),
        (
            "CORREÇÃO & BUILD",
            &[
                Self::CentralDiff,
                Self::EmulatorGenerator,
                Self::BuildCompilation,
            ],
        ),
        ("SISTEMA", &[Self::Settings, Self::HistoryAndLogs]),
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Dashboard => "Painel & Pipeline",
            Self::ClientAnalyzer => "Análise do Cliente",
            Self::EmulatorAnalyzer => "Análise do Emulador",
            Self::ReverseEngineering => "Ghidra Reversa",
            Self::PacketFlows => "Fluxo de Pacotes",
            Self::StaticDataAnalyzer => "Dados Estáticos & Z",
            Self::AiAssistant => "Agente Gemini AI",
            Self::CentralDiff => "Central de DIFF",
            Self::EmulatorGenerator => "Gerar Emulador 5.0",
            Self::BuildCompilation => "Compilação Maven",
            Self::Settings => "Configurações",
            Self::HistoryAndLogs => "Histórico & Logs",
        }
    }
}

struct ScreenshotShot {
    filename: &'static str,
    section: NavSection,
    layman_mode: bool,
    expand_diff_tech: bool,
    history_tab: views::build_and_history::HistorySubTab,
    static_selection: Option<views::static_data_view::StaticDataSelection>,
}

struct ScreenshotCapturer {
    out_dir: PathBuf,
    shots: Vec<ScreenshotShot>,
    index: usize,
    settle_frames: u8,
    waiting_event: bool,
}

impl ScreenshotCapturer {
    fn new(out_dir: PathBuf) -> Self {
        use views::build_and_history::HistorySubTab;
        use views::static_data_view::StaticDataSelection;
        Self {
            out_dir,
            shots: vec![
                ScreenshotShot {
                    filename: "01_central_diff_acessivel.png",
                    section: NavSection::CentralDiff,
                    layman_mode: true,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: None,
                },
                ScreenshotShot {
                    filename: "02_central_diff_tecnico_fluxo.png",
                    section: NavSection::CentralDiff,
                    layman_mode: false,
                    expand_diff_tech: true,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: None,
                },
                ScreenshotShot {
                    filename: "03_painel_pipeline_progressivo.png",
                    section: NavSection::Dashboard,
                    layman_mode: true,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: None,
                },
                ScreenshotShot {
                    filename: "04_analise_cliente.png",
                    section: NavSection::ClientAnalyzer,
                    layman_mode: true,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: None,
                },
                ScreenshotShot {
                    filename: "05_analise_emulador_ast.png",
                    section: NavSection::EmulatorAnalyzer,
                    layman_mode: false,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: None,
                },
                ScreenshotShot {
                    filename: "06_ghidra_reversa_decompiler.png",
                    section: NavSection::ReverseEngineering,
                    layman_mode: false,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: None,
                },
                ScreenshotShot {
                    filename: "07_fluxo_bidirecional_pacotes.png",
                    section: NavSection::PacketFlows,
                    layman_mode: true,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: None,
                },
                ScreenshotShot {
                    filename: "08_dados_estaticos_30_dominios.png",
                    section: NavSection::StaticDataAnalyzer,
                    layman_mode: true,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: Some(StaticDataSelection::OverviewAndTerrain),
                },
                ScreenshotShot {
                    filename: "08b_dominio_items_diff_atributos.png",
                    section: NavSection::StaticDataAnalyzer,
                    layman_mode: false,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: Some(StaticDataSelection::Domain("items".into())),
                },
                ScreenshotShot {
                    filename: "08c_inspetor_quests_11_abas.png",
                    section: NavSection::StaticDataAnalyzer,
                    layman_mode: false,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: Some(StaticDataSelection::QuestInspector),
                },
                ScreenshotShot {
                    filename: "08d_inspetor_instances_7_abas.png",
                    section: NavSection::StaticDataAnalyzer,
                    layman_mode: false,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: Some(StaticDataSelection::InstanceInspector),
                },
                ScreenshotShot {
                    filename: "08e_grafo_dependencias.png",
                    section: NavSection::StaticDataAnalyzer,
                    layman_mode: false,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: Some(StaticDataSelection::DependencyGraph),
                },
                ScreenshotShot {
                    filename: "09_agente_gemini_ai_staging.png",
                    section: NavSection::AiAssistant,
                    layman_mode: true,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: None,
                },
                ScreenshotShot {
                    filename: "10_gerar_emulador_independente_boot.png",
                    section: NavSection::EmulatorGenerator,
                    layman_mode: true,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: None,
                },
                ScreenshotShot {
                    filename: "11_compilacao_maven_java25.png",
                    section: NavSection::BuildCompilation,
                    layman_mode: false,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: None,
                },
                ScreenshotShot {
                    filename: "12_configuracoes_perfis.png",
                    section: NavSection::Settings,
                    layman_mode: true,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: None,
                },
                ScreenshotShot {
                    filename: "13_historico_e_logs.png",
                    section: NavSection::HistoryAndLogs,
                    layman_mode: true,
                    expand_diff_tech: false,
                    history_tab: HistorySubTab::Sessions,
                    static_selection: None,
                },
            ],
            index: 0,
            settle_frames: 0,
            waiting_event: false,
        }
    }
}

struct AionEmulatorGeneratorApp {
    engine: PlatformEngine,
    active_section: NavSection,
    layman_mode: bool,
    startup_pipeline_triggered: bool,
    logo_texture: Option<egui::TextureHandle>,
    settings_state: views::settings::SettingsViewState,
    client_state: views::client_analyzer::ClientAnalyzerViewState,
    emulator_state: views::emulator_analyzer::EmulatorAnalyzerViewState,
    re_state: views::reverse_engineering::ReverseEngineeringViewState,
    diff_state: views::diff_view::DiffViewState,
    protocol_state: views::protocol_view::ProtocolViewState,
    static_data_state: views::static_data_view::StaticDataViewState,
    generator_state: views::emulator_generator::EmulatorGeneratorViewState,
    ai_state: views::ai_assistant::AiAssistantViewState,
    build_state: views::build_and_history::BuildViewState,
    history_tab: views::build_and_history::HistorySubTab,
    doc_state: views::build_and_history::DocViewState,
    log_filter: String,
    capturer: Option<ScreenshotCapturer>,
}

impl AionEmulatorGeneratorApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        engine: PlatformEngine,
        capture_dir: Option<PathBuf>,
    ) -> Self {
        theme::apply_lost_academy_theme(&cc.egui_ctx);
        let repaint_ctx = cc.egui_ctx.clone();
        engine
            .tasks
            .set_repaint_hook(Arc::new(move || repaint_ctx.request_repaint()));

        let logo_texture = image::load_from_memory(BRAND_LOGO_PNG).ok().map(|img| {
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let color_img = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            cc.egui_ctx
                .load_texture("lost_academy_logo", color_img, egui::TextureOptions::LINEAR)
        });

        let cfg = engine.current_config();
        let settings_state = views::settings::SettingsViewState::load(&engine);
        let generator_state =
            views::emulator_generator::EmulatorGeneratorViewState::from_engine(&engine);
        let build_state = views::build_and_history::BuildViewState::from_engine(&engine);
        let capturer = capture_dir.map(ScreenshotCapturer::new);
        let default_section = if capturer.is_some() {
            NavSection::CentralDiff
        } else {
            NavSection::CentralDiff
        };

        Self {
            engine,
            active_section: default_section,
            layman_mode: cfg.layman_mode_default,
            startup_pipeline_triggered: capturer.is_some(), // When capturing, pipeline was already run synchronously!
            logo_texture,
            settings_state,
            client_state: Default::default(),
            emulator_state: Default::default(),
            re_state: Default::default(),
            diff_state: Default::default(),
            protocol_state: Default::default(),
            static_data_state: Default::default(),
            generator_state,
            ai_state: Default::default(),
            build_state,
            history_tab: Default::default(),
            doc_state: views::build_and_history::DocViewState::default(),
            log_filter: String::new(),
            capturer,
        }
    }

    fn section_badge(&self, sec: NavSection) -> Option<(usize, egui::Color32)> {
        let st = self.engine.state.read().ok()?;
        match sec {
            NavSection::CentralDiff => st
                .diff_report
                .as_ref()
                .map(|d| {
                    let urgent = d.confirmed_count + d.probable_count;
                    if d.confirmed_count > 0 {
                        (urgent, theme::STATUS_ERR)
                    } else {
                        (urgent, theme::STATUS_WARN)
                    }
                })
                .filter(|(n, _)| *n > 0),
            NavSection::AiAssistant => {
                let n = st.staged_ai_proposals.len();
                if n > 0 {
                    Some((n, theme::ACCENT_CYAN))
                } else {
                    None
                }
            }
            NavSection::PacketFlows => st
                .protocol_report
                .as_ref()
                .map(|p| (p.mismatch_count + p.payload_mismatch_count, theme::STATUS_WARN))
                .filter(|(n, _)| *n > 0),
            NavSection::EmulatorAnalyzer => st
                .emulator_report
                .as_ref()
                .map(|e| (e.issues.len(), theme::STATUS_INFO))
                .filter(|(n, _)| *n > 0),
            _ => None,
        }
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        let cfg = self.engine.current_config();
        egui::SidePanel::left("sidebar")
            .exact_width(226.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::BG_SIDEBAR)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(12, 12)),
            )
            .show(ctx, |ui| {
                // Brand Header
                ui.horizontal(|ui| {
                    if let Some(ref tex) = self.logo_texture {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(egui::vec2(36.0, 36.0)));
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(
                            egui::RichText::new("AION EMULATOR")
                                .size(12.2)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        );
                        ui.label(
                            egui::RichText::new("GENERATOR")
                                .size(11.5)
                                .strong()
                                .color(theme::ACCENT_CYAN),
                        );
                        ui.label(
                            egui::RichText::new("LOST ACADEMY GROUP")
                                .size(9.0)
                                .color(theme::TEXT_MUTED),
                        );
                    });
                });

                ui.add_space(10.0);

                // Grouped Navigation matching Nano Banana Reference
                egui::ScrollArea::vertical()
                    .id_salt("sidebar_nav_v2")
                    .auto_shrink([false, false])
                    .max_height(ui.available_height() - 78.0)
                    .show(ui, |ui| {
                        for (group_title, items) in NavSection::GROUPS {
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new(group_title)
                                    .size(9.5)
                                    .strong()
                                    .color(theme::TEXT_MUTED),
                            );
                            ui.add_space(3.0);

                            for &section in items {
                                let active = self.active_section == section;
                                let badge_opt = self.section_badge(section);
                                let fill = if active {
                                    egui::Color32::from_rgba_unmultiplied(34, 211, 238, 28)
                                } else {
                                    egui::Color32::TRANSPARENT
                                };
                                let stroke = if active {
                                    egui::Stroke::new(1.1, theme::BORDER_ACCENT)
                                } else {
                                    egui::Stroke::NONE
                                };
                                let text_color = if active {
                                    egui::Color32::WHITE
                                } else {
                                    theme::TEXT_SECONDARY
                                };

                                let resp = egui::Frame::new()
                                    .fill(fill)
                                    .stroke(stroke)
                                    .corner_radius(egui::CornerRadius::same(7))
                                    .inner_margin(egui::Margin::symmetric(10, 6))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.set_width(ui.available_width());
                                            ui.label(
                                                egui::RichText::new(section.label())
                                                    .size(12.0)
                                                    .color(text_color)
                                                    .strong(),
                                            );
                                            if let Some((cnt, bcol)) = badge_opt {
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        theme::badge(ui, &cnt.to_string(), bcol);
                                                    },
                                                );
                                            }
                                        });
                                    })
                                    .response
                                    .interact(egui::Sense::click());
                                if resp.clicked() {
                                    self.active_section = section;
                                }
                                ui.add_space(2.0);
                            }
                        }
                    });

                // Bottom Emerald Safety Shield (Exact Nano Banana Anchor)
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    let (shield_title, shield_sub, shield_col) = if cfg.read_only_mode {
                        (
                            "Backup & Proteção Ativos",
                            "Modo Somente Leitura (Seguro)",
                            theme::STATUS_OK,
                        )
                    } else {
                        (
                            "Backup Automático & Rollback",
                            "Ativo • Integridade SHA-256",
                            theme::STATUS_OK,
                        )
                    };
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgba_unmultiplied(16, 185, 129, 22))
                        .stroke(egui::Stroke::new(
                            1.0,
                            egui::Color32::from_rgba_unmultiplied(16, 185, 129, 95),
                        ))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(
                                    egui::RichText::new(shield_title)
                                        .size(11.0)
                                        .strong()
                                        .color(shield_col),
                                );
                                ui.label(
                                    egui::RichText::new(shield_sub)
                                        .size(10.0)
                                        .color(theme::TEXT_SECONDARY),
                                );
                            });
                        });
                });
            });
    }

    fn render_topbar(&mut self, ctx: &egui::Context) {
        let cache = self.engine.ui_cache_snapshot();
        egui::TopBottomPanel::top("topbar")
            .exact_height(52.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::BG_TOPBAR)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    theme::status_dot_chip(
                        ui,
                        "Cliente",
                        if cache.client_path_exists { "5.0 EU" } else { "Ausente" },
                        if cache.client_path_exists { theme::STATUS_OK } else { theme::STATUS_ERR },
                    );
                    theme::status_dot_chip(
                        ui,
                        "Emulador",
                        if cache.emulator_path_exists { "Java 25" } else { "Ausente" },
                        if cache.emulator_path_exists { theme::STATUS_OK } else { theme::STATUS_ERR },
                    );
                    theme::status_dot_chip(
                        ui,
                        "Ghidra",
                        if cache.ghidra_health.installed { "Pronto" } else { "Pendente" },
                        if cache.ghidra_health.installed { theme::STATUS_OK } else { theme::STATUS_WARN },
                    );
                    theme::status_dot_chip(
                        ui,
                        "Gemini AI",
                        if cache.ai_health.configured { "Online" } else { "Offline" },
                        if cache.ai_health.configured { theme::ACCENT_CYAN } else { theme::STATUS_WARN },
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button(if cache.refreshing { "↻ ..." } else { "↻ Atualizar" })
                            .on_hover_text("Recarregar .env e status do ambiente")
                            .clicked()
                        {
                            self.engine.reload_env_and_refresh_async();
                        }

                        // Segmented [Modo Acessível | Técnico] Pill Toggle (Exact Nano Banana spec!)
                        egui::Frame::new()
                            .fill(theme::BG_CANVAS)
                            .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                            .corner_radius(egui::CornerRadius::same(16))
                            .inner_margin(egui::Margin::symmetric(3, 2))
                            .show(ui, |ui| {
                                ui.with_layout(
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.spacing_mut().item_spacing.x = 2.0;
                                        if mode_pill_btn(ui, "Modo Acessível", self.layman_mode) {
                                            self.layman_mode = true;
                                        }
                                        if mode_pill_btn(ui, "Técnico", !self.layman_mode) {
                                            self.layman_mode = false;
                                        }
                                    },
                                );
                            });
                    });
                });
            });
    }

    fn render_progressive_pipeline_bar(&mut self, ctx: &egui::Context) {
        let pipe = self.engine.pipeline_snapshot();
        egui::TopBottomPanel::top("pipeline_stepper_bar")
            .frame(
                egui::Frame::new()
                    .fill(theme::BG_CANVAS)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Análise Progressiva Automática")
                            .size(12.5)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.label(
                        egui::RichText::new(format!("— {}", pipe.overall_summary))
                            .size(11.5)
                            .color(theme::TEXT_SECONDARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if pipe.running {
                            if pipe.paused {
                                if ui.small_button("▶ Retomar").clicked() {
                                    self.engine.resume_pipeline();
                                }
                            } else if ui.small_button("⏸ Pausar").clicked() {
                                self.engine.pause_pipeline();
                            }
                            if ui.small_button("✕ Cancelar").clicked() {
                                self.engine.cancel_pipeline();
                            }
                        } else if ui.small_button("↻ Reanalisar").clicked() {
                            self.engine.start_progressive_pipeline(true);
                        }
                    });
                });

                ui.add_space(6.0);

                // 6 Horizontal Pill Cards matching UiStageGroup::ALL & Nano Banana Reference
                ui.columns(6, |cols| {
                    for (idx, group) in UiStageGroup::ALL.iter().enumerate() {
                        let matching: Vec<_> = pipe
                            .stages
                            .iter()
                            .filter(|s| s.stage.ui_group() == *group)
                            .collect();
                        let agg_status = aggregate_group_status(&matching);
                        let (col, fill) = match agg_status {
                            StageStatus::Completed | StageStatus::CachedReused => (
                                theme::STATUS_OK,
                                egui::Color32::from_rgba_unmultiplied(16, 185, 129, 20),
                            ),
                            StageStatus::Running => (
                                theme::ACCENT_CYAN,
                                egui::Color32::from_rgba_unmultiplied(34, 211, 238, 28),
                            ),
                            StageStatus::Degraded => (
                                theme::STATUS_WARN,
                                egui::Color32::from_rgba_unmultiplied(245, 158, 11, 22),
                            ),
                            StageStatus::Failed => (
                                theme::STATUS_ERR,
                                egui::Color32::from_rgba_unmultiplied(244, 63, 94, 24),
                            ),
                            _ => (theme::TEXT_MUTED, theme::BG_CARD),
                        };

                        let detail_line = matching
                            .iter()
                            .find(|s| s.status == StageStatus::Running)
                            .or_else(|| matching.last())
                            .map(|s| {
                                if s.status == StageStatus::Running && s.total > 0 {
                                    format!("{}/{} • {}", s.processed, s.total, truncate_chars(&s.current_item, 18))
                                } else if s.status == StageStatus::CachedReused {
                                    "Cache SHA-256".to_string()
                                } else {
                                    truncate_chars(&s.summary, 24)
                                }
                            })
                            .unwrap_or_default();

                        let resp = egui::Frame::new()
                            .fill(fill)
                            .stroke(egui::Stroke::new(
                                if agg_status == StageStatus::Running { 1.4 } else { 1.0 },
                                col,
                            ))
                            .corner_radius(egui::CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(8, 6))
                            .show(&mut cols[idx], |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    // Crisp vector status icon (zero missing Unicode font glyphs!)
                                    let (icon_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(12.0, 12.0),
                                        egui::Sense::hover(),
                                    );
                                    let p = ui.painter();
                                    match agg_status {
                                        StageStatus::Completed | StageStatus::CachedReused => {
                                            let c = icon_rect.center();
                                            let p1 = egui::pos2(c.x - 4.0, c.y + 0.2);
                                            let p2 = egui::pos2(c.x - 1.2, c.y + 3.2);
                                            let p3 = egui::pos2(c.x + 4.2, c.y - 3.2);
                                            p.line_segment([p1, p2], egui::Stroke::new(1.8, col));
                                            p.line_segment([p2, p3], egui::Stroke::new(1.8, col));
                                        }
                                        StageStatus::Running => {
                                            p.circle_filled(icon_rect.center(), 4.2, col);
                                        }
                                        StageStatus::Degraded => {
                                            ui.painter().text(
                                                icon_rect.center(),
                                                egui::Align2::CENTER_CENTER,
                                                "!",
                                                egui::FontId::proportional(12.0),
                                                col,
                                            );
                                        }
                                        StageStatus::Failed => {
                                            let r = icon_rect.shrink(2.5);
                                            p.line_segment([r.left_top(), r.right_bottom()], egui::Stroke::new(1.7, col));
                                            p.line_segment([r.right_top(), r.left_bottom()], egui::Stroke::new(1.7, col));
                                        }
                                        _ => {
                                            p.circle_stroke(icon_rect.center(), 3.8, egui::Stroke::new(1.3, col));
                                        }
                                    }
                                    ui.label(
                                        egui::RichText::new(group.pill_title())
                                            .size(11.5)
                                            .strong()
                                            .color(theme::TEXT_PRIMARY),
                                    );
                                });
                                ui.label(
                                    egui::RichText::new(detail_line)
                                        .size(9.8)
                                        .color(theme::TEXT_SECONDARY),
                                );
                            })
                            .response
                            .interact(egui::Sense::click());

                        if resp.clicked() {
                            self.active_section = match group {
                                UiStageGroup::Client => NavSection::ClientAnalyzer,
                                UiStageGroup::Emulator => NavSection::EmulatorAnalyzer,
                                UiStageGroup::Ghidra => NavSection::ReverseEngineering,
                                UiStageGroup::PacketFlows => NavSection::PacketFlows,
                                UiStageGroup::GeminiAi => NavSection::AiAssistant,
                                UiStageGroup::DiffsReady => NavSection::CentralDiff,
                            };
                        }
                    }
                });
            });
    }

    fn render_footer(&mut self, ctx: &egui::Context) {
        let active_tasks = self.engine.tasks.active_tasks();
        let last_err = self
            .engine
            .state
            .read()
            .ok()
            .and_then(|s| s.last_error.clone());

        egui::TopBottomPanel::bottom("status_footer_v2")
            .frame(
                egui::Frame::new()
                    .fill(theme::BG_TOPBAR)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(16, 6)),
            )
            .show(ctx, |ui| {
                if let Some(rec) = active_tasks.first() {
                    let p = &rec.progress;
                    ui.horizontal(|ui| {
                        theme::badge(ui, &rec.category, theme::ACCENT_CYAN);
                        ui.label(egui::RichText::new(&p.stage).strong().size(11.2));
                        ui.label(
                            egui::RichText::new(&p.message)
                                .size(11.0)
                                .color(theme::TEXT_SECONDARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Cancelar").clicked() {
                                self.engine.tasks.cancel_task(&rec.id);
                            }
                            ui.monospace(
                                egui::RichText::new(format!("{}/{} | {}ms", p.processed, p.total, p.elapsed_ms))
                                    .size(10.5)
                                    .color(theme::TEXT_MUTED),
                            );
                        });
                    });
                } else if let Some(err) = last_err {
                    ui.horizontal(|ui| {
                        theme::badge(ui, "AVISO", theme::STATUS_ERR);
                        ui.label(egui::RichText::new(err).size(11.0).color(theme::STATUS_ERR));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Fechar").clicked() {
                                if let Ok(mut st) = self.engine.state.write() {
                                    st.last_error = None;
                                }
                            }
                        });
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "Execução 100% em segundo plano (0 janelas CMD) • Cache SHA-256 SQLite WAL ativo • Modo: {}",
                                if self.layman_mode { "Acessível" } else { "Técnico" }
                            ))
                            .size(10.8)
                            .color(theme::TEXT_MUTED),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(if self.engine.paths.standalone_mode {
                                    "STANDALONE • 0% CPU Idle"
                                } else {
                                    "DEV WORKSPACE • 0% CPU Idle"
                                })
                                .size(10.5)
                                .monospace()
                                .color(theme::STATUS_OK),
                            );
                        });
                    });
                }
            });
    }

    fn tick_screenshot_capturer(&mut self, ctx: &egui::Context) {
        let Some(ref mut cap) = self.capturer else {
            return;
        };

        // Check for incoming Screenshot event from egui viewport
        let mut received_img: Option<Arc<egui::ColorImage>> = None;
        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Screenshot { image, .. } = ev {
                    received_img = Some(image.clone());
                }
            }
        });

        if let Some(img) = received_img {
            if let Some(shot) = cap.shots.get(cap.index) {
                let _ = std::fs::create_dir_all(&cap.out_dir);
                let out_path = cap.out_dir.join(shot.filename);
                let rgba: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
                let _ = image::save_buffer(
                    &out_path,
                    &rgba,
                    img.size[0] as u32,
                    img.size[1] as u32,
                    image::ColorType::Rgba8,
                );
            }
            cap.index += 1;
            cap.settle_frames = 0;
            cap.waiting_event = false;
        }

        if cap.index >= cap.shots.len() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        // Configure UI state for the current target shot
        let shot = &cap.shots[cap.index];
        self.active_section = shot.section;
        self.layman_mode = shot.layman_mode;
        self.diff_state.show_technical_drawer = shot.expand_diff_tech;
        self.history_tab = shot.history_tab;
        if let Some(ref sel) = shot.static_selection {
            self.static_data_state.selection = sel.clone();
        }

        if !cap.waiting_event {
            cap.settle_frames += 1;
            ctx.request_repaint();
            if cap.settle_frames >= 4 {
                cap.waiting_event = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
        } else {
            ctx.request_repaint();
        }
    }
}

impl eframe::App for AionEmulatorGeneratorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = self.engine.tasks.drain_events();

        // Trigger Automatic Progressive Startup Pipeline on first frame when enabled
        if !self.startup_pipeline_triggered {
            self.startup_pipeline_triggered = true;
            if self.engine.current_config().auto_run_pipeline_on_startup {
                self.engine.start_progressive_pipeline(false);
            }
        }

        // Handle screenshot automation cleanly when --capture-screenshots is passed
        self.tick_screenshot_capturer(ctx);

        if let Ok(mut st) = self.engine.state.write() {
            if st.open_correction_center_requested {
                st.open_correction_center_requested = false;
                self.active_section = NavSection::CentralDiff;
            }
        }

        self.render_sidebar(ctx);
        self.render_topbar(ctx);
        self.render_progressive_pipeline_bar(ctx);
        self.render_footer(ctx);

        let mut nav_target: Option<NavSection> = None;
        let layman = self.layman_mode;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::BG_CANVAS)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("main_center_scroll")
                    .show(ui, |ui| match self.active_section {
                        NavSection::Dashboard => {
                            views::dashboard::render(ui, &self.engine, layman, &mut nav_target)
                        }
                        NavSection::ClientAnalyzer => views::client_analyzer::render(
                            ui,
                            &self.engine,
                            &mut self.client_state,
                        ),
                        NavSection::EmulatorAnalyzer => views::emulator_analyzer::render(
                            ui,
                            &self.engine,
                            &mut self.emulator_state,
                            layman,
                        ),
                        NavSection::ReverseEngineering => views::reverse_engineering::render(
                            ui,
                            &self.engine,
                            &mut self.re_state,
                            layman,
                        ),
                        NavSection::PacketFlows => views::protocol_view::render(
                            ui,
                            &self.engine,
                            &mut self.protocol_state,
                            layman,
                            &mut nav_target,
                        ),
                        NavSection::StaticDataAnalyzer => views::static_data_view::render(
                            ui,
                            &self.engine,
                            &mut self.static_data_state,
                            layman,
                        ),
                        NavSection::AiAssistant => views::ai_assistant::render(
                            ui,
                            &self.engine,
                            &mut self.ai_state,
                            layman,
                            &mut nav_target,
                        ),
                        NavSection::CentralDiff => views::diff_view::render(
                            ui,
                            &self.engine,
                            &mut self.diff_state,
                            layman,
                            &mut nav_target,
                        ),
                        NavSection::EmulatorGenerator => views::emulator_generator::render(
                            ui,
                            &self.engine,
                            &mut self.generator_state,
                            layman,
                            &mut nav_target,
                        ),
                        NavSection::BuildCompilation => views::build_and_history::render_build(
                            ui,
                            &self.engine,
                            &mut self.build_state,
                        ),
                        NavSection::Settings => {
                            views::settings::render(ui, &self.engine, &mut self.settings_state)
                        }
                        NavSection::HistoryAndLogs => {
                            views::build_and_history::render_history_and_logs(
                                ui,
                                &self.engine,
                                &mut self.history_tab,
                                &mut self.log_filter,
                                &mut self.doc_state,
                            )
                        }
                    });
            });

        if let Some(target) = nav_target {
            self.active_section = target;
        }
    }
}

fn mode_pill_btn(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let fill = if active {
        theme::ACCENT_CYAN
    } else {
        egui::Color32::TRANSPARENT
    };
    let txt_col = if active {
        theme::ACCENT_CYAN_TEXT
    } else {
        theme::TEXT_SECONDARY
    };
    ui.add(
        egui::Button::new(egui::RichText::new(label).size(11.2).strong().color(txt_col))
            .fill(fill)
            .stroke(egui::Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(13)),
    )
    .clicked()
}

fn aggregate_group_status(stages: &[&eg_core::PipelineStageState]) -> StageStatus {
    if stages.iter().any(|s| s.status == StageStatus::Failed) {
        return StageStatus::Failed;
    }
    if stages.iter().any(|s| s.status == StageStatus::Running) {
        return StageStatus::Running;
    }
    if stages.iter().any(|s| s.status == StageStatus::Paused) {
        return StageStatus::Paused;
    }
    if stages.iter().any(|s| s.status == StageStatus::Degraded) {
        return StageStatus::Degraded;
    }
    if !stages.is_empty() && stages.iter().all(|s| s.status == StageStatus::CachedReused) {
        return StageStatus::CachedReused;
    }
    if !stages.is_empty() && stages.iter().all(|s| s.status.is_done()) {
        return StageStatus::Completed;
    }
    StageStatus::Pending
}

fn truncate_chars(s: &str, max_c: usize) -> String {
    if s.chars().count() <= max_c {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_c.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(BRAND_LOGO_PNG).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}

#[cfg(target_os = "windows")]
fn attach_parent_console_for_cli() {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() -> anyhow::Result<()> {
    let cli = CliArgs::parse();
    if cli.cli || cli.command.is_some() {
        #[cfg(target_os = "windows")]
        attach_parent_console_for_cli();
        return cli::run_cli(cli.command.unwrap_or(cli::CliCommand::Doctor));
    }

    let engine = PlatformEngine::bootstrap()?;
    if cli.capture_screenshots.is_some() {
        // Populate real workspace data via the progressive pipeline before opening the GUI capture pass!
        let _ = engine.run_progressive_pipeline_sync(false);
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Aion Emulator Generator — Lost Academy Group")
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([1160.0, 740.0]);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let capture_dir = cli.capture_screenshots;
    let _ = PipelineStageId::ClientDiscovery;
    eframe::run_native(
        "Aion Emulator Generator - Lost Academy Group",
        native_options,
        Box::new(move |cc| Ok(Box::new(AionEmulatorGeneratorApp::new(cc, engine, capture_dir)))),
    )
    .map_err(|e| anyhow::anyhow!("Erro ao inicializar interface gráfica: {e}"))
}
