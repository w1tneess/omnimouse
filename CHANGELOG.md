# Changelog

All notable changes to Sentinel Control are documented in this file.

## [0.3.1] - 2026-12-21

### Changed
- **Real Cosmic Byte Sentinel product cutout:** Replaced the stylized SVG mouse with a clean, edge-defringed top-down cutout of the real Cosmic Byte Sentinel (`ui/mouse/sentinel-base.png`, `sentinel-rgb-mask.png`, `sentinel-wheel-mask.png` — 133 KB total embedded into the executable).
- **Live mask-composited RGB & DPI wheel glow:** CSS `mask-image` + `mix-blend-mode: screen` animates the real honeycomb diffuser matrix at 60fps across all 10 hardware LED modes and tints the physical scroll-wheel light pipes to your active DPI stage color, paired with frosted-glass interactive button pins (`1–6`).

## [0.3.0] - 2026-12-21

### Added
- **Bespoke Sentinel Control logo & native Windows icon:** Designed a custom vector emblem (`assets/logo.svg`, `logo-512.png`, `logo-256.png`, and multi-size `assets/sentinel.ico` 16–256 px) depicting twin sculpted wing-paddles cradling a glowing emerald optical wheel/diamond core. Embedded natively into `sentinel-control.exe` via `build.rs` + `rc.exe` and rendered in the sidebar, Command Palette, and `README.md`.
- **Command Palette (`Ctrl+K`) & keyboard shortcuts:** Instant search & execution for navigation, profiles, polling rate, LOD, all 10 LED modes, presets, themes, and hardware actions (`Ctrl+S` Apply, `Ctrl+B` collapse sidebar, `1–7` switch tabs, `Esc` close).
- **Overview Quick Tune dock:** Inline `− / +` DPI stepper on the sticky hero mouse stage, polling rate segmented bar (`125–1000 Hz`), `1 mm / 2 mm` LOD toggle, top 6 LED quick chips, and always-visible live battery pill in the topbar.
- **Interactive pin hover tooltips:** Hovering any button pin (`1–6`) on the Overview mouse stage displays its live assignment pill.

### Fixed
- Locked hero stage with `isolation: isolate` and sticky positioning so the sculpted mouse and DPI stepper stay centered above the fold.
- Removed stray backticks in the Overview subtitle.

## [0.2.0] - 2026-12-21

### Changed
- **Complete UI overhaul:** Replaced the `eframe`/`egui` frontend with a pure-Rust `wry` + `tao` desktop shell (WebView2, zero Node/npm build step), shrinking the standalone binary from `5.23 MB` to **`1.80 MB`** and idle RAM from `~78 MB` to **`~26 MB`**.
- **OpenMouse Desktop aesthetic:** Self-hosted `DM Sans` variable typography (SIL OFL 1.1), layered obsidian surfaces with specular sheen and ambient phosphor ASCII field, native Windows 11 dark titlebar (`DWMWA_USE_IMMERSIVE_DARK_MODE`), 6 switchable themes, collapsible sidebar, crisp stroke-1.8 SVG icons, inset segmented controls, 36×20 pill switches, and floating pending-changes bar.
- **Sculpted SVG Sentinel hero:** Multi-layer contoured gaming mouse silhouette with matte shell lighting, grooved scroll wheel with glowing DPI LED ring, honeycomb palm vent RGB diffuser bloom, curved rear lightbar arc, and live 60fps simulation across all 10 LED modes.
- **Live Polling Rate Oscilloscope:** Upgraded to a DPR-aware `<canvas>` oscilloscope with gradient fill and 250/500/1000 Hz dashed reference lines.
- **Overview DPI stage strip:** Direct clickable stage pills (`S1–S6`) with color swatches right on the Overview page.

## [0.1.0] - 2026-12-21

### Added
- Native Rust Windows control panel (`eframe`/`egui` + direct Win32 HID via `windows-sys`) for the Cosmic Byte Sentinel (`248A:5B2F` 2.4 GHz receiver & `248A:5B2E` wired USB, `M019` / `PMW3325`).
- Verified HID Feature Report `0x0C` codec covering DPI stages (`0x05`), DPI indicator colors (`0x06`), polling rate (`0x07`), all 10 LED lighting modes (`0x08`), 2-byte LOD (`0x09`), debounce (`0x0A`), power/sleep (`0x0B`), motion wakeup (`0x0C`), button mapping (`0x04` with exact Sentinel Forward/Backward order), chunked macros (`0x0E`), wake/ping (`0x0F`), and status readback (`0x20`).
- Live passive input-report listener (`0x05`/`0x06`) for real-time physical DPI button sync.
- Interactive Sentinel vector diagram with live RGB animation across all 10 modes and clickable button hotspots.
- 5 profiles with `%APPDATA%\sentinel-control\state.json` persistence and UTF-16LE importer for official Sentinel `.psf` profiles.
- Universal Windows mouse controls (`SystemParametersInfoW`), double-click test pad, live Polling Rate Analyzer sparkline, 5 accent themes, HID interface scanner, and raw packet hex logger.
- Unit tests covering live `0x20` status decoding, the 59-step PMW3325 DPI ladder, and disassembled command layouts.
