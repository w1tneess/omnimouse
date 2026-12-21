//! OpenMouse Desktop-inspired design tokens and egui theme helpers.
//! Ground `#0c0d0f`, Sidebar `#08090a`, Panel `#141618`, Floating `#1b1e21`,
//! Hairline edges, calm tabular hardware control aesthetic.

use crate::profile::AccentTheme;
use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke, Vec2};

pub const INK_0: Color32 = Color32::from_rgb(0x08, 0x09, 0x0A); // Sidebar
pub const INK_1: Color32 = Color32::from_rgb(0x0C, 0x0D, 0x0F); // Ground
pub const SOLID_1: Color32 = Color32::from_rgb(0x13, 0x15, 0x18); // Panel
pub const SOLID_2: Color32 = Color32::from_rgb(0x1B, 0x1E, 0x22); // Elevated
pub const WELL: Color32 = Color32::from_rgb(0x0A, 0x0B, 0x0D); // Inset control well

pub const TEXT_1: Color32 = Color32::from_rgb(0xEE, 0xF0, 0xF2);
pub const TEXT_2: Color32 = Color32::from_rgb(0xAA, 0xB0, 0xB7);
pub const TEXT_3: Color32 = Color32::from_rgb(0x7F, 0x85, 0x8D);
pub const TEXT_4: Color32 = Color32::from_rgb(0x56, 0x5B, 0x63);

pub const LINE_1: Color32 = Color32::from_rgba_premultiplied(214, 228, 240, 18);
pub const LINE_2: Color32 = Color32::from_rgba_premultiplied(214, 228, 240, 30);
pub const LINE_3: Color32 = Color32::from_rgba_premultiplied(214, 228, 240, 48);

pub const OK: Color32 = Color32::from_rgb(0x5D, 0xDE, 0x89);
pub const WARN: Color32 = Color32::from_rgb(0xF2, 0xB8, 0x4B);
pub const BAD: Color32 = Color32::from_rgb(0xFF, 0x6B, 0x6B);
pub const INFO: Color32 = Color32::from_rgb(0x67, 0xD8, 0xFF);

pub fn accent_color(theme: AccentTheme) -> Color32 {
    let [r, g, b] = theme.rgb();
    Color32::from_rgb(r, g, b)
}

pub fn accent_soft(theme: AccentTheme) -> Color32 {
    let [r, g, b] = theme.rgb();
    Color32::from_rgba_unmultiplied(r, g, b, 34)
}

pub fn accent_line(theme: AccentTheme) -> Color32 {
    let [r, g, b] = theme.rgb();
    Color32::from_rgba_unmultiplied(r, g, b, 118)
}

pub fn on_accent(theme: AccentTheme) -> Color32 {
    let [r, g, b] = theme.rgb();
    let lum = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32;
    if lum > 150.0 {
        Color32::from_rgb(0x07, 0x12, 0x0C)
    } else {
        TEXT_1
    }
}

pub fn apply_theme(ctx: &egui::Context, theme: AccentTheme) {
    let acc = accent_color(theme);
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = INK_1;
    visuals.window_fill = SOLID_2;
    visuals.faint_bg_color = SOLID_1;
    visuals.extreme_bg_color = WELL;
    visuals.code_bg_color = WELL;
    visuals.override_text_color = Some(TEXT_1);

    visuals.selection.bg_fill = accent_soft(theme);
    visuals.selection.stroke = Stroke::new(1.0_f32, acc);

    visuals.widgets.noninteractive.bg_fill = SOLID_1;
    visuals.widgets.noninteractive.weak_bg_fill = SOLID_1;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE_1);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_2);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = SOLID_2;
    visuals.widgets.inactive.weak_bg_fill = SOLID_2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, LINE_2);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_1);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x23, 0x27, 0x2C);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x23, 0x27, 0x2C);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, LINE_3);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_1);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = acc;
    visuals.widgets.active.weak_bg_fill = acc;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, acc);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, on_accent(theme));
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.window_stroke = Stroke::new(1.0_f32, LINE_2);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.slider_width = 180.0;
    style.spacing.combo_height = 240.0;
    ctx.set_style(style);
}

pub fn panel_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(SOLID_1)
        .stroke(Stroke::new(1.0_f32, LINE_1))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(16))
}

pub fn panel_frame_lit(theme: AccentTheme) -> egui::Frame {
    egui::Frame::NONE
        .fill(SOLID_1)
        .stroke(Stroke::new(1.0_f32, accent_line(theme)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(16))
}

pub fn well_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(WELL)
        .stroke(Stroke::new(1.0_f32, LINE_1))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
}

pub fn pill_badge(ui: &mut egui::Ui, label: &str, fg: Color32, bg: Color32, border: Color32) {
    egui::Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(label).size(11.0).strong().color(fg));
        });
}

pub fn section_heading(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.label(egui::RichText::new(title).size(15.0).strong().color(TEXT_1));
    if !subtitle.is_empty() {
        ui.add_space(1.0);
        ui.label(egui::RichText::new(subtitle).size(12.0).color(TEXT_3));
    }
    ui.add_space(6.0);
}

pub fn figure_card(ui: &mut egui::Ui, label: &str, value: &str, unit: &str, meta: &str, accent: Color32) {
    egui::Frame::NONE
        .fill(WELL)
        .stroke(Stroke::new(1.0_f32, LINE_1))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(egui::RichText::new(label).size(10.5).color(TEXT_3));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.label(
                        egui::RichText::new(value)
                            .size(20.0)
                            .monospace()
                            .strong()
                            .color(accent),
                    );
                    if !unit.is_empty() {
                        ui.label(egui::RichText::new(unit).size(11.5).color(TEXT_2));
                    }
                });
                if !meta.is_empty() {
                    ui.label(egui::RichText::new(meta).size(10.5).color(TEXT_4));
                }
            });
        });
}
