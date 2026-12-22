#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod hid_generic;
mod hid_win;
mod profile;
mod protocol;
mod tray_win;
mod win_mouse;

use hid_generic::{enumerate_all_hid, GenericHidManager};
use hid_win::{active_foreground_exe, list_running_apps, HidBridge, HidCommand, HidEvent};
use profile::{
    app_state_path, export_state_json, import_all_official_profiles, import_state_json, load_state,
    save_state, AppState, MouseProfile,
};
use protocol::{InputEvent, MacroDef};
use serde::Deserialize;
use serde_json::json;
use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon, WindowBuilder};
use tray_win::{TrayAction, TrayHandle};
use win_mouse::{apply_system_mouse, read_system_mouse, WinMouseSettings};
use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use wry::http::{header::CONTENT_TYPE, Response, StatusCode};
use wry::WebViewBuilder;

static UI_HTML: &str = include_str!("../ui/index.html");
static UI_CSS: &str = include_str!("../ui/styles.css");
static UI_JS: &str = include_str!("../ui/app.js");
static UI_WEBHID_BRIDGE: &str = include_str!("../ui/webhid-bridge.js");
static UI_UNIVERSAL_JS: &str = include_str!("../ui/universal.js");
static UI_OM_PROTOCOL: &[u8] = include_bytes!("../ui/protocol/om-protocol.js");
static UI_FONT_DM_SANS: &[u8] = include_bytes!("../ui/fonts/DMSans-Variable.ttf");
static UI_LOGO_SVG: &[u8] = include_bytes!("../ui/logo.svg");
static UI_MOUSE_BASE: &[u8] = include_bytes!("../ui/mouse/sentinel-base.png");
static UI_MOUSE_RGB_MASK: &[u8] = include_bytes!("../ui/mouse/sentinel-rgb-mask.png");
static UI_MOUSE_WHEEL_MASK: &[u8] = include_bytes!("../ui/mouse/sentinel-wheel-mask.png");
static APP_ICON_RGBA: &[u8] = include_bytes!("../assets/icon-64.rgba");

enum UserEvent {
    Ipc(String),
    Tick,
    GhidReply { id: u64, ok: bool, payload: serde_json::Value },
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcMessage {
    Ready,
    GhidCall {
        id: u64,
        op: String,
        #[serde(default)]
        path: String,
        #[serde(default, rename = "reportId")]
        report_id: u8,
        #[serde(default)]
        data: Vec<u8>,
    },
    Rescan,
    QueryStatus,
    Ping,
    ClearLogs,
    SaveState { state: AppState },
    ResetProfile,
    ImportOfficialProfiles,
    ExportJson,
    ImportJson { json: String },
    ApplyProfile { profile: MouseProfile },
    SaveAndExit { profile: MouseProfile },
    ApplyDpi { profile: MouseProfile },
    ApplyLighting { profile: MouseProfile },
    ApplyPolling { hz: u16 },
    ApplyLod { mm: u8 },
    ApplyDebounce { ms: u8 },
    ApplyPower { minutes: u8, lights_off_on_move: bool },
    ApplyMotionWake { enabled: bool },
    ApplyButton { index: u8, code: [u8; 3] },
    UploadMacro { #[serde(rename = "macro")] macro_def: MacroDef },
    ReloadWinMouse,
    ApplyWinMouse { win_mouse: WinMouseSettings },
    ListRunningApps,
    OpenConfigFolder,
    OpenWinMouseSettings,
}

fn build_app_icon() -> Option<Icon> {
    Icon::from_rgba(APP_ICON_RGBA.to_vec(), 64, 64).ok()
}

fn enable_dark_titlebar(hwnd: isize) {
    let dark: i32 = 1;
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd as *mut _,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

fn push_js(webview: &wry::WebView, value: &serde_json::Value) {
    if let Ok(encoded) = serde_json::to_string(value) {
        let script = format!("window.__sentinelReceive && window.__sentinelReceive({encoded});");
        let _ = webview.evaluate_script(&script);
    }
}

fn serve_asset(path: &str) -> Response<Cow<'static, [u8]>> {
    let (status, mime, body): (StatusCode, &str, Cow<'static, [u8]>) = match path {
        "/" | "/index.html" => (StatusCode::OK, "text/html; charset=utf-8", Cow::Borrowed(UI_HTML.as_bytes())),
        "/styles.css" => (StatusCode::OK, "text/css; charset=utf-8", Cow::Borrowed(UI_CSS.as_bytes())),
        "/app.js" => (StatusCode::OK, "application/javascript; charset=utf-8", Cow::Borrowed(UI_JS.as_bytes())),
        "/webhid-bridge.js" => (StatusCode::OK, "application/javascript; charset=utf-8", Cow::Borrowed(UI_WEBHID_BRIDGE.as_bytes())),
        "/universal.js" => (StatusCode::OK, "application/javascript; charset=utf-8", Cow::Borrowed(UI_UNIVERSAL_JS.as_bytes())),
        "/protocol/om-protocol.js" => (StatusCode::OK, "application/javascript; charset=utf-8", Cow::Borrowed(UI_OM_PROTOCOL)),
        "/fonts/DMSans-Variable.ttf" => (StatusCode::OK, "font/ttf", Cow::Borrowed(UI_FONT_DM_SANS)),
        "/logo.svg" => (StatusCode::OK, "image/svg+xml", Cow::Borrowed(UI_LOGO_SVG)),
        "/mouse/sentinel-base.png" => (StatusCode::OK, "image/png", Cow::Borrowed(UI_MOUSE_BASE)),
        "/mouse/sentinel-rgb-mask.png" => (StatusCode::OK, "image/png", Cow::Borrowed(UI_MOUSE_RGB_MASK)),
        "/mouse/sentinel-wheel-mask.png" => (StatusCode::OK, "image/png", Cow::Borrowed(UI_MOUSE_WHEEL_MASK)),
        _ => (StatusCode::NOT_FOUND, "text/plain", Cow::Borrowed(b"Not found")),
    };
    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, mime)
        .body(body)
        .unwrap()
}

fn format_tray_tip(snap: &hid_win::DeviceSnapshot) -> String {
    if let Some(st) = &snap.status {
        format!(
            "OmniMouse — {}% ({}) · {}",
            st.battery_percent,
            st.charge_label(),
            st.model_tag
        )
    } else {
        format!("OmniMouse — {}", snap.link_mode.label())
    }
}

fn sync_hw_status_into_state(
    st: &mut AppState,
    snap: &hid_win::DeviceSnapshot,
    last_hw_stage: &mut Option<u8>,
    last_hw_hz: &mut Option<u16>,
) -> Option<(u8, Option<u16>)> {
    let hw = snap.status.as_ref()?;
    if !hw.linked {
        return None;
    }
    let stage_changed = *last_hw_stage != Some(hw.active_stage);
    let hz_changed = hw.polling_hz.is_some() && *last_hw_hz != hw.polling_hz;
    if !stage_changed && !hz_changed {
        return None;
    }
    *last_hw_stage = Some(hw.active_stage);
    if hw.polling_hz.is_some() {
        *last_hw_hz = hw.polling_hz;
    }
    let idx = st.active_profile;
    let prof = st.profiles.get_mut(idx)?;
    if stage_changed {
        prof.dpi.active_stage = hw.active_stage;
    }
    if hz_changed {
        if let Some(hz) = hw.polling_hz {
            prof.polling_hz = hz;
        }
    }
    Some((prof.dpi.active_stage, hw.polling_hz))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut builder = WindowBuilder::new()
        .with_title("OmniMouse — Universal Mouse Studio")
        .with_inner_size(LogicalSize::new(1260.0, 820.0))
        .with_min_inner_size(LogicalSize::new(980.0, 650.0));
    if let Some(icon) = build_app_icon() {
        builder = builder.with_window_icon(Some(icon));
    }
    let window = builder.build(&event_loop)?;
    enable_dark_titlebar(window.hwnd());

    let bridge = HidBridge::spawn();
    let ghid = Arc::new(GenericHidManager::new());
    let initial_state = load_state();
    let initial_tray_on = initial_state.tray_mode;
    let app_state = Rc::new(RefCell::new(initial_state));

    let mut tray = if initial_tray_on {
        let t = TrayHandle::start(format_tray_tip(&bridge.snapshot()));
        {
            let st = app_state.borrow();
            t.set_profiles(st.profiles.iter().map(|p| p.name.clone()).collect(), st.active_profile);
        }
        t
    } else {
        TrayHandle::inactive()
    };
    let mut low_batt_notified = false;
    let mut last_tray_tip = String::new();
    let mut last_hw_stage: Option<u8> = None;
    let mut last_hw_hz: Option<u16> = None;
    let mut last_fg_check = Instant::now();
    let mut last_switched_profile: Option<usize> = None;

    let ipc_proxy = event_loop.create_proxy();
    let webview = WebViewBuilder::new()
        .with_background_color((13, 15, 19, 255))
        .with_custom_protocol("app".into(), |_id, req| {
            serve_asset(req.uri().path())
        })
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.body().clone()));
        })
        .with_url("http://app.localhost/index.html")
        .build(&window)?;

    let tick_proxy = proxy.clone();
    thread::Builder::new()
        .name("sentinel-ui-tick".into())
        .spawn(move || loop {
            thread::sleep(Duration::from_millis(450));
            if tick_proxy.send_event(UserEvent::Tick).is_err() {
                break;
            }
        })?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                if app_state.borrow().tray_mode && tray.is_active() {
                    window.set_visible(false);
                } else {
                    ghid.close_all();
                    tray.stop();
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(UserEvent::GhidReply { id, ok, payload }) => {
                if let Ok(encoded) = serde_json::to_string(&payload) {
                    let script = format!(
                        "window.__nativeHidResolve && window.__nativeHidResolve({id}, {ok}, {encoded});"
                    );
                    let _ = webview.evaluate_script(&script);
                }
            }
            Event::UserEvent(UserEvent::Tick) => {
                // Handle tray menu actions
                while let Ok(action) = tray.rx.try_recv() {
                    match action {
                        TrayAction::OpenWindow => {
                            window.set_visible(true);
                            window.set_focus();
                        }
                        TrayAction::RefreshStatus => bridge.send(HidCommand::QueryStatus),
                        TrayAction::SwitchProfile(pi) => {
                            let prof_opt = {
                                let mut st = app_state.borrow_mut();
                                if pi < st.profiles.len() {
                                    st.active_profile = pi;
                                    let _ = save_state(&st);
                                    Some((st.profiles[pi].clone(), st.profiles.iter().map(|p| p.name.clone()).collect::<Vec<_>>()))
                                } else {
                                    None
                                }
                            };
                            if let Some((profile, names)) = prof_opt {
                                tray.set_profiles(names, pi);
                                bridge.send(HidCommand::ApplyProfile(profile));
                                push_js(&webview, &json!({
                                    "type": "auto_switched",
                                    "profile_index": pi,
                                    "exe": "tray menu",
                                }));
                            }
                        }
                        TrayAction::LedOff => {
                            let prof_opt = {
                                let mut st = app_state.borrow_mut();
                                let idx = st.active_profile;
                                if let Some(p) = st.profiles.get_mut(idx) {
                                    p.lighting.mode = protocol::LightingMode::Off;
                                    let cloned = p.clone();
                                    let _ = save_state(&st);
                                    Some(cloned)
                                } else {
                                    None
                                }
                            };
                            if let Some(p) = prof_opt {
                                bridge.send(HidCommand::ApplyLighting(p));
                                push_js(&webview, &json!({
                                    "type": "imported_profiles",
                                    "state": &*app_state.borrow(),
                                }));
                            }
                        }
                        TrayAction::ExitApp => {
                            ghid.close_all();
                            tray.stop();
                            *control_flow = ControlFlow::Exit;
                            return;
                        }
                    }
                }

                // Handle HID events
                for ev in bridge.poll_events() {
                    match ev {
                        HidEvent::Toast { ok, message } => {
                            push_js(&webview, &json!({ "type": "toast", "ok": ok, "message": message }));
                        }
                        HidEvent::ReadyToExit { ok, message } => {
                            let _ = ok;
                            let _ = message;
                            ghid.close_all();
                            tray.stop();
                            *control_flow = ControlFlow::Exit;
                            return;
                        }
                        HidEvent::LiveInput(InputEvent::DpiOrPollingChanged { active_stage, polling_hz }) => {
                            {
                                let mut st = app_state.borrow_mut();
                                let idx = st.active_profile;
                                if let Some(p) = st.profiles.get_mut(idx) {
                                    p.dpi.active_stage = active_stage;
                                    if let Some(hz) = polling_hz {
                                        p.polling_hz = hz;
                                    }
                                }
                            }
                            push_js(&webview, &json!({
                                "type": "live_input",
                                "active_stage": active_stage,
                                "polling_hz": polling_hz,
                            }));
                        }
                    }
                }

                let snap = bridge.snapshot();
                if let Some((active_stage, polling_hz)) = sync_hw_status_into_state(
                    &mut app_state.borrow_mut(),
                    &snap,
                    &mut last_hw_stage,
                    &mut last_hw_hz,
                ) {
                    push_js(&webview, &json!({
                        "type": "live_input",
                        "active_stage": active_stage,
                        "polling_hz": polling_hz,
                    }));
                }
                if tray.is_active() {
                    let tip = format_tray_tip(&snap);
                    if tip != last_tray_tip {
                        tray.set_tooltip(tip.clone());
                        last_tray_tip = tip;
                    }
                    if app_state.borrow().low_battery_alert {
                        if let Some(st) = &snap.status {
                            if st.charge_state == 0 && st.battery_percent <= 20 && !low_batt_notified {
                                low_batt_notified = true;
                                tray.notify_low_battery(
                                    "Cosmic Byte Sentinel — Low Battery".into(),
                                    format!("Battery is at {}%. Connect USB cable to charge.", st.battery_percent),
                                );
                            } else if st.battery_percent >= 30 || st.charge_state != 0 {
                                low_batt_notified = false;
                            }
                        }
                    }
                }

                // Opt-in foreground app profile auto-switching (checked every 2 seconds)
                let should_watch = app_state.borrow().auto_switch_enabled;
                if !should_watch {
                    last_switched_profile = None;
                }
                if should_watch && last_fg_check.elapsed() >= Duration::from_secs(2) {
                    last_fg_check = Instant::now();
                    if let Some(exe) = active_foreground_exe() {
                        let matched_idx = {
                            let st = app_state.borrow();
                            st.app_rules
                                .iter()
                                .find(|r| !r.exe_name.trim().is_empty() && r.exe_name.trim().eq_ignore_ascii_case(&exe))
                                .map(|r| r.profile_index)
                                .filter(|&idx| idx < st.profiles.len())
                        };
                        let target_idx = if matched_idx.is_some() {
                            matched_idx
                        } else if exe != "omnimouse.exe" && exe != "sentinel-control.exe" {
                            let fb = app_state.borrow().fallback_profile;
                            Some(fb.min(app_state.borrow().profiles.len().saturating_sub(1)))
                        } else {
                            None
                        };
                        if let Some(ti) = target_idx {
                            if last_switched_profile != Some(ti) {
                                last_switched_profile = Some(ti);
                                let profile = {
                                    let mut st = app_state.borrow_mut();
                                    st.active_profile = ti;
                                    st.profiles[ti].clone()
                                };
                                bridge.send(HidCommand::ApplyProfile(profile.clone()));
                                push_js(&webview, &json!({
                                    "type": "auto_switched",
                                    "profile_index": ti,
                                    "exe": exe,
                                }));
                            }
                        }
                    }
                }

                let in_events = ghid.drain_input_events();
                if !in_events.is_empty() {
                    if let Ok(encoded) = serde_json::to_string(&in_events) {
                        let script = format!("window.__nativeHidInput && window.__nativeHidInput({encoded});");
                        let _ = webview.evaluate_script(&script);
                    }
                }

                push_js(&webview, &json!({
                    "type": "snapshot",
                    "snapshot": snap,
                    "logs": bridge.logs(),
                }));
            }
            Event::UserEvent(UserEvent::Ipc(raw)) => {
                let Ok(msg) = serde_json::from_str::<IpcMessage>(&raw) else {
                    return;
                };
                match msg {
                    IpcMessage::Ready => {
                        let snap = bridge.snapshot();
                        let _ = sync_hw_status_into_state(
                            &mut app_state.borrow_mut(),
                            &snap,
                            &mut last_hw_stage,
                            &mut last_hw_hz,
                        );
                        push_js(&webview, &json!({
                            "type": "init",
                            "state": &*app_state.borrow(),
                            "snapshot": snap,
                            "logs": bridge.logs(),
                            "win_mouse": read_system_mouse(),
                        }));
                    }
                    IpcMessage::GhidCall { id, op, path, report_id, data } => {
                        let mgr = Arc::clone(&ghid);
                        let pxy = proxy.clone();
                        let _ = thread::Builder::new().name("omnimouse-ghid-op".into()).spawn(move || {
                            let (ok, payload) = match op.as_str() {
                                "list" => {
                                    let devs = enumerate_all_hid();
                                    (true, serde_json::to_value(devs).unwrap_or(json!([])))
                                }
                                "open" => match mgr.open(&path) {
                                    Ok(()) => (true, json!(null)),
                                    Err(e) => (false, json!(e)),
                                },
                                "close" => {
                                    mgr.close(&path);
                                    (true, json!(null))
                                }
                                "close_all" => {
                                    mgr.close_all();
                                    (true, json!(null))
                                }
                                "send_feature" => match mgr.send_feature(&path, report_id, &data) {
                                    Ok(()) => (true, json!(null)),
                                    Err(e) => (false, json!(e)),
                                },
                                "receive_feature" => match mgr.receive_feature(&path, report_id) {
                                    Ok(bytes) => (true, json!(bytes)),
                                    Err(e) => (false, json!(e)),
                                },
                                "send_report" => match mgr.send_report(&path, report_id, &data) {
                                    Ok(()) => (true, json!(null)),
                                    Err(e) => (false, json!(e)),
                                },
                                _ => (false, json!(format!("Unknown HID op: {op}"))),
                            };
                            let _ = pxy.send_event(UserEvent::GhidReply { id, ok, payload });
                        });
                    }
                    IpcMessage::Rescan => bridge.send(HidCommand::Rescan),
                    IpcMessage::QueryStatus => bridge.send(HidCommand::QueryStatus),
                    IpcMessage::Ping => bridge.send(HidCommand::Ping),
                    IpcMessage::ClearLogs => bridge.clear_logs(),
                    IpcMessage::SaveState { state } => {
                        let want_tray = state.tray_mode;
                        if let Err(e) = save_state(&state) {
                            push_js(&webview, &json!({ "type": "toast", "ok": false, "message": e }));
                        }
                        *app_state.borrow_mut() = state;
                        {
                            let st = app_state.borrow();
                            tray.set_profiles(st.profiles.iter().map(|p| p.name.clone()).collect(), st.active_profile);
                        }
                        // Dynamically toggle Win32 tray icon when user flips setting
                        if want_tray && !tray.is_active() {
                            let tip = format_tray_tip(&bridge.snapshot());
                            tray = TrayHandle::start(tip.clone());
                            let st = app_state.borrow();
                            tray.set_profiles(st.profiles.iter().map(|p| p.name.clone()).collect(), st.active_profile);
                            last_tray_tip = tip;
                        } else if !want_tray && tray.is_active() {
                            tray.stop();
                            last_tray_tip.clear();
                        }
                    }
                    IpcMessage::ResetProfile => {
                        let (st_snapshot, auto_prof) = {
                            let mut st = app_state.borrow_mut();
                            let idx = st.active_profile;
                            let name = st.profiles[idx].name.clone();
                            let mut fresh = MouseProfile::default();
                            fresh.name = name;
                            st.profiles[idx] = fresh.clone();
                            let _ = save_state(&st);
                            (st.clone(), if st.auto_apply { Some(fresh) } else { None })
                        };
                        if let Some(p) = auto_prof {
                            bridge.send(HidCommand::ApplyProfile(p));
                        }
                        push_js(&webview, &json!({ "type": "imported_profiles", "state": st_snapshot }));
                        push_js(&webview, &json!({ "type": "toast", "ok": true, "message": "Profile reset to defaults" }));
                    }
                    IpcMessage::ImportOfficialProfiles => {
                        let imported = import_all_official_profiles();
                        if imported.is_empty() {
                            push_js(&webview, &json!({ "type": "toast", "ok": false, "message": "No official Sentinel .psf profiles found" }));
                        } else {
                            let (st_snapshot, auto_prof) = {
                                let mut st = app_state.borrow_mut();
                                for (i, p) in imported.into_iter().take(5).enumerate() {
                                    if i < st.profiles.len() {
                                        st.profiles[i] = p;
                                    } else {
                                        st.profiles.push(p);
                                    }
                                }
                                let _ = save_state(&st);
                                let idx = st.active_profile;
                                let ap = if st.auto_apply { st.profiles.get(idx).cloned() } else { None };
                                (st.clone(), ap)
                            };
                            if let Some(p) = auto_prof {
                                bridge.send(HidCommand::ApplyProfile(p));
                            }
                            push_js(&webview, &json!({ "type": "imported_profiles", "state": st_snapshot }));
                            push_js(&webview, &json!({ "type": "toast", "ok": true, "message": "Imported official Cosmic Byte Sentinel profiles" }));
                        }
                    }
                    IpcMessage::ExportJson => {
                        match export_state_json(&app_state.borrow()) {
                            Ok(payload) => push_js(&webview, &json!({ "type": "export_json_ready", "json": payload })),
                            Err(e) => push_js(&webview, &json!({ "type": "toast", "ok": false, "message": e })),
                        }
                    }
                    IpcMessage::ImportJson { json } => {
                        match import_state_json(&json) {
                            Ok(st) => {
                                let want_tray = st.tray_mode;
                                let auto_prof = if st.auto_apply {
                                    st.profiles.get(st.active_profile).cloned()
                                } else {
                                    None
                                };
                                *app_state.borrow_mut() = st.clone();
                                let _ = save_state(&st);
                                if want_tray && !tray.is_active() {
                                    let tip = format_tray_tip(&bridge.snapshot());
                                    tray = TrayHandle::start(tip.clone());
                                    last_tray_tip = tip;
                                } else if !want_tray && tray.is_active() {
                                    tray.stop();
                                    last_tray_tip.clear();
                                }
                                if let Some(p) = auto_prof {
                                    bridge.send(HidCommand::ApplyProfile(p));
                                }
                                push_js(&webview, &json!({ "type": "imported_profiles", "state": st }));
                                push_js(&webview, &json!({ "type": "toast", "ok": true, "message": "Backup imported cleanly" }));
                            }
                            Err(e) => push_js(&webview, &json!({ "type": "toast", "ok": false, "message": e })),
                        }
                    }
                    IpcMessage::ApplyProfile { profile } => bridge.send(HidCommand::ApplyProfile(profile)),
                    IpcMessage::SaveAndExit { profile } => {
                        let _ = save_state(&app_state.borrow());
                        push_js(&webview, &json!({ "type": "toast", "ok": true, "message": "Writing to onboard memory & exiting…" }));
                        bridge.send(HidCommand::ApplyAndExit(profile));
                    }
                    IpcMessage::ApplyDpi { profile } => bridge.send(HidCommand::ApplyDpi(profile)),
                    IpcMessage::ApplyLighting { profile } => bridge.send(HidCommand::ApplyLighting(profile)),
                    IpcMessage::ApplyPolling { hz } => bridge.send(HidCommand::ApplyPolling(hz)),
                    IpcMessage::ApplyLod { mm } => bridge.send(HidCommand::ApplyLiftOff(mm)),
                    IpcMessage::ApplyDebounce { ms } => bridge.send(HidCommand::ApplyDebounce(ms)),
                    IpcMessage::ApplyPower { minutes, lights_off_on_move } => {
                        bridge.send(HidCommand::ApplyPower(minutes, lights_off_on_move));
                    }
                    IpcMessage::ApplyMotionWake { enabled } => bridge.send(HidCommand::ApplyMotionWake(enabled)),
                    IpcMessage::ApplyButton { index, code } => bridge.send(HidCommand::ApplyButton(index, code)),
                    IpcMessage::UploadMacro { macro_def } => bridge.send(HidCommand::UploadMacro(macro_def)),
                    IpcMessage::ReloadWinMouse => {
                        push_js(&webview, &json!({ "type": "win_mouse", "win_mouse": read_system_mouse() }));
                    }
                    IpcMessage::ApplyWinMouse { win_mouse } => match apply_system_mouse(&win_mouse) {
                        Ok(()) => push_js(&webview, &json!({ "type": "toast", "ok": true, "message": "Windows mouse settings updated" })),
                        Err(e) => push_js(&webview, &json!({ "type": "toast", "ok": false, "message": e })),
                    },
                    IpcMessage::ListRunningApps => {
                        let apps = list_running_apps();
                        push_js(&webview, &json!({ "type": "running_apps", "apps": apps }));
                    }
                    IpcMessage::OpenConfigFolder => {
                        let p = app_state_path();
                        let dir = p.parent().unwrap_or(std::path::Path::new("."));
                        let _ = std::fs::create_dir_all(dir);
                        let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
                    }
                    IpcMessage::OpenWinMouseSettings => {
                        let _ = std::process::Command::new("explorer.exe")
                            .arg("ms-settings:mousetouchpad")
                            .spawn();
                    }
                }
            }
            _ => {}
        }
    });
}
