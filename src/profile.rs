//! Persistent profile store (`%APPDATA%\omnimouse\state.json`, migrating
//! legacy `%APPDATA%\sentinel-control\state.json`) and importer for official
//! Cosmic Byte Sentinel `.psf` profiles (`%APPDATA%\GamingMouseData20230410B\config\default0..4.psf`).

use crate::protocol::{
    default_buttons, lookup_action_label, nearest_dpi, ButtonBinding, DpiConfig, DpiStage,
    LightingConfig, LightingMode, MacroDef, PMW3325_DPI_LADDER,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccentTheme {
    PhosphorGreen,
    IceCyan,
    SignalAmber,
    VioletDusk,
    Crimson,
}

impl AccentTheme {
    pub const ALL: [AccentTheme; 5] = [
        AccentTheme::PhosphorGreen,
        AccentTheme::IceCyan,
        AccentTheme::SignalAmber,
        AccentTheme::VioletDusk,
        AccentTheme::Crimson,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::PhosphorGreen => "Phosphor",
            Self::IceCyan => "Ice Cyan",
            Self::SignalAmber => "Amber",
            Self::VioletDusk => "Violet",
            Self::Crimson => "Crimson",
        }
    }

    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::PhosphorGreen => [0x5D, 0xDE, 0x89],
            Self::IceCyan => [0x67, 0xD8, 0xFF],
            Self::SignalAmber => [0xF2, 0xB8, 0x4B],
            Self::VioletDusk => [0xA7, 0x8B, 0xFA],
            Self::Crimson => [0xFF, 0x6B, 0x6B],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MouseProfile {
    pub name: String,
    pub dpi: DpiConfig,
    pub polling_hz: u16,
    pub lift_off_mm: u8,         // 1 or 2
    pub debounce_ms: u8,         // even 0..=30
    pub sleep_minutes: u8,       // 3..=10
    pub lights_off_on_move: bool,
    pub motion_wakeup: bool,
    pub lighting: LightingConfig,
    pub buttons: [ButtonBinding; 6],
}

impl Default for MouseProfile {
    fn default() -> Self {
        Self {
            name: "Profile 1".to_string(),
            dpi: DpiConfig::default(),
            polling_hz: 1000,
            lift_off_mm: 2,
            debounce_ms: 4,
            sleep_minutes: 3,
            lights_off_on_move: true,
            motion_wakeup: true,
            lighting: LightingConfig::default(),
            buttons: default_buttons(),
        }
    }
}

impl MouseProfile {
    pub fn preset_power_saving() -> Self {
        let mut p = Self::default();
        p.name = "Power Saving".into();
        p.polling_hz = 125;
        p.debounce_ms = 12;
        p.sleep_minutes = 3;
        p.lights_off_on_move = true;
        p.lighting.mode = LightingMode::Off;
        p
    }

    pub fn preset_office() -> Self {
        let mut p = Self::default();
        p.name = "Office".into();
        p.polling_hz = 250;
        p.debounce_ms = 8;
        p.sleep_minutes = 5;
        p.lights_off_on_move = true;
        p.lighting.mode = LightingMode::Steady;
        p.lighting.brightness = 1;
        p.lighting.steady_color = [0x67, 0xD8, 0xFF];
        p
    }

    pub fn preset_gaming() -> Self {
        let mut p = Self::default();
        p.name = "Gaming".into();
        p.polling_hz = 1000;
        p.lift_off_mm = 1;
        p.debounce_ms = 2;
        p.sleep_minutes = 8;
        p.lights_off_on_move = false;
        p.motion_wakeup = true;
        p.lighting.mode = LightingMode::ColorfulStreaming;
        p.lighting.brightness = 2;
        p.lighting.speed = 1;
        p
    }

    pub fn preset_esports() -> Self {
        let mut p = Self::default();
        p.name = "Esports".into();
        p.polling_hz = 1000;
        p.lift_off_mm = 1;
        p.debounce_ms = 0;
        p.sleep_minutes = 10;
        p.lights_off_on_move = true;
        p.motion_wakeup = true;
        p.lighting.mode = LightingMode::Off;
        p
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppRule {
    pub exe_name: String,
    pub profile_index: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub active_profile: usize,
    pub profiles: Vec<MouseProfile>,
    pub macros: Vec<MacroDef>,
    #[serde(default)]
    pub auto_apply: bool,
    #[serde(default = "default_accent")]
    pub accent: AccentTheme,
    /// Opt-in system tray mode (default false = zero-daemon on close).
    #[serde(default)]
    pub tray_mode: bool,
    /// Opt-in low-battery toast notification (only active when tray mode is on).
    #[serde(default = "default_true")]
    pub low_battery_alert: bool,
    /// Opt-in foreground .exe profile auto-switcher.
    #[serde(default)]
    pub auto_switch_enabled: bool,
    /// Default fallback profile index when no app rule matches.
    #[serde(default)]
    pub fallback_profile: usize,
    /// Foreground app → profile mapping rules.
    #[serde(default)]
    pub app_rules: Vec<AppRule>,
}

fn default_accent() -> AccentTheme {
    AccentTheme::PhosphorGreen
}

fn default_true() -> bool {
    true
}

impl Default for AppState {
    fn default() -> Self {
        let mut p1 = MouseProfile::default();
        p1.name = "Main".into();
        let mut p2 = MouseProfile::preset_gaming();
        p2.name = "Gaming".into();
        let mut p3 = MouseProfile::preset_esports();
        p3.name = "Esports".into();
        let mut p4 = MouseProfile::preset_office();
        p4.name = "Office".into();
        let mut p5 = MouseProfile::preset_power_saving();
        p5.name = "Battery Saver".into();

        Self {
            active_profile: 0,
            profiles: vec![p1, p2, p3, p4, p5],
            macros: Vec::new(),
            auto_apply: false,
            accent: AccentTheme::PhosphorGreen,
            tray_mode: false,
            low_battery_alert: true,
            auto_switch_enabled: false,
            fallback_profile: 0,
            app_rules: Vec::new(),
        }
    }
}

pub fn app_state_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("omnimouse").join("state.json")
}

fn legacy_state_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("sentinel-control").join("state.json")
}

pub fn official_sentinel_config_dir() -> Option<PathBuf> {
    let appdata = PathBuf::from(std::env::var_os("APPDATA")?);
    let candidate = appdata.join("GamingMouseData20230410B").join("config");
    if candidate.is_dir() {
        Some(candidate)
    } else {
        None
    }
}

pub fn load_state() -> AppState {
    let path = app_state_path();
    let candidate = if path.exists() { path } else { legacy_state_path() };
    if let Ok(text) = std::fs::read_to_string(&candidate) {
        if let Ok(mut st) = serde_json::from_str::<AppState>(&text) {
            if st.profiles.is_empty() {
                st = AppState::default();
            }
            st.active_profile = st.active_profile.min(st.profiles.len() - 1);
            return st;
        }
    }
    let mut st = AppState::default();
    // On first launch, seed Profile 1 from the user's real Cosmic Byte Sentinel config!
    if let Some(dir) = official_sentinel_config_dir() {
        let p0 = dir.join("default0.psf");
        if let Ok(imported) = import_sentinel_psf(&p0) {
            st.profiles[0] = imported;
        }
    }
    st
}

pub fn save_state(st: &AppState) -> Result<(), String> {
    let path = app_state_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Could not create config dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(st)
        .map_err(|e| format!("Serialize error: {e}"))?;
    std::fs::write(&path, json).map_err(|e| format!("Write error: {e}"))
}

pub fn export_state_json(st: &AppState) -> Result<String, String> {
    serde_json::to_string_pretty(st).map_err(|e| format!("Export failed: {e}"))
}

pub fn parse_and_validate_state_json(raw: &str) -> Result<AppState, String> {
    let mut st: AppState = serde_json::from_str(raw)
        .map_err(|e| format!("Invalid backup JSON: {e}"))?;
    if st.profiles.is_empty() {
        return Err("Backup contains no profiles".into());
    }
    if st.profiles.len() > 10 {
        st.profiles.truncate(10);
    }
    st.active_profile = st.active_profile.min(st.profiles.len() - 1);
    st.fallback_profile = st.fallback_profile.min(st.profiles.len() - 1);
    for p in &mut st.profiles {
        p.lift_off_mm = if p.lift_off_mm == 1 { 1 } else { 2 };
        let c = p.debounce_ms.min(30);
        p.debounce_ms = c - (c % 2);
        p.sleep_minutes = p.sleep_minutes.clamp(3, 10);
        if !p.buttons.iter().any(|b| b.is_left_click()) {
            p.buttons[0] = ButtonBinding::new("Mouse", "Left Click", [0x10, 0x01, 0x00]);
        }
    }
    Ok(st)
}

pub fn import_state_json(raw: &str) -> Result<AppState, String> {
    let st = parse_and_validate_state_json(raw)?;
    save_state(&st)?;
    Ok(st)
}

fn read_text_auto(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Read {}: {e}", path.display()))?;
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        Ok(String::from_utf16_lossy(&u16s))
    } else if bytes.starts_with(&[0xFE, 0xFF]) {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        Ok(String::from_utf16_lossy(&u16s))
    } else {
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}

fn parse_hex_rgb(s: &str) -> Option<[u8; 3]> {
    let s = s.trim();
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some([r, g, b])
}

/// Imports an official Cosmic Byte Sentinel `.psf` file (UTF-16LE INI).
pub fn import_sentinel_psf(path: &Path) -> Result<MouseProfile, String> {
    let text = read_text_auto(path)?;
    let mut kv: HashMap<String, String> = HashMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('[') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            kv.insert(k.trim().to_string(), v.trim().to_string());
        }
    }

    let mut p = MouseProfile::default();
    if let Some(name) = kv.get("ProfileName").filter(|s| !s.is_empty()) {
        p.name = name.clone();
    }

    if let Some(v) = kv.get("DPIOffOnFlagValue") {
        if let Ok(mask) = u8::from_str_radix(v, 16) {
            for i in 0..6 {
                p.dpi.stages[i].enabled = (mask & (1 << i)) != 0;
            }
        }
    }

    for i in 0..6 {
        let key = format!("XYSetting{}Value", i + 1);
        if let Some(v) = kv.get(&key) {
            if let Ok(idx) = usize::from_str_radix(v, 16) {
                let dpi = PMW3325_DPI_LADDER.get(idx).copied().unwrap_or(1600);
                p.dpi.stages[i].dpi = nearest_dpi(dpi);
            }
        }
        let ckey = format!("DPILevelIndication{}Valuer", i);
        if let Some(rgb) = kv.get(&ckey).and_then(|s| parse_hex_rgb(s)) {
            p.dpi.stages[i].color = rgb;
        }
    }

    if let Some(v) = kv.get("CurrentDPILevelValue") {
        if let Ok(st) = u8::from_str_radix(v, 16) {
            p.dpi.active_stage = st.min(5);
        }
    }

    if let Some(v) = kv.get("PollingRateValue") {
        p.polling_hz = match v.as_str() {
            "000000" => 125,
            "010000" => 250,
            "020000" => 500,
            _ => 1000,
        };
    }

    if let Some(v) = kv.get("LiftDetectionHeight").and_then(|s| s.parse::<u8>().ok()) {
        p.lift_off_mm = if v == 1 { 1 } else { 2 };
    }
    if let Some(v) = kv.get("KeyDebounce").and_then(|s| s.parse::<u8>().ok()) {
        let c = v.min(30);
        p.debounce_ms = c - (c % 2);
    }
    if let Some(v) = kv.get("PowerDownTime").and_then(|s| s.parse::<u8>().ok()) {
        p.sleep_minutes = v.clamp(3, 10);
    }
    if let Some(v) = kv.get("MoveLightingOnOffMode").and_then(|s| s.parse::<u8>().ok()) {
        p.lights_off_on_move = v != 0;
    }
    if let Some(v) = kv.get("MotionWakeup").and_then(|s| s.parse::<u8>().ok()) {
        p.motion_wakeup = v != 0;
    }

    // Lighting
    if let Some(v) = kv.get("Lighting1ModeValue") {
        if v.len() >= 2 {
            if let Ok(mode) = u8::from_str_radix(&v[..2], 16) {
                p.lighting.mode = LightingMode::from_u8(mode);
            }
        }
    }
    if let Some(v) = kv.get("Lighting1OffOn") {
        if v == "00" {
            p.lighting.mode = LightingMode::Off;
        }
    }
    let m_idx = p.lighting.mode as usize;
    if let Some(speeds) = kv.get("Lighting1Speed") {
        let parts: Vec<&str> = speeds.split('|').collect();
        if let Some(s) = parts.get(m_idx).and_then(|x| u8::from_str_radix(x, 16).ok()) {
            p.lighting.speed = s.min(2);
        }
    }
    if let Some(brights) = kv.get("Lighting1Brightness") {
        let parts: Vec<&str> = brights.split('|').collect();
        if let Some(b) = parts.get(m_idx).and_then(|x| u8::from_str_radix(x, 16).ok()) {
            p.lighting.brightness = b.min(3);
        }
    }
    if let Some(dirs) = kv.get("Lighting1Direction") {
        let parts: Vec<&str> = dirs.split('|').collect();
        if let Some(d) = parts.get(1).and_then(|x| u8::from_str_radix(x, 16).ok()) {
            p.lighting.direction = d.min(1);
        }
    }
    if let (Some(sel_all), Some(col_all)) = (
        kv.get("Lighting1ColorSelected"),
        kv.get("Lighting1FixedColor"),
    ) {
        let sel_rows: Vec<&str> = sel_all.split(';').collect();
        let col_rows: Vec<&str> = col_all.split(';').collect();
        // Breathing (mode 2)
        if let (Some(sr), Some(cr)) = (sel_rows.get(2), col_rows.get(2)) {
            let sels: Vec<&str> = sr.split('|').collect();
            let cols: Vec<&str> = cr.split('|').collect();
            let mut palette = Vec::new();
            for i in 0..7 {
                if sels.get(i).copied() == Some("01") {
                    if let Some(rgb) = cols.get(i).and_then(|c| parse_hex_rgb(c)) {
                        if rgb != [0, 0, 0] {
                            palette.push(rgb);
                        }
                    }
                }
            }
            if !palette.is_empty() {
                p.lighting.breathing_colors = palette;
            }
        }
        // Steady (mode 3)
        if let Some(cr) = col_rows.get(3) {
            if let Some(rgb) = cr.split('|').next().and_then(parse_hex_rgb) {
                p.lighting.steady_color = rgb;
            }
        }
        // Colorful Steady (mode 6)
        if let Some(cr) = col_rows.get(6) {
            let cols: Vec<&str> = cr.split('|').collect();
            for i in 0..7 {
                if let Some(rgb) = cols.get(i).and_then(|c| parse_hex_rgb(c)) {
                    p.lighting.multi_colors[i] = rgb;
                }
            }
        }
        // Flicker (mode 7)
        if let Some(cr) = col_rows.get(7) {
            let cols: Vec<&str> = cr.split('|').collect();
            for i in 0..2 {
                if let Some(rgb) = cols.get(i).and_then(|c| parse_hex_rgb(c)) {
                    p.lighting.flicker_colors[i] = rgb;
                }
            }
        }
    }

    // Buttons (Key0..Key5)
    for i in 0..6 {
        let key = format!("Key{}Value", i);
        if let Some(v) = kv.get(&key) {
            if v.len() == 6 {
                if let (Ok(b0), Ok(b1), Ok(b2)) = (
                    u8::from_str_radix(&v[0..2], 16),
                    u8::from_str_radix(&v[2..4], 16),
                    u8::from_str_radix(&v[4..6], 16),
                ) {
                    let code = [b0, b1, b2];
                    let label = lookup_action_label(code);
                    let cat = match b0 {
                        0x10 | 0x30 => "Mouse",
                        0x40 => "DPI",
                        0x60 => "Lighting",
                        0x70 => "Shortcut",
                        0x80 => "Media",
                        0x90 => "Macro",
                        _ => "System",
                    };
                    p.buttons[i] = ButtonBinding::new(cat, &label, code);
                }
            }
        }
    }

    // Ensure at least one Left Click exists
    if !p.buttons.iter().any(|b| b.is_left_click()) {
        p.buttons[0] = ButtonBinding::new("Mouse", "Left Click", [0x10, 0x01, 0x00]);
    }

    Ok(p)
}

pub fn import_all_official_profiles() -> Vec<MouseProfile> {
    let mut out = Vec::new();
    if let Some(dir) = official_sentinel_config_dir() {
        for i in 0..5 {
            let p = dir.join(format!("default{i}.psf"));
            if let Ok(prof) = import_sentinel_psf(&p) {
                out.push(prof);
            }
        }
    }
    out
}

#[allow(dead_code)]
fn _unused_dpi_stage(_s: DpiStage) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_backup_roundtrip_and_clamping() {
        let mut st = AppState::default();
        st.active_profile = 99;
        st.fallback_profile = 99;
        st.profiles[0].lift_off_mm = 7;
        st.profiles[0].debounce_ms = 13;
        st.profiles[0].sleep_minutes = 99;
        st.profiles[0].buttons[0] = ButtonBinding::new("Mouse", "Right Click", [0x10, 0x02, 0x00]);
        let json = export_state_json(&st).expect("export");
        let parsed = parse_and_validate_state_json(&json).expect("validate");
        assert!(parsed.active_profile < parsed.profiles.len());
        assert!(parsed.fallback_profile < parsed.profiles.len());
        assert_eq!(parsed.profiles[0].lift_off_mm, 2);
        assert_eq!(parsed.profiles[0].debounce_ms, 12);
        assert_eq!(parsed.profiles[0].sleep_minutes, 10);
        assert!(parsed.profiles[0].buttons.iter().any(|b| b.is_left_click()));
        assert!(!parsed.tray_mode);
        assert!(!parsed.auto_switch_enabled);
    }
}
