# Architecture

Sentinel Control is a single-binary pure-Rust GUI application targeting Windows x86_64 (`eframe` / `egui` over `glow` + direct `windows-sys` Win32 APIs).

## Module Layout

| File | Responsibility |
| --- | --- |
| `src/main.rs` | Window creation (`1180×760`, min `920×620`), programmatic app icon, release `windows_subsystem = "windows"`. |
| `src/protocol.rs` | Pure, unit-tested protocol codec for Cosmic Byte Sentinel (`M019` / `PMW3325`): DPI ladder, 33-byte `0x0C` framing, all 10 LED modes, buttons, macros, `0x20` status decoder, and `0x05` input-event decoder. |
| `src/hid_win.rs` | Direct Win32 HID enumeration (`SetupDi*`, `HidD_*`, `HidP_GetCaps`), background worker thread owning device handles, command queue (`mpsc`), 3-second battery/link polling, passive `0x05` input-report listener, and ring-buffered hex packet logger. |
| `src/win_mouse.rs` | Universal Win32 mouse settings (`SystemParametersInfoW`, `GetDoubleClickTime`/`SetDoubleClickTime`, `SwapMouseButton`). |
| `src/profile.rs` | Profile/macro/theme JSON persistence (`%APPDATA%\sentinel-control\state.json`), presets, and UTF-16LE importer for official Sentinel `.psf` files (`%APPDATA%\GamingMouseData20230410B\config\`). |
| `src/theme.rs` | Dark instrument-style design tokens (`#08090a` sidebar, `#0c0d0f` ground, `#131518` panel, `#1b1e22` elevated), 5 selectable accent themes, and reusable card/badge helpers. |
| `src/mouse_art.rs` | Interactive `egui::Painter` Cosmic Byte Sentinel silhouette with animated RGB simulation across all 10 LED modes, active DPI wheel indicator, and clickable button hotspots. |
| `src/app.rs` | 7-page desktop UI (`Overview`, `DPI Stages`, `LED Lighting`, `Performance`, `Buttons`, `Macros`, `Windows & HID`), custom vector nav icons, Polling Rate Analyzer, Double-Click Test Pad, and toast bar. |

## Threading Model

- **UI Thread (`eframe`):** Renders controls at interactive frame rates (33 ms repaint when animated LED preview is active, 500 ms idle tick for status updates). Never blocks on USB/HID I/O.
- **HID Worker Thread (`sentinel-hid-worker`):** Owns the read/write HID handle, processes queued `HidCommand` messages with `60 ms` write pacing, rescans every `3 s` on disconnect, and records `TX`/`RX`/`ERR`/`INFO` entries.
- **Input Listener Thread (`sentinel-input-events`):** Passively reads report ID `0x05` on the notification collection to keep active DPI/polling state synced when hardware buttons are pressed.

## Safety Guards

- **No unprompted writes:** Hardware writes only happen on explicit **Apply to Mouse** (or section Apply button) clicks, unless **Auto-apply** is enabled by the user.
- **Left-click protection:** Button assignment refuses to overwrite the last remaining `Left Click` (`10 01 00`) binding.
- **Bounded inputs:** Debounce clamps to even `0–30 ms`, sleep timeout to `3–10 min`, macro slots to `1–15`, events to `125`, and delays to `0–4095 ms`.
