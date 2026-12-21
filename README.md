# Sentinel Control

A lightweight, native Rust Windows control panel for the **Cosmic Byte Sentinel** (`M019` / PixArt `PMW3325`, `248A:5B2F` 2.4 GHz wireless receiver & `248A:5B2E` wired USB), plus universal Windows mouse controls that work with any mouse.

Built on a **pure-Rust `wry` + `tao` desktop shell** (~1.8 MB single `.exe`, ~26 MB RAM, zero Node.js/npm/Electron) with a dark instrument-style interface inspired by [OpenMouse Desktop](https://github.com/OpenMouse-Project/Desktop), self-hosted **DM Sans** typography, an animated sculpted SVG mouse, and protocol cross-checks against [`@openmouse/protocol/kmart`](https://github.com/OpenMouse-Project/mouse-protocol).

![Sentinel Control Overview](docs/screenshot.png)

## Features

- **Overview & Live Telemetry**
  - Interactive top-down Cosmic Byte Sentinel diagram with clickable button hotspots (`1–6`), active DPI wheel color ring, and real-time RGB lighting simulation.
  - Direct Win32 HID status readback: connection mode (`2.4 GHz Wireless` / `Wired USB` / `Sleeping` / `Offline`), model tag (`M019`), sensor (`PMW3325`), battery percentage, and charge state.
  - Quick presets (`Power Save`, `Office`, `Gaming`, `Esports`), 5 customizable profiles, and **one-click import** of official Sentinel `.psf` profiles (`%APPDATA%\GamingMouseData20230410B\config\`).
- **DPI Stages**
  - Full 6-stage editor using the exact 59-step PMW3325 ladder (`200–5,000 DPI` in 100-DPI steps, plus `5,500–10,000 DPI` presets).
  - Per-stage enable toggles (with a min-1 safety guard), active stage selector, per-stage RGB indicator colors (`0x06`), quick DPI presets, and real-time input-report sync when pressing the mouse's physical DPI button.
- **LED Lighting**
  - All 10 hardware modes (`Colorful Streaming`, `Breathing` 1–7 colors, `Steady`, `Neon`, `Tail`, `Colorful Steady` 7 colors, `Flicker` 2 colors, `Tailing`, `Wave`, `Off`).
  - Brightness (`25% / 50% / 75% / 100%`), speed (`Slow / Medium / Fast`), streaming direction, animated lightbar preview, and battery-saving *Turn off LEDs while moving*.
- **Performance & Power**
  - Polling rate (`125 / 250 / 500 / 1000 Hz`), lift-off distance (`1 mm / 2 mm`), button debounce (`0–30 ms` even steps), auto-sleep timer (`3–10 min`), and wake-on-movement toggle.
  - Built-in **Live Polling Rate Analyzer** sparkline pad (works with any mouse).
- **Buttons**
  - Remap all 6 programmable buttons (`Left`, `Right`, `Middle`, `Forward`, `Backward`, `DPI Loop`) with a safety guard ensuring at least one Left Click binding always remains.
  - Supports mouse actions, custom Fire Key (interval `5–255 ms`, loop `0–255`), DPI, lighting toggle, media keys, Office/Windows shortcuts, macro slots (`1–15` with repeat count), and Disabled.
- **Macros**
  - Up to 15 hardware macro slots with up to 125 events each (keyboard keys, modifiers, mouse clicks, press/release pairs, delays `0–4095 ms`), uploaded via chunked `0x0E` feature reports.
- **Windows & HID (Universal)**
  - System-wide Windows pointer speed (`1–20`), Enhance Pointer Precision, scroll wheel lines / one-page scrolling, double-click speed with a live test pad, and primary button swap — applies to any mouse.
  - 6 accent themes (`Emerald`, `Ice`, `Amber`, `Violet`, `Crimson`, `Mono`) with instant theme switching and ambient phosphor background motif.
  - Raw HID interface scanner and live 33-byte `0x0C` packet inspector (`TX` / `RX` / `ERR` hex log) with manual `Query Status (0x20)` and `Wake / Ping (0x0F)`.

## Supported Hardware

| Device | VID:PID | Transport | Model Tag | Sensor |
| --- | --- | --- | --- | --- |
| Cosmic Byte Sentinel (2.4 GHz) | `248A:5B2F` | Wireless Receiver | `M019` | `PMW3325` (`0x25`) |
| Cosmic Byte Sentinel (Wired) | `248A:5B2E` | USB | `M019` | `PMW3325` (`0x25`) |

Universal Windows mouse controls and the Polling Rate Analyzer work with **any** mouse connected to Windows.

## Build & Run

Requires Windows 10/11 (WebView2 Runtime, built into Windows 11) and Rust (MSVC toolchain). Zero Node.js, npm, Vite, or Electron build steps are required — all HTML, CSS, JS, and fonts are embedded directly into the single executable.

```powershell
cargo test
cargo build --release
```

The standalone executable is generated at `target\release\sentinel-control.exe` (~1.8 MB).

## Safety & Local Storage

- Changes are **not** written to the mouse automatically unless you click **Apply to Mouse** or enable **Auto-apply**.
- A safety guard prevents removing the last remaining **Left Click** assignment.
- Profiles, macros, and theme preferences are stored at `%APPDATA%\sentinel-control\state.json`.
- On first launch, Profile 1 automatically seeds from `%APPDATA%\GamingMouseData20230410B\config\default0.psf` if the official Cosmic Byte Sentinel software config is present.

## Documentation

- [Protocol Reference (`docs/PROTOCOL.md`)](docs/PROTOCOL.md) — verified HID Feature Report `0x0C` packet layouts, DPI ladder, all 10 LED modes, button mapping, and `.psf` format notes.
- [Architecture (`docs/ARCHITECTURE.md`)](docs/ARCHITECTURE.md) — pure-Rust module overview, HID worker threading model, and safety guards.
- [Changelog (`CHANGELOG.md`)](CHANGELOG.md)

## Credits & License

- UI aesthetic and protocol cross-checks reference the open-source [OpenMouse Project](https://github.com/OpenMouse-Project) ([`openmouse`](https://github.com/OpenMouse-Project/openmouse), [`Desktop`](https://github.com/OpenMouse-Project/Desktop), [`mouse-protocol`](https://github.com/OpenMouse-Project/mouse-protocol)).
- Not affiliated with Cosmic Byte or the OpenMouse Project.
- Licensed under the **GNU Affero General Public License v3.0 or later** ([`LICENSE`](LICENSE)).
