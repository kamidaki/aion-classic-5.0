#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;
mod theme;
mod views;

use clap::Parser;
use eg_engine::PlatformEngine;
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

    #[command(subcommand)]
    command: Option<cli::CliCommand>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavSection {
    Dashboard,
    Settings,
    ClientAnalyzer,
    EmulatorAnalyzer,
    ReverseEngineering,
    CompatibilityDiff,
    ProtocolAnalyzer,
    StaticDataAnalyzer,
    CorrectionCenter,
    EmulatorGenerator,
    AiAssistant,
    BuildCompilation,
    History,
    Logs,
    Documentation,
}

impl NavSection {
    const ALL: [NavSection; 15] = [
        Self::Dashboard,
        Self::Settings,
        Self::ClientAnalyzer,
        Self::EmulatorAnalyzer,
        Self::ReverseEngineering,
        Self::CompatibilityDiff,
        Self::ProtocolAnalyzer,
        Self::StaticDataAnalyzer,
        Self::CorrectionCenter,
        Self::EmulatorGenerator,
        Self::AiAssistant,
        Self::BuildCompilation,
        Self::History,
        Self::Logs,
        Self::Documentation,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Settings => "Configurações",
            Self::ClientAnalyzer => "Client Analyzer",
            Self::EmulatorAnalyzer => "Emulator Analyzer",
            Self::ReverseEngineering => "Reverse Engineering",
            Self::CompatibilityDiff => "Compatibility & Diff",
            Self::ProtocolAnalyzer => "Protocol Analyzer",
            Self::StaticDataAnalyzer => "Static Data Analyzer",
            Self::CorrectionCenter => "Correction Center",
            Self::EmulatorGenerator => "Emulator Generator",
            Self::AiAssistant => "AI Assistant",
            Self::BuildCompilation => "Build & Compilation",
            Self::History => "History",
            Self::Logs => "Logs",
            Self::Documentation => "Documentation",
        }
    }
}

struct AionEmulatorGeneratorApp {
    engine: PlatformEngine,
    active_section: NavSection,
    logo_texture: Option<egui::TextureHandle>,
    settings_state: views::settings::SettingsViewState,
    client_state: views::client_analyzer::ClientAnalyzerViewState,
    emulator_state: views::emulator_analyzer::EmulatorAnalyzerViewState,
    re_state: views::reverse_engineering::ReverseEngineeringViewState,
    diff_state: views::diff_view::DiffViewState,
    protocol_state: views::protocol_view::ProtocolViewState,
    correction_state: views::correction_center::CorrectionCenterState,
    generator_state: views::emulator_generator::EmulatorGeneratorViewState,
    ai_state: views::ai_assistant::AiAssistantViewState,
    build_state: views::build_and_history::BuildViewState,
    doc_state: views::build_and_history::DocViewState,
    log_filter: String,
}

impl AionEmulatorGeneratorApp {
    fn new(cc: &eframe::CreationContext<'_>, engine: PlatformEngine) -> Self {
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

        let settings_state = views::settings::SettingsViewState::load(&engine);
        let generator_state =
            views::emulator_generator::EmulatorGeneratorViewState::from_engine(&engine);
        let build_state = views::build_and_history::BuildViewState::from_engine(&engine);

        Self {
            engine,
            active_section: NavSection::Dashboard,
            logo_texture,
            settings_state,
            client_state: Default::default(),
            emulator_state: Default::default(),
            re_state: Default::default(),
            diff_state: Default::default(),
            protocol_state: Default::default(),
            correction_state: Default::default(),
            generator_state,
            ai_state: Default::default(),
            build_state,
            doc_state: views::build_and_history::DocViewState::default(),
            log_filter: String::new(),
        }
    }

    fn section_badge(&self, sec: NavSection) -> Option<usize> {
        let st = self.engine.state.read().ok()?;
        match sec {
            NavSection::CompatibilityDiff => {
                st.diff_report.as_ref().map(|d| d.total_items).filter(|&n| n > 0)
            }
            NavSection::ProtocolAnalyzer => st
                .protocol_report
                .as_ref()
                .map(|p| p.mismatch_count + p.missing_in_emulator_count)
                .filter(|&n| n > 0),
            NavSection::EmulatorAnalyzer => st
                .emulator_report
                .as_ref()
                .map(|e| e.issues.len())
                .filter(|&n| n > 0),
            NavSection::CorrectionCenter => st.active_proposal.as_ref().map(|_| 1),
            _ => None,
        }
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        let cfg = self.engine.current_config();
        egui::SidePanel::left("sidebar")
            .exact_width(250.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::BG_SIDEBAR)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(ref tex) = self.logo_texture {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(egui::vec2(38.0, 38.0)));
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("AION EMULATOR GENERATOR")
                                .size(13.0)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        );
                        ui.label(
                            egui::RichText::new("LOST ACADEMY GROUP")
                                .size(10.0)
                                .strong()
                                .color(theme::ACCENT_CYAN),
                        );
                    });
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                egui::ScrollArea::vertical()
                    .id_salt("sidebar_nav")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for section in NavSection::ALL {
                            let active = self.active_section == section;
                            let badge_val = self.section_badge(section);
                            let fill = if active {
                                egui::Color32::from_rgba_unmultiplied(34, 211, 238, 30)
                            } else {
                                egui::Color32::TRANSPARENT
                            };
                            let stroke = if active {
                                egui::Stroke::new(1.0, theme::BORDER_ACCENT)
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
                                                .size(12.2)
                                                .color(text_color)
                                                .strong(),
                                        );
                                        if let Some(cnt) = badge_val {
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    theme::badge(
                                                        ui,
                                                        &cnt.to_string(),
                                                        theme::STATUS_WARN,
                                                    );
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
                            ui.add_space(1.5);
                        }
                    });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(4.0);
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgba_unmultiplied(245, 158, 11, 16))
                        .stroke(egui::Stroke::new(
                            1.0,
                            egui::Color32::from_rgba_unmultiplied(245, 158, 11, 60),
                        ))
                        .corner_radius(egui::CornerRadius::same(7))
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            let mode = if cfg.read_only_mode {
                                "Somente Leitura: aprovação obrigatória"
                            } else if cfg.simulation_mode {
                                "Dry-Run ativo: simulação segura"
                            } else {
                                "Escrita Transacional com Backup"
                            };
                            ui.label(egui::RichText::new(mode).size(10.5).color(theme::STATUS_WARN));
                        });
                    ui.add_space(3.0);
                    egui::Frame::new()
                        .fill(theme::BG_CANVAS)
                        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius::same(7))
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Event-Driven UI")
                                        .size(10.5)
                                        .color(theme::STATUS_OK),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new("0% CPU Idle")
                                                .size(10.0)
                                                .monospace()
                                                .color(theme::TEXT_MUTED),
                                        );
                                    },
                                );
                            });
                        });
                });
            });
    }

    fn render_topbar(&mut self, ctx: &egui::Context) {
        // Strictly reads from in-memory RwLock cache — ZERO filesystem, SQLite, or process spawns!
        let cache = self.engine.ui_cache_snapshot();
        let client_ok = cache.client_path_exists;
        let emu_ok = cache.emulator_path_exists;
        let ghidra_ok = cache.ghidra_health.installed;
        let ai_ok = cache.ai_health.configured;

        egui::TopBottomPanel::top("topbar")
            .exact_height(54.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::BG_TOPBAR)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(16, 9)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    theme::status_pill(
                        ui,
                        "Cliente",
                        client_ok,
                        if client_ok { "OK" } else { "AUSENTE" },
                    );
                    theme::status_pill(
                        ui,
                        "Emulador",
                        emu_ok,
                        if emu_ok { "OK" } else { "AUSENTE" },
                    );
                    theme::status_pill(
                        ui,
                        "Ghidra",
                        ghidra_ok,
                        if ghidra_ok { "PRONTO" } else { "PENDENTE" },
                    );
                    theme::status_pill(
                        ui,
                        "Gemini AI",
                        ai_ok,
                        if ai_ok { "ONLINE" } else { "OFFLINE" },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        theme::badge(
                            ui,
                            if self.engine.paths.standalone_mode {
                                "STANDALONE"
                            } else {
                                "DEV WORKSPACE"
                            },
                            theme::ACCENT_SKY,
                        );
                        if ui
                            .small_button(if cache.refreshing {
                                "Atualizando..."
                            } else {
                                "Recarregar .env / Status"
                            })
                            .clicked()
                        {
                            self.engine.reload_env_and_refresh_async();
                        }
                    });
                });
            });
    }

    fn render_task_footer(&mut self, ctx: &egui::Context) {
        let active_list = self.engine.tasks.active_tasks();
        let last_err = self
            .engine
            .state
            .read()
            .ok()
            .and_then(|s| s.last_error.clone());
        if active_list.is_empty() && last_err.is_none() {
            return;
        }
        egui::TopBottomPanel::bottom("task_progress_bar")
            .frame(
                egui::Frame::new()
                    .fill(theme::BG_TOPBAR)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(14, 8)),
            )
            .show(ctx, |ui| {
                if !active_list.is_empty() {
                    for rec in active_list.iter().take(3) {
                        let p = &rec.progress;
                        ui.horizontal(|ui| {
                            theme::badge(ui, &rec.category, theme::ACCENT_CYAN);
                            ui.label(egui::RichText::new(&p.stage).strong().size(12.0));
                            ui.label(
                                egui::RichText::new(&p.message)
                                    .size(11.5)
                                    .color(theme::TEXT_SECONDARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button("Cancelar").clicked() {
                                        self.engine.tasks.cancel_task(&rec.id);
                                    }
                                    ui.monospace(
                                        egui::RichText::new(format!(
                                            "proc={} pend={} err={} warn={} | {} ms",
                                            p.processed,
                                            p.pending(),
                                            p.errors,
                                            p.warnings,
                                            p.elapsed_ms
                                        ))
                                        .size(11.0)
                                        .color(theme::TEXT_MUTED),
                                    );
                                },
                            );
                        });
                        ui.add(egui::ProgressBar::new(p.fraction()).desired_height(6.0));
                    }
                } else if let Some(err) = last_err {
                    ui.horizontal(|ui| {
                        theme::badge(ui, "AVISO", theme::STATUS_ERR);
                        ui.label(egui::RichText::new(err).size(11.5).color(theme::STATUS_ERR));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Fechar").clicked() {
                                if let Ok(mut st) = self.engine.state.write() {
                                    st.last_error = None;
                                }
                            }
                        });
                    });
                }
            });
    }
}

impl eframe::App for AionEmulatorGeneratorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Strictly reactive event drain — ZERO polling loops, ZERO blocking I/O -> 0% CPU in idle!
        let _ = self.engine.tasks.drain_events();

        // Check if an async background action requested navigating to Correction Center
        if let Ok(mut st) = self.engine.state.write() {
            if st.open_correction_center_requested {
                st.open_correction_center_requested = false;
                self.active_section = NavSection::CorrectionCenter;
            }
        }

        self.render_sidebar(ctx);
        self.render_topbar(ctx);
        self.render_task_footer(ctx);

        let mut nav_target: Option<NavSection> = None;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::BG_CANVAS)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| match self.active_section {
                    NavSection::Dashboard => {
                        views::dashboard::render(ui, &self.engine, &mut nav_target)
                    }
                    NavSection::Settings => {
                        views::settings::render(ui, &self.engine, &mut self.settings_state)
                    }
                    NavSection::ClientAnalyzer => {
                        views::client_analyzer::render(ui, &self.engine, &mut self.client_state)
                    }
                    NavSection::EmulatorAnalyzer => {
                        views::emulator_analyzer::render(ui, &self.engine, &mut self.emulator_state)
                    }
                    NavSection::ReverseEngineering => {
                        views::reverse_engineering::render(ui, &self.engine, &mut self.re_state)
                    }
                    NavSection::CompatibilityDiff => views::diff_view::render(
                        ui,
                        &self.engine,
                        &mut self.diff_state,
                        &mut nav_target,
                    ),
                    NavSection::ProtocolAnalyzer => views::protocol_view::render(
                        ui,
                        &self.engine,
                        &mut self.protocol_state,
                        &mut nav_target,
                    ),
                    NavSection::StaticDataAnalyzer => {
                        views::static_data_view::render(ui, &self.engine)
                    }
                    NavSection::CorrectionCenter => views::correction_center::render(
                        ui,
                        &self.engine,
                        &mut self.correction_state,
                    ),
                    NavSection::EmulatorGenerator => views::emulator_generator::render(
                        ui,
                        &self.engine,
                        &mut self.generator_state,
                        &mut nav_target,
                    ),
                    NavSection::AiAssistant => {
                        views::ai_assistant::render(ui, &self.engine, &mut self.ai_state)
                    }
                    NavSection::BuildCompilation => views::build_and_history::render_build(
                        ui,
                        &self.engine,
                        &mut self.build_state,
                    ),
                    NavSection::History => {
                        views::build_and_history::render_history(ui, &self.engine)
                    }
                    NavSection::Logs => views::build_and_history::render_logs(
                        ui,
                        &self.engine,
                        &mut self.log_filter,
                    ),
                    NavSection::Documentation => views::build_and_history::render_documentation(
                        ui,
                        &self.engine,
                        &mut self.doc_state,
                    ),
                });
            });

        if let Some(target) = nav_target {
            self.active_section = target;
        }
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
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Aion Emulator Generator — Lost Academy Group")
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([1100.0, 720.0]);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Aion Emulator Generator - Lost Academy Group",
        native_options,
        Box::new(move |cc| Ok(Box::new(AionEmulatorGeneratorApp::new(cc, engine)))),
    )
    .map_err(|e| anyhow::anyhow!("Erro ao inicializar interface gráfica: {e}"))
}
