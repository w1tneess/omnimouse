//! Interactive vector illustration of the Cosmic Byte Sentinel gaming mouse
//! with real-time RGB lighting simulation across all 10 hardware modes and
//! clickable button hitboxes (0=Left, 1=Right, 2=Middle, 3=Forward, 4=Backward, 5=DPI).

use crate::protocol::{LightingConfig, LightingMode};
use crate::theme::{LINE_2, TEXT_1, TEXT_2, TEXT_3};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = (h.rem_euclid(1.0)) * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8]
}

fn scale_rgb(rgb: [u8; 3], factor: f32) -> Color32 {
    let f = factor.clamp(0.0, 1.0);
    Color32::from_rgb(
        (rgb[0] as f32 * f) as u8,
        (rgb[1] as f32 * f) as u8,
        (rgb[2] as f32 * f) as u8,
    )
}

fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

/// Evaluates the simulated RGB color at phase offset `zone` (`0.0..1.0`) for the current frame.
pub fn sample_lighting_color(cfg: &LightingConfig, time_sec: f64, zone: f32) -> Color32 {
    let bright = match cfg.brightness {
        0 => 0.30,
        1 => 0.55,
        2 => 0.78,
        _ => 1.0,
    };
    let speed = match cfg.speed {
        0 => 0.35,
        1 => 0.75,
        _ => 1.35,
    };
    let t = (time_sec * speed as f64) as f32;
    let dir = if cfg.direction == 1 { -1.0 } else { 1.0 };

    match cfg.mode {
        LightingMode::Off => Color32::from_rgb(0x28, 0x2C, 0x32),
        LightingMode::ColorfulStreaming => {
            scale_rgb(hsv_to_rgb(t * 0.25 * dir + zone * 0.65, 0.9, 1.0), bright)
        }
        LightingMode::Breathing => {
            let list = if cfg.breathing_colors.is_empty() {
                &[[0x5D, 0xDE, 0x89]][..]
            } else {
                &cfg.breathing_colors[..]
            };
            let idx = (t * 0.35).floor() as usize % list.len();
            let pulse = (0.5 - 0.5 * (t * std::f32::consts::TAU * 0.35).cos()).max(0.08);
            scale_rgb(list[idx], bright * pulse)
        }
        LightingMode::Steady => scale_rgb(cfg.steady_color, bright),
        LightingMode::Neon => scale_rgb(hsv_to_rgb(t * 0.20, 0.95, 1.0), bright),
        LightingMode::Tail => {
            let head = (t * 0.65).rem_euclid(1.0);
            let dist = (zone - head).rem_euclid(1.0);
            let glow = (1.0 - dist * 1.4).max(0.08);
            scale_rgb(hsv_to_rgb(t * 0.15 + zone * 0.25, 0.85, 1.0), bright * glow)
        }
        LightingMode::ColorfulSteady => {
            let idx = ((zone * cfg.multi_colors.len() as f32) as usize)
                .min(cfg.multi_colors.len() - 1);
            scale_rgb(cfg.multi_colors[idx], bright)
        }
        LightingMode::Flicker => {
            let phase = (t * 1.5).rem_euclid(2.0);
            let rgb = if phase < 1.0 {
                lerp_rgb(cfg.flicker_colors[0], cfg.flicker_colors[1], (phase - 0.7).max(0.0) / 0.3)
            } else {
                lerp_rgb(cfg.flicker_colors[1], cfg.flicker_colors[0], (phase - 1.7).max(0.0) / 0.3)
            };
            scale_rgb(rgb, bright)
        }
        LightingMode::Tailing => {
            let head = (t * 0.85 * dir).rem_euclid(1.0);
            let dist = (zone - head).abs().min(1.0 - (zone - head).abs());
            let glow = (1.0 - dist * 3.0).max(0.10);
            scale_rgb(hsv_to_rgb(head + zone * 0.4, 0.92, 1.0), bright * glow)
        }
        LightingMode::Wave => {
            let wave = 0.5 + 0.5 * ((t * 2.5 + zone * 5.0).sin());
            scale_rgb(hsv_to_rgb(t * 0.18 + zone * 0.5, 0.9, 0.45 + 0.55 * wave), bright)
        }
    }
}

/// Renders the interactive Cosmic Byte Sentinel silhouette.
/// Returns `Some(button_index)` if the user clicked one of the 6 button zones.
pub fn draw_sentinel_mouse(
    ui: &mut egui::Ui,
    size: Vec2,
    lighting: &LightingConfig,
    dpi_color: [u8; 3],
    dpi_value: u16,
    selected_button: Option<usize>,
    highlight_color: Color32,
    interactive: bool,
) -> Option<usize> {
    let time = ui.input(|i| i.time);
    let sense = if interactive {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let painter = ui.painter_at(rect);

    let cx = rect.center().x;
    let cy = rect.center().y - 16.0;
    let scale = (size.x / 235.0).min((size.y - 44.0) / 292.0);
    let p = |dx: f32, dy: f32| Pos2::new(cx + dx * scale, cy + dy * scale);

    // Subtle ambient RGB underglow on canvas
    let led_top = sample_lighting_color(lighting, time, 0.1);
    let led_mid = sample_lighting_color(lighting, time, 0.5);
    let led_bot = sample_lighting_color(lighting, time, 0.85);
    if lighting.mode != LightingMode::Off {
        for (radius, alpha) in [(98.0, 12u8), (74.0, 20u8), (52.0, 26u8)] {
            painter.circle_filled(
                p(0.0, 32.0),
                radius * scale,
                Color32::from_rgba_unmultiplied(led_bot.r(), led_bot.g(), led_bot.b(), alpha),
            );
        }
    }

    // Main ergonomic body silhouette
    let body_rect = Rect::from_center_size(p(0.0, 4.0), Vec2::new(136.0 * scale, 246.0 * scale));
    let body_radius = (62.0 * scale) as u8;
    painter.rect_filled(body_rect, body_radius, Color32::from_rgb(0x16, 0x19, 0x1D));
    painter.rect_stroke(
        body_rect,
        body_radius,
        Stroke::new(2.0 * scale, Color32::from_rgb(0x2F, 0x35, 0x3E)),
        egui::StrokeKind::Middle,
    );

    // Rear lower RGB lightbar arc
    let bar_pts: Vec<Pos2> = (0..=18)
        .map(|i| {
            let t = i as f32 / 18.0;
            let angle = std::f32::consts::PI * (0.14 + 0.72 * t);
            p(angle.cos() * 64.0, 62.0 + angle.sin() * 60.0)
        })
        .collect();
    for seg in 0..bar_pts.len() - 1 {
        let z = seg as f32 / (bar_pts.len() - 1) as f32;
        let col = sample_lighting_color(lighting, time, z);
        painter.line_segment([bar_pts[seg], bar_pts[seg + 1]], Stroke::new(4.2 * scale, col));
    }

    // Split top buttons (Left=0, Right=1)
    let left_rect = Rect::from_min_max(p(-60.0, -110.0), p(-3.5, -16.0));
    let right_rect = Rect::from_min_max(p(3.5, -110.0), p(60.0, -16.0));
    let wheel_rect = Rect::from_center_size(p(0.0, -68.0), Vec2::new(18.0 * scale, 48.0 * scale));
    let dpi_rect = Rect::from_center_size(p(0.0, -24.0), Vec2::new(16.0 * scale, 22.0 * scale));
    let fwd_rect = Rect::from_center_size(p(-70.0, -24.0), Vec2::new(13.0 * scale, 34.0 * scale));
    let back_rect = Rect::from_center_size(p(-70.0, 18.0), Vec2::new(13.0 * scale, 34.0 * scale));

    let btn_rects = [left_rect, right_rect, wheel_rect, fwd_rect, back_rect, dpi_rect];
    let hover_pos = response.hover_pos();
    let mut clicked_btn = None;

    for (idx, r) in btn_rects.iter().enumerate() {
        let hovered = interactive && hover_pos.map_or(false, |hp| r.expand(5.0).contains(hp));
        let selected = selected_button == Some(idx);

        if idx == 0 || idx == 1 {
            let fill = if selected {
                Color32::from_rgba_unmultiplied(highlight_color.r(), highlight_color.g(), highlight_color.b(), 58)
            } else if hovered {
                Color32::from_rgb(0x23, 0x28, 0x30)
            } else {
                Color32::from_rgb(0x1B, 0x1F, 0x25)
            };
            let stroke_col = if selected {
                highlight_color
            } else if hovered {
                Color32::from_rgb(0x4E, 0x57, 0x64)
            } else {
                Color32::from_rgb(0x2B, 0x31, 0x3A)
            };
            let corner = if idx == 0 {
                egui::CornerRadius { nw: (46.0 * scale) as u8, ne: (6.0 * scale) as u8, sw: (8.0 * scale) as u8, se: (4.0 * scale) as u8 }
            } else {
                egui::CornerRadius { nw: (6.0 * scale) as u8, ne: (46.0 * scale) as u8, sw: (4.0 * scale) as u8, se: (8.0 * scale) as u8 }
            };
            painter.rect_filled(*r, corner, fill);
            painter.rect_stroke(*r, corner, Stroke::new(1.5 * scale, stroke_col), egui::StrokeKind::Middle);
        } else if idx == 3 || idx == 4 {
            let fill = if selected {
                highlight_color
            } else if hovered {
                Color32::from_rgb(0x3B, 0x43, 0x4F)
            } else {
                Color32::from_rgb(0x24, 0x29, 0x31)
            };
            painter.rect_filled(*r, 5, fill);
            painter.rect_stroke(*r, 5, Stroke::new(1.0_f32, LINE_2), egui::StrokeKind::Middle);
        }

        if hovered && response.clicked() {
            clicked_btn = Some(idx);
        }
    }

    // Center spine groove
    painter.line_segment(
        [p(0.0, -110.0), p(0.0, -96.0)],
        Stroke::new(2.0 * scale, Color32::from_rgb(0x0B, 0x0C, 0x0E)),
    );
    painter.line_segment(
        [p(-58.0, -12.0), p(58.0, -12.0)],
        Stroke::new(1.2 * scale, Color32::from_rgb(0x26, 0x2B, 0x33)),
    );

    // Scroll wheel with active DPI stage LED color glow
    let dpi_led = Color32::from_rgb(dpi_color[0], dpi_color[1], dpi_color[2]);
    let wheel_selected = selected_button == Some(2);
    painter.rect_filled(wheel_rect.expand(2.5 * scale), 9, Color32::from_rgb(0x0B, 0x0C, 0x0E));
    painter.rect_filled(wheel_rect, 7, Color32::from_rgb(0x23, 0x27, 0x2F));
    painter.rect_stroke(
        wheel_rect,
        7,
        Stroke::new(
            (if wheel_selected { 2.5 } else { 1.6 }) * scale,
            if wheel_selected { highlight_color } else { dpi_led },
        ),
        egui::StrokeKind::Middle,
    );
    // Wheel LED strip ticks
    for row in 0..5 {
        let y = wheel_rect.top() + (8.0 + row as f32 * 8.0) * scale;
        painter.line_segment(
            [Pos2::new(wheel_rect.left() + 4.0 * scale, y), Pos2::new(wheel_rect.right() - 4.0 * scale, y)],
            Stroke::new(1.6 * scale, if row == 2 { dpi_led } else { led_top }),
        );
    }

    // DPI Loop button
    let dpi_selected = selected_button == Some(5);
    painter.rect_filled(
        dpi_rect,
        4,
        if dpi_selected {
            highlight_color
        } else {
            Color32::from_rgb(0x2A, 0x30, 0x38)
        },
    );
    painter.rect_stroke(dpi_rect, 4, Stroke::new(1.0_f32, if dpi_selected { TEXT_1 } else { LINE_2 }), egui::StrokeKind::Middle);

    // Subtle palm honeycomb motif (Sentinel style)
    let dots: [(f32, f32); 12] = [
        (-22.0, 22.0), (0.0, 22.0), (22.0, 22.0),
        (-33.0, 38.0), (-11.0, 38.0), (11.0, 38.0), (33.0, 38.0),
        (-22.0, 54.0), (0.0, 54.0), (22.0, 54.0),
        (-11.0, 70.0), (11.0, 70.0),
    ];
    for (dx, dy) in dots {
        let z = ((dx + 33.0) / 66.0).clamp(0.0, 1.0);
        let c = sample_lighting_color(lighting, time, z);
        let inner = if lighting.mode == LightingMode::Off {
            Color32::from_rgb(0x0E, 0x10, 0x13)
        } else {
            Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 44)
        };
        painter.circle_filled(p(dx, dy), 5.0 * scale, inner);
        painter.circle_stroke(p(dx, dy), 5.0 * scale, Stroke::new(0.8 * scale, Color32::from_rgb(0x24, 0x29, 0x31)));
    }

    // Center palm glowing Sentinel crest ring
    painter.circle_stroke(p(0.0, 56.0), 14.0 * scale, Stroke::new(2.2 * scale, led_mid));
    painter.text(
        p(0.0, 56.0),
        egui::Align2::CENTER_CENTER,
        "S",
        egui::FontId::proportional(13.0 * scale),
        if lighting.mode == LightingMode::Off { TEXT_3 } else { led_mid },
    );

    // Numeric DPI callout below mouse
    painter.text(
        p(0.0, 148.0),
        egui::Align2::CENTER_CENTER,
        format!("{} DPI", dpi_value),
        egui::FontId::monospace(12.5 * scale.max(0.85)),
        TEXT_1,
    );
    painter.text(
        p(0.0, 165.0),
        egui::Align2::CENTER_CENTER,
        "COSMIC BYTE SENTINEL · M019",
        egui::FontId::proportional(9.5 * scale.max(0.85)),
        TEXT_3,
    );

    // Subtle button index badges when interactive (well-separated, zero overlap)
    if interactive {
        let badge_pos = [
            p(-32.0, -64.0),  // 1: Left
            p(34.0, -64.0),   // 2: Right
            p(0.0, -104.0),   // 3: Middle / Scroll Wheel
            p(-92.0, -24.0),  // 4: Forward
            p(-92.0, 18.0),   // 5: Backward
            p(28.0, -24.0),   // 6: DPI Loop
        ];
        for (idx, bp) in badge_pos.iter().enumerate() {
            let sel = selected_button == Some(idx);
            let bg = if sel { highlight_color } else { Color32::from_rgb(0x1E, 0x22, 0x28) };
            let fg = if sel { Color32::from_rgb(0x07, 0x12, 0x0C) } else { TEXT_2 };
            painter.circle_filled(*bp, 8.5 * scale.max(0.85), bg);
            painter.circle_stroke(*bp, 8.5 * scale.max(0.85), Stroke::new(1.0_f32, if sel { highlight_color } else { LINE_2 }));
            painter.text(
                *bp,
                egui::Align2::CENTER_CENTER,
                format!("{}", idx + 1),
                egui::FontId::proportional(10.0 * scale.max(0.85)),
                fg,
            );
        }
    }

    if lighting.mode != LightingMode::Off {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }

    clicked_btn
}
