<div align="center">

  <img src="assets/logo-256.png" alt="OmniMouse logo" width="116" height="116" />

  <h1>OmniMouse</h1>

  <p><strong>Universal, zero-bloat native Rust Windows mouse studio — 65+ gaming brands via OpenMouse + verified Cosmic Byte Sentinel (<code>M019</code>) + universal Windows controls.</strong></p>

  <p>
    <a href="https://github.com/w1tneess/omnimouse/actions/workflows/ci.yml"><img src="https://github.com/w1tneess/omnimouse/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
    <a href="https://github.com/w1tneess/omnimouse/releases/latest"><img src="https://img.shields.io/github/v/release/w1tneess/omnimouse?color=5dde89&amp;label=release" alt="Latest release" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--or--later-3b82f6" alt="License: AGPL-3.0-or-later" /></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078d4" alt="Windows 10 / 11" />
    <img src="https://img.shields.io/badge/drivers-65%2B%20brands-22d3ee" alt="65+ mouse brands" />
  </p>

  <p>
    <a href="#download--install"><strong>Download</strong></a> &nbsp;·&nbsp;
    <a href="#supported-brands">Brands</a> &nbsp;·&nbsp;
    <a href="#features">Features</a> &nbsp;·&nbsp;
    <a href="#keyboard-shortcuts">Shortcuts</a> &nbsp;·&nbsp;
    <a href="#build-from-source">Build</a> &nbsp;·&nbsp;
    <a href="SECURITY.md">Security</a> &nbsp;·&nbsp;
    <a href="docs/PROTOCOL.md">Protocol</a>
  </p>

  <br />

  <img src="docs/screenshot.png" alt="OmniMouse v1.1.1 showing the refined Glacier palette, Kinetic Blade logo, mouse-only detection, and live synced Cosmic Byte Sentinel studio" width="100%" />

  <p><sub><em>Pure-Rust <code>wry</code> + <code>tao</code> shell · Native Win32 WebHID bridge · Offline <code>@openmouse/protocol</code> bundle · Zero Node.js at runtime</em></sub></p>

</div>

---

## At a Glance

| Portable Size | Idle RAM | Brands Covered | Telemetry / Cloud | Background Daemon |
| :---: | :---: | :---: | :---: | :---: |
| **`4.47 MB`** | **`~29 MB`** | **`65+` + Universal OS** | **`0` calls** (offline) | **Off by default** |

Formerly **Sentinel Control** — existing settings in `%APPDATA%\sentinel-control\state.json` migrate automatically on first launch.

---

## Download & Install

Grab **`v1.1.1`** from **[GitHub Releases](https://github.com/w1tneess/omnimouse/releases/tag/v1.1.1)**:

| Artifact | Best For | Details |
| :--- | :--- | :--- |
| **[`OmniMouse-Setup-1.1.1.exe`](https://github.com/w1tneess/omnimouse/releases/download/v1.1.1/OmniMouse-Setup-1.1.1.exe)** | Most users | Per-user Inno Setup 6 installer (no admin prompt required), Start Menu shortcut, optional Desktop shortcut, clean uninstaller. |
| **[`omnimouse.exe`](https://github.com/w1tneess/omnimouse/releases/download/v1.1.1/omnimouse.exe)** | Portable use | Single offline executable containing the Rust HID engine, 65+ protocol drivers, fonts, and assets. |
| **[`SHA256SUMS.txt`](https://github.com/w1tneess/omnimouse/releases/download/v1.1.1/SHA256SUMS.txt)** | Verification | SHA-256 hashes for verifying both downloads. |

> [!NOTE]
> Release binaries are unsigned open-source builds, so Windows SmartScreen may display an *"Unknown publisher"* warning. Verify checksums locally or see [`SECURITY.md`](SECURITY.md#smartscreen-notice).

---

## Supported Brands

OmniMouse embeds OpenMouse's [`@openmouse/protocol`](https://github.com/OpenMouse-Project/mouse-protocol) (`f9aa90ba090b27fc783e6294b8452fc0e115ded9`, `AGPL-3.0-or-later`) over a **native Rust Win32 WebHID bridge** (`src/hid_generic.rs`) — no Chrome permission prompts, no cloud login, and 100% offline:

| Tier | Coverage |
| :--- | :--- |
| **Hardware-Verified Native Backend** | **Cosmic Byte Sentinel** (`248A:5B2F` wireless / `248A:5B2E` wired, `M019 · PMW3325`) — exact `437×828` studio cutout, synced 7-zone RGB, live DPI sync, macros, `.psf` import, `Save & exit` |
| **OpenMouse Community Drivers (`65+` Brands)** | Logitech (HID++), Razer, SteelSeries, Corsair, Glorious, Pulsar, Lamzu, ATK, VGN, MCHOSE, Darmoshark, WLMouse, Keychron, Endgame Gear, HyperX, ASUS, Redragon, Redgear, Fantech, AJAZZ, AULA, Delux, Ninjutso, Scyrox, Zaopin, Vaxee, Finalmouse, Hitscan, G-Wolves, Rapoo, ROCCAT, Cooler Master, Bloody, Amkette, Ryunix, 8BitDo, Angry Miao, Dareu, GravaStar, HECATE, Incott, K-snake, Leobog, Microsoft, Moddo, Motospeed, Noir Gear, Orbital, RAWM, Sades, Teevolution, Thermaltake, VortexSeries, WALLHACK, Wooting, Xiaomi, HUAWEI, and more |
| **Universal OS Fallback (Any Mouse)** | Every USB / 2.4 GHz / Bluetooth mouse gets Windows pointer/scroll/double-click tuning, DPR-aware **Polling Rate Oscilloscope**, and a **read-only HID descriptor JSON exporter** |

> [!TIP]
> Controls in the **Device studio** are generated **strictly from each driver's actual capabilities** — no fake sliders for unsupported firmware knobs. Community OpenMouse drivers outside `Cosmic Byte Sentinel (M019)` were integrated from OpenMouse's verified codebase but not physically tested on every hardware model here.

---

## Features

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>Multi-Device Switcher &amp; Studio</h3>
      <ul>
        <li>Automatically detects every connected mouse and ranks the best native or OpenMouse driver match.</li>
        <li>Dynamic capability UI: renders DPI / X-Y / stages, polling rate, LOD, debounce, Motion Sync, angle snapping, ripple control, hi-res/invert scroll, battery (<code>%</code> &amp; mV), and RGB zones only when exposed.</li>
        <li>Deferred background protocol loading so the app opens cleanly and instantly.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>Verified Sentinel M019 Experience</h3>
      <ul>
        <li>Exact studio-remastered <code>437×828</code> cutout with live 60 fps mask-composited RGB across all 10 hardware modes + active blue/colored DPI wheel.</li>
        <li>Exact 59-step PMW3325 ladder, 6-button remap with Left Click guard, 15-slot macro recorder &amp; timeline editor, <code>.psf</code> import, and <strong>Save &amp; exit</strong> (<code>Ctrl+Q</code>).</li>
        <li>Opt-in Win32 system tray (live battery tooltip + <code>≤ 20%</code> alert) &amp; per-app profile auto-switching.</li>
      </ul>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Universal Windows Controls</h3>
      <ul>
        <li>Pointer speed (<code>1–20</code>), Enhance Pointer Precision, scroll lines / one-page scrolling, double-click test pad, and primary button swap.</li>
        <li>Built-in DPR-aware <strong>Live Polling Rate Oscilloscope</strong> works with any mouse.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>Zero-Bloat &amp; Private</h3>
      <ul>
        <li>Single offline <code>.exe</code> with <strong>6 accent themes</strong>, <code>Ctrl+K</code> Command Palette, and validated JSON profile backups.</li>
        <li>Zero cloud accounts, zero telemetry, zero firmware flashing / DFU write paths.</li>
        <li>Raw <code>0x0C</code> packet logger + read-only HID descriptor JSON exporter for unsupported mice.</li>
      </ul>
    </td>
  </tr>
</table>

---

## Keyboard Shortcuts

| Shortcut | Action |
| :---: | :--- |
| `Ctrl + K` | Open **Command Palette** |
| `Ctrl + S` | Apply active Sentinel profile to onboard memory |
| `Ctrl + Q` | **Save & exit** (flush to onboard memory & quit cleanly) |
| `Ctrl + R` | Rescan connected mice & refresh status |
| `Ctrl + B` | Collapse / expand sidebar |
| `1` – `7` | Switch Sentinel tabs (`Overview` through `Windows & HID`) |
| `Esc` | Dismiss Command Palette |

---

<a id="build-from-source"></a>
<details>
<summary><strong>Build from Source (Rust + optional bundle / Inno Setup 6)</strong></summary>

<br />

**Requirements:** Windows 10 (1809+) or Windows 11 with WebView2 Runtime, stable Rust (`x86_64-pc-windows-msvc`), and VS C++ Build Tools (`rc.exe`). `ui/protocol/om-protocol.js` is already committed for zero-Node builds; Node.js is only needed if you regenerate the bundle.

```powershell
git clone https://github.com/w1tneess/omnimouse.git
cd omnimouse

# Unit tests + release executable (target\release\omnimouse.exe)
cargo test --locked
cargo build --release --locked

# Optional: rebuild @openmouse/protocol bundle (pinned commit; requires Node.js + esbuild)
git -C <path-to-OpenMouse-mouse-protocol> checkout f9aa90ba090b27fc783e6294b8452fc0e115ded9
npx --yes esbuild --version
node scripts\bundle-openmouse-protocol.mjs <path-to-OpenMouse-mouse-protocol>

# Optional: build Windows installer (dist\OmniMouse-Setup-1.1.1.exe)
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" installer\sentinel-control.iss
```

</details>

<details>
<summary><strong>Project Layout</strong></summary>

<br />

```text
omnimouse/
├── assets/                   # Kinetic Blade SVG, PNGs & 7-size omnimouse.ico
├── docs/                     # PROTOCOL.md, ARCHITECTURE.md, screenshot.png
├── installer/                # Inno Setup 6 script & obsidian/cyan wizard banners
├── scripts/                  # Reproducible @openmouse/protocol offline bundler
├── src/
│   ├── main.rs               # tao/wry shell, offline server, async IPC & tray/auto-switch
│   ├── hid_generic.rs        # Generic Win32 WebHID bridge (65+ brands, CancelIoEx reader)
│   ├── hid_win.rs            # Native Cosmic Byte Sentinel M019 worker & 0x05 listener
│   ├── protocol.rs           # Pure verified M019 codec & unit tests
│   ├── tray_win.rs           # Opt-in pure-Win32 Shell_NotifyIconW tray icon
│   ├── win_mouse.rs          # Universal SystemParametersInfoW mouse controls
│   └── profile.rs            # JSON store, clamping, .psf import & legacy migration
└── ui/                       # index.html, styles.css, app.js, universal.js, webhid-bridge.js,
                              # protocol/om-protocol.js, DM Sans font & 437×828 Sentinel layers
```

</details>

---

## Documentation & Governance

- [Protocol Reference (`docs/PROTOCOL.md`)](docs/PROTOCOL.md) · [Architecture (`docs/ARCHITECTURE.md`)](docs/ARCHITECTURE.md) · [Changelog (`CHANGELOG.md`)](CHANGELOG.md)
- [Security Policy (`SECURITY.md`)](SECURITY.md) · [Contributing (`CONTRIBUTING.md`)](CONTRIBUTING.md) · [Code of Conduct (`CODE_OF_CONDUCT.md`)](CODE_OF_CONDUCT.md) · [Third-Party Notices (`THIRD_PARTY_NOTICES.md`)](THIRD_PARTY_NOTICES.md)

<div align="center">
  <p><sub>
    Built with <a href="https://github.com/OpenMouse-Project/mouse-protocol"><code>@openmouse/protocol</code></a> · Inspired by <a href="https://github.com/OpenMouse-Project/Desktop">OpenMouse Desktop</a>.<br />
    Independent open-source project — not affiliated with any mouse manufacturer or the OpenMouse Project.<br />
    Licensed under <a href="LICENSE"><strong>GNU AGPL-3.0-or-later</strong></a>.
  </sub></p>
</div>
