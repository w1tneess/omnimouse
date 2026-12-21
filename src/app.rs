use crate::hid_win::{HidBridge, HidCommand, HidEvent, LinkMode};
use crate::mouse_art::{draw_sentinel_mouse, sample_lighting_color};
use crate::profile::{
    import_all_official_profiles, load_state, official_sentinel_config_dir, save_state,
    AccentTheme, AppState, MouseProfile,
};
use crate::protocol::{
    action_catalog, build_macro_action_code, common_hid_keys, common_mod_codes, common_mouse_codes,
    dpi_to_wire_code, macro_event_label, nearest_dpi, BRIGHTNESS_LABELS, BUTTON_LABELS,
    LightingMode, MacroDef, MacroEvent, MacroKind, MACRO_MAX_EVENTS, MACRO_MAX_SLOTS,
    PMW3325_DPI_LADDER, POLLING_RATES, SLEEP_MAX_MINUTES, SLEEP_MIN_MINUTES, SPEED_LABELS,
};
use crate::theme::{
    accent_color, accent_line, accent_soft, apply_theme, figure_card, on_accent, panel_frame,
    panel_frame_lit, pill_badge, section_heading, well_frame, BAD, INFO, INK_0, LINE_1, LINE_2,
    OK, SOLID_1, SOLID_2, TEXT_1, TEXT_2, TEXT_3, TEXT_4, WARN, WELL,
};
use crate::win_mouse::{apply_system_mouse, read_system_mouse, WinMouseSettings};
use eframe::egui::{self, Color32, CornerRadius, Margin, Pos2, Rect, Sense, Stroke, Vec2};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavPage {
    Overview,
    Dpi,
    Lighting,
    Performance,
    Buttons,
    Macros,
    WindowsAndHid,
}

impl NavPage {
    const ALL: [(NavPage, &'static str); 7] = [
        (NavPage::Overview, "Overview"),
        (NavPage::Dpi, "DPI Stages"),
        (NavPage::Lighting, "LED Lighting"),
        (NavPage::Performance, "Performance"),
        (NavPage::Buttons, "Buttons"),
        (NavPage::Macros, "Macros"),
        (NavPage::WindowsAndHid, "Windows & HID"),
    ];

    fn draw_icon(self, painter: &egui::Painter, rect: Rect, color: Color32) {
        let c = rect.center();
        let s = 5.5_f32;
        let st = Stroke::new(1.4_f32, color);
        match self {
            NavPage::Overview => {
                painter.rect_stroke(Rect::from_center_size(c + Vec2::new(-3.2, -3.2), Vec2::splat(4.6)), 1, st, egui::StrokeKind::Middle);
                painter.rect_stroke(Rect::from_center_size(c + Vec2::new(3.2, -3.2), Vec2::splat(4.6)), 1, st, egui::StrokeKind::Middle);
                painter.rect_stroke(Rect::from_center_size(c + Vec2::new(-3.2, 3.2), Vec2::splat(4.6)), 1, st, egui::StrokeKind::Middle);
                painter.rect_stroke(Rect::from_center_size(c + Vec2::new(3.2, 3.2), Vec2::splat(4.6)), 1, st, egui::StrokeKind::Middle);
            }
            NavPage::Dpi => {
                painter.circle_stroke(c, s, st);
                painter.circle_filled(c, 2.0, color);
            }
            NavPage::Lighting => {
                painter.circle_stroke(c, 3.6, st);
                for a in 0..4 {
                    let ang = a as f32 * std::f32::consts::FRAC_PI_2;
                    let dir = Vec2::new(ang.cos(), ang.sin());
                    painter.line_segment([c + dir * 5.0, c + dir * 6.8], st);
                }
            }
            NavPage::Performance => {
                let pts = [
                    c + Vec2::new(-6.0, 3.5),
                    c + Vec2::new(-2.0, 3.5),
                    c + Vec2::new(0.0, -4.5),
                    c + Vec2::new(2.5, 2.5),
                    c + Vec2::new(6.0, -1.0),
                ];
                for pair in pts.windows(2) {
                    painter.line_segment([pair[0], pair[1]], st);
                }
            }
            NavPage::Buttons => {
                let body = Rect::from_center_size(c, Vec2::new(9.5, 12.5));
                painter.rect_stroke(body, 4, st, egui::StrokeKind::Middle);
                painter.line_segment([c + Vec2::new(0.0, -6.0), c + Vec2::new(0.0, -1.0)], st);
                painter.line_segment([c + Vec2::new(-4.5, -1.0), c + Vec2::new(4.5, -1.0)], st);
            }
            NavPage::Macros => {
                painter.rect_stroke(Rect::from_center_size(c, Vec2::new(11.5, 9.5)), 2, st, egui::StrokeKind::Middle);
                painter.line_segment([c + Vec2::new(-3.2, -1.6), c + Vec2::new(-1.0, 0.0)], st);
                painter.line_segment([c + Vec2::new(-3.2, 1.6), c + Vec2::new(-1.0, 0.0)], st);
                painter.line_segment([c + Vec2::new(0.5, 1.8), c + Vec2::new(3.4, 1.8)], st);
            }
            NavPage::WindowsAndHid => {
                painter.line_segment([c + Vec2::new(-5.5, -3.5), c + Vec2::new(5.5, -3.5)], st);
                painter.circle_filled(c + Vec2::new(-2.0, -3.5), 2.1, color);
                painter.line_segment([c + Vec2::new(-5.5, 3.5), c + Vec2::new(5.5, 3.5)], st);
                painter.circle_filled(c + Vec2::new(2.2, 3.5), 2.1, color);
            }
        }
    }
}

struct Toast {
    ok: bool,
    text: String,
    expires: Instant,
}

struct PollingTester {
    last_time: Option<Instant>,
    hz_samples: VecDeque<f32>,
    event_count: u64,
    peak_hz: f32,
    avg_hz: f32,
    last_hz: f32,
    total_distance_px: f32,
}

impl Default for PollingTester {
    fn default() -> Self {
        Self {
            last_time: None,
            hz_samples: VecDeque::with_capacity(96),
            event_count: 0,
            peak_hz: 0.0,
            avg_hz: 0.0,
            last_hz: 0.0,
            total_distance_px: 0.0,
        }
    }
}

impl PollingTester {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn record_move(&mut self, delta: Vec2) {
        let now = Instant::now();
        self.total_distance_px += delta.length();
        self.event_count += 1;
        if let Some(prev) = self.last_time {
            let dt = now.duration_since(prev).as_secs_f32();
            if dt > 0.0002 && dt < 0.25 {
                let hz = (1.0 / dt).clamp(1.0, 2000.0);
                self.last_hz = hz;
                if hz > self.peak_hz {
                    self.peak_hz = hz;
                }
                if self.hz_samples.len() >= 96 {
                    self.hz_samples.pop_front();
                }
                self.hz_samples.push_back(hz);
                let sum: f32 = self.hz_samples.iter().sum();
                self.avg_hz = sum / self.hz_samples.len() as f32;
            }
        }
        self.last_time = Some(now);
    }
}

pub struct SentinelApp {
    bridge: HidBridge,
    state: AppState,
    page: NavPage,
    dirty: bool,
    selected_button: usize,
    fire_interval_ms: u8,
    fire_loop_count: u8,
    macro_repeat_count: u8,
    selected_macro_slot: u8,
    new_macro_kind: MacroKind,
    new_macro_code: u8,
    new_macro_delay: u16,
    new_macro_pair: bool,
    new_macro_release: bool,
    win_mouse: WinMouseSettings,
    win_mouse_dirty: bool,
    dbl_click_last: Option<Instant>,
    dbl_click_result: Option<(u128, bool)>,
    tester: PollingTester,
    toast: Option<Toast>,
    rename_buf: String,
    renaming_profile: bool,
}

impl SentinelApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let state = load_state();
        apply_theme(&cc.egui_ctx, state.accent);
        let bridge = HidBridge::spawn();
        let win_mouse = read_system_mouse();
        let rename_buf = state.profiles[state.active_profile].name.clone();

        Self {
            bridge,
            state,
            page: NavPage::Overview,
            dirty: false,
            selected_button: 0,
            fire_interval_ms: 50,
            fire_loop_count: 0,
            macro_repeat_count: 1,
            selected_macro_slot: 1,
            new_macro_kind: MacroKind::Key,
            new_macro_code: 0x04, // 'A'
            new_macro_delay: 35,
            new_macro_pair: true,
            new_macro_release: false,
            win_mouse,
            win_mouse_dirty: false,
            dbl_click_last: None,
            dbl_click_result: None,
            tester: PollingTester::default(),
            toast: None,
            rename_buf,
            renaming_profile: false,
        }
    }

    fn active_profile(&self) -> &MouseProfile {
        &self.state.profiles[self.state.active_profile]
    }

    fn active_profile_mut(&mut self) -> &mut MouseProfile {
        &mut self.state.profiles[self.state.active_profile]
    }

    fn set_toast(&mut self, ok: bool, text: impl Into<String>) {
        self.toast = Some(Toast {
            ok,
            text: text.into(),
            expires: Instant::now() + Duration::from_secs(4),
        });
    }

    fn persist_state(&mut self) {
        if let Err(e) = save_state(&self.state) {
            self.set_toast(false, e);
        }
    }

    fn mark_dirty_and_maybe_send(&mut self, auto_cmd: Option<HidCommand>) {
        self.dirty = true;
        self.persist_state();
        if self.state.auto_apply {
            if let Some(c) = auto_cmd {
                self.bridge.send(c);
                self.dirty = false;
            }
        }
    }

    fn apply_all_to_mouse(&mut self) {
        let prof = self.active_profile().clone();
        self.bridge.send(HidCommand::ApplyProfile(prof));
        self.dirty = false;
        self.persist_state();
    }

    fn handle_events(&mut self) {
        for ev in self.bridge.poll_events() {
            match ev {
                HidEvent::Toast { ok, message } => {
                    self.set_toast(ok, message);
                }
                HidEvent::LiveInput(inp) => {
                    let crate::protocol::InputEvent::DpiOrPollingChanged {
                        active_stage,
                        polling_hz,
                    } = inp;
                    self.active_profile_mut().dpi.active_stage = active_stage;
                    if let Some(hz) = polling_hz {
                        self.active_profile_mut().polling_hz = hz;
                    }
                    let dpi = self.active_profile().dpi.active_dpi();
                    self.set_toast(true, format!("Mouse DPI switched → Stage {} ({} DPI)", active_stage + 1, dpi));
                }
            }
        }
        if let Some(t) = &self.toast {
            if Instant::now() >= t.expires {
                self.toast = None;
            }
        }
    }

    fn render_sidebar(&mut self, ctx: &egui::Context, snap: &crate::hid_win::DeviceSnapshot) {
        let acc = accent_color(self.state.accent);
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(228.0)
            .frame(
                egui::Frame::NONE
                    .fill(INK_0)
                    .stroke(Stroke::new(1.0_f32, LINE_1))
                    .inner_margin(Margin::symmetric(12, 16)),
            )
            .show(ctx, |ui| {
                // Brand header
                ui.horizontal(|ui| {
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                    ui.painter().rect_filled(dot_rect, 7, accent_soft(self.state.accent));
                    ui.painter().rect_stroke(
                        dot_rect,
                        7,
                        Stroke::new(1.0_f32, accent_line(self.state.accent)),
                        egui::StrokeKind::Middle,
                    );
                    ui.painter().text(
                        dot_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "S",
                        egui::FontId::proportional(14.0),
                        acc,
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(egui::RichText::new("Sentinel Control").size(14.0).strong().color(TEXT_1));
                        ui.label(egui::RichText::new("Rust · OpenMouse Core").size(10.5).color(TEXT_3));
                    });
                });

                ui.add_space(18.0);
                ui.label(egui::RichText::new("CONTROL PANEL").size(10.0).color(TEXT_4));
                ui.add_space(4.0);

                for (page, label) in NavPage::ALL {
                    let selected = self.page == page;
                    let fill = if selected { accent_soft(self.state.accent) } else { Color32::TRANSPARENT };
                    let border = if selected { accent_line(self.state.accent) } else { Color32::TRANSPARENT };
                    let fg = if selected { acc } else { TEXT_2 };

                    let resp = egui::Frame::NONE
                        .fill(fill)
                        .stroke(Stroke::new(1.0_f32, border))
                        .corner_radius(CornerRadius::same(7))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                page.draw_icon(ui.painter(), icon_rect, fg);
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(label)
                                        .size(13.0)
                                        .strong()
                                        .color(if selected { TEXT_1 } else { TEXT_2 }),
                                );
                            });
                        })
                        .response
                        .interact(Sense::click());
                    if resp.clicked() {
                        self.page = page;
                    }
                    ui.add_space(2.0);
                }

                // Bottom live device status card pinned cleanly without overlapping nav
                let spacer = (ui.available_height() - 176.0).max(12.0);
                ui.add_space(spacer);

                // Accent theme dots
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Theme").size(10.5).color(TEXT_4));
                    for t in AccentTheme::ALL {
                        let col = accent_color(t);
                        let (r, resp) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::click());
                        ui.painter().circle_filled(r.center(), 5.0, col);
                        if self.state.accent == t {
                            ui.painter().circle_stroke(r.center(), 7.0, Stroke::new(1.2_f32, TEXT_1));
                        }
                        if resp.on_hover_text(t.label()).clicked() {
                            self.state.accent = t;
                            apply_theme(ctx, t);
                            self.persist_state();
                        }
                    }
                });
                ui.add_space(8.0);

                well_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let connected = snap.link_mode != LinkMode::Disconnected;
                    let dot_col = match (&snap.link_mode, snap.status.as_ref().map(|s| s.linked)) {
                        (LinkMode::Disconnected, _) => BAD,
                        (_, Some(true)) => OK,
                        (_, Some(false)) => WARN,
                        (_, None) => INFO,
                    };
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 4.0, dot_col);
                        ui.label(
                            egui::RichText::new(snap.link_mode.label())
                                .size(11.5)
                                .strong()
                                .color(TEXT_1),
                        );
                    });
                    if connected {
                        if let Some(st) = &snap.status {
                            ui.label(
                                egui::RichText::new(format!("{} · {}", st.model_tag, st.sensor_label()))
                                    .size(11.0)
                                    .monospace()
                                    .color(TEXT_3),
                            );
                            ui.add_space(4.0);
                            let frac = st.battery_percent as f32 / 100.0;
                            let bcol = if st.battery_percent <= 20 {
                                BAD
                            } else if st.battery_percent <= 45 {
                                WARN
                            } else {
                                OK
                            };
                            let bar = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::hover()).0;
                            ui.painter().rect_filled(bar, 3, SOLID_2);
                            let fill_rect = Rect::from_min_size(bar.min, Vec2::new(bar.width() * frac, bar.height()));
                            ui.painter().rect_filled(fill_rect, 3, bcol);
                            ui.add_space(3.0);
                            ui.label(
                                egui::RichText::new(format!("{}% · {}", st.battery_percent, st.charge_label()))
                                    .size(11.0)
                                    .monospace()
                                    .color(TEXT_2),
                            );
                        } else {
                            ui.label(egui::RichText::new("Waiting for status reply…").size(11.0).color(TEXT_3));
                        }
                    } else {
                        ui.label(
                            egui::RichText::new("Plug in 248A:5B2F or 5B2E")
                                .size(10.5)
                                .color(TEXT_3),
                        );
                    }
                });
                ui.add_space(8.0);
                if ui.add_sized([ui.available_width(), 30.0], egui::Button::new("Rescan Devices")).clicked() {
                    self.bridge.send(HidCommand::Rescan);
                }
            });
    }

    fn render_topbar(&mut self, ctx: &egui::Context, snap: &crate::hid_win::DeviceSnapshot) {
        let acc = accent_color(self.state.accent);
        egui::TopBottomPanel::top("topbar")
            .frame(
                egui::Frame::NONE
                    .fill(INK_0)
                    .stroke(Stroke::new(1.0_f32, LINE_1))
                    .inner_margin(Margin::symmetric(24, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Cosmic Byte Sentinel")
                                    .size(18.0)
                                    .strong()
                                    .color(TEXT_1),
                            );
                            if let Some(st) = &snap.status {
                                let badge_label = if st.is_sentinel() {
                                    format!("{} · {}", st.model_tag, st.sensor_label())
                                } else {
                                    format!("{} ({})", st.model_tag, st.sensor_label())
                                };
                                pill_badge(
                                    ui,
                                    &badge_label,
                                    acc,
                                    accent_soft(self.state.accent),
                                    accent_line(self.state.accent),
                                );
                                if !st.linked {
                                    pill_badge(
                                        ui,
                                        "Sleeping",
                                        WARN,
                                        Color32::from_rgba_unmultiplied(0xF2, 0xB8, 0x4B, 30),
                                        WARN,
                                    );
                                }
                            } else if snap.link_mode == LinkMode::Disconnected {
                                pill_badge(
                                    ui,
                                    "Offline",
                                    BAD,
                                    Color32::from_rgba_unmultiplied(0xFF, 0x6B, 0x6B, 28),
                                    BAD,
                                );
                            }
                        });
                        ui.label(
                            egui::RichText::new(format!(
                                "VID:PID 248A:{} · {} · Active profile: {}",
                                if snap.link_mode == LinkMode::WiredUsb { "5B2E" } else { "5B2F" },
                                snap.link_mode.label(),
                                self.active_profile().name
                            ))
                            .size(11.5)
                            .color(TEXT_3),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let apply_text = if self.dirty {
                            "Apply to Mouse ●"
                        } else {
                            "Apply to Mouse"
                        };
                        let btn = egui::Button::new(
                            egui::RichText::new(apply_text)
                                .strong()
                                .color(on_accent(self.state.accent)),
                        )
                        .fill(acc)
                        .stroke(Stroke::new(1.0_f32, acc));
                        if ui.add_sized([138.0, 32.0], btn).clicked() {
                            self.apply_all_to_mouse();
                        }

                        ui.add_space(6.0);
                        let mut auto = self.state.auto_apply;
                        if ui
                            .checkbox(&mut auto, egui::RichText::new("Auto-apply").size(12.0).color(TEXT_2))
                            .changed()
                        {
                            self.state.auto_apply = auto;
                            self.persist_state();
                        }

                        ui.add_space(10.0);
                        let cur_name = self.active_profile().name.clone();
                        egui::ComboBox::from_id_salt("profile_switcher")
                            .width(140.0)
                            .selected_text(cur_name)
                            .show_ui(ui, |ui| {
                                for i in 0..self.state.profiles.len() {
                                    let label = format!("{}. {}", i + 1, self.state.profiles[i].name);
                                    if ui.selectable_label(self.state.active_profile == i, label).clicked() {
                                        self.state.active_profile = i;
                                        self.rename_buf = self.state.profiles[i].name.clone();
                                        self.dirty = true;
                                        self.persist_state();
                                    }
                                }
                            });
                    });
                });
            });
    }

    fn render_bottom_toast(&mut self, ctx: &egui::Context) {
        let info = self.toast.as_ref().map(|t| (t.ok, t.text.clone()));
        let mut dismiss = false;
        if let Some((ok, text)) = info {
            let col = if ok { OK } else { BAD };
            egui::TopBottomPanel::bottom("toast_bar")
                .frame(
                    egui::Frame::NONE
                        .fill(SOLID_2)
                        .stroke(Stroke::new(1.0_f32, col))
                        .inner_margin(Margin::symmetric(20, 8)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(if ok { "●" } else { "▲" }).color(col));
                        ui.label(egui::RichText::new(&text).size(12.5).color(TEXT_1));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Dismiss").clicked() {
                                dismiss = true;
                            }
                        });
                    });
                });
        }
        if dismiss {
            self.toast = None;
        }
    }

    fn render_overview(&mut self, ui: &mut egui::Ui, snap: &crate::hid_win::DeviceSnapshot) {
        let acc = accent_color(self.state.accent);
        ui.columns(2, |cols| {
            // Left: Hero Sentinel device canvas
            panel_frame_lit(self.state.accent).show(&mut cols[0], |ui| {
                ui.set_min_height(390.0);
                ui.vertical_centered(|ui| {
                    let prof = self.active_profile();
                    let clicked = draw_sentinel_mouse(
                        ui,
                        Vec2::new(260.0, 355.0),
                        &prof.lighting,
                        prof.dpi.active_color(),
                        prof.dpi.active_dpi(),
                        None,
                        acc,
                        true,
                    );
                    if let Some(btn_idx) = clicked {
                        self.selected_button = btn_idx;
                        self.page = NavPage::Buttons;
                    }
                    ui.label(
                        egui::RichText::new("Click any button zone to customize · Live LED preview active")
                            .size(11.0)
                            .color(TEXT_4),
                    );
                });
            });

            // Right: Live hardware figures + presets + official profile importer
            let prof = self.active_profile().clone();
            cols[1].vertical(|ui| {
                panel_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section_heading(ui, "Live Telemetry", "Direct readback from Cosmic Byte Sentinel");
                    let batt = snap
                        .status
                        .as_ref()
                        .map(|s| format!("{}", s.battery_percent))
                        .unwrap_or_else(|| "–".into());
                    let batt_meta = snap
                        .status
                        .as_ref()
                        .map(|s| s.charge_label())
                        .unwrap_or("Not connected");
                    let hw_poll = snap
                        .status
                        .as_ref()
                        .and_then(|s| s.polling_hz)
                        .map(|h| format!("{h}"))
                        .unwrap_or_else(|| format!("{}", prof.polling_hz));
                    let hw_poll_meta = if snap.status.as_ref().and_then(|s| s.polling_hz).is_some() {
                        "Hardware report"
                    } else {
                        "Profile target"
                    };

                    ui.columns(2, |c| {
                        let batt_col = if snap.status.as_ref().map_or(false, |s| s.battery_percent <= 20) { BAD } else { acc };
                        figure_card(&mut c[0], "BATTERY", &batt, "%", batt_meta, batt_col);
                        figure_card(&mut c[1], "ACTIVE DPI", &format!("{}", prof.dpi.active_dpi()), "DPI", &format!("Stage {} of {}", prof.dpi.active_stage + 1, prof.dpi.enabled_count()), TEXT_1);
                    });
                    ui.add_space(6.0);
                    ui.columns(2, |c| {
                        figure_card(&mut c[0], "POLLING RATE", &hw_poll, "Hz", hw_poll_meta, INFO);
                        figure_card(&mut c[1], "LED MODE", prof.lighting.mode.label(), "", &format!("{} brightness", BRIGHTNESS_LABELS[prof.lighting.brightness as usize]), TEXT_1);
                    });
                });

                ui.add_space(10.0);

                panel_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section_heading(ui, "Quick Mode Presets", "One-click tuning matching Sentinel's hardware modes");
                    ui.columns(4, |c| {
                        let presets: [(&str, fn() -> MouseProfile); 4] = [
                            ("Power Save", MouseProfile::preset_power_saving),
                            ("Office", MouseProfile::preset_office),
                            ("Gaming", MouseProfile::preset_gaming),
                            ("Esports", MouseProfile::preset_esports),
                        ];
                        for (i, (label, builder)) in presets.iter().enumerate() {
                            if c[i].add_sized([c[i].available_width(), 32.0], egui::Button::new(*label)).clicked() {
                                let name = self.active_profile().name.clone();
                                let dpi = self.active_profile().dpi.clone();
                                let btns = self.active_profile().buttons.clone();
                                let mut next = builder();
                                next.name = name;
                                next.dpi = dpi;
                                next.buttons = btns;
                                *self.active_profile_mut() = next;
                                self.dirty = true;
                                self.persist_state();
                                self.set_toast(true, format!("Loaded \"{label}\" preset — click Apply to Mouse"));
                            }
                        }
                    });
                });

                ui.add_space(10.0);

                panel_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section_heading(ui, "Profiles & Official Sentinel Import", "Manage 5 profiles or import your saved default0–4.psf");
                    ui.horizontal(|ui| {
                        if self.renaming_profile {
                            ui.text_edit_singleline(&mut self.rename_buf);
                            if ui.button("Save").clicked() && !self.rename_buf.trim().is_empty() {
                                self.active_profile_mut().name = self.rename_buf.trim().to_string();
                                self.renaming_profile = false;
                                self.persist_state();
                            }
                            if ui.button("Cancel").clicked() {
                                self.renaming_profile = false;
                            }
                        } else if ui.button("Rename Current").clicked() {
                            self.rename_buf = self.active_profile().name.clone();
                            self.renaming_profile = true;
                        }

                        if official_sentinel_config_dir().is_some() {
                            if ui.button("Import Sentinel .psf").clicked() {
                                let imported = import_all_official_profiles();
                                if !imported.is_empty() {
                                    for (i, p) in imported.into_iter().take(5).enumerate() {
                                        if i < self.state.profiles.len() {
                                            self.state.profiles[i] = p;
                                        } else {
                                            self.state.profiles.push(p);
                                        }
                                    }
                                    self.rename_buf = self.active_profile().name.clone();
                                    self.dirty = true;
                                    self.persist_state();
                                    self.set_toast(true, "Imported all official Cosmic Byte Sentinel profiles");
                                }
                            }
                        }

                        if ui.button("Reset Defaults").clicked() {
                            let name = self.active_profile().name.clone();
                            let mut fresh = MouseProfile::default();
                            fresh.name = name;
                            *self.active_profile_mut() = fresh;
                            self.dirty = true;
                            self.persist_state();
                            self.set_toast(true, "Profile reset to defaults");
                        }
                    });
                });
            });
        });

        ui.add_space(12.0);
        panel_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Hardware Summary").size(15.0).strong().color(TEXT_1));
                    ui.label(egui::RichText::new("Verified direct HID command set · Zero background vendor bloat").size(12.0).color(TEXT_3));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Wake / Ping (0x0F)").clicked() {
                        self.bridge.send(HidCommand::Ping);
                    }
                    if ui.button("Refresh Status (0x20)").clicked() {
                        self.bridge.send(HidCommand::QueryStatus);
                    }
                });
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let p = self.active_profile();
                pill_badge(ui, &format!("LOD: {} mm", p.lift_off_mm), TEXT_2, WELL, LINE_2);
                pill_badge(ui, &format!("Debounce: {} ms", p.debounce_ms), TEXT_2, WELL, LINE_2);
                pill_badge(ui, &format!("Auto-Sleep: {} min", p.sleep_minutes), TEXT_2, WELL, LINE_2);
                pill_badge(ui, if p.lights_off_on_move { "Move LED Off: On" } else { "Move LED Off: Off" }, TEXT_2, WELL, LINE_2);
                pill_badge(ui, if p.motion_wakeup { "Motion Wake: On" } else { "Motion Wake: Off" }, TEXT_2, WELL, LINE_2);
            });
        });
    }

    fn render_dpi(&mut self, ui: &mut egui::Ui) {
        let acc = accent_color(self.state.accent);
        panel_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                section_heading(
                    ui,
                    "DPI Stages · PixArt PMW3325",
                    "Exact 59-step hardware ladder (200–5,000 DPI in 100 steps, 5,500–10,000 DPI presets)",
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Apply DPI Now").clicked() {
                        self.bridge.send(HidCommand::ApplyDpi(self.active_profile().clone()));
                        self.dirty = false;
                    }
                });
            });

            // Quick DPI Presets
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Presets:").size(12.0).color(TEXT_3));
                for (name, vals) in [
                    ("FPS Classic", [400, 800, 1600, 3200, 6400, 10000]),
                    ("Balanced", [800, 1200, 1600, 2400, 3200, 6400]),
                    ("High Sens", [1200, 2000, 3200, 4800, 7000, 10000]),
                ] {
                    if ui.small_button(name).clicked() {
                        let p = self.active_profile_mut();
                        for (i, &d) in vals.iter().enumerate() {
                            p.dpi.stages[i].dpi = d;
                            p.dpi.stages[i].enabled = i < 4;
                        }
                        if p.dpi.active_stage >= 4 {
                            p.dpi.active_stage = 1;
                        }
                        let cmd = HidCommand::ApplyDpi(p.clone());
                        self.mark_dirty_and_maybe_send(Some(cmd));
                    }
                }
            });
            ui.add_space(10.0);

            let mut changed = false;
            let enabled_count = self.active_profile().dpi.enabled_count();

            for i in 0..6 {
                let is_active = self.active_profile().dpi.active_stage == i as u8;
                let frame = if is_active {
                    egui::Frame::NONE
                        .fill(accent_soft(self.state.accent))
                        .stroke(Stroke::new(1.0_f32, accent_line(self.state.accent)))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(14, 10))
                } else {
                    well_frame()
                };

                frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let st = &mut self.active_profile_mut().dpi.stages[i];
                        let prev_en = st.enabled;
                        if ui.checkbox(&mut st.enabled, "").changed() {
                            if !st.enabled && enabled_count <= 1 {
                                st.enabled = prev_en;
                            } else {
                                changed = true;
                            }
                        }

                        if ui
                            .selectable_label(
                                is_active,
                                egui::RichText::new(format!("Stage {}", i + 1)).strong(),
                            )
                            .clicked()
                            && self.active_profile().dpi.stages[i].enabled
                        {
                            self.active_profile_mut().dpi.active_stage = i as u8;
                            changed = true;
                        }

                        ui.add_space(8.0);
                        let mut cur_idx = PMW3325_DPI_LADDER
                            .iter()
                            .position(|&d| d == self.active_profile().dpi.stages[i].dpi)
                            .unwrap_or(6);
                        let slider = egui::Slider::new(&mut cur_idx, 0..=PMW3325_DPI_LADDER.len() - 1)
                            .show_value(false);
                        if ui.add_enabled(self.active_profile().dpi.stages[i].enabled, slider).changed() {
                            self.active_profile_mut().dpi.stages[i].dpi = PMW3325_DPI_LADDER[cur_idx];
                            changed = true;
                        }

                        let dpi_val = self.active_profile().dpi.stages[i].dpi;
                        ui.label(
                            egui::RichText::new(format!("{:>5} DPI", dpi_val))
                                .monospace()
                                .strong()
                                .size(14.0)
                                .color(if is_active { acc } else { TEXT_1 }),
                        );
                        ui.label(
                            egui::RichText::new(format!("code 0x{:02X}", dpi_to_wire_code(dpi_val)))
                                .monospace()
                                .size(11.0)
                                .color(TEXT_4),
                        );

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let c = &mut self.active_profile_mut().dpi.stages[i].color;
                            if ui.color_edit_button_srgb(c).changed() {
                                changed = true;
                            }
                            ui.label(egui::RichText::new("Indicator").size(11.0).color(TEXT_3));
                        });
                    });
                });
                ui.add_space(6.0);
            }

            if changed {
                let p = self.active_profile().clone();
                self.mark_dirty_and_maybe_send(Some(HidCommand::ApplyDpi(p)));
            }
        });
    }

    fn render_lighting(&mut self, ui: &mut egui::Ui) {
        let acc = accent_color(self.state.accent);
        let mut changed = false;

        ui.columns(2, |cols| {
            // Left column: live animated mouse preview + strip
            panel_frame_lit(self.state.accent).show(&mut cols[0], |ui| {
                section_heading(ui, "Live LED Preview", self.active_profile().lighting.mode.description());
                let time = ui.input(|i| i.time);
                let prof = self.active_profile();

                // Animated 24-segment RGB lightbar preview
                let (bar, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::hover());
                let segs = 24;
                let sw = bar.width() / segs as f32;
                for i in 0..segs {
                    let z = i as f32 / (segs - 1) as f32;
                    let col = sample_lighting_color(&prof.lighting, time, z);
                    let r = Rect::from_min_size(Pos2::new(bar.left() + i as f32 * sw, bar.top()), Vec2::new(sw + 0.5, bar.height()));
                    ui.painter().rect_filled(r, 0, col);
                }
                ui.painter().rect_stroke(bar, 4, Stroke::new(1.0_f32, LINE_2), egui::StrokeKind::Middle);

                ui.add_space(10.0);
                ui.vertical_centered(|ui| {
                    draw_sentinel_mouse(
                        ui,
                        Vec2::new(235.0, 320.0),
                        &prof.lighting,
                        prof.dpi.active_color(),
                        prof.dpi.active_dpi(),
                        None,
                        acc,
                        false,
                    );
                });
            });

            // Right column: mode selector + parameters + palette editors
            cols[1].vertical(|ui| {
                panel_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        section_heading(ui, "Hardware Lighting Mode", "All 10 modes from Cosmic Byte Sentinel firmware");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Apply LED Now").clicked() {
                                self.bridge.send(HidCommand::ApplyLighting(self.active_profile().clone()));
                                self.dirty = false;
                            }
                        });
                    });

                    ui.horizontal_wrapped(|ui| {
                        for mode in LightingMode::ALL {
                            let active = self.active_profile().lighting.mode == mode;
                            let btn = egui::Button::new(
                                egui::RichText::new(mode.label())
                                    .size(12.0)
                                    .color(if active { on_accent(self.state.accent) } else { TEXT_1 }),
                            )
                            .fill(if active { acc } else { SOLID_2 })
                            .stroke(Stroke::new(1.0_f32, if active { acc } else { LINE_2 }));
                            if ui.add_sized([128.0, 30.0], btn).clicked() {
                                self.active_profile_mut().lighting.mode = mode;
                                changed = true;
                            }
                        }
                    });
                });

                ui.add_space(10.0);

                panel_frame().show(ui, |ui| {
                    let mode = self.active_profile().lighting.mode;
                    section_heading(ui, "Parameters", "Brightness, speed, direction, and battery behavior");

                    if mode.supports_brightness() {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Brightness").size(12.5).color(TEXT_2));
                            ui.add_space(12.0);
                            for (i, lbl) in BRIGHTNESS_LABELS.iter().enumerate() {
                                let sel = self.active_profile().lighting.brightness == i as u8;
                                if ui.selectable_label(sel, *lbl).clicked() {
                                    self.active_profile_mut().lighting.brightness = i as u8;
                                    changed = true;
                                }
                            }
                        });
                    }

                    if mode.supports_speed() {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Speed").size(12.5).color(TEXT_2));
                            ui.add_space(36.0);
                            for (i, lbl) in SPEED_LABELS.iter().enumerate() {
                                let sel = self.active_profile().lighting.speed == i as u8;
                                if ui.selectable_label(sel, *lbl).clicked() {
                                    self.active_profile_mut().lighting.speed = i as u8;
                                    changed = true;
                                }
                            }
                        });
                    }

                    if mode.supports_direction() {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Direction").size(12.5).color(TEXT_2));
                            ui.add_space(20.0);
                            let d = self.active_profile().lighting.direction;
                            if ui.selectable_label(d == 0, "← Forward").clicked() {
                                self.active_profile_mut().lighting.direction = 0;
                                changed = true;
                            }
                            if ui.selectable_label(d == 1, "Reverse →").clicked() {
                                self.active_profile_mut().lighting.direction = 1;
                                changed = true;
                            }
                        });
                    }

                    ui.add_space(6.0);
                    let mut move_off = self.active_profile().lights_off_on_move;
                    if ui
                        .checkbox(&mut move_off, "Turn off LEDs while moving (saves wireless battery)")
                        .changed()
                    {
                        self.active_profile_mut().lights_off_on_move = move_off;
                        let mins = self.active_profile().sleep_minutes;
                        self.mark_dirty_and_maybe_send(Some(HidCommand::ApplyPower(mins, move_off)));
                    }

                    // Palette editor for modes that use custom colors
                    if mode.color_slot_count() > 0 {
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(6.0);
                        match mode {
                            LightingMode::Steady => {
                                ui.horizontal(|ui| {
                                    ui.label("Static RGB Color:");
                                    if ui
                                        .color_edit_button_srgb(&mut self.active_profile_mut().lighting.steady_color)
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                });
                            }
                            LightingMode::Breathing => {
                                ui.label(egui::RichText::new("Breathing Color Palette (1–7 colors)").size(12.0).color(TEXT_2));
                                ui.horizontal_wrapped(|ui| {
                                    let mut remove_idx = None;
                                    let len = self.active_profile().lighting.breathing_colors.len();
                                    for idx in 0..len {
                                        let c = &mut self.active_profile_mut().lighting.breathing_colors[idx];
                                        if ui.color_edit_button_srgb(c).changed() {
                                            changed = true;
                                        }
                                        if len > 1 && ui.small_button("×").clicked() {
                                            remove_idx = Some(idx);
                                        }
                                    }
                                    if let Some(ri) = remove_idx {
                                        self.active_profile_mut().lighting.breathing_colors.remove(ri);
                                        changed = true;
                                    }
                                    if len < 7 && ui.small_button("+ Add Color").clicked() {
                                        let rgb = self.state.accent.rgb();
                                        self.active_profile_mut().lighting.breathing_colors.push(rgb);
                                        changed = true;
                                    }
                                });
                            }
                            LightingMode::ColorfulSteady => {
                                ui.label(egui::RichText::new("7-Zone Static Palette").size(12.0).color(TEXT_2));
                                ui.horizontal_wrapped(|ui| {
                                    for idx in 0..7 {
                                        let c = &mut self.active_profile_mut().lighting.multi_colors[idx];
                                        if ui.color_edit_button_srgb(c).changed() {
                                            changed = true;
                                        }
                                    }
                                });
                            }
                            LightingMode::Flicker => {
                                ui.label(egui::RichText::new("Dual Flicker Colors").size(12.0).color(TEXT_2));
                                ui.horizontal(|ui| {
                                    if ui
                                        .color_edit_button_srgb(&mut self.active_profile_mut().lighting.flicker_colors[0])
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.label("↔");
                                    if ui
                                        .color_edit_button_srgb(&mut self.active_profile_mut().lighting.flicker_colors[1])
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                });
                            }
                            _ => {}
                        }
                    }
                });
            });
        });

        if changed {
            let p = self.active_profile().clone();
            self.mark_dirty_and_maybe_send(Some(HidCommand::ApplyLighting(p)));
        }
    }

    fn render_performance(&mut self, ui: &mut egui::Ui) {
        let acc = accent_color(self.state.accent);
        ui.columns(2, |cols| {
            // Left: Hardware performance tuning
            panel_frame().show(&mut cols[0], |ui| {
                section_heading(ui, "Polling Rate", "USB report interval written via command 0x07");
                ui.horizontal(|ui| {
                    for &hz in &POLLING_RATES {
                        let active = self.active_profile().polling_hz == hz;
                        let btn = egui::Button::new(
                            egui::RichText::new(format!("{hz} Hz\n({} ms)", 1000 / hz))
                                .size(12.0)
                                .color(if active { on_accent(self.state.accent) } else { TEXT_1 }),
                        )
                        .fill(if active { acc } else { SOLID_2 })
                        .stroke(Stroke::new(1.0_f32, if active { acc } else { LINE_2 }));
                        if ui.add_sized([82.0, 44.0], btn).clicked() {
                            self.active_profile_mut().polling_hz = hz;
                            self.mark_dirty_and_maybe_send(Some(HidCommand::ApplyPolling(hz)));
                        }
                    }
                });

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(10.0);

                section_heading(ui, "Lift-Off Distance (LOD)", "2-byte hardware packet (cmd 0x09) verified from Sentinel exe");
                ui.horizontal(|ui| {
                    for (mm, label) in [(1u8, "1 mm · Low"), (2u8, "2 mm · High")] {
                        let active = self.active_profile().lift_off_mm == mm;
                        let btn = egui::Button::new(
                            egui::RichText::new(label)
                                .color(if active { on_accent(self.state.accent) } else { TEXT_1 }),
                        )
                        .fill(if active { acc } else { SOLID_2 })
                        .stroke(Stroke::new(1.0_f32, if active { acc } else { LINE_2 }));
                        if ui.add_sized([124.0, 34.0], btn).clicked() {
                            self.active_profile_mut().lift_off_mm = mm;
                            self.mark_dirty_and_maybe_send(Some(HidCommand::ApplyLiftOff(mm)));
                        }
                    }
                });

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(10.0);

                section_heading(ui, "Button Debounce Time", "Even steps 0–30 ms (lower = faster clicks, higher = less double-clicking)");
                let mut deb = self.active_profile().debounce_ms as i32;
                let deb_slider = egui::Slider::new(&mut deb, 0..=30).step_by(2.0).suffix(" ms");
                if ui.add(deb_slider).changed() {
                    let v = (deb as u8) - ((deb as u8) % 2);
                    self.active_profile_mut().debounce_ms = v;
                    self.mark_dirty_and_maybe_send(Some(HidCommand::ApplyDebounce(v)));
                }
            });

            // Right: Power management
            panel_frame().show(&mut cols[1], |ui| {
                section_heading(ui, "Power Management", "Wireless battery tuning (commands 0x0B & 0x0C)");
                let mut mins = self.active_profile().sleep_minutes;
                if ui
                    .add(egui::Slider::new(&mut mins, SLEEP_MIN_MINUTES..=SLEEP_MAX_MINUTES).text("Auto-Sleep").suffix(" min"))
                    .changed()
                {
                    self.active_profile_mut().sleep_minutes = mins;
                    let lo = self.active_profile().lights_off_on_move;
                    self.mark_dirty_and_maybe_send(Some(HidCommand::ApplyPower(mins, lo)));
                }

                ui.add_space(8.0);
                let mut light_off = self.active_profile().lights_off_on_move;
                if ui.checkbox(&mut light_off, "Turn off LEDs while moving the mouse").changed() {
                    self.active_profile_mut().lights_off_on_move = light_off;
                    let m = self.active_profile().sleep_minutes;
                    self.mark_dirty_and_maybe_send(Some(HidCommand::ApplyPower(m, light_off)));
                }

                let mut wake = self.active_profile().motion_wakeup;
                if ui.checkbox(&mut wake, "Wake up mouse automatically on movement").changed() {
                    self.active_profile_mut().motion_wakeup = wake;
                    self.mark_dirty_and_maybe_send(Some(HidCommand::ApplyMotionWake(wake)));
                }

                ui.add_space(16.0);
                ui.separator();
                ui.add_space(10.0);

                ui.label(egui::RichText::new("Tips for Cosmic Byte Sentinel").size(12.5).strong().color(TEXT_1));
                ui.label(
                    egui::RichText::new(
                        "• 1000 Hz + 0 ms debounce gives lowest latency for FPS.\n\
                         • 250 Hz + \"Turn off LEDs while moving\" dramatically extends 2.4 GHz battery life.\n\
                         • If the mouse stops moving for your sleep timeout, moving it wakes immediately when Motion Wake is enabled.",
                    )
                    .size(11.5)
                    .color(TEXT_3),
                );
            });
        });

        ui.add_space(12.0);

        // Live Polling Rate Analyzer (universal for any mouse!)
        panel_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                section_heading(
                    ui,
                    "Live Polling Rate Analyzer",
                    "Move your mouse rapidly in circles inside the pad below (works with any mouse)",
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Reset Stats").clicked() {
                        self.tester.reset();
                    }
                });
            });

            ui.columns(4, |c| {
                figure_card(&mut c[0], "CURRENT", &format!("{:.0}", self.tester.last_hz), "Hz", "Latest sample", acc);
                figure_card(&mut c[1], "AVERAGE", &format!("{:.0}", self.tester.avg_hz), "Hz", "Rolling 96 samples", INFO);
                figure_card(&mut c[2], "PEAK", &format!("{:.0}", self.tester.peak_hz), "Hz", "Highest observed", TEXT_1);
                figure_card(&mut c[3], "EVENTS", &format!("{}", self.tester.event_count), "pts", &format!("{:.0} px path", self.tester.total_distance_px), TEXT_2);
            });

            ui.add_space(10.0);
            let (pad, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 132.0), Sense::hover());
            ui.painter().rect_filled(pad, 8, WELL);
            ui.painter().rect_stroke(pad, 8, Stroke::new(1.0_f32, LINE_2), egui::StrokeKind::Middle);

            if resp.hovered() {
                let delta = ui.input(|i| i.pointer.delta());
                if delta.length_sq() > 0.1 {
                    self.tester.record_move(delta);
                }
            }

            // Grid reference lines (250 / 500 / 1000 Hz)
            for ref_hz in [250.0f32, 500.0, 1000.0] {
                let y = pad.bottom() - (ref_hz / 1200.0).clamp(0.0, 1.0) * (pad.height() - 16.0) - 8.0;
                ui.painter().line_segment(
                    [Pos2::new(pad.left() + 8.0, y), Pos2::new(pad.right() - 8.0, y)],
                    Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(214, 228, 240, 22)),
                );
                ui.painter().text(
                    Pos2::new(pad.left() + 12.0, y - 7.0),
                    egui::Align2::LEFT_CENTER,
                    format!("{ref_hz:.0} Hz"),
                    egui::FontId::monospace(9.5),
                    TEXT_4,
                );
            }

            if self.tester.hz_samples.len() >= 2 {
                let pts: Vec<Pos2> = self
                    .tester
                    .hz_samples
                    .iter()
                    .enumerate()
                    .map(|(i, &hz)| {
                        let x = pad.left() + 56.0 + (i as f32 / 95.0) * (pad.width() - 68.0);
                        let y = pad.bottom() - (hz / 1200.0).clamp(0.0, 1.0) * (pad.height() - 16.0) - 8.0;
                        Pos2::new(x, y)
                    })
                    .collect();
                for pair in pts.windows(2) {
                    ui.painter().line_segment([pair[0], pair[1]], Stroke::new(2.0_f32, acc));
                }
            } else {
                ui.painter().text(
                    pad.center(),
                    egui::Align2::CENTER_CENTER,
                    "Hover and sweep your cursor here to measure live polling rate",
                    egui::FontId::proportional(12.5),
                    TEXT_3,
                );
            }
        });
    }

    fn render_buttons(&mut self, ui: &mut egui::Ui) {
        let acc = accent_color(self.state.accent);
        ui.columns(2, |cols| {
            // Left: Clickable Sentinel mouse diagram
            panel_frame_lit(self.state.accent).show(&mut cols[0], |ui| {
                section_heading(ui, "Select a Button", "Click directly on the mouse diagram or pick below");
                let lighting = self.active_profile().lighting.clone();
                let dpi_color = self.active_profile().dpi.active_color();
                let dpi_value = self.active_profile().dpi.active_dpi();
                let mut clicked_btn = None;
                ui.vertical_centered(|ui| {
                    clicked_btn = draw_sentinel_mouse(
                        ui,
                        Vec2::new(245.0, 340.0),
                        &lighting,
                        dpi_color,
                        dpi_value,
                        Some(self.selected_button),
                        acc,
                        true,
                    );
                });
                if let Some(idx) = clicked_btn {
                    self.selected_button = idx;
                }
                ui.add_space(6.0);
                for (i, name) in BUTTON_LABELS.iter().enumerate() {
                    let sel = self.selected_button == i;
                    let cur = &self.active_profile().buttons[i];
                    let row = well_frame();
                    let resp = row
                        .stroke(Stroke::new(1.0_f32, if sel { acc } else { LINE_1 }))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(format!("{}. {name}", i + 1)).strong().color(if sel { acc } else { TEXT_1 }));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(egui::RichText::new(&cur.label).size(12.0).color(TEXT_2));
                                });
                            });
                        })
                        .response
                        .interact(Sense::click());
                    if resp.clicked() {
                        self.selected_button = i;
                    }
                    ui.add_space(3.0);
                }
            });

            // Right: Action assignment editor
            panel_frame().show(&mut cols[1], |ui| {
                let idx = self.selected_button.min(5);
                section_heading(
                    ui,
                    &format!("Assign Action → Button {}: {}", idx + 1, BUTTON_LABELS[idx]),
                    "Hardware remap written via command 0x04 · Left-click safety lock enforced",
                );

                let current_code = self.active_profile().buttons[idx].code;
                let catalog = action_catalog();
                let categories = ["Mouse", "DPI", "Lighting", "Media", "Shortcut", "System"];

                let mut chosen: Option<crate::protocol::ButtonBinding> = None;
                for cat in categories {
                    ui.label(egui::RichText::new(cat.to_uppercase()).size(10.0).color(TEXT_4));
                    ui.horizontal_wrapped(|ui| {
                        for item in catalog.iter().filter(|a| a.category == cat) {
                            let active = item.code == current_code;
                            let btn = egui::Button::new(
                                egui::RichText::new(&item.label)
                                    .size(11.5)
                                    .color(if active { on_accent(self.state.accent) } else { TEXT_1 }),
                            )
                            .fill(if active { acc } else { SOLID_2 })
                            .stroke(Stroke::new(1.0_f32, if active { acc } else { LINE_2 }));
                            if ui.add(btn).clicked() {
                                chosen = Some(item.clone());
                            }
                        }
                    });
                    ui.add_space(6.0);
                }

                ui.separator();
                ui.add_space(6.0);
                ui.label(egui::RichText::new("CUSTOM FIRE KEY").size(10.0).color(TEXT_4));
                ui.horizontal(|ui| {
                    ui.add(egui::Slider::new(&mut self.fire_interval_ms, 5..=255).text("Interval").suffix(" ms"));
                    ui.add(egui::Slider::new(&mut self.fire_loop_count, 0..=255).text("Loop"));
                });
                if ui.button("Assign Custom Fire Key (0 = hold)").clicked() {
                    chosen = Some(crate::protocol::ButtonBinding::new(
                        "Mouse",
                        &format!("Fire Key ({}ms, loop {})", self.fire_interval_ms, self.fire_loop_count),
                        [0x30, self.fire_interval_ms, self.fire_loop_count],
                    ));
                }

                ui.add_space(8.0);
                ui.label(egui::RichText::new("ASSIGN MACRO").size(10.0).color(TEXT_4));
                if self.state.macros.is_empty() {
                    ui.label(egui::RichText::new("Create a macro in the Macros tab to bind it here.").size(11.5).color(TEXT_3));
                } else {
                    ui.add(egui::Slider::new(&mut self.macro_repeat_count, 1..=255).text("Repeat count"));
                    ui.horizontal_wrapped(|ui| {
                        for m in &self.state.macros {
                            if ui.button(format!("Slot {}: {}", m.slot, m.name)).clicked() {
                                let code = build_macro_action_code(m.slot, self.macro_repeat_count);
                                chosen = Some(crate::protocol::ButtonBinding::new(
                                    "Macro",
                                    &format!("{} ({}×)", m.name, self.macro_repeat_count),
                                    code,
                                ));
                            }
                        }
                    });
                }

                if let Some(new_binding) = chosen {
                    // Enforce Sentinel safety rule: at least one button must remain Left Click!
                    let replacing_last_left = self.active_profile().buttons[idx].is_left_click()
                        && !new_binding.is_left_click()
                        && self.active_profile().buttons.iter().filter(|b| b.is_left_click()).count() <= 1;
                    if replacing_last_left {
                        self.set_toast(false, "Safety guard: at least one button must stay assigned to Left Click");
                    } else {
                        let code = new_binding.code;
                        self.active_profile_mut().buttons[idx] = new_binding;
                        self.mark_dirty_and_maybe_send(Some(HidCommand::ApplyButton(idx as u8, code)));
                    }
                }
            });
        });
    }

    fn render_macros(&mut self, ui: &mut egui::Ui) {
        let acc = accent_color(self.state.accent);
        ui.columns(2, |cols| {
            // Left: Macro slot list
            panel_frame().show(&mut cols[0], |ui| {
                section_heading(ui, "Macro Slots (1–15)", "Hardware-stored macros uploaded via chunked cmd 0x0E");
                ui.horizontal(|ui| {
                    if ui.button("+ Create Macro").clicked() && self.state.macros.len() < MACRO_MAX_SLOTS as usize {
                        let next_slot = (1..=MACRO_MAX_SLOTS)
                            .find(|s| !self.state.macros.iter().any(|m| m.slot == *s))
                            .unwrap_or(1);
                        self.state.macros.push(MacroDef {
                            slot: next_slot,
                            name: format!("Macro {next_slot}"),
                            events: Vec::new(),
                        });
                        self.selected_macro_slot = next_slot;
                        self.persist_state();
                    }
                });
                ui.add_space(8.0);

                let mut delete_slot = None;
                for m in &self.state.macros {
                    let sel = self.selected_macro_slot == m.slot;
                    well_frame()
                        .stroke(Stroke::new(1.0_f32, if sel { acc } else { LINE_1 }))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.selectable_label(sel, format!("Slot {} · {} ({} events)", m.slot, m.name, m.events.len())).clicked() {
                                    self.selected_macro_slot = m.slot;
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("Delete").clicked() {
                                        delete_slot = Some(m.slot);
                                    }
                                });
                            });
                        });
                    ui.add_space(4.0);
                }
                if let Some(ds) = delete_slot {
                    self.state.macros.retain(|m| m.slot != ds);
                    self.persist_state();
                }
                if self.state.macros.is_empty() {
                    ui.label(egui::RichText::new("No macros yet. Click \"+ Create Macro\" to start.").size(12.0).color(TEXT_3));
                }
            });

            // Right: Event editor for selected macro
            panel_frame().show(&mut cols[1], |ui| {
                let pos = self.state.macros.iter().position(|m| m.slot == self.selected_macro_slot);
                if let Some(idx) = pos {
                    let slot = self.state.macros[idx].slot;
                    let ev_count = self.state.macros[idx].events.len();
                    ui.horizontal(|ui| {
                        section_heading(
                            ui,
                            &format!("Editing Slot {slot}"),
                            &format!("{ev_count} / {MACRO_MAX_EVENTS} hardware events"),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let upload_btn = egui::Button::new(
                                egui::RichText::new("Upload to Mouse").strong().color(on_accent(self.state.accent)),
                            )
                            .fill(acc);
                            if ui.add(upload_btn).clicked() {
                                let m = self.state.macros[idx].clone();
                                self.bridge.send(HidCommand::UploadMacro(m));
                            }
                        });
                    });

                    ui.horizontal(|ui| {
                        ui.label("Name:");
                        if ui.text_edit_singleline(&mut self.state.macros[idx].name).changed() {
                            self.persist_state();
                        }
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);

                    // Add event row
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("macro_kind")
                            .width(96.0)
                            .selected_text(match self.new_macro_kind {
                                MacroKind::Key => "Key",
                                MacroKind::Modifier => "Modifier",
                                MacroKind::MouseButton => "Mouse",
                            })
                            .show_ui(ui, |ui| {
                                if ui.selectable_value(&mut self.new_macro_kind, MacroKind::Key, "Key").clicked() {
                                    self.new_macro_code = 0x04;
                                }
                                if ui.selectable_value(&mut self.new_macro_kind, MacroKind::Modifier, "Modifier").clicked() {
                                    self.new_macro_code = 0x01;
                                }
                                if ui.selectable_value(&mut self.new_macro_kind, MacroKind::MouseButton, "Mouse").clicked() {
                                    self.new_macro_code = 0x01;
                                }
                            });

                        let list = match self.new_macro_kind {
                            MacroKind::Key => common_hid_keys(),
                            MacroKind::Modifier => common_mod_codes(),
                            MacroKind::MouseButton => common_mouse_codes(),
                        };
                        let cur_lbl = list
                            .iter()
                            .find(|(c, _)| *c == self.new_macro_code)
                            .map(|(_, n)| *n)
                            .unwrap_or("Select");
                        egui::ComboBox::from_id_salt("macro_code")
                            .width(105.0)
                            .selected_text(cur_lbl)
                            .show_ui(ui, |ui| {
                                for &(code, name) in list {
                                    ui.selectable_value(&mut self.new_macro_code, code, name);
                                }
                            });

                        ui.add(egui::DragValue::new(&mut self.new_macro_delay).range(0..=4095).suffix(" ms"));
                    });

                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.new_macro_pair, "Insert Press + Release pair");
                        if !self.new_macro_pair {
                            ui.checkbox(&mut self.new_macro_release, "Release (UP)");
                        }
                        if ui.button("Add Event").clicked() {
                            if self.new_macro_pair && self.state.macros[idx].events.len() + 2 <= MACRO_MAX_EVENTS {
                                self.state.macros[idx].events.push(MacroEvent {
                                    kind: self.new_macro_kind,
                                    release: false,
                                    delay_ms: self.new_macro_delay,
                                    code: self.new_macro_code,
                                });
                                self.state.macros[idx].events.push(MacroEvent {
                                    kind: self.new_macro_kind,
                                    release: true,
                                    delay_ms: 25,
                                    code: self.new_macro_code,
                                });
                                self.persist_state();
                            } else if !self.new_macro_pair && self.state.macros[idx].events.len() < MACRO_MAX_EVENTS {
                                self.state.macros[idx].events.push(MacroEvent {
                                    kind: self.new_macro_kind,
                                    release: self.new_macro_release,
                                    delay_ms: self.new_macro_delay,
                                    code: self.new_macro_code,
                                });
                                self.persist_state();
                            }
                        }
                    });

                    ui.add_space(8.0);
                    let mut remove_ev = None;
                    egui::ScrollArea::vertical().max_height(310.0).show(ui, |ui| {
                        for (ei, ev) in self.state.macros[idx].events.iter().enumerate() {
                            well_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(format!("{:>3}.", ei + 1)).monospace().color(TEXT_4));
                                    ui.label(egui::RichText::new(macro_event_label(ev)).monospace().size(12.0).color(if ev.release { WARN } else { OK }));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("×").clicked() {
                                            remove_ev = Some(ei);
                                        }
                                    });
                                });
                            });
                            ui.add_space(2.0);
                        }
                    });
                    if let Some(ei) = remove_ev {
                        self.state.macros[idx].events.remove(ei);
                        self.persist_state();
                    }
                } else {
                    ui.label(egui::RichText::new("Select or create a macro slot on the left.").color(TEXT_3));
                }
            });
        });
    }

    fn render_windows_and_hid(&mut self, ui: &mut egui::Ui, snap: &crate::hid_win::DeviceSnapshot) {
        let acc = accent_color(self.state.accent);
        ui.columns(2, |cols| {
            // Left: Universal Windows mouse settings (works on ANY mouse!)
            panel_frame().show(&mut cols[0], |ui| {
                ui.horizontal(|ui| {
                    section_heading(
                        ui,
                        "Universal Windows Mouse Settings",
                        "Applies system-wide via Win32 — works with your Sentinel and any mouse",
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Reload").clicked() {
                            self.win_mouse = read_system_mouse();
                            self.win_mouse_dirty = false;
                        }
                    });
                });

                let mut ch = false;
                ui.label(egui::RichText::new("Pointer Speed (Windows 1–20, default 10)").size(12.0).color(TEXT_2));
                if ui.add(egui::Slider::new(&mut self.win_mouse.pointer_speed, 1..=20)).changed() {
                    ch = true;
                }
                ui.add_space(6.0);
                if ui.checkbox(&mut self.win_mouse.enhance_precision, "Enhance Pointer Precision (acceleration)").changed() {
                    ch = true;
                }
                if ui.checkbox(&mut self.win_mouse.swap_buttons, "Swap primary left / right buttons").changed() {
                    ch = true;
                }
                ui.add_space(6.0);
                if ui.checkbox(&mut self.win_mouse.scroll_one_page, "Scroll one full page per wheel notch").changed() {
                    ch = true;
                }
                if !self.win_mouse.scroll_one_page {
                    if ui.add(egui::Slider::new(&mut self.win_mouse.scroll_lines, 1..=100).text("Scroll lines")).changed() {
                        ch = true;
                    }
                }
                ui.add_space(6.0);
                if ui.add(egui::Slider::new(&mut self.win_mouse.double_click_ms, 200..=900).text("Double-click speed").suffix(" ms")).changed() {
                    ch = true;
                }
                if ch {
                    self.win_mouse_dirty = true;
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let btn = egui::Button::new(
                        egui::RichText::new(if self.win_mouse_dirty { "Apply Windows Settings ●" } else { "Apply Windows Settings" })
                            .strong()
                            .color(on_accent(self.state.accent)),
                    )
                    .fill(acc);
                    if ui.add(btn).clicked() {
                        match apply_system_mouse(&self.win_mouse) {
                            Ok(()) => {
                                self.win_mouse_dirty = false;
                                self.set_toast(true, "Windows mouse settings updated");
                            }
                            Err(e) => self.set_toast(false, e),
                        }
                    }

                    // Double-click test pad
                    let (pad, resp) = ui.allocate_exact_size(Vec2::new(140.0, 32.0), Sense::click());
                    ui.painter().rect_filled(pad, 6, WELL);
                    ui.painter().rect_stroke(pad, 6, Stroke::new(1.0_f32, LINE_2), egui::StrokeKind::Middle);
                    let lbl = match self.dbl_click_result {
                        Some((ms, true)) => format!("OK · {ms}ms"),
                        Some((ms, false)) => format!("Slow · {ms}ms"),
                        None => "Double-Click Test".into(),
                    };
                    ui.painter().text(
                        pad.center(),
                        egui::Align2::CENTER_CENTER,
                        lbl,
                        egui::FontId::proportional(11.0),
                        match self.dbl_click_result {
                            Some((_, true)) => OK,
                            Some((_, false)) => WARN,
                            None => TEXT_2,
                        },
                    );
                    if resp.clicked() {
                        let now = Instant::now();
                        if let Some(prev) = self.dbl_click_last {
                            let ms = now.duration_since(prev).as_millis();
                            if ms <= 1500 {
                                let ok = ms <= self.win_mouse.double_click_ms as u128;
                                self.dbl_click_result = Some((ms, ok));
                                self.dbl_click_last = None;
                            } else {
                                self.dbl_click_last = Some(now);
                            }
                        } else {
                            self.dbl_click_last = Some(now);
                        }
                    }
                });
            });

            // Right: Detected HID interfaces
            panel_frame().show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    section_heading(ui, "Detected HID Interfaces", "Sentinel (248A:5B2F / 5B2E) and all other mice on this PC");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Rescan").clicked() {
                            self.bridge.send(HidCommand::Rescan);
                        }
                    });
                });
                egui::ScrollArea::vertical().max_height(250.0).show(ui, |ui| {
                    for col in &snap.collections {
                        well_frame().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("{:04X}:{:04X}", col.vid, col.pid))
                                        .monospace()
                                        .strong()
                                        .color(if col.vid == 0x248A { acc } else { TEXT_1 }),
                                );
                                pill_badge(ui, col.role, TEXT_2, SOLID_2, LINE_2);
                            });
                            ui.label(
                                egui::RichText::new(format!(
                                    "{}{}FW 0x{:04X} · UP 0x{:04X} · U 0x{:02X} · In {} · Out {} · Feat {}",
                                    col.product,
                                    if col.product.is_empty() { "" } else { " · " },
                                    col.version,
                                    col.usage_page,
                                    col.usage,
                                    col.input_len,
                                    col.output_len,
                                    col.feature_len
                                ))
                                .monospace()
                                .size(10.5)
                                .color(TEXT_3),
                            );
                        });
                        ui.add_space(3.0);
                    }
                    if snap.collections.is_empty() {
                        ui.label(egui::RichText::new("No HID mice detected.").color(TEXT_3));
                    }
                });
            });
        });

        ui.add_space(12.0);

        // Raw HID Packet Log
        panel_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                section_heading(ui, "Raw HID Packet Inspector", "Every 33-byte Feature Report 0x0C sent/received");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Clear Log").clicked() {
                        self.bridge.clear_logs();
                    }
                    if ui.button("Send Ping (0x0F)").clicked() {
                        self.bridge.send(HidCommand::Ping);
                    }
                    if ui.button("Send Status Query (0x20)").clicked() {
                        self.bridge.send(HidCommand::QueryStatus);
                    }
                });
            });
            let logs = self.bridge.logs();
            egui::ScrollArea::vertical().max_height(210.0).stick_to_bottom(true).show(ui, |ui| {
                for entry in &logs {
                    let col = match entry.direction {
                        "TX" => INFO,
                        "RX" => OK,
                        "ERR" => BAD,
                        _ => TEXT_3,
                    };
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&entry.timestamp).monospace().size(10.5).color(TEXT_4));
                        ui.label(egui::RichText::new(format!("{:<4}", entry.direction)).monospace().strong().size(10.5).color(col));
                        ui.label(egui::RichText::new(&entry.summary).size(11.5).color(TEXT_1));
                    });
                    if !entry.hex.is_empty() {
                        ui.label(egui::RichText::new(&entry.hex).monospace().size(10.0).color(TEXT_3));
                    }
                }
                if logs.is_empty() {
                    ui.label(egui::RichText::new("No packets logged yet.").size(12.0).color(TEXT_3));
                }
            });
        });
    }
}

impl eframe::App for SentinelApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_events();
        let snap = self.bridge.snapshot();

        self.render_sidebar(ctx, &snap);
        self.render_topbar(ctx, &snap);
        self.render_bottom_toast(ctx);

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(SOLID_1.gamma_multiply(0.0)).inner_margin(Margin::same(22)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| match self.page {
                    NavPage::Overview => self.render_overview(ui, &snap),
                    NavPage::Dpi => self.render_dpi(ui),
                    NavPage::Lighting => self.render_lighting(ui),
                    NavPage::Performance => self.render_performance(ui),
                    NavPage::Buttons => self.render_buttons(ui),
                    NavPage::Macros => self.render_macros(ui),
                    NavPage::WindowsAndHid => self.render_windows_and_hid(ui, &snap),
                });
            });

        // Periodic repaint for live battery/link updates even when lighting is Off
        ctx.request_repaint_after(Duration::from_millis(500));
    }
}

#[allow(dead_code)]
fn _keep_nearest_dpi_used() {
    let _ = nearest_dpi(800);
}
