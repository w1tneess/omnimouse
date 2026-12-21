<div align="center">
  <img src="assets/logo-256.png" alt="Sentinel Control logo" width="112" height="112" />
  <h1>Sentinel Control</h1>
  <p><strong>Native Rust Windows control panel for Cosmic Byte Sentinel (M019 / PMW3325) and universal Windows mouse tuning.</strong></p>
</div>

Built on a **pure-Rust `wry` + `tao` desktop shell** (~2.4 MB portable `.exe` or **Windows installer `SentinelControl-Setup-0.5.1.exe`**, ~27 MB RAM, zero Node.js/npm/Electron) with a modern OpenMouse-inspired dark studio interface, self-hosted **DM Sans** typography, a **customized Cosmic Byte CB-diamond emblem**, a `Ctrl+K` Command Palette, an **exact studio-remastered Cosmic Byte Sentinel cutout** (`437×828`) with live synced RGB & scroll-wheel DPI overlays, and protocol cross-checks against [`@openmouse/protocol/kmart`](https://github.com/OpenMouse-Project/mouse-protocol).

![Sentinel Control Overview](docs/screenshot.png)

## Install or Run

Download either artifact from **[GitHub Releases](https://github.com/w1tneess/sentinel-control/releases/latest)** and verify its hash against `SHA256SUMS.txt`:

- **Windows Installer (recommended):** `SentinelControl-Setup-0.5.1.exe` — per-user Inno Setup 6 install (no admin prompt required), Start Menu shortcut, optional Desktop shortcut, clean Add/Remove Programs uninstaller.
- **Portable Executable:** `sentinel-control.exe` — zero installation, run from anywhere.

See [`SECURITY.md`](SECURITY.md#smartscreen-notice) for details about unsigned open-source Windows builds.

## Highlights

- **Hardware-Synced RGB & DPI Previews:** Automatically aligns active DPI stage and polling rate from live `0x20` status reads, renders all 7 `Colorful Steady` colors left-to-right matching the physical diffuser matrix, resets animation phase when lighting is applied, syncs profile/preset switches when **Auto-apply** is on, alerts if the wireless mouse is asleep during a write, and offers one-click **Match UI theme**.
- **Customized Cosmic Byte Diamond Emblem & Native PE Icon:** Rebuilt the official Cosmic Byte Sentinel Start Menu `CB` diamond mark in crisp vectors with brushed titanium, luminous amber-gold, an obsidian squircle chassis, and a precision scroll-wheel center spine (`assets/logo.svg`, `logo-512.png`, 7-size `sentinel.ico` `16–256 px` embedded into `sentinel-control.exe` and the Inno Setup installer).
- **Command Palette (`Ctrl+K`) & Keyboard Shortcuts:** Press `Ctrl+K` to jump to any page, switch profiles, change polling rate / LOD / LED effects, apply presets, or switch themes. Also supports `Ctrl+S` (Apply), `Ctrl+B` (collapse sidebar), `1–7` (tabs), and `Esc` (dismiss).
- **One-Screen Quick Tune & Save & Exit:** Change DPI stages (`S1–S6`), nudge active DPI inline (`− / +`), switch polling rate (`125 / 250 / 500 / 1000 Hz`), toggle lift-off distance (`1 mm / 2 mm`), pick top LED effects, monitor live battery from the topbar pill, or click **Save & exit** (`Ctrl+Q`) to flush to onboard flash and quit with zero lingering background process.
- **Zero-Daemon by Default, Opt-In Tray & Auto-Switch:** No mandatory accounts, telemetry, or background services. Optionally enable the pure-Win32 system tray icon (live battery `%` tooltip + low-battery warning at `≤ 20%`) and foreground `.exe` per-app profile auto-switching under **Windows & HID**.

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
  - Polling rate (`125 / 250 / 500 / 1000 Hz`) with wireless battery-life impact hints, lift-off distance (`1 mm / 2 mm`), button debounce (`0–30 ms` even steps), auto-sleep timer (`3–10 min`), and wake-on-movement toggle.
  - Built-in **Live Polling Rate Analyzer** sparkline pad (works with any mouse).
- **Buttons**
  - Remap all 6 programmable buttons (`Left`, `Right`, `Middle`, `Forward`, `Backward`, `DPI Loop`) with a safety guard ensuring at least one Left Click binding always remains.
  - Supports mouse actions, custom Fire Key (interval `5–255 ms`, loop `0–255`), DPI, lighting toggle, media keys, Office/Windows shortcuts, macro slots (`1–15` with repeat count), and Disabled.
- **Macros**
  - Up to 15 hardware macro slots with up to 125 events each (keyboard keys, modifiers, mouse clicks, press/release pairs, delays `0–4095 ms`), **live keyboard/modifier recorder**, inline delay editing, event reordering (`↑ / ↓`), and safe onboard finite-repeat playback (`1–255×`), uploaded via chunked `0x0E` feature reports.
- **Windows & HID (Universal)**
  - System-wide Windows pointer speed (`1–20`), Enhance Pointer Precision, scroll wheel lines / one-page scrolling, double-click speed with a live test pad, and primary button swap — applies to any mouse.
  - **JSON Backup Export / Import** with validation and clamping for profiles, macros, and rules (no cloud account required).
  - **Opt-In System Tray & Per-App Auto-Switch:** Pure-Win32 tray icon with live battery tooltip, low-battery balloon warning (`≤ 20%`, resets `≥ 30%`), and optional foreground `.exe` profile switching with fallback profile restoration.
  - **Honest M019 Hardware Capabilities Panel:** Clearly notes which tuning knobs `M019` / `PMW3325` firmware does *not* expose (no independent X/Y DPI, angle snapping, motion sync, battery mV, separate RGB dim timeout, MagSpeed smart-shift, or unverified firmware updater).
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
cargo test --locked
cargo build --release --locked

# Optional: build Windows installer (requires Inno Setup 6)
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" installer\sentinel-control.iss
```

The standalone executable is generated at `target\release\sentinel-control.exe` (~2.4 MB) and the installer at `dist\SentinelControl-Setup-0.5.1.exe` (~3.2 MB).

## Safety & Local Storage

- Changes are **not** written to the mouse automatically unless you click **Apply to Mouse** or enable **Auto-apply**.
- A safety guard prevents removing the last remaining **Left Click** assignment.
- Profiles, macros, and theme preferences are stored at `%APPDATA%\sentinel-control\state.json`.
- On first launch, Profile 1 automatically seeds from `%APPDATA%\GamingMouseData20230410B\config\default0.psf` if the official Cosmic Byte Sentinel software config is present.

## Documentation & Governance

- [Protocol Reference (`docs/PROTOCOL.md`)](docs/PROTOCOL.md) — verified HID Feature Report `0x0C` packet layouts, DPI ladder, all 10 LED modes, button mapping, and `.psf` format notes.
- [Architecture (`docs/ARCHITECTURE.md`)](docs/ARCHITECTURE.md) — pure-Rust module overview, HID worker threading model, and safety guards.
- [Security Policy (`SECURITY.md`)](SECURITY.md) — private vulnerability reporting, offline/HID attack-surface design, checksum verification, and SmartScreen note.
- [Contributing (`CONTRIBUTING.md`)](CONTRIBUTING.md) · [Code of Conduct (`CODE_OF_CONDUCT.md`)](CODE_OF_CONDUCT.md) · [Third-Party Notices (`THIRD_PARTY_NOTICES.md`)](THIRD_PARTY_NOTICES.md)
- [Changelog (`CHANGELOG.md`)](CHANGELOG.md)

## Credits & License

- UI aesthetic and protocol cross-checks reference the open-source [OpenMouse Project](https://github.com/OpenMouse-Project) ([`openmouse`](https://github.com/OpenMouse-Project/openmouse), [`Desktop`](https://github.com/OpenMouse-Project/Desktop), [`mouse-protocol`](https://github.com/OpenMouse-Project/mouse-protocol)).
- Not affiliated with Cosmic Byte or the OpenMouse Project.
- Licensed under the **GNU Affero General Public License v3.0 or later** ([`LICENSE`](LICENSE)).
