<div align="center">

  <img src="assets/logo-256.png" alt="Sentinel Control logo" width="116" height="116" />

  <h1>Sentinel Control</h1>

  <p><strong>A fast, zero-bloat, native Rust Windows control panel for the Cosmic Byte Sentinel (<code>M019 · PMW3325</code>) — plus universal Windows mouse tuning.</strong></p>

  <p>
    <a href="https://github.com/w1tneess/sentinel-control/actions/workflows/ci.yml"><img src="https://github.com/w1tneess/sentinel-control/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
    <a href="https://github.com/w1tneess/sentinel-control/releases/latest"><img src="https://img.shields.io/github/v/release/w1tneess/sentinel-control?color=5dde89&amp;label=release" alt="Latest release" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--or--later-3b82f6" alt="License: AGPL-3.0-or-later" /></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078d4" alt="Windows 10 / 11" />
    <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20WebView2-f59e0b" alt="Built with Rust and WebView2" />
  </p>

  <p>
    <a href="#download--install"><strong>Download</strong></a> &nbsp;·&nbsp;
    <a href="#features">Features</a> &nbsp;·&nbsp;
    <a href="#supported-hardware">Hardware</a> &nbsp;·&nbsp;
    <a href="#keyboard-shortcuts">Shortcuts</a> &nbsp;·&nbsp;
    <a href="#build-from-source">Build</a> &nbsp;·&nbsp;
    <a href="SECURITY.md">Security</a> &nbsp;·&nbsp;
    <a href="docs/PROTOCOL.md">Protocol</a>
  </p>

  <br />

  <img src="docs/screenshot.png" alt="Sentinel Control v0.5.1 Overview showing the exact Cosmic Byte Sentinel cutout with synced 7-zone RGB lighting and blue DPI wheel indicator" width="100%" />

  <p><sub><em>Pure-Rust <code>wry</code> + <code>tao</code> desktop shell · Self-hosted DM Sans · Offline <code>http://app.localhost/</code> assets · Zero Node.js, npm, or Electron</em></sub></p>

</div>

---

## At a Glance

| Portable Size | Idle RAM | Network / Telemetry | Background Daemon |
| :---: | :---: | :---: | :---: |
| **`2.42 MB`** | **`~27 MB`** | **`0` calls** (100% offline) | **Off by default** (opt-in tray) |

Open it, tune onboard memory, hit **Save & exit** (`Ctrl+Q`), and close it completely — no accounts, no store tabs, no auto-updaters, no 400 MB browser runtime.

---

## Download & Install

Grab **`v0.5.1`** from **[GitHub Releases](https://github.com/w1tneess/sentinel-control/releases/tag/v0.5.1)** (or browse [all releases](https://github.com/w1tneess/sentinel-control/releases)):

| Artifact | Size | Best For | Details |
| :--- | :---: | :--- | :--- |
| **[`SentinelControl-Setup-0.5.1.exe`](https://github.com/w1tneess/sentinel-control/releases/download/v0.5.1/SentinelControl-Setup-0.5.1.exe)** | `3.19 MB` | Most users | Per-user Inno Setup 6 installer (no admin prompt required), Start Menu shortcut, optional Desktop shortcut, clean Add/Remove Programs uninstaller. |
| **[`sentinel-control.exe`](https://github.com/w1tneess/sentinel-control/releases/download/v0.5.1/sentinel-control.exe)** | `2.42 MB` | Portable use | Single standalone executable with embedded icon and all assets. Run from anywhere. |
| **[`SHA256SUMS.txt`](https://github.com/w1tneess/sentinel-control/releases/download/v0.5.1/SHA256SUMS.txt)** | `< 1 KB` | Verification | SHA-256 hashes for both downloads. |

> [!NOTE]
> Release binaries are unsigned open-source builds compiled from this repository, so Windows SmartScreen may show an *"Unknown publisher"* warning. Verify checksums with `Get-FileHash .\SentinelControl-Setup-0.5.1.exe -Algorithm SHA256` or see [`SECURITY.md`](SECURITY.md#smartscreen-notice).

---

## Features

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>Exact Cutout &amp; Synced RGB</h3>
      <ul>
        <li>Studio-remastered <code>437×828</code> Cosmic Byte Sentinel cutout matching the real elongated honeycomb shell and full lower diffuser matrix.</li>
        <li>All <strong>10 hardware LED modes</strong> simulated at 60 fps (<code>Streaming</code>, <code>Breathing</code>, <code>Steady</code>, <code>Neon</code>, <code>Tail</code>, 7-zone <code>Colorful Steady</code>, <code>Flicker</code>, <code>Tailing</code>, <code>Wave</code>, <code>Off</code>).</li>
        <li><strong>Live sync:</strong> aligns active DPI stage &amp; polling from <code>0x20</code> reads, resets animation phase on apply, renders all 7 colors left-to-right, and offers one-click <strong>Match UI theme</strong>.</li>
        <li>Brightness (<code>25–100%</code>), speed, streaming direction, wake warning while asleep, and <em>Turn off LEDs while moving</em> battery saver.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>Sensor, DPI &amp; Power</h3>
      <ul>
        <li>6-stage DPI editor on the exact <strong>59-step PMW3325 ladder</strong> (<code>200–5,000 DPI</code> step <code>100</code>, plus <code>5,500–10,000</code>).</li>
        <li>Per-stage enable toggles, RGB wheel colors (<code>0x06</code>), quick presets (FPS / Balanced / High), and live sync from the physical DPI button.</li>
        <li>Polling rate (<code>125 / 250 / 500 / 1000 Hz</code>) with wireless battery-impact hints + DPR-aware <strong>Live Polling Rate Oscilloscope</strong>.</li>
        <li>Lift-off distance (<code>1 / 2 mm</code>), debounce (<code>0–30 ms</code> even steps), auto-sleep (<code>3–10 min</code>), and wake-on-movement.</li>
      </ul>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Buttons &amp; Macro Engine</h3>
      <ul>
        <li>Remap all <strong>6 hardware buttons</strong> (<code>Left</code>, <code>Right</code>, <code>Middle</code>, <code>Forward</code>, <code>Backward</code>, <code>DPI Loop</code>) with clickable pins right on the mouse.</li>
        <li>Supports mouse clicks, custom Fire Key (<code>5–255 ms</code>, loop <code>0–255</code>), DPI, lighting toggle, media keys, OS shortcuts, macro slots, and Disabled.</li>
        <li><strong>15 macro slots × 125 events:</strong> live <code>keydown</code>/<code>keyup</code> recorder, inline delay editing (<code>0–4095 ms</code>), <code>↑ / ↓</code> reordering, and safe onboard finite-repeat playback (<code>1–255×</code>) via chunked <code>0x0E</code> writes.</li>
        <li>Built-in safety guard prevents removing the last remaining <strong>Left Click</strong> binding.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>Universal Tools &amp; Workflow</h3>
      <ul>
        <li><strong>Save &amp; exit (<code>Ctrl+Q</code>):</strong> flush changes to onboard flash and quit with zero lingering processes.</li>
        <li><strong>Local profiles &amp; backups:</strong> 5 profiles, one-click official <code>.psf</code> import, and validated/clamped JSON export &amp; import.</li>
        <li><strong>Opt-in system tray &amp; auto-switch:</strong> pure-Win32 tray icon with live battery <code>%</code> tooltip, low-battery warning (<code>≤ 20%</code>), and foreground <code>.exe</code> profile switching with fallback restore.</li>
        <li><strong>Universal Windows mouse tuning:</strong> pointer speed, Enhance Pointer Precision, scroll lines / one-page scroll, double-click tester, button swap, 6 accent themes, and raw <code>0x0C</code> packet inspector.</li>
      </ul>
    </td>
  </tr>
</table>

### Honest Hardware Limits (`M019 · PMW3325`)

Instead of showing fake or broken sliders, Sentinel Control explicitly documents what the `M019` firmware does **not** expose over HID: independent X/Y DPI, angle snapping, motion sync, battery millivoltage, a separate RGB dim timeout, MagSpeed smart-shift, and unverified firmware/DFU flashing.

---

## Supported Hardware

| Device | VID:PID | Transport | Model Tag | Sensor | Support |
| :--- | :---: | :--- | :---: | :---: | :--- |
| **Cosmic Byte Sentinel** | `248A:5B2F` | 2.4 GHz Wireless | `M019` | `PMW3325` (`0x25`) | Full onboard tuning & telemetry |
| **Cosmic Byte Sentinel** | `248A:5B2E` | Wired USB | `M019` | `PMW3325` (`0x25`) | Full onboard tuning & telemetry |
| **Any Windows Mouse** | *Any* | USB / Wireless / BT | — | — | Universal Windows controls & Polling Rate Oscilloscope |

---

## Keyboard Shortcuts

| Shortcut | Action |
| :---: | :--- |
| `Ctrl + K` | Open **Command Palette** (jump pages, modes, polling, presets, themes) |
| `Ctrl + S` | Apply active profile to mouse onboard memory |
| `Ctrl + Q` | **Save & exit** (flush to onboard memory & quit cleanly) |
| `Ctrl + B` | Collapse / expand sidebar |
| `1` – `7` | Switch tabs (`Overview` through `Windows & HID`) |
| `Esc` | Dismiss Command Palette |

---

<details>
<summary><strong>Build from Source (Rust + optional Inno Setup 6)</strong></summary>

<br />

**Requirements:** Windows 10 (1809+) or Windows 11 with WebView2 Runtime (preinstalled on Windows 11), stable Rust (`x86_64-pc-windows-msvc`), and Visual Studio C++ Build Tools (for Windows Kits `rc.exe`). Zero Node.js or npm steps.

```powershell
git clone https://github.com/w1tneess/sentinel-control.git
cd sentinel-control

# Run protocol & JSON-validation unit tests
cargo test --locked

# Build optimized standalone executable (target\release\sentinel-control.exe)
cargo build --release --locked

# Optional: build Windows installer (dist\SentinelControl-Setup-0.5.1.exe)
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" installer\sentinel-control.iss
```

</details>

<details>
<summary><strong>Project Layout</strong></summary>

<br />

```text
sentinel-control/
├── assets/                   # Customized CB-diamond SVG, PNGs & 7-size sentinel.ico
├── docs/                     # PROTOCOL.md, ARCHITECTURE.md, screenshot.png
├── installer/                # Inno Setup 6 script & obsidian/amber wizard banners
├── src/
│   ├── main.rs               # tao/wry shell, offline protocol, IPC & state sync
│   ├── protocol.rs           # Verified 0x0C HID codec, DPI ladder, LED & macro builders
│   ├── hid_win.rs            # Direct Win32 HID worker, 0x05 listener & packet logger
│   ├── tray_win.rs           # Opt-in pure-Win32 Shell_NotifyIconW tray icon
│   ├── win_mouse.rs          # Universal SystemParametersInfoW mouse controls
│   └── profile.rs            # JSON persistence, backup clamping & .psf importer
└── ui/                       # Embedded HTML/CSS/JS, DM Sans font & 437×828 mouse layers
```

</details>

<details>
<summary><strong>Safety, Privacy & Local Storage</strong></summary>

<br />

- **No unprompted writes:** Hardware writes occur only when clicking **Apply**, enabling **Auto-apply**, or using **Save & exit**.
- **Left-click protection:** Refuses to overwrite the last remaining `Left Click` (`10 01 00`) binding.
- **No firmware flashing:** DFU/bootloader writes are intentionally excluded to prevent bricking.
- **Local storage:** Profiles, macros, rules, and theme settings live at `%APPDATA%\sentinel-control\state.json`.
- **Automatic `.psf` seed:** On first launch, Profile 1 imports `%APPDATA%\GamingMouseData20230410B\config\default0.psf` if present.

</details>

---

## Documentation & Governance

| Document | Description |
| :--- | :--- |
| **[`docs/PROTOCOL.md`](docs/PROTOCOL.md)** | Verified `0x0C` feature report layouts, `0x20` status decode, DPI ladder, LED modes & button order |
| **[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)** | Pure-Rust modules, threading model, offline asset server & safety guards |
| **[`SECURITY.md`](SECURITY.md)** | Private vulnerability reporting, offline/HID attack surface, checksums & SmartScreen notice |
| **[`CONTRIBUTING.md`](CONTRIBUTING.md)** | Dev setup, PR checklist & hardware protocol verification rules |
| **[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)** | Community standards (Contributor Covenant 2.1) |
| **[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)** | Bundled fonts, Rust crates, OpenMouse attribution & trademark notices |
| **[`CHANGELOG.md`](CHANGELOG.md)** | Release-by-release history from `v0.1.0` to `v0.5.1` |

---

<div align="center">

  <p>
    <sub>
      UI aesthetic and HID protocol cross-checks reference the open-source <a href="https://github.com/OpenMouse-Project">OpenMouse Project</a>
      (<a href="https://github.com/OpenMouse-Project/openmouse">openmouse</a>,
       <a href="https://github.com/OpenMouse-Project/Desktop">Desktop</a>,
       <a href="https://github.com/OpenMouse-Project/mouse-protocol">mouse-protocol</a>).<br />
      Independent community project — not affiliated with Cosmic Byte, PixArt, or the OpenMouse Project.<br />
      Licensed under <a href="LICENSE"><strong>GNU AGPL-3.0-or-later</strong></a>.
    </sub>
  </p>

</div>
