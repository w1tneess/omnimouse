# Changelog

All notable changes to Sentinel Control are documented in this file.

## [0.1.0] - 2026-12-21

### Added
- Native Rust Windows control panel (`eframe`/`egui` + direct Win32 HID via `windows-sys`) for the Cosmic Byte Sentinel (`248A:5B2F` 2.4 GHz receiver & `248A:5B2E` wired USB, `M019` / `PMW3325`).
- Verified HID Feature Report `0x0C` codec covering DPI stages (`0x05`), DPI indicator colors (`0x06`), polling rate (`0x07`), all 10 LED lighting modes (`0x08`), 2-byte LOD (`0x09`), debounce (`0x0A`), power/sleep (`0x0B`), motion wakeup (`0x0C`), button mapping (`0x04` with exact Sentinel Forward/Backward order), chunked macros (`0x0E`), wake/ping (`0x0F`), and status readback (`0x20`).
- Live passive input-report listener (`0x05`/`0x06`) for real-time physical DPI button sync.
- Interactive Sentinel vector diagram with live RGB animation across all 10 modes and clickable button hotspots.
- 5 profiles with `%APPDATA%\sentinel-control\state.json` persistence and UTF-16LE importer for official Sentinel `.psf` profiles.
- Universal Windows mouse controls (`SystemParametersInfoW`), double-click test pad, live Polling Rate Analyzer sparkline, 5 accent themes, HID interface scanner, and raw packet hex logger.
- Unit tests covering live `0x20` status decoding, the 59-step PMW3325 DPI ladder, and disassembled command layouts.
