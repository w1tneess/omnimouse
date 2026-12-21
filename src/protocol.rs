//! Cosmic Byte Sentinel (M019 / ZY-M293, XCTECH 0x248A:0x5B2E wired & 0x5B2F 2.4 GHz)
//! HID feature-report protocol (`Report ID 0x0C`, 32-byte payload + 1-byte report ID = 33 bytes).
//!
//! Verified directly against the locally installed `CosmicByteSentinel.exe` (v1.0.0.1)
//! and cross-checked with OpenMouse's `@openmouse/protocol/kmart` driver.

use serde::{Deserialize, Serialize};

pub const VENDOR_ID: u16 = 0x248A;
pub const PID_WIRED: u16 = 0x5B2E;
pub const PID_RECEIVER: u16 = 0x5B2F;
pub const USAGE_PAGE_VENDOR: u16 = 0xFF00;
pub const USAGE_VENDOR: u16 = 0x01;
pub const REPORT_ID: u8 = 0x0C;
pub const REPORT_LEN: usize = 33; // 1 byte report ID + 32 bytes payload
pub const MAX_DATA_LEN: usize = 26; // 32 - 6 header bytes
pub const MODEL_TAG_SENTINEL: &str = "M019";

pub const SENSOR_PAW3104: u8 = 0x04;
pub const SENSOR_PAW3212: u8 = 0x12;
pub const SENSOR_PMW3325: u8 = 0x25;
pub const SENSOR_PMW3327: u8 = 0x27;
pub const SENSOR_PAW3335: u8 = 0x35;
pub const SENSOR_PMW3360: u8 = 0x60;
pub const SENSOR_PAW3370: u8 = 0x70;
pub const SENSOR_PMW3389: u8 = 0x89;
pub const SENSOR_PAW3395: u8 = 0x95;
pub const SENSOR_PAW3399: u8 = 0x99;

pub mod cmd {
    pub const BUTTON: u8 = 0x04;
    pub const DPI_STAGES: u8 = 0x05;
    pub const DPI_COLORS: u8 = 0x06;
    pub const POLLING_RATE: u8 = 0x07;
    pub const LIGHTING: u8 = 0x08;
    pub const LIFT_OFF: u8 = 0x09;
    pub const DEBOUNCE: u8 = 0x0A;
    pub const POWER: u8 = 0x0B;
    pub const MOTION_WAKEUP: u8 = 0x0C;
    pub const MACRO: u8 = 0x0E;
    pub const PING: u8 = 0x0F;
    pub const STATUS: u8 = 0x20;
}

/// Exact 59-entry PMW3325 DPI ladder extracted from `CosmicByteSentinel.exe` (`0x408889`).
/// Wire code is `index + 1` (1..=59).
pub const PMW3325_DPI_LADDER: [u16; 59] = [
    200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1700,
    1800, 1900, 2000, 2100, 2200, 2300, 2400, 2500, 2600, 2700, 2800, 2900, 3000, 3100, 3200,
    3300, 3400, 3500, 3600, 3700, 3800, 3900, 4000, 4100, 4200, 4300, 4400, 4500, 4600, 4700,
    4800, 4900, 5000, 5500, 6000, 6400, 7000, 7500, 8000, 8500, 9000, 9500, 10000,
];

pub const POLLING_RATES: [u16; 4] = [125, 250, 500, 1000];
pub const BRIGHTNESS_LABELS: [&str; 4] = ["25%", "50%", "75%", "100%"];
pub const SPEED_LABELS: [&str; 3] = ["Slow", "Medium", "Fast"];
pub const SLEEP_MIN_MINUTES: u8 = 3;
pub const SLEEP_MAX_MINUTES: u8 = 10;
pub const MACRO_MAX_SLOTS: u8 = 15;
pub const MACRO_MAX_EVENTS: usize = 125;

/// Verified button names matching `CosmicByteSentinel.exe` and `default0.psf` (`Key0..Key5`).
/// NOTE: Key3 is Forward (`0x10, 0x10, 0x00`) and Key4 is Backward (`0x10, 0x08, 0x00`)!
pub const BUTTON_LABELS: [&str; 6] = [
    "Left Button",
    "Right Button",
    "Middle Button",
    "Forward",
    "Backward",
    "DPI Loop",
];

pub fn sensor_name(code: u8) -> &'static str {
    match code {
        SENSOR_PAW3104 => "PAW3104",
        SENSOR_PAW3212 => "PAW3212",
        SENSOR_PMW3325 => "PMW3325",
        SENSOR_PMW3327 => "PMW3327",
        SENSOR_PAW3335 => "PAW3335",
        SENSOR_PMW3360 => "PMW3360",
        SENSOR_PAW3370 => "PAW3370",
        SENSOR_PMW3389 => "PMW3389",
        SENSOR_PAW3395 => "PAW3395",
        SENSOR_PAW3399 => "PAW3399",
        _ => "Unknown",
    }
}

pub fn dpi_to_wire_code(dpi: u16) -> u16 {
    let mut best_idx = 0usize;
    let mut best_diff = u16::MAX;
    for (idx, &val) in PMW3325_DPI_LADDER.iter().enumerate() {
        let diff = val.abs_diff(dpi);
        if diff < best_diff {
            best_diff = diff;
            best_idx = idx;
        }
    }
    (best_idx + 1) as u16
}

pub fn dpi_index_to_value(idx: usize) -> u16 {
    PMW3325_DPI_LADDER
        .get(idx)
        .copied()
        .unwrap_or(*PMW3325_DPI_LADDER.last().unwrap())
}

pub fn nearest_dpi(dpi: u16) -> u16 {
    dpi_index_to_value((dpi_to_wire_code(dpi) - 1) as usize)
}

pub fn polling_hz_to_interval(hz: u16) -> u8 {
    match hz {
        125 => 8,
        250 => 4,
        500 => 2,
        1000 => 1,
        _ => 1,
    }
}

pub fn interval_to_polling_hz(interval: u8) -> Option<u16> {
    match interval {
        8 => Some(125),
        4 => Some(250),
        2 => Some(500),
        1 => Some(1000),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceStatus {
    pub linked: bool,
    pub model_tag: String,
    pub firmware_tag: String,
    pub sensor_code: u8,
    pub active_stage: u8,      // 0-based (0..5)
    pub enabled_count: u8,     // 1..6
    pub polling_hz: Option<u16>,
    pub battery_percent: u8,   // 0..100
    pub charge_state: u8,      // 0=battery, 1=charging, 2=full
    pub raw: [u8; 32],
}

impl DeviceStatus {
    pub fn sensor_label(&self) -> &'static str {
        sensor_name(self.sensor_code)
    }
    pub fn is_sentinel(&self) -> bool {
        self.model_tag == MODEL_TAG_SENTINEL
    }
    pub fn charge_label(&self) -> &'static str {
        match self.charge_state {
            1 => "Charging",
            2 => "Full",
            _ => "On Battery",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent {
    DpiOrPollingChanged {
        active_stage: u8,
        polling_hz: Option<u16>,
    },
}

/// All 10 lighting modes decoded from `CosmicByteSentinel.exe` (`0x430B13..0x430F4C`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum LightingMode {
    Off = 0,
    ColorfulStreaming = 1,
    Breathing = 2,
    Steady = 3,
    Neon = 4,
    Tail = 5,
    ColorfulSteady = 6,
    Flicker = 7,
    Tailing = 8,
    Wave = 9,
}

impl LightingMode {
    pub const ALL: [LightingMode; 10] = [
        LightingMode::ColorfulStreaming,
        LightingMode::Breathing,
        LightingMode::Steady,
        LightingMode::Neon,
        LightingMode::Tail,
        LightingMode::ColorfulSteady,
        LightingMode::Flicker,
        LightingMode::Tailing,
        LightingMode::Wave,
        LightingMode::Off,
    ];

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Off,
            1 => Self::ColorfulStreaming,
            2 => Self::Breathing,
            3 => Self::Steady,
            4 => Self::Neon,
            5 => Self::Tail,
            6 => Self::ColorfulSteady,
            7 => Self::Flicker,
            8 => Self::Tailing,
            9 => Self::Wave,
            _ => Self::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::ColorfulStreaming => "Colorful Streaming",
            Self::Breathing => "Breathing",
            Self::Steady => "Steady",
            Self::Neon => "Neon",
            Self::Tail => "Tail",
            Self::ColorfulSteady => "Colorful Steady",
            Self::Flicker => "Flicker",
            Self::Tailing => "Tailing",
            Self::Wave => "Wave",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Off => "Turn off all LED zones to save battery",
            Self::ColorfulStreaming => "Flowing spectrum wave with direction control",
            Self::Breathing => "Smoothly cycles and pulses through 1–7 custom colors",
            Self::Steady => "Solid static illumination in a single color",
            Self::Neon => "Continuous full-spectrum color transition",
            Self::Tail => "Sweeping comet trail glow animation",
            Self::ColorfulSteady => "Displays up to 7 static palette colors across zones",
            Self::Flicker => "Alternating dual-color flash pulse",
            Self::Tailing => "Chasing RGB ribbon along the shell",
            Self::Wave => "Rippling multi-color wave",
        }
    }

    pub fn color_slot_count(self) -> usize {
        match self {
            Self::Breathing => 7,
            Self::Steady => 1,
            Self::ColorfulSteady => 7,
            Self::Flicker => 2,
            _ => 0,
        }
    }

    pub fn supports_direction(self) -> bool {
        matches!(self, Self::ColorfulStreaming)
    }

    pub fn supports_speed(self) -> bool {
        !matches!(self, Self::Off | Self::Steady | Self::ColorfulSteady)
    }

    pub fn supports_brightness(self) -> bool {
        !matches!(self, Self::Off)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LightingConfig {
    pub mode: LightingMode,
    /// 0..=3 (25%, 50%, 75%, 100%); encoded as `(brightness + 1) << 4`.
    pub brightness: u8,
    /// 0..=2 (Slow, Medium, Fast); encoded as `speed + 1`.
    pub speed: u8,
    /// 0 = forward/left, 1 = reverse/right (Colorful Streaming).
    pub direction: u8,
    /// Single steady color (mode 3).
    pub steady_color: [u8; 3],
    /// Up to 7 colors for Breathing (mode 2).
    pub breathing_colors: Vec<[u8; 3]>,
    /// 7 colors for Colorful Steady (mode 6).
    pub multi_colors: [[u8; 3]; 7],
    /// 2 colors for Flicker (mode 7).
    pub flicker_colors: [[u8; 3]; 2],
}

impl Default for LightingConfig {
    fn default() -> Self {
        Self {
            mode: LightingMode::Breathing,
            brightness: 3,
            speed: 1,
            direction: 1,
            steady_color: [0x5D, 0xDE, 0x89],
            breathing_colors: vec![
                [0xFF, 0x00, 0x00],
                [0x00, 0xFF, 0x00],
                [0x00, 0x00, 0xFF],
                [0x00, 0xFF, 0xFF],
                [0xFF, 0xFF, 0x00],
                [0xFF, 0x00, 0xFF],
                [0xFF, 0xFF, 0xFF],
            ],
            multi_colors: [
                [0xFF, 0x00, 0x00],
                [0x00, 0xFF, 0x00],
                [0x00, 0x00, 0xFF],
                [0xFF, 0xFF, 0x00],
                [0x00, 0xFF, 0xFF],
                [0xFA, 0x00, 0xFA],
                [0xFF, 0xFF, 0xFF],
            ],
            flicker_colors: [[0x00, 0xFF, 0x00], [0xFA, 0x00, 0x6A]],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DpiStage {
    pub enabled: bool,
    pub dpi: u16,
    pub color: [u8; 3],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DpiConfig {
    pub stages: [DpiStage; 6],
    pub active_stage: u8, // 0..=5
}

impl Default for DpiConfig {
    fn default() -> Self {
        Self {
            stages: [
                DpiStage { enabled: true,  dpi: 800,   color: [0xFF, 0x00, 0x00] },
                DpiStage { enabled: true,  dpi: 1600,  color: [0x00, 0xFF, 0x00] },
                DpiStage { enabled: true,  dpi: 2400,  color: [0x00, 0x00, 0xFF] },
                DpiStage { enabled: true,  dpi: 3200,  color: [0xFF, 0x00, 0xFF] },
                DpiStage { enabled: false, dpi: 6400,  color: [0xFF, 0xFF, 0x00] },
                DpiStage { enabled: false, dpi: 10000, color: [0x00, 0xFF, 0xFF] },
            ],
            active_stage: 1,
        }
    }
}

impl DpiConfig {
    pub fn enabled_mask(&self) -> u8 {
        let mut mask = 0u8;
        for (i, s) in self.stages.iter().enumerate() {
            if s.enabled {
                mask |= 1 << i;
            }
        }
        if mask == 0 {
            1
        } else {
            mask
        }
    }

    pub fn enabled_count(&self) -> u8 {
        self.enabled_mask().count_ones() as u8
    }

    pub fn active_dpi(&self) -> u16 {
        let idx = (self.active_stage as usize).min(5);
        self.stages[idx].dpi
    }

    pub fn active_color(&self) -> [u8; 3] {
        let idx = (self.active_stage as usize).min(5);
        self.stages[idx].color
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ButtonBinding {
    pub category: String,
    pub label: String,
    pub code: [u8; 3],
}

impl ButtonBinding {
    pub fn new(category: &str, label: &str, code: [u8; 3]) -> Self {
        Self {
            category: category.to_string(),
            label: label.to_string(),
            code,
        }
    }

    pub fn is_left_click(&self) -> bool {
        self.code == [0x10, 0x01, 0x00]
    }
}

pub fn default_buttons() -> [ButtonBinding; 6] {
    [
        ButtonBinding::new("Mouse", "Left Click", [0x10, 0x01, 0x00]),
        ButtonBinding::new("Mouse", "Right Click", [0x10, 0x02, 0x00]),
        ButtonBinding::new("Mouse", "Middle Click", [0x10, 0x04, 0x00]),
        ButtonBinding::new("Mouse", "Forward", [0x10, 0x10, 0x00]),
        ButtonBinding::new("Mouse", "Backward", [0x10, 0x08, 0x00]),
        ButtonBinding::new("DPI", "DPI Loop", [0x40, 0x01, 0x00]),
    ]
}

pub fn action_catalog() -> Vec<ButtonBinding> {
    vec![
        // Mouse
        ButtonBinding::new("Mouse", "Left Click", [0x10, 0x01, 0x00]),
        ButtonBinding::new("Mouse", "Right Click", [0x10, 0x02, 0x00]),
        ButtonBinding::new("Mouse", "Middle Click", [0x10, 0x04, 0x00]),
        ButtonBinding::new("Mouse", "Backward", [0x10, 0x08, 0x00]),
        ButtonBinding::new("Mouse", "Forward", [0x10, 0x10, 0x00]),
        ButtonBinding::new("Mouse", "Triple Click", [0x30, 0x32, 0x03]),
        ButtonBinding::new("Mouse", "Fire Key (Fast · 25ms)", [0x30, 0x19, 0x00]),
        ButtonBinding::new("Mouse", "Fire Key (Med · 50ms)", [0x30, 0x32, 0x00]),
        ButtonBinding::new("Mouse", "Fire Key (Slow · 100ms)", [0x30, 0x64, 0x00]),
        // DPI & Lighting
        ButtonBinding::new("DPI", "DPI Loop", [0x40, 0x01, 0x00]),
        ButtonBinding::new("DPI", "DPI +", [0x40, 0x02, 0x00]),
        ButtonBinding::new("DPI", "DPI -", [0x40, 0x03, 0x00]),
        ButtonBinding::new("Lighting", "Switch Effect", [0x60, 0x04, 0x00]),
        // Multimedia
        ButtonBinding::new("Media", "Play / Pause", [0x80, 0xCD, 0x00]),
        ButtonBinding::new("Media", "Stop", [0x80, 0xB7, 0x00]),
        ButtonBinding::new("Media", "Next Track", [0x80, 0xB5, 0x00]),
        ButtonBinding::new("Media", "Previous Track", [0x80, 0xB6, 0x00]),
        ButtonBinding::new("Media", "Mute", [0x80, 0xE2, 0x00]),
        ButtonBinding::new("Media", "Volume +", [0x80, 0xE9, 0x00]),
        ButtonBinding::new("Media", "Volume -", [0x80, 0xEA, 0x00]),
        ButtonBinding::new("Media", "Media Player", [0x80, 0x83, 0x01]),
        ButtonBinding::new("Media", "Mail", [0x80, 0x8A, 0x01]),
        ButtonBinding::new("Media", "Calculator", [0x80, 0x92, 0x01]),
        ButtonBinding::new("Media", "My Computer", [0x80, 0x94, 0x01]),
        // Shortcuts
        ButtonBinding::new("Shortcut", "Copy (Ctrl+C)", [0x70, 0x01, 0x06]),
        ButtonBinding::new("Shortcut", "Paste (Ctrl+V)", [0x70, 0x01, 0x19]),
        ButtonBinding::new("Shortcut", "Cut (Ctrl+X)", [0x70, 0x01, 0x1B]),
        ButtonBinding::new("Shortcut", "Undo (Ctrl+Z)", [0x70, 0x01, 0x1D]),
        ButtonBinding::new("Shortcut", "Select All (Ctrl+A)", [0x70, 0x01, 0x04]),
        ButtonBinding::new("Shortcut", "Save (Ctrl+S)", [0x70, 0x01, 0x16]),
        ButtonBinding::new("Shortcut", "Close Window (Alt+F4)", [0x70, 0x04, 0x3D]),
        ButtonBinding::new("Shortcut", "Show Desktop (Win+D)", [0x70, 0x08, 0x07]),
        ButtonBinding::new("Shortcut", "Explorer (Win+E)", [0x70, 0x08, 0x08]),
        // Disabled
        ButtonBinding::new("System", "Disabled", [0x00, 0x00, 0x00]),
    ]
}

pub fn lookup_action_label(code: [u8; 3]) -> String {
    if code[0] == 0x90 {
        let slot = code[1] & 0x0F;
        let repeat = code[2];
        return format!("Macro {} ({}×)", slot, repeat);
    }
    if code[0] == 0x30 {
        return format!("Fire Key ({}ms, loop {})", code[1], code[2]);
    }
    for entry in action_catalog() {
        if entry.code == code {
            return entry.label;
        }
    }
    format!("Custom {:02X} {:02X} {:02X}", code[0], code[1], code[2])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MacroKind {
    MouseButton = 1,
    Modifier = 2,
    Key = 3,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroEvent {
    pub kind: MacroKind,
    pub release: bool,
    pub delay_ms: u16, // 0..=4095
    pub code: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroDef {
    pub slot: u8, // 1..=15
    pub name: String,
    pub events: Vec<MacroEvent>,
}

pub fn common_hid_keys() -> &'static [(u8, &'static str)] {
    &[
        (0x04, "A"), (0x05, "B"), (0x06, "C"), (0x07, "D"), (0x08, "E"), (0x09, "F"),
        (0x0A, "G"), (0x0B, "H"), (0x0C, "I"), (0x0D, "J"), (0x0E, "K"), (0x0F, "L"),
        (0x10, "M"), (0x11, "N"), (0x12, "O"), (0x13, "P"), (0x14, "Q"), (0x15, "R"),
        (0x16, "S"), (0x17, "T"), (0x18, "U"), (0x19, "V"), (0x1A, "W"), (0x1B, "X"),
        (0x1C, "Y"), (0x1D, "Z"),
        (0x1E, "1"), (0x1F, "2"), (0x20, "3"), (0x21, "4"), (0x22, "5"),
        (0x23, "6"), (0x24, "7"), (0x25, "8"), (0x26, "9"), (0x27, "0"),
        (0x28, "Enter"), (0x29, "Esc"), (0x2A, "Backspace"), (0x2B, "Tab"), (0x2C, "Space"),
        (0x3A, "F1"), (0x3B, "F2"), (0x3C, "F3"), (0x3D, "F4"), (0x3E, "F5"), (0x3F, "F6"),
        (0x40, "F7"), (0x41, "F8"), (0x42, "F9"), (0x43, "F10"), (0x44, "F11"), (0x45, "F12"),
    ]
}

pub fn common_mouse_codes() -> &'static [(u8, &'static str)] {
    &[
        (0x01, "Left Click"),
        (0x02, "Right Click"),
        (0x04, "Middle Click"),
        (0x08, "Back"),
        (0x10, "Forward"),
    ]
}

pub fn common_mod_codes() -> &'static [(u8, &'static str)] {
    &[
        (0x01, "Left Ctrl"),
        (0x02, "Left Shift"),
        (0x04, "Left Alt"),
        (0x08, "Left Win"),
        (0x10, "Right Ctrl"),
        (0x20, "Right Shift"),
        (0x40, "Right Alt"),
    ]
}

pub fn macro_event_label(ev: &MacroEvent) -> String {
    let dir = if ev.release { "UP" } else { "DN" };
    let name = match ev.kind {
        MacroKind::Key => common_hid_keys()
            .iter()
            .find(|(c, _)| *c == ev.code)
            .map(|(_, n)| *n)
            .unwrap_or("Key"),
        MacroKind::MouseButton => common_mouse_codes()
            .iter()
            .find(|(c, _)| *c == ev.code)
            .map(|(_, n)| *n)
            .unwrap_or("Mouse"),
        MacroKind::Modifier => common_mod_codes()
            .iter()
            .find(|(c, _)| *c == ev.code)
            .map(|(_, n)| *n)
            .unwrap_or("Mod"),
    };
    format!("{} {} (0x{:02X}) · {}ms", name, dir, ev.code, ev.delay_ms)
}

/// Builds a 33-byte HID Feature Report frame (`[REPORT_ID, 0x01, cmd, 0x00, seq, chunk, len, data...]`).
pub fn build_request(command: u8, seq: u8, chunk: u8, data: &[u8], write: bool) -> [u8; REPORT_LEN] {
    let mut pkt = [0u8; REPORT_LEN];
    pkt[0] = REPORT_ID;
    pkt[1] = 0x01;
    pkt[2] = command;
    pkt[3] = 0x00;
    pkt[4] = seq;
    if write {
        let len = data.len().min(MAX_DATA_LEN);
        pkt[5] = chunk;
        pkt[6] = len as u8;
        pkt[7..7 + len].copy_from_slice(&data[..len]);
    }
    pkt
}

pub fn build_status_query(seq: u8) -> [u8; REPORT_LEN] {
    build_request(cmd::STATUS, seq, 0x00, &[], false)
}

pub fn build_ping(seq: u8) -> [u8; REPORT_LEN] {
    build_request(cmd::PING, seq, 0x01, &[0xFF], true)
}

/// Decodes a 33-byte (with report ID) or 32-byte (payload only) status response.
pub fn decode_status(raw_buf: &[u8]) -> Result<DeviceStatus, String> {
    let payload = if raw_buf.len() >= 33 && raw_buf[0] == REPORT_ID && raw_buf[1] == 0x01 {
        &raw_buf[1..33]
    } else if raw_buf.len() >= 21 {
        raw_buf
    } else {
        return Err(format!("Status packet too short ({} bytes)", raw_buf.len()));
    };

    if payload[1] != cmd::STATUS {
        return Err(format!("Unexpected command reply 0x{:02X} (expected 0x20)", payload[1]));
    }
    if payload[2] != 0x00 {
        return Err(format!("Device returned non-zero status 0x{:02X}", payload[2]));
    }

    let tag_bytes = &payload[7..11];
    let model_tag: String = tag_bytes.iter().map(|&b| b as char).collect();
    if !model_tag.starts_with('M') {
        return Err(format!("Unknown model signature: {:?}", model_tag));
    }
    let extra = payload[11];
    let mut firmware_tag = model_tag.clone();
    if extra.is_ascii_alphanumeric() {
        firmware_tag.push(extra as char);
    }

    let stage_byte = payload[15];
    let active_stage = (stage_byte >> 4).saturating_sub(1).min(5);
    let enabled_count = (stage_byte & 0x0F).clamp(1, 6);
    let charge_state = payload[18];
    let battery_percent = if charge_state == 2 {
        100
    } else {
        payload[17].min(100)
    };
    let linked = payload[2] == 0x00 && payload[20] == 0x01;

    let mut raw = [0u8; 32];
    let copy_len = payload.len().min(32);
    raw[..copy_len].copy_from_slice(&payload[..copy_len]);

    Ok(DeviceStatus {
        linked,
        model_tag,
        firmware_tag,
        sensor_code: payload[14],
        active_stage,
        enabled_count,
        polling_hz: interval_to_polling_hz(payload[16]),
        battery_percent,
        charge_state,
        raw,
    })
}

/// Command `0x05` — 18 bytes: `[(active+1)<<4 | enabled_count, enabled_mask, 6x u16 LE code, 0,0,0,0]`.
pub fn build_dpi_stages_data(cfg: &DpiConfig) -> [u8; 18] {
    let mut data = [0u8; 18];
    let mask = cfg.enabled_mask();
    let count = mask.count_ones() as u8;
    let active = cfg.active_stage.min(5);
    data[0] = ((active + 1) << 4) | (count & 0x0F);
    data[1] = mask;
    for (i, stage) in cfg.stages.iter().enumerate() {
        let code = dpi_to_wire_code(stage.dpi);
        data[2 + i * 2] = (code & 0xFF) as u8;
        data[3 + i * 2] = (code >> 8) as u8;
    }
    data
}

/// Command `0x06` — 24 bytes: `8 x [R, G, B]`.
pub fn build_dpi_colors_data(cfg: &DpiConfig) -> [u8; 24] {
    let mut data = [0xFFu8; 24];
    for (i, stage) in cfg.stages.iter().enumerate() {
        data[i * 3] = stage.color[0];
        data[i * 3 + 1] = stage.color[1];
        data[i * 3 + 2] = stage.color[2];
    }
    data
}

/// Command `0x07` — 1 byte polling interval (`1=1000Hz, 2=500Hz, 4=250Hz, 8=125Hz`).
pub fn build_polling_data(hz: u16) -> [u8; 1] {
    [polling_hz_to_interval(hz)]
}

/// Command `0x08` — variable length payload verified from `CosmicByteSentinel.exe` (`0x430B13..0x430F4C`).
pub fn build_lighting_data(cfg: &LightingConfig) -> Vec<u8> {
    let mode_byte = cfg.mode as u8;
    let b = (cfg.brightness.min(3) + 1) << 4;
    let s = cfg.speed.min(2) + 1;
    let level = b | (s & 0x0F);

    let mut out = vec![mode_byte, level];
    match cfg.mode {
        LightingMode::Off
        | LightingMode::Neon
        | LightingMode::Tail
        | LightingMode::Tailing
        | LightingMode::Wave => {}
        LightingMode::ColorfulStreaming => {
            out.push(cfg.direction.min(1));
        }
        LightingMode::Breathing => {
            let colors: Vec<[u8; 3]> = cfg.breathing_colors.iter().copied().take(7).collect();
            let colors = if colors.is_empty() {
                vec![[0x5D, 0xDE, 0x89]]
            } else {
                colors
            };
            out.push(colors.len() as u8);
            for rgb in colors {
                out.extend_from_slice(&rgb);
            }
        }
        LightingMode::Steady => {
            out.extend_from_slice(&cfg.steady_color);
        }
        LightingMode::ColorfulSteady => {
            for rgb in &cfg.multi_colors {
                out.extend_from_slice(rgb);
            }
        }
        LightingMode::Flicker => {
            out.extend_from_slice(&cfg.flicker_colors[0]);
            out.extend_from_slice(&cfg.flicker_colors[1]);
        }
    }
    out
}

/// Command `0x09` — **2 bytes** `[lod_mm (1 or 2), 0x00]` (confirmed at `0x431372` in `CosmicByteSentinel.exe`).
pub fn build_lift_off_data(lod_mm: u8) -> [u8; 2] {
    [if lod_mm == 1 { 1 } else { 2 }, 0x00]
}

/// Command `0x0A` — 1 byte debounce time in ms (even values `0..=30`).
pub fn build_debounce_data(ms: u8) -> [u8; 1] {
    let clamped = ms.min(30);
    [clamped - (clamped % 2)]
}

/// Command `0x0B` — 2 bytes `[idle_minutes (3..=10), turn_off_lights_on_move (0|1)]`.
pub fn build_power_data(idle_minutes: u8, lights_off_on_move: bool) -> [u8; 2] {
    [
        idle_minutes.clamp(SLEEP_MIN_MINUTES, SLEEP_MAX_MINUTES),
        if lights_off_on_move { 1 } else { 0 },
    ]
}

/// Command `0x0C` — 1 byte motion wakeup (`0|1`).
pub fn build_motion_wake_data(enabled: bool) -> [u8; 1] {
    [if enabled { 1 } else { 0 }]
}

/// Command `0x04` — 4 bytes `[button_index (0..=5), type, b1, b2]`.
pub fn build_button_data(button_index: u8, action: [u8; 3]) -> [u8; 4] {
    [button_index.min(5), action[0], action[1], action[2]]
}

pub fn build_macro_action_code(slot: u8, repeat: u8) -> [u8; 3] {
    [0x90, 0x20 | slot.clamp(1, MACRO_MAX_SLOTS), repeat.max(1)]
}

pub fn encode_macro_event(ev: &MacroEvent) -> [u8; 3] {
    let delay = ev.delay_ms.min(4095);
    let b0 = if ev.release { 0x80 } else { 0x00 }
        | (((ev.kind as u8) & 0x07) << 4)
        | (((delay >> 8) & 0x0F) as u8);
    let b1 = (delay & 0xFF) as u8;
    [b0, b1, ev.code]
}

/// Command `0x0E` — chunked macro upload (`chunk = (idx << 4) | total`, max 25 bytes per frame).
pub fn build_macro_chunks(slot: u8, events: &[MacroEvent]) -> Vec<(u8, Vec<u8>)> {
    let slot = slot.clamp(1, MACRO_MAX_SLOTS);
    let mut raw = Vec::with_capacity(events.len().min(MACRO_MAX_EVENTS) * 3);
    for ev in events.iter().take(MACRO_MAX_EVENTS) {
        raw.extend_from_slice(&encode_macro_event(ev));
    }
    let total = raw.chunks(25).len().max(1);
    let mut out = Vec::with_capacity(total);
    if raw.is_empty() {
        out.push(((0u8 << 4) | 1, vec![slot]));
    } else {
        for (idx, slice) in raw.chunks(25).enumerate() {
            let chunk = ((idx as u8) << 4) | (total as u8);
            let mut data = Vec::with_capacity(1 + slice.len());
            data.push(slot);
            data.extend_from_slice(slice);
            out.push((chunk, data));
        }
    }
    out
}

/// Decodes the mouse's asynchronous notification input report (`Report ID 0x05`, cmd `0x06`).
pub fn decode_input_event(buf: &[u8]) -> Option<InputEvent> {
    if buf.len() >= 5 && buf[0] == 0x05 && buf[1] == 0x06 {
        let polling_hz = interval_to_polling_hz(buf[3]);
        let active_stage = buf[4].saturating_sub(1).min(5);
        return Some(InputEvent::DpiOrPollingChanged {
            active_stage,
            polling_hz,
        });
    }
    None
}

pub fn format_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_live_sentinel_status_capture() {
        // Exact live capture from the connected Cosmic Byte Sentinel (248A:5B2F)
        let pkt: [u8; 33] = [
            0x0c, 0x01, 0x20, 0x00, 0x01, 0x01, 0x10, 0x00,
            0x4d, 0x30, 0x31, 0x39, 0x25, 0x01, 0x00, 0x25,
            0x12, 0xff, 0x5c, 0x00, 0xff, 0x01, 0x00, 0x00,
            0xa8, 0x99, 0x61, 0x38, 0xff, 0xc7, 0x67, 0x09, 0x6d,
        ];
        let st = decode_status(&pkt).expect("valid Sentinel status");
        assert!(st.linked);
        assert!(st.is_sentinel());
        assert_eq!(st.model_tag, "M019");
        assert_eq!(st.sensor_code, SENSOR_PMW3325);
        assert_eq!(st.sensor_label(), "PMW3325");
        assert_eq!(st.active_stage, 0);
        assert_eq!(st.enabled_count, 2);
        assert_eq!(st.polling_hz, None);
        assert_eq!(st.battery_percent, 92);
        assert_eq!(st.charge_state, 0);
    }

    #[test]
    fn dpi_ladder_matches_sentinel_exe() {
        assert_eq!(PMW3325_DPI_LADDER.len(), 59);
        assert_eq!(dpi_to_wire_code(200), 1);
        assert_eq!(dpi_to_wire_code(800), 7);
        assert_eq!(dpi_to_wire_code(1200), 11);
        assert_eq!(dpi_to_wire_code(1600), 15);
        assert_eq!(dpi_to_wire_code(3200), 31);
        assert_eq!(dpi_to_wire_code(6400), 52);
        assert_eq!(dpi_to_wire_code(10000), 59);
    }

    #[test]
    fn command_layouts_match_disassembly() {
        assert_eq!(build_lift_off_data(1), [1, 0]);
        assert_eq!(build_lift_off_data(2), [2, 0]);
        assert_eq!(build_debounce_data(11), [10]);
        assert_eq!(build_power_data(3, true), [3, 1]);
        assert_eq!(build_polling_data(1000), [1]);
        assert_eq!(build_polling_data(125), [8]);

        let mut light = LightingConfig::default();
        light.mode = LightingMode::ColorfulStreaming;
        light.brightness = 3; // 100% -> 4
        light.speed = 1; // Medium -> 2
        light.direction = 1;
        assert_eq!(build_lighting_data(&light), vec![1, 0x42, 1]);

        light.mode = LightingMode::Steady;
        light.steady_color = [0xFF, 0x00, 0xFF];
        assert_eq!(build_lighting_data(&light), vec![3, 0x42, 0xFF, 0x00, 0xFF]);

        light.mode = LightingMode::ColorfulSteady;
        assert_eq!(build_lighting_data(&light).len(), 23);

        light.mode = LightingMode::Flicker;
        assert_eq!(build_lighting_data(&light).len(), 8);

        let dpi_cfg = DpiConfig::default();
        let data = build_dpi_stages_data(&dpi_cfg);
        assert_eq!(data[0], 0x24); // active=1 -> 2<<4, enabled=4
        assert_eq!(data[1], 0x0F); // first 4 stages
        assert_eq!(u16::from_le_bytes([data[2], data[3]]), 7); // 800 DPI
    }
}
