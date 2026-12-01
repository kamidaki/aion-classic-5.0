use eg_core::{DiagnosticCertainty, Severity};
use egui::{Color32, CornerRadius, Margin, Stroke, Style, Visuals};

// Exact Nano Banana Reference Palette (Lost Academy Group — Dark Obsidian / Slate + Luminous Cyan)
pub const BG_CANVAS: Color32 = Color32::from_rgb(10, 16, 29); // #0A101D
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(13, 20, 36); // #0D1424
pub const BG_TOPBAR: Color32 = Color32::from_rgb(14, 22, 39); // #0E1627
pub const BG_CARD: Color32 = Color32::from_rgb(17, 25, 43); // #11192B
pub const BG_CARD_ALT: Color32 = Color32::from_rgb(22, 33, 55); // #162137
pub const BG_CODE: Color32 = Color32::from_rgb(8, 14, 26); // #080E1A
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(31, 45, 70); // #1F2D46
pub const BORDER_ACCENT: Color32 = Color32::from_rgb(34, 211, 238); // #22D3EE

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249); // #F1F5F9
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(148, 163, 184); // #94A3B8
pub const TEXT_MUTED: Color32 = Color32::from_rgb(100, 116, 139); // #64748B

pub const ACCENT_CYAN: Color32 = Color32::from_rgb(34, 211, 238); // #22D3EE
pub const ACCENT_CYAN_TEXT: Color32 = Color32::from_rgb(5, 19, 30); // #05131E
pub const ACCENT_SKY: Color32 = Color32::from_rgb(56, 189, 248); // #38BDF8
pub const STATUS_OK: Color32 = Color32::from_rgb(16, 185, 129); // #10B981 Emerald
pub const STATUS_WARN: Color32 = Color32::from_rgb(245, 158, 11); // #F59E0B Amber
pub const STATUS_ERR: Color32 = Color32::from_rgb(244, 63, 94); // #F43F5E Rose
pub const STATUS_INFO: Color32 = Color32::from_rgb(129, 140, 248); // #818CF8 Indigo

// High-contrast DIFF line backgrounds matching Nano Banana reference
pub const DIFF_DEL_BG: Color32 = Color32::from_rgb(56, 23, 36); // #381724
pub const DIFF_DEL_TEXT: Color32 = Color32::from_rgb(253, 164, 175); // #FDA4AF
pub const DIFF_ADD_BG: Color32 = Color32::from_rgb(18, 51, 38); // #123326
pub const DIFF_ADD_TEXT: Color32 = Color32::from_rgb(110, 231, 183); // #6EE7B7

pub fn apply_lost_academy_theme(ctx: &egui::Context) {
    let mut style = Style::default();
    let mut visuals = Visuals::dark();

    visuals.panel_fill = BG_CANVAS;
    visuals.window_fill = BG_CARD;
    visuals.extreme_bg_color = BG_CODE;
    visuals.faint_bg_color = BG_CARD_ALT;
    visuals.code_bg_color = BG_CODE;
    visuals.override_text_color = Some(TEXT_PRIMARY);

    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = BG_CARD_ALT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(28, 43, 72);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT_CYAN);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = Color32::from_rgb(14, 116, 144);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT_CYAN);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(34, 211, 238, 42);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT_CYAN);
    visuals.window_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.window_corner_radius = CornerRadius::same(12);

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.window_margin = Margin::same(14);
    ctx.set_style(style);
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(14))
}

pub fn accent_card_frame(accent: Color32) -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.2, accent))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(14))
}

pub fn code_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CODE)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
}

pub fn badge(ui: &mut egui::Ui, label: &str, color: Color32) {
    let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 26);
    let stroke = Stroke::new(
        1.0,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 100),
    );
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(10.8)
                    .strong()
                    .color(color),
            );
        });
}

/// Primary luminous cyan CTA matching the Nano Banana reference (`Aplicar Selecionadas`, `Gerar`, etc.).
pub fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .strong()
                .size(12.2)
                .color(ACCENT_CYAN_TEXT),
        )
        .fill(ACCENT_CYAN)
        .stroke(Stroke::new(1.0, Color32::from_rgb(103, 232, 249)))
        .corner_radius(CornerRadius::same(8)),
    )
}

/// Subtle bordered dark button for secondary actions (`Simular (Dry-Run)`, `Reexecutar`, etc.).
pub fn secondary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .size(12.0)
                .color(TEXT_PRIMARY),
        )
        .fill(BG_CARD_ALT)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8)),
    )
}

/// Crimson-accented button for rollback / cancel / destructive guard actions.
pub fn danger_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .size(12.0)
                .strong()
                .color(DIFF_DEL_TEXT),
        )
        .fill(Color32::from_rgba_unmultiplied(244, 63, 94, 28))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(244, 63, 94, 120)))
        .corner_radius(CornerRadius::same(8)),
    )
}

/// Semantic certainty + severity badge enforcing epistemic clarity across all views.
pub fn certainty_badge(ui: &mut egui::Ui, certainty: DiagnosticCertainty, severity: &Severity) {
    let (label, color) = match certainty {
        DiagnosticCertainty::ConfirmedIncompatible => {
            let sev_pt = match severity {
                Severity::Critical => "CRÍTICA",
                Severity::High => "ALTA",
                Severity::Medium => "MÉDIA",
                Severity::Low => "BAIXA",
                Severity::Informational => "INFO",
            };
            (format!("CONFIRMADO • {sev_pt}"), STATUS_ERR)
        }
        DiagnosticCertainty::Probable => ("PROVÁVEL • REVISAR".to_string(), STATUS_WARN),
        DiagnosticCertainty::UnknownInsufficientEvidence => {
            ("INCONCLUSIVO • SEM EVIDÊNCIA".to_string(), Color32::from_rgb(251, 191, 36))
        }
        DiagnosticCertainty::NotFoundInSource => ("CUSTOM / LEGADO".to_string(), STATUS_INFO),
    };
    badge(ui, &label, color);
}

/// Topbar environment status chip with glowing colored status dot (Nano Banana spec).
pub fn status_dot_chip(ui: &mut egui::Ui, label: &str, value: &str, color: Color32) {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                ui.painter().circle_filled(
                    rect.center(),
                    5.5,
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 45),
                );
                ui.painter().circle_filled(rect.center(), 3.6, color);
                ui.label(egui::RichText::new(format!("{label}:")).size(11.5).color(TEXT_SECONDARY));
                ui.label(
                    egui::RichText::new(value)
                        .size(11.5)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
            });
        });
}

pub fn metric_card(ui: &mut egui::Ui, title: &str, value: &str, subtitle: &str, color: Color32) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(egui::RichText::new(title).size(11.2).color(TEXT_SECONDARY));
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(value)
                .size(22.0)
                .monospace()
                .strong()
                .color(color),
        );
        if !subtitle.is_empty() {
            ui.add_space(2.0);
            ui.label(egui::RichText::new(subtitle).size(10.5).color(TEXT_MUTED));
        }
    });
}
