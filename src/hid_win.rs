//! Native Windows HID transport for Cosmic Byte Sentinel (`0x248A:0x5B2F` wireless
//! receiver and `0x248A:0x5B2E` wired USB) plus universal HID mouse discovery.

use crate::protocol::{
    build_button_data, build_debounce_data, build_dpi_colors_data, build_dpi_stages_data,
    build_lift_off_data, build_lighting_data, build_macro_chunks, build_motion_wake_data,
    build_ping, build_polling_data, build_power_data, build_request, build_status_query, cmd,
    decode_input_event, decode_status, format_hex, DeviceStatus, InputEvent, MacroDef,
    PID_RECEIVER, PID_WIRED, REPORT_ID, REPORT_LEN, VENDOR_ID, USAGE_PAGE_VENDOR, USAGE_VENDOR,
};
use crate::profile::MouseProfile;
use serde::Serialize;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
    SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT,
    SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W,
};
use windows_sys::Win32::Devices::HumanInterfaceDevice::{
    HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetFeature, HidD_GetHidGuid,
    HidD_GetPreparsedData, HidD_GetProductString, HidD_SetFeature, HidP_GetCaps, HIDD_ATTRIBUTES,
    HIDP_CAPS,
};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, ReadFile, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};

const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;

#[derive(Debug, Clone, Serialize)]
pub struct HidCollectionInfo {
    pub path: String,
    pub vid: u16,
    pub pid: u16,
    pub version: u16,
    pub usage_page: u16,
    pub usage: u16,
    pub input_len: u16,
    pub output_len: u16,
    pub feature_len: u16,
    pub product: String,
    pub role: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct PacketLogEntry {
    pub timestamp: String,
    pub direction: &'static str, // "TX" | "RX" | "ERR" | "INFO"
    pub summary: String,
    pub hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum LinkMode {
    Disconnected,
    #[serde(rename = "2.4 GHz Wireless")]
    WirelessReceiver,
    #[serde(rename = "Wired USB")]
    WiredUsb,
}

impl LinkMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Disconnected => "Disconnected",
            Self::WirelessReceiver => "2.4 GHz Wireless",
            Self::WiredUsb => "Wired USB",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceSnapshot {
    pub link_mode: LinkMode,
    pub active_path: Option<String>,
    pub status: Option<DeviceStatus>,
    pub collections: Vec<HidCollectionInfo>,
    #[serde(skip)]
    pub last_event: Option<InputEvent>,
    pub last_error: Option<String>,
    #[serde(skip)]
    pub last_updated: Option<Instant>,
}

impl Default for DeviceSnapshot {
    fn default() -> Self {
        Self {
            link_mode: LinkMode::Disconnected,
            active_path: None,
            status: None,
            collections: Vec::new(),
            last_event: None,
            last_error: None,
            last_updated: None,
        }
    }
}

pub enum HidCommand {
    Rescan,
    QueryStatus,
    Ping,
    ApplyProfile(MouseProfile),
    ApplyAndExit(MouseProfile),
    ApplyDpi(MouseProfile),
    ApplyLighting(MouseProfile),
    ApplyPolling(u16),
    ApplyLiftOff(u8),
    ApplyDebounce(u8),
    ApplyPower(u8, bool),
    ApplyMotionWake(bool),
    ApplyButton(u8, [u8; 3]),
    UploadMacro(MacroDef),
    Shutdown,
}

#[derive(Debug, Clone)]
pub enum HidEvent {
    Toast { ok: bool, message: String },
    LiveInput(InputEvent),
    ReadyToExit { ok: bool, message: String },
}

pub struct HidBridge {
    tx: Sender<HidCommand>,
    pub snapshot: Arc<Mutex<DeviceSnapshot>>,
    pub logs: Arc<Mutex<Vec<PacketLogEntry>>>,
    events: Mutex<Receiver<HidEvent>>,
    stop_flag: Arc<AtomicBool>,
}

impl HidBridge {
    pub fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<HidCommand>();
        let (evt_tx, evt_rx) = mpsc::channel::<HidEvent>();
        let snapshot = Arc::new(Mutex::new(DeviceSnapshot::default()));
        let logs = Arc::new(Mutex::new(Vec::<PacketLogEntry>::new()));
        let stop_flag = Arc::new(AtomicBool::new(false));

        let snap_clone = Arc::clone(&snapshot);
        let logs_clone = Arc::clone(&logs);
        let stop_clone = Arc::clone(&stop_flag);

        thread::Builder::new()
            .name("sentinel-hid-worker".into())
            .spawn(move || {
                worker_loop(rx, evt_tx, snap_clone, logs_clone, stop_clone);
            })
            .expect("spawn HID worker");

        Self {
            tx,
            snapshot,
            logs,
            events: Mutex::new(evt_rx),
            stop_flag,
        }
    }

    pub fn send(&self, cmd: HidCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn poll_events(&self) -> Vec<HidEvent> {
        let mut out = Vec::new();
        if let Ok(rx) = self.events.lock() {
            loop {
                match rx.try_recv() {
                    Ok(ev) => out.push(ev),
                    Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => break,
                }
            }
        }
        out
    }

    pub fn snapshot(&self) -> DeviceSnapshot {
        self.snapshot.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn logs(&self) -> Vec<PacketLogEntry> {
        self.logs.lock().map(|l| l.clone()).unwrap_or_default()
    }

    pub fn clear_logs(&self) {
        if let Ok(mut l) = self.logs.lock() {
            l.clear();
        }
    }
}

impl Drop for HidBridge {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        let _ = self.tx.send(HidCommand::Shutdown);
    }
}

fn push_log(logs: &Arc<Mutex<Vec<PacketLogEntry>>>, dir: &'static str, summary: impl Into<String>, hex: String) {
    let elapsed = START_INSTANT
        .get_or_init(Instant::now)
        .elapsed();
    let secs = elapsed.as_secs();
    let millis = elapsed.subsec_millis();
    let entry = PacketLogEntry {
        timestamp: format!("{:02}:{:02}.{:03}", secs / 60, secs % 60, millis),
        direction: dir,
        summary: summary.into(),
        hex,
    };
    if let Ok(mut l) = logs.lock() {
        l.push(entry);
        if l.len() > 250 {
            let drain = l.len() - 250;
            l.drain(0..drain);
        }
    }
}

static START_INSTANT: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn read_product_string(handle: HANDLE) -> String {
    let mut buf = [0u16; 128];
    let ok = unsafe {
        HidD_GetProductString(
            handle,
            buf.as_mut_ptr() as *mut _,
            (buf.len() * 2) as u32,
        )
    };
    if ok != 0 {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        OsString::from_wide(&buf[..len])
            .to_string_lossy()
            .trim()
            .to_string()
    } else {
        String::new()
    }
}

fn classify_role(vid: u16, pid: u16, usage_page: u16, usage: u16, feat_len: u16, in_len: u16) -> &'static str {
    if vid == VENDOR_ID && (pid == PID_RECEIVER || pid == PID_WIRED) {
        if usage_page == USAGE_PAGE_VENDOR && usage == USAGE_VENDOR && feat_len >= 33 {
            return "Sentinel Config (0x0C)";
        }
        if usage_page == 0x0001 && usage == 0x02 {
            return "Sentinel Mouse Input";
        }
        if usage_page == 0x0001 && usage == 0x00 && in_len >= 33 {
            return "Sentinel Live Events";
        }
        if usage_page == 0xFFEF {
            return "Vendor Aux / DFU";
        }
        if usage_page == 0x0001 && usage == 0x06 {
            return "Macro Keyboard";
        }
        if usage_page == 0x000C {
            return "Consumer Control";
        }
        if usage_page == 0x0001 && usage == 0x80 {
            return "System Control";
        }
        return "Sentinel HID";
    }
    if usage_page == 0x0001 && usage == 0x02 {
        return "Generic HID Mouse";
    }
    "Other HID"
}

fn is_non_mouse_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [
        "keyboard", "keypad", "numpad", "tablet", "stylus", "headset", "microphone",
        "gamepad", "controller", "joystick", "touchpad", "trackpad",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
}

pub fn enumerate_interesting_hid() -> Vec<HidCollectionInfo> {
    let mut result = Vec::new();
    let mut all_mouse_candidates = Vec::new();
    let mut kbd_any = std::collections::HashSet::<(u16, u16)>::new();
    let mut kbd_mi00 = std::collections::HashSet::<(u16, u16)>::new();
    let mut mouse_mi00 = std::collections::HashSet::<(u16, u16)>::new();
    unsafe {
        let mut guid = GUID {
            data1: 0,
            data2: 0,
            data3: 0,
            data4: [0; 8],
        };
        HidD_GetHidGuid(&mut guid);
        let hdev = SetupDiGetClassDevsW(
            &guid,
            std::ptr::null(),
            std::ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        );
        if hdev == INVALID_HANDLE_VALUE as isize {
            return result;
        }

        let mut index: u32 = 0;
        loop {
            let mut did: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
            did.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            if SetupDiEnumDeviceInterfaces(hdev, std::ptr::null(), &guid, index, &mut did) == 0 {
                break;
            }
            index += 1;

            let mut required: u32 = 0;
            SetupDiGetDeviceInterfaceDetailW(
                hdev,
                &did,
                std::ptr::null_mut(),
                0,
                &mut required,
                std::ptr::null_mut(),
            );
            if required == 0 {
                continue;
            }

            let mut raw = vec![0u8; required as usize];
            let detail = raw.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            // On 64-bit Windows, cbSize is 8; on 32-bit it is 6.
            (*detail).cbSize = if cfg!(target_pointer_width = "64") { 8 } else { 6 };

            if SetupDiGetDeviceInterfaceDetailW(
                hdev,
                &did,
                detail,
                required,
                &mut required,
                std::ptr::null_mut(),
            ) == 0
            {
                continue;
            }

            let path_ptr = (*detail).DevicePath.as_ptr();
            let mut len = 0usize;
            while *path_ptr.add(len) != 0 {
                len += 1;
            }
            let path = String::from_utf16_lossy(std::slice::from_raw_parts(path_ptr, len));

            let wide = to_wide_null(&path);
            let h = CreateFileW(
                wide.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            );
            if h == INVALID_HANDLE_VALUE {
                continue;
            }

            let mut attrs: HIDD_ATTRIBUTES = std::mem::zeroed();
            attrs.Size = std::mem::size_of::<HIDD_ATTRIBUTES>() as u32;
            let got_attrs = HidD_GetAttributes(h, &mut attrs) != 0;

            let mut caps: HIDP_CAPS = std::mem::zeroed();
            let mut pp = std::mem::zeroed();
            let got_caps = if HidD_GetPreparsedData(h, &mut pp) != 0 {
                let ok = HidP_GetCaps(pp, &mut caps) != 0;
                HidD_FreePreparsedData(pp);
                ok
            } else {
                false
            };

            let product = read_product_string(h);
            CloseHandle(h);

            if !got_attrs || !got_caps {
                continue;
            }

            let vp = (attrs.VendorID, attrs.ProductID);
            let path_lower = path.to_ascii_lowercase();
            let is_mi00 = path_lower.contains("&mi_00&") || path_lower.contains("&mi_00#");
            let is_kbd = caps.UsagePage == 0x0001 && caps.Usage == 0x06;
            let is_mouse = caps.UsagePage == 0x0001 && caps.Usage == 0x02;
            if is_kbd {
                kbd_any.insert(vp);
                if is_mi00 {
                    kbd_mi00.insert(vp);
                }
            }
            if is_mouse && is_mi00 {
                mouse_mi00.insert(vp);
            }

            let is_sentinel = attrs.VendorID == VENDOR_ID
                && (attrs.ProductID == PID_RECEIVER || attrs.ProductID == PID_WIRED);

            if is_sentinel || is_mouse {
                let role = classify_role(
                    attrs.VendorID,
                    attrs.ProductID,
                    caps.UsagePage,
                    caps.Usage,
                    caps.FeatureReportByteLength,
                    caps.InputReportByteLength,
                );
                let info = HidCollectionInfo {
                    path,
                    vid: attrs.VendorID,
                    pid: attrs.ProductID,
                    version: attrs.VersionNumber,
                    usage_page: caps.UsagePage,
                    usage: caps.Usage,
                    input_len: caps.InputReportByteLength,
                    output_len: caps.OutputReportByteLength,
                    feature_len: caps.FeatureReportByteLength,
                    product,
                    role,
                };
                if is_sentinel {
                    result.push(info);
                } else {
                    all_mouse_candidates.push(info);
                }
            }
        }

        SetupDiDestroyDeviceInfoList(hdev);
    }

    for info in all_mouse_candidates {
        let vp = (info.vid, info.pid);
        let is_kbd_primary = kbd_mi00.contains(&vp)
            || (kbd_any.contains(&vp) && !mouse_mi00.contains(&vp));
        if is_kbd_primary || is_non_mouse_name(&info.product) {
            continue;
        }
        result.push(info);
    }

    result.sort_by_key(|c| (c.vid != VENDOR_ID, c.pid != PID_WIRED, c.usage_page != USAGE_PAGE_VENDOR));
    result
}

struct DeviceHandle(HANDLE);

impl DeviceHandle {
    fn open_rw(path: &str) -> Result<Self, String> {
        let wide = to_wide_null(path);
        let h = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        if h == INVALID_HANDLE_VALUE {
            Err(format!("Failed to open HID interface: {path}"))
        } else {
            Ok(Self(h))
        }
    }

    fn set_feature(&self, pkt: &[u8; REPORT_LEN]) -> bool {
        unsafe { HidD_SetFeature(self.0, pkt.as_ptr() as *const _, REPORT_LEN as u32) != 0 }
    }

    fn get_feature(&self, out: &mut [u8; REPORT_LEN]) -> bool {
        out.fill(0xFF);
        out[0] = REPORT_ID;
        unsafe { HidD_GetFeature(self.0, out.as_mut_ptr() as *mut _, REPORT_LEN as u32) != 0 }
    }
}

impl Drop for DeviceHandle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

fn send_cmd_write(
    handle: &DeviceHandle,
    seq: &mut u8,
    command: u8,
    chunk: u8,
    data: &[u8],
    summary: &str,
    logs: &Arc<Mutex<Vec<PacketLogEntry>>>,
) -> Result<(), String> {
    let pkt = build_request(command, *seq, chunk, data, true);
    *seq = seq.wrapping_add(1);
    let ok = handle.set_feature(&pkt);
    if ok {
        push_log(logs, "TX", summary, format_hex(&pkt));
        thread::sleep(Duration::from_millis(60));
        Ok(())
    } else {
        push_log(logs, "ERR", format!("{summary} failed"), format_hex(&pkt));
        Err(format!("{summary}: HidD_SetFeature failed"))
    }
}

fn query_status_once(
    handle: &DeviceHandle,
    seq: &mut u8,
    logs: &Arc<Mutex<Vec<PacketLogEntry>>>,
    log_packet: bool,
) -> Result<DeviceStatus, String> {
    for attempt in 0..2 {
        let pkt = build_status_query(*seq);
        *seq = seq.wrapping_add(1);
        if !handle.set_feature(&pkt) {
            if log_packet {
                push_log(logs, "ERR", "Status query TX failed", format_hex(&pkt));
            }
            return Err("HidD_SetFeature failed for status query".into());
        }
        thread::sleep(Duration::from_millis(12));
        let mut resp = [0u8; REPORT_LEN];
        if !handle.get_feature(&mut resp) {
            if log_packet {
                push_log(logs, "ERR", "Status query RX failed", format_hex(&resp));
            }
            return Err("HidD_GetFeature failed for status query".into());
        }
        // Retry once if mouse returned empty status byte
        if resp[3] == 0x00 && attempt == 0 {
            continue;
        }
        if log_packet {
            push_log(logs, "TX", "Query Status (0x20)", format_hex(&pkt));
            push_log(logs, "RX", "Status Reply (0x20)", format_hex(&resp));
        }
        return decode_status(&resp);
    }
    Err("Mouse did not respond to status query".into())
}

fn spawn_input_listener(
    path: String,
    stop: Arc<AtomicBool>,
    alive: Arc<AtomicBool>,
    snap: Arc<Mutex<DeviceSnapshot>>,
    evt_tx: Sender<HidEvent>,
    logs: Arc<Mutex<Vec<PacketLogEntry>>>,
) {
    alive.store(true, Ordering::Release);
    let alive_thread = Arc::clone(&alive);
    let spawn_res = thread::Builder::new()
        .name("sentinel-input-events".into())
        .spawn(move || {
            let wide = to_wide_null(&path);
            let h = unsafe {
                CreateFileW(
                    wide.as_ptr(),
                    GENERIC_READ,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    std::ptr::null(),
                    OPEN_EXISTING,
                    0,
                    std::ptr::null_mut(),
                )
            };
            if h == INVALID_HANDLE_VALUE {
                alive_thread.store(false, Ordering::Release);
                return;
            }
            let mut buf = [0u8; 64];
            let mut read_bytes: u32 = 0;
            while !stop.load(Ordering::Relaxed) {
                let ok = unsafe {
                    ReadFile(
                        h,
                        buf.as_mut_ptr() as *mut _,
                        buf.len() as u32,
                        &mut read_bytes,
                        std::ptr::null_mut(),
                    )
                };
                if ok == 0 {
                    break;
                }
                if read_bytes > 0 {
                    let slice = &buf[..read_bytes as usize];
                    if let Some(ev) = decode_input_event(slice) {
                        push_log(&logs, "RX", "Live DPI/Polling Event (0x05)", format_hex(slice));
                        if let Ok(mut s) = snap.lock() {
                            s.last_event = Some(ev);
                            if let Some(st) = s.status.as_mut() {
                                let InputEvent::DpiOrPollingChanged {
                                    active_stage,
                                    polling_hz,
                                } = ev;
                                st.active_stage = active_stage;
                                if polling_hz.is_some() {
                                    st.polling_hz = polling_hz;
                                }
                            }
                        }
                        let _ = evt_tx.send(HidEvent::LiveInput(ev));
                    }
                }
            }
            unsafe {
                CloseHandle(h);
            }
            alive_thread.store(false, Ordering::Release);
        });
    if spawn_res.is_err() {
        alive.store(false, Ordering::Release);
    }
}

fn worker_loop(
    rx: Receiver<HidCommand>,
    evt_tx: Sender<HidEvent>,
    snap: Arc<Mutex<DeviceSnapshot>>,
    logs: Arc<Mutex<Vec<PacketLogEntry>>>,
    stop: Arc<AtomicBool>,
) {
    let mut handle: Option<DeviceHandle> = None;
    let mut current_path: Option<String> = None;
    let mut seq: u8 = 1;
    let mut last_poll: Instant;
    let mut listener_started_for: Option<String> = None;
    let mut listener_alive = Arc::new(AtomicBool::new(false));

    let rescan = |handle: &mut Option<DeviceHandle>,
                  current_path: &mut Option<String>,
                  listener_started_for: &mut Option<String>,
                  listener_alive: &mut Arc<AtomicBool>,
                  seq: &mut u8,
                  log_status: bool| {
        let cols = enumerate_interesting_hid();
        // Prefer wired USB (0x5B2E) over wireless receiver (0x5B2F) if both plugged in
        let chosen = cols
            .iter()
            .find(|c| c.vid == VENDOR_ID && c.pid == PID_WIRED && c.usage_page == USAGE_PAGE_VENDOR && c.usage == USAGE_VENDOR && c.feature_len >= 33)
            .or_else(|| {
                cols.iter().find(|c| {
                    c.vid == VENDOR_ID
                        && c.pid == PID_RECEIVER
                        && c.usage_page == USAGE_PAGE_VENDOR
                        && c.usage == USAGE_VENDOR
                        && c.feature_len >= 33
                })
            })
            .cloned();

        if let Some(target) = chosen {
            let link_mode = if target.pid == PID_WIRED {
                LinkMode::WiredUsb
            } else {
                LinkMode::WirelessReceiver
            };
            if current_path.as_deref() != Some(target.path.as_str()) || handle.is_none() {
                match DeviceHandle::open_rw(&target.path) {
                    Ok(h) => {
                        push_log(
                            &logs,
                            "INFO",
                            format!(
                                "Connected {:04X}:{:04X} ({})",
                                target.vid,
                                target.pid,
                                link_mode.label()
                            ),
                            String::new(),
                        );
                        *current_path = Some(target.path.clone());
                        *handle = Some(h);
                    }
                    Err(e) => {
                        *handle = None;
                        *current_path = None;
                        if let Ok(mut s) = snap.lock() {
                            s.link_mode = LinkMode::Disconnected;
                            s.active_path = None;
                            s.collections = cols;
                            s.last_error = Some(e);
                        }
                        return;
                    }
                }
            }

            // Start passive input-event listener if present (report ID 0x05, MI_01&COL06)
            if let Some(ev_col) = cols.iter().find(|c| {
                c.vid == VENDOR_ID
                    && c.pid == target.pid
                    && c.usage_page == 0x0001
                    && c.usage == 0x00
                    && c.input_len >= 33
            }) {
                let need_start = listener_started_for.as_deref() != Some(ev_col.path.as_str())
                    || !listener_alive.load(Ordering::Acquire);
                if need_start {
                    *listener_started_for = Some(ev_col.path.clone());
                    let alive = Arc::new(AtomicBool::new(false));
                    *listener_alive = Arc::clone(&alive);
                    spawn_input_listener(
                        ev_col.path.clone(),
                        Arc::clone(&stop),
                        alive,
                        Arc::clone(&snap),
                        evt_tx.clone(),
                        Arc::clone(&logs),
                    );
                }
            }

            let status_res = handle
                .as_ref()
                .ok_or_else(|| "No handle".to_string())
                .and_then(|h| query_status_once(h, seq, &logs, log_status));

            if let Ok(mut s) = snap.lock() {
                s.link_mode = link_mode;
                s.active_path = Some(target.path);
                s.collections = cols;
                s.last_updated = Some(Instant::now());
                match status_res {
                    Ok(st) => {
                        s.status = Some(st);
                        s.last_error = None;
                    }
                    Err(e) => {
                        s.last_error = Some(e);
                    }
                }
            }
        } else {
            *handle = None;
            *current_path = None;
            *listener_started_for = None;
            listener_alive.store(false, Ordering::Release);
            if let Ok(mut s) = snap.lock() {
                s.link_mode = LinkMode::Disconnected;
                s.active_path = None;
                s.status = None;
                s.collections = cols;
                s.last_updated = Some(Instant::now());
            }
        }
    };

    rescan(&mut handle, &mut current_path, &mut listener_started_for, &mut listener_alive, &mut seq, true);
    last_poll = Instant::now();

    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let msg = match rx.recv_timeout(Duration::from_millis(250)) {
            Ok(c) => Some(c),
            Err(mpsc::RecvTimeoutError::Timeout) => None,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };

        if let Some(command) = msg {
            match command {
                HidCommand::Shutdown => break,
                HidCommand::Rescan => {
                    rescan(&mut handle, &mut current_path, &mut listener_started_for, &mut listener_alive, &mut seq, true);
                    last_poll = Instant::now();
                }
                HidCommand::QueryStatus => {
                    if let Some(h) = handle.as_ref() {
                        match query_status_once(h, &mut seq, &logs, true) {
                            Ok(st) => {
                                if let Ok(mut s) = snap.lock() {
                                    s.status = Some(st.clone());
                                    s.last_error = None;
                                    s.last_updated = Some(Instant::now());
                                }
                                let _ = evt_tx.send(HidEvent::Toast {
                                    ok: true,
                                    message: format!(
                                        "{} · {} · {}% battery",
                                        st.model_tag,
                                        st.sensor_label(),
                                        st.battery_percent
                                    ),
                                });
                            }
                            Err(e) => {
                                let _ = evt_tx.send(HidEvent::Toast { ok: false, message: e });
                            }
                        }
                    } else {
                        let _ = evt_tx.send(HidEvent::Toast {
                            ok: false,
                            message: "Cosmic Byte Sentinel not connected".into(),
                        });
                    }
                }
                HidCommand::Ping => {
                    if let Some(h) = handle.as_ref() {
                        let pkt = build_ping(seq);
                        seq = seq.wrapping_add(1);
                        let ok = h.set_feature(&pkt);
                        push_log(
                            &logs,
                            if ok { "TX" } else { "ERR" },
                            "Wake / Ping (0x0F)",
                            format_hex(&pkt),
                        );
                        let _ = evt_tx.send(HidEvent::Toast {
                            ok,
                            message: if ok {
                                "Wake / Ping sent to mouse".into()
                            } else {
                                "Wake / Ping failed".into()
                            },
                        });
                    }
                }
                HidCommand::ApplyProfile(p) => {
                    let res = apply_full_profile(handle.as_ref(), &mut seq, &p, &logs, &snap);
                    let sleeping = snap.lock().ok().and_then(|s| s.status.as_ref().map(|st| !st.linked)).unwrap_or(false);
                    let _ = evt_tx.send(match res {
                        Ok(()) => HidEvent::Toast {
                            ok: true,
                            message: if sleeping {
                                format!("Sent \"{}\" — mouse is sleeping, move it to sync", p.name)
                            } else {
                                format!("Applied profile \"{}\" to Cosmic Byte Sentinel", p.name)
                            },
                        },
                        Err(e) => HidEvent::Toast { ok: false, message: e },
                    });
                }
                HidCommand::ApplyAndExit(p) => {
                    let res = apply_full_profile(handle.as_ref(), &mut seq, &p, &logs, &snap);
                    let _ = evt_tx.send(match res {
                        Ok(()) => HidEvent::ReadyToExit {
                            ok: true,
                            message: format!("Saved \"{}\" to onboard memory", p.name),
                        },
                        Err(e) => HidEvent::ReadyToExit { ok: false, message: e },
                    });
                }
                HidCommand::ApplyDpi(p) => {
                    if let Some(h) = handle.as_ref() {
                        let r = send_cmd_write(
                            h, &mut seq, cmd::DPI_STAGES, 0x01, &build_dpi_stages_data(&p.dpi),
                            "Write DPI Stages (0x05)", &logs,
                        ).and_then(|_| {
                            send_cmd_write(
                                h, &mut seq, cmd::DPI_COLORS, 0x01, &build_dpi_colors_data(&p.dpi),
                                "Write DPI Colors (0x06)", &logs,
                            )
                        });
                        let _ = evt_tx.send(match r {
                            Ok(()) => HidEvent::Toast { ok: true, message: "DPI stages & colors applied".into() },
                            Err(e) => HidEvent::Toast { ok: false, message: e },
                        });
                    }
                }
                HidCommand::ApplyLighting(p) => {
                    if let Some(h) = handle.as_ref() {
                        let r = send_cmd_write(
                            h, &mut seq, cmd::LIGHTING, 0x01, &build_lighting_data(&p.lighting),
                            &format!("Write Lighting {} (0x08)", p.lighting.mode.label()), &logs,
                        );
                        let sleeping = snap.lock().ok().and_then(|s| s.status.as_ref().map(|st| !st.linked)).unwrap_or(false);
                        let _ = evt_tx.send(match r {
                            Ok(()) => HidEvent::Toast {
                                ok: true,
                                message: if sleeping {
                                    format!("LED queued ({}) — move mouse to wake & sync", p.lighting.mode.label())
                                } else {
                                    format!("LED synced to {}", p.lighting.mode.label())
                                },
                            },
                            Err(e) => HidEvent::Toast { ok: false, message: e },
                        });
                    }
                }
                HidCommand::ApplyPolling(hz) => {
                    if let Some(h) = handle.as_ref() {
                        let r = send_cmd_write(
                            h, &mut seq, cmd::POLLING_RATE, 0x01, &build_polling_data(hz),
                            &format!("Write Polling Rate {} Hz (0x07)", hz), &logs,
                        );
                        let _ = evt_tx.send(match r {
                            Ok(()) => HidEvent::Toast { ok: true, message: format!("Polling rate set to {hz} Hz") },
                            Err(e) => HidEvent::Toast { ok: false, message: e },
                        });
                    }
                }
                HidCommand::ApplyLiftOff(mm) => {
                    if let Some(h) = handle.as_ref() {
                        let r = send_cmd_write(
                            h, &mut seq, cmd::LIFT_OFF, 0x01, &build_lift_off_data(mm),
                            &format!("Write LOD {mm} mm (0x09)"), &logs,
                        );
                        let _ = evt_tx.send(match r {
                            Ok(()) => HidEvent::Toast { ok: true, message: format!("LOD set to {mm} mm") },
                            Err(e) => HidEvent::Toast { ok: false, message: e },
                        });
                    }
                }
                HidCommand::ApplyDebounce(ms) => {
                    if let Some(h) = handle.as_ref() {
                        let r = send_cmd_write(
                            h, &mut seq, cmd::DEBOUNCE, 0x01, &build_debounce_data(ms),
                            &format!("Write Debounce {ms} ms (0x0A)"), &logs,
                        );
                        let _ = evt_tx.send(match r {
                            Ok(()) => HidEvent::Toast { ok: true, message: format!("Debounce set to {ms} ms") },
                            Err(e) => HidEvent::Toast { ok: false, message: e },
                        });
                    }
                }
                HidCommand::ApplyPower(mins, light_off) => {
                    if let Some(h) = handle.as_ref() {
                        let r = send_cmd_write(
                            h, &mut seq, cmd::POWER, 0x01, &build_power_data(mins, light_off),
                            &format!("Write Power {mins}m light_off={light_off} (0x0B)"), &logs,
                        );
                        let _ = evt_tx.send(match r {
                            Ok(()) => HidEvent::Toast { ok: true, message: "Power settings applied".into() },
                            Err(e) => HidEvent::Toast { ok: false, message: e },
                        });
                    }
                }
                HidCommand::ApplyMotionWake(en) => {
                    if let Some(h) = handle.as_ref() {
                        let r = send_cmd_write(
                            h, &mut seq, cmd::MOTION_WAKEUP, 0x01, &build_motion_wake_data(en),
                            &format!("Write Motion Wake {en} (0x0C)"), &logs,
                        );
                        let _ = evt_tx.send(match r {
                            Ok(()) => HidEvent::Toast { ok: true, message: format!("Motion wakeup {}", if en { "enabled" } else { "disabled" }) },
                            Err(e) => HidEvent::Toast { ok: false, message: e },
                        });
                    }
                }
                HidCommand::ApplyButton(idx, code) => {
                    if let Some(h) = handle.as_ref() {
                        let r = send_cmd_write(
                            h, &mut seq, cmd::BUTTON, 0x01, &build_button_data(idx, code),
                            &format!("Write Button {idx} (0x04)"), &logs,
                        );
                        let _ = evt_tx.send(match r {
                            Ok(()) => HidEvent::Toast { ok: true, message: format!("Button {} updated", idx + 1) },
                            Err(e) => HidEvent::Toast { ok: false, message: e },
                        });
                    }
                }
                HidCommand::UploadMacro(m) => {
                    if let Some(h) = handle.as_ref() {
                        let chunks = build_macro_chunks(m.slot, &m.events);
                        let mut r = Ok(());
                        for (chunk, data) in chunks {
                            r = r.and_then(|_| {
                                send_cmd_write(
                                    h, &mut seq, cmd::MACRO, chunk, &data,
                                    &format!("Upload Macro {} chunk 0x{:02X} (0x0E)", m.slot, chunk),
                                    &logs,
                                )
                            });
                        }
                        let _ = evt_tx.send(match r {
                            Ok(()) => HidEvent::Toast {
                                ok: true,
                                message: format!("Uploaded macro \"{}\" to slot {}", m.name, m.slot),
                            },
                            Err(e) => HidEvent::Toast { ok: false, message: e },
                        });
                    } else {
                        let _ = evt_tx.send(HidEvent::Toast {
                            ok: false,
                            message: "Mouse not connected — cannot upload macro".into(),
                        });
                    }
                }
            }
        } else if last_poll.elapsed() >= Duration::from_secs(3) {
            if let Some(h) = handle.as_ref() {
                match query_status_once(h, &mut seq, &logs, false) {
                    Ok(st) => {
                        if let Ok(mut s) = snap.lock() {
                            s.status = Some(st);
                            s.last_error = None;
                            s.last_updated = Some(Instant::now());
                        }
                    }
                    Err(_) => {
                        // Device may have disconnected or switched wired/wireless
                        rescan(&mut handle, &mut current_path, &mut listener_started_for, &mut listener_alive, &mut seq, false);
                    }
                }
            } else {
                rescan(&mut handle, &mut current_path, &mut listener_started_for, &mut listener_alive, &mut seq, false);
            }
            last_poll = Instant::now();
        }
    }
}

fn apply_full_profile(
    handle: Option<&DeviceHandle>,
    seq: &mut u8,
    p: &MouseProfile,
    logs: &Arc<Mutex<Vec<PacketLogEntry>>>,
    snap: &Arc<Mutex<DeviceSnapshot>>,
) -> Result<(), String> {
    let Some(h) = handle else {
        return Err("Mouse not connected — saved locally only".into());
    };
    send_cmd_write(
        h,
        seq,
        cmd::DPI_STAGES,
        0x01,
        &build_dpi_stages_data(&p.dpi),
        "Write DPI Stages (0x05)",
        logs,
    )?;
    send_cmd_write(
        h,
        seq,
        cmd::DPI_COLORS,
        0x01,
        &build_dpi_colors_data(&p.dpi),
        "Write DPI Colors (0x06)",
        logs,
    )?;
    send_cmd_write(
        h,
        seq,
        cmd::POLLING_RATE,
        0x01,
        &build_polling_data(p.polling_hz),
        &format!("Write Polling Rate {} Hz (0x07)", p.polling_hz),
        logs,
    )?;
    send_cmd_write(
        h,
        seq,
        cmd::LIFT_OFF,
        0x01,
        &build_lift_off_data(p.lift_off_mm),
        &format!("Write LOD {} mm (0x09)", p.lift_off_mm),
        logs,
    )?;
    send_cmd_write(
        h,
        seq,
        cmd::DEBOUNCE,
        0x01,
        &build_debounce_data(p.debounce_ms),
        &format!("Write Debounce {} ms (0x0A)", p.debounce_ms),
        logs,
    )?;
    send_cmd_write(
        h,
        seq,
        cmd::LIGHTING,
        0x01,
        &build_lighting_data(&p.lighting),
        &format!("Write Lighting {} (0x08)", p.lighting.mode.label()),
        logs,
    )?;
    send_cmd_write(
        h,
        seq,
        cmd::POWER,
        0x01,
        &build_power_data(p.sleep_minutes, p.lights_off_on_move),
        &format!("Write Power {}m (0x0B)", p.sleep_minutes),
        logs,
    )?;
    send_cmd_write(
        h,
        seq,
        cmd::MOTION_WAKEUP,
        0x01,
        &build_motion_wake_data(p.motion_wakeup),
        "Write Motion Wake (0x0C)",
        logs,
    )?;
    for (idx, btn) in p.buttons.iter().enumerate() {
        send_cmd_write(
            h,
            seq,
            cmd::BUTTON,
            0x01,
            &build_button_data(idx as u8, btn.code),
            &format!("Write Button {} → {} (0x04)", idx, btn.label),
            logs,
        )?;
    }
    if let Ok(st) = query_status_once(h, seq, logs, false) {
        if let Ok(mut s) = snap.lock() {
            s.status = Some(st);
            s.last_updated = Some(Instant::now());
        }
    }
    Ok(())
}

/// Returns the lowercase executable filename (e.g. `cs2.exe`) of the active foreground window.
pub fn active_foreground_exe() -> Option<String> {
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };

    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }
        let proc_h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if proc_h.is_null() {
            return None;
        }
        let mut buf = [0u16; 512];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(proc_h, 0, buf.as_mut_ptr(), &mut size);
        CloseHandle(proc_h);
        if ok == 0 || size == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..size as usize]);
        std::path::Path::new(&full)
            .file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.to_ascii_lowercase())
    }
}

/// Lists unique lowercase `.exe` names for visible top-level windows so users
/// can pick a running game or app in one click for auto-switch rules.
pub fn list_running_apps() -> Vec<String> {
    use std::collections::BTreeSet;
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible,
    };

    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if IsWindowVisible(hwnd) == 0 || GetWindowTextLengthW(hwnd) == 0 {
            return 1;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return 1;
        }
        let proc_h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if proc_h.is_null() {
            return 1;
        }
        let mut buf = [0u16; 512];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(proc_h, 0, buf.as_mut_ptr(), &mut size);
        CloseHandle(proc_h);
        if ok != 0 && size > 0 {
            let full = String::from_utf16_lossy(&buf[..size as usize]);
            if let Some(name) = std::path::Path::new(&full)
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_ascii_lowercase())
            {
                if !matches!(
                    name.as_str(),
                    "omnimouse.exe" | "sentinel-control.exe" | "applicationframehost.exe" | "textinputhost.exe" | "shellexperiencehost.exe" | "startmenuexperiencehost.exe" | "searchhost.exe"
                ) {
                    let set = &mut *(lparam as *mut BTreeSet<String>);
                    set.insert(name);
                }
            }
        }
        1
    }

    let mut set = BTreeSet::<String>::new();
    unsafe {
        EnumWindows(Some(cb), &mut set as *mut BTreeSet<String> as LPARAM);
    }
    set.into_iter().collect()
}
