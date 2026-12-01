use egui::{Color32, CornerRadius, Margin, Stroke, Style, Visuals};

// Authentic Lost Academy / Publicador dark slate palette
pub const BG_CANVAS: Color32 = Color32::from_rgb(10, 15, 26); // #0A0F1A
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(13, 19, 31); // #0D131F
pub const BG_TOPBAR: Color32 = Color32::from_rgb(15, 22, 36); // #0F1624
pub const BG_CARD: Color32 = Color32::from_rgb(17, 25, 39); // #111927
pub const BG_CARD_ALT: Color32 = Color32::from_rgb(22, 31, 49); // #161F31
pub const BG_CODE: Color32 = Color32::from_rgb(8, 11, 18); // #080B12
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(30, 41, 59); // #1E293B
pub const BORDER_ACCENT: Color32 = Color32::from_rgb(34, 211, 238); // #22D3EE

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249); // slate-100
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(148, 163, 184); // slate-400
pub const TEXT_MUTED: Color32 = Color32::from_rgb(100, 116, 139); // slate-500

pub const ACCENT_CYAN: Color32 = Color32::from_rgb(34, 211, 238); // #22D3EE
pub const ACCENT_SKY: Color32 = Color32::from_rgb(56, 189, 248); // #38BDF8
pub const STATUS_OK: Color32 = Color32::from_rgb(52, 211, 153); // #34D399
pub const STATUS_WARN: Color32 = Color32::from_rgb(245, 158, 11); // #F59E0B
pub const STATUS_ERR: Color32 = Color32::from_rgb(244, 63, 94); // #F43F5E
pub const STATUS_INFO: Color32 = Color32::from_rgb(129, 140, 248); // #818CF8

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

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(30, 41, 64);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT_SKY);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = Color32::from_rgb(14, 116, 144);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT_CYAN);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(34, 211, 238, 45);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT_CYAN);
    visuals.window_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.window_corner_radius = CornerRadius::same(12);

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    ctx.set_style(style);
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(14))
}

pub fn badge(ui: &mut egui::Ui, label: &str, color: Color32) {
    let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28);
    let stroke = Stroke::new(
        1.0,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 95),
    );
    egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(11.0)
                    .strong()
                    .color(color),
            );
        });
}

pub fn status_pill(ui: &mut egui::Ui, label: &str, ok: bool, value: &str) {
    let color = if ok { STATUS_OK } else { STATUS_WARN };
    egui::Frame::new()
        .fill(BG_CANVAS)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                ui.painter().circle_filled(rect.center(), 4.0, color);
                ui.label(egui::RichText::new(label).size(11.5).color(TEXT_SECONDARY));
                ui.label(
                    egui::RichText::new(format!("[{value}]"))
                        .size(11.0)
                        .monospace()
                        .strong()
                        .color(color),
                );
            });
        });
}
