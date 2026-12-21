#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod hid_win;
mod profile;
mod protocol;
mod win_mouse;

use hid_win::{HidBridge, HidCommand, HidEvent};
use profile::{import_all_official_profiles, load_state, save_state, AppState, MouseProfile};
use protocol::{InputEvent, MacroDef};
use serde::Deserialize;
use serde_json::json;
use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::thread;
use std::time::Duration;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon, WindowBuilder};
use win_mouse::{apply_system_mouse, read_system_mouse, WinMouseSettings};
use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use wry::http::{header::CONTENT_TYPE, Response, StatusCode};
use wry::WebViewBuilder;

static UI_HTML: &str = include_str!("../ui/index.html");
static UI_CSS: &str = include_str!("../ui/styles.css");
static UI_JS: &str = include_str!("../ui/app.js");
static UI_FONT_DM_SANS: &[u8] = include_bytes!("../ui/fonts/DMSans-Variable.ttf");

enum UserEvent {
    Ipc(String),
    Tick,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcMessage {
    Ready,
    Rescan,
    QueryStatus,
    Ping,
    ClearLogs,
    SaveState { state: AppState },
    ResetProfile,
    ImportOfficialProfiles,
    ApplyProfile { profile: MouseProfile },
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
}

fn build_app_icon() -> Option<Icon> {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let nx = (x as f32 / (size - 1) as f32) * 2.0 - 1.0;
            let ny = (y as f32 / (size - 1) as f32) * 2.0 - 1.0;
            let idx = (y * size + x) * 4;
            let corner = nx.abs().max(ny.abs());
            if corner <= 0.94 {
                rgba[idx] = 0x10;
                rgba[idx + 1] = 0x13;
                rgba[idx + 2] = 0x17;
                rgba[idx + 3] = 0xFF;
                let mx = nx / 0.44;
                let my = ny / 0.68;
                let d = mx * mx + my * my;
                if d <= 1.0 {
                    rgba[idx] = 0x1C;
                    rgba[idx + 1] = 0x20;
                    rgba[idx + 2] = 0x27;
                    if d >= 0.78 {
                        rgba[idx] = 0x5D;
                        rgba[idx + 1] = 0xDE;
                        rgba[idx + 2] = 0x89;
                    }
                    if nx.abs() < 0.09 && ny > -0.46 && ny < -0.10 {
                        rgba[idx] = 0x5D;
                        rgba[idx + 1] = 0xDE;
                        rgba[idx + 2] = 0x89;
                    }
                    if nx.abs() < 0.025 && ny < 0.0 && ny > -0.68 {
                        rgba[idx] = 0x0B;
                        rgba[idx + 1] = 0x0D;
                        rgba[idx + 2] = 0x0F;
                    }
                }
            }
        }
    }
    Icon::from_rgba(rgba, size as u32, size as u32).ok()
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
        "/fonts/DMSans-Variable.ttf" => (StatusCode::OK, "font/ttf", Cow::Borrowed(UI_FONT_DM_SANS)),
        _ => (StatusCode::NOT_FOUND, "text/plain", Cow::Borrowed(b"Not found")),
    };
    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, mime)
        .body(body)
        .unwrap()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut builder = WindowBuilder::new()
        .with_title("Sentinel Control — Cosmic Byte Sentinel")
        .with_inner_size(LogicalSize::new(1240.0, 800.0))
        .with_min_inner_size(LogicalSize::new(960.0, 640.0));
    if let Some(icon) = build_app_icon() {
        builder = builder.with_window_icon(Some(icon));
    }
    let window = builder.build(&event_loop)?;
    enable_dark_titlebar(window.hwnd());

    let bridge = HidBridge::spawn();
    let app_state = Rc::new(RefCell::new(load_state()));

    let ipc_proxy = event_loop.create_proxy();
    let webview = WebViewBuilder::new()
        .with_background_color((12, 13, 15, 255))
        .with_custom_protocol("app".into(), |_id, req| {
            let path = req.uri().path();
            serve_asset(path)
        })
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.body().clone()));
        })
        .with_url("http://app.localhost/index.html")
        .build(&window)?;

    // Periodic UI tick to stream live battery, link state, input reports, and packet logs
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
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::Tick) => {
                for ev in bridge.poll_events() {
                    match ev {
                        HidEvent::Toast { ok, message } => {
                            push_js(&webview, &json!({ "type": "toast", "ok": ok, "message": message }));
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
                push_js(&webview, &json!({
                    "type": "snapshot",
                    "snapshot": bridge.snapshot(),
                    "logs": bridge.logs(),
                }));
            }
            Event::UserEvent(UserEvent::Ipc(raw)) => {
                let Ok(msg) = serde_json::from_str::<IpcMessage>(&raw) else {
                    return;
                };
                match msg {
                    IpcMessage::Ready => {
                        push_js(&webview, &json!({
                            "type": "init",
                            "state": &*app_state.borrow(),
                            "snapshot": bridge.snapshot(),
                            "logs": bridge.logs(),
                            "win_mouse": read_system_mouse(),
                        }));
                    }
                    IpcMessage::Rescan => bridge.send(HidCommand::Rescan),
                    IpcMessage::QueryStatus => bridge.send(HidCommand::QueryStatus),
                    IpcMessage::Ping => bridge.send(HidCommand::Ping),
                    IpcMessage::ClearLogs => bridge.clear_logs(),
                    IpcMessage::SaveState { state } => {
                        if let Err(e) = save_state(&state) {
                            push_js(&webview, &json!({ "type": "toast", "ok": false, "message": e }));
                        }
                        *app_state.borrow_mut() = state;
                    }
                    IpcMessage::ResetProfile => {
                        let mut st = app_state.borrow_mut();
                        let idx = st.active_profile;
                        let name = st.profiles[idx].name.clone();
                        let mut fresh = MouseProfile::default();
                        fresh.name = name;
                        st.profiles[idx] = fresh;
                        let _ = save_state(&st);
                        push_js(&webview, &json!({ "type": "imported_profiles", "state": &*st }));
                        push_js(&webview, &json!({ "type": "toast", "ok": true, "message": "Profile reset to defaults" }));
                    }
                    IpcMessage::ImportOfficialProfiles => {
                        let imported = import_all_official_profiles();
                        if imported.is_empty() {
                            push_js(&webview, &json!({ "type": "toast", "ok": false, "message": "No official Sentinel .psf profiles found" }));
                        } else {
                            let mut st = app_state.borrow_mut();
                            for (i, p) in imported.into_iter().take(5).enumerate() {
                                if i < st.profiles.len() {
                                    st.profiles[i] = p;
                                } else {
                                    st.profiles.push(p);
                                }
                            }
                            let _ = save_state(&st);
                            push_js(&webview, &json!({ "type": "imported_profiles", "state": &*st }));
                            push_js(&webview, &json!({ "type": "toast", "ok": true, "message": "Imported official Cosmic Byte Sentinel profiles" }));
                        }
                    }
                    IpcMessage::ApplyProfile { profile } => bridge.send(HidCommand::ApplyProfile(profile)),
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
                }
            }
            _ => {}
        }
    });
}
