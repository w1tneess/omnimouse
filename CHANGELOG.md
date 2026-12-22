# Changelog

All notable changes to OmniMouse (formerly Sentinel Control) are documented in this file.

## [1.2.0] - 2026-12-22

### Added
- **Offline eDPI & cm/360° Sensitivity Calculator:** Live calculator inside **Performance** supporting CS2/CS:GO, Valorant, Apex Legends, Overwatch 2, Fortnite, Call of Duty, and custom yaw — with one-click **Use active DPI** linked to your connected mouse (Sentinel or any OpenMouse driver).
- **Expanded Universal OpenMouse Controls (`ui/universal.js`):** Added inline **DPI stage value & color editors** (`setDpiStageValue`, `setDpiStageColor`), **lighting brightness & speed** controls when exposed by the driver, and a clear **no-device empty state** with Rescan action.
- **Keyboard Shortcuts Modal (`?`):** Accessible reference for every shortcut from the sidebar footer, `Ctrl+K` palette, or pressing `?`.

### Changed
- **Refined Chrome & Translucent Depth (`unslop` / `apple-design` / `antigravity-design-expert`):**
  - Quieted non-hero chrome by removing colored ambient glows from logos, primary buttons, indicator dots, pins, and lit panels so the live Sentinel mouse RGB preview remains the single luminous focal point.
  - Replaced the continuous `#ascii-field` `requestAnimationFrame` loop with a crisp static dot matrix painted once on load/resize/theme change (zero idle CPU/GPU draw).
  - Upgraded `.topbar`, `.pending-bar`, `.cmd-dialog`, `.shortcuts-dialog`, `.toast`, and `.mouse-hover-pill` to subtle frosted glass (`backdrop-filter` + 1px specular top edge) with full `prefers-reduced-transparency` fallbacks.
  - Aligned spacing to a consistent `4px` grid (`16px` layout gaps, `16px 20px` panels, `repeat(4, 1fr)` equalized KPI row), converted `.ds-head` to sentence case, replaced `✓`/`–`/`●`/`■`/`↑`/`↓`/`×` text glyphs with crisp inline SVG icons, and grouped **M019 hardware capabilities** into clean two-column lists.

## [1.1.2] - 2026-12-22

### Changed
- **Unified Glacier × Cobalt brand system everywhere:** Updated the **Kinetic Blade** logo (`assets/logo.svg`, `ui/logo.svg`) from mint-green to **Glacier → Cobalt (`#B8ECFA → #3EC1E0 → #5B8DEF`)** over cool obsidian (`#0D0F13`), regenerated all PNGs (`512`, `256`, `64`), `icon-64.rgba`, 7-size `omnimouse.ico`, and Inno Setup 6 banners (`wizard-banner.bmp`, `wizard-small.bmp`).
- **Synced README badges, WebView background & canvas colors:** Updated `README.md` shields badges (`3ec1e0`, `5b8def`, `8ba4f8`), matched `src/main.rs` native WebView2 background to `--ground` (`rgb(13, 15, 19)`) for zero launch flash, synced `src/profile.rs` `AccentTheme` RGBs (defaulting new configs to `IceCyan` / Glacier), and updated polling-canvas grid/labels and LED mode swatch pips in `ui/app.js`.

## [1.1.1] - 2026-12-22

### Changed
- **Refined OKLCH color system (`better-colors` audit):** Replaced the overly vivid default green (`#5dde89`, `0°` hue collision with `--ok`) with calm **Glacier** (`#3ec1e0`, `OKLCH 0.754 / 0.118 / 217°`, `8.57:1` on-accent, `9.05:1` vs canvas) harmonizing with the Kinetic Blade logo.
- **Separated all semantic status hues (`>= 53°` from default accent):** `--ok` (`#3dbd7e`, `158°`), `--info` (`#8ba4f8`, `271°`), `--warn` (`#e0a952`, `77°`), and `--bad` (`#ec6d75`, `18°`) with paired `--*-rgb` tokens; eliminated all 12 hardcoded status `rgb(...)` literals in `ui/styles.css`.
- **Upgraded neutral & theme ramps:** Refined cool obsidian neutrals (`--ink-0 #090a0d`, `--ground #0d0f13`, `--solid-1 #13161c`, `--text-3 #8d98a8` at `6.57:1`, `--text-4 #737d8e` raised from `2.76:1` → `4.62:1`) and 7 calmer, balanced themes (**Glacier**, **Cobalt**, **Jade**, **Brass**, **Iris**, **Coral**, **Titanium**). Legacy theme IDs remain aliased cleanly.

## [1.1.0] - 2026-12-22

### Added
- **Updated `@openmouse/protocol` (`f9aa90ba090b27fc783e6294b8452fc0e115ded9`):** Pulls 6 new upstream commits from `OpenMouse-Project/mouse-protocol` including Redragon M933-ULT, Attack Shark V2 Air receiver LED/DPI lighting, ATK A9 Plus 3.0 NK behind NANO receiver, Lamzu receiver reply fix, live DPI button reporting on Logitech & Razer, and community device requests (`#471`).
- **8,000 Hz Polling Rate Analyzer (from OpenMouse `polling-stats.ts`):** Upgrades the universal analyzer to `pointerrawupdate` / `getCoalescedEvents()` with auto-scaling Y-axis (`1K` / `2K` / `4K` / `8K`), 24-sample rolling median **Current Hz**, **Average Hz**, **Peak Hz**, **5% Low Hz**, color-coded **Stability %**, and **Dropouts**.
- **Universal Switch & Scroll Chatter Tester:** Tests Left, Right, Middle, Back, Forward clicks live, flags potential switch double-click chatter (`< 80 ms`), and counts Scroll Up / Down notches — works with any mouse.
- **Battery Trend Sparkline (inspired by OpenMouse `DESIGN.md`):** Logs up to 48 local battery `%` samples (`localStorage`) and renders a clean inline SVG battery-over-time chart inside Overview.
- **Expanded Universal Driver Controls (`ui/universal.js`):** Exposes separate **DPI (Y axis)** (`setDpiStageAxes`) and **Sleep timeout (min)** (`setSleepTimer` / `setSleepTimeout`) whenever an OpenMouse driver supports them.

## [1.0.5] - 2026-12-22

### Fixed
- **Mouse-only device detection (`ui/webhid-bridge.js`, `src/hid_win.rs`):** Filtered out keyboards and non-mouse composite peripherals (e.g. gaming keyboards like `FIREFLY KEYBOARD 04D9:A1CD` that expose an auxiliary `0x01:0x02` mouse interface for macros) by checking whether a `VID:PID`'s primary `MI_00` interface is a keyboard (`0x01:0x06`) or lacks a primary `MI_00` mouse interface, plus non-mouse product-name checks. Applies to both the **Active mouse** switcher and **Detected HID interfaces** list while keeping every real wired/wireless mouse (including mice with secondary macro keyboard collections).

## [1.0.4] - 2026-12-22

### Added
- **Running-app picker for auto-switch rules:** Click **Pick running app…** in *Windows & HID* to choose any visible open desktop `.exe` (via on-demand Win32 `EnumWindows`, zero background polling).
- **System tray quick actions:** Right-click the opt-in tray icon to switch profiles (`1–5`, active profile checked) or turn **LED off (save battery)** immediately without opening the main window.
- **Faster daily workflows:**
  - **Mouse-wheel DPI stepping** directly over the hero stage DPI pill.
  - **`Enter` key submits** profile rename and auto-switch executable rule inputs.
  - **Copy to next** profile button for cloning tweaks quickly.
  - **Click-to-copy hex frames** in the *Raw HID packet inspector* + **Copy HID JSON** in universal mode.
  - **Open config folder** (`%APPDATA%\omnimouse`) and **Windows Settings** (`ms-settings:mousetouchpad`) shortcuts.
  - **Upgraded `Ctrl+K` Command Palette:** Switch connected mice, switch active DPI stages (`S1`–`S6`), adjust `DPI + / −`, toggle auto-apply, toggle tray mode, and open config folder / Windows Settings.
  - **`Ctrl+R` shortcut** to rescan devices & refresh status (preventing accidental WebView reload).
  - **Persistent UI memory:** Remembers your last active tab and collapsed sidebar state across launches.
  - Auto-resetting **Double-click test pad** feedback.

### Fixed
- **Universal-mode badge leak:** Stopped Sentinel's 450 ms background `renderStatus()` tick from overwriting `#badge-model`, `#badge-sleep`, and `#badge-offline` while viewing a non-Sentinel mouse, aligned the `Copy HID JSON` button style, and shortened the universal sidebar metadata label so it doesn't truncate.

## [1.0.3] - 2026-12-22

### Changed
- **New flagship Kinetic Blade logo:** Replaced the orbital-ring icon with the original pure-vector **Kinetic Blade** mark (`assets/logo.svg`, `ui/logo.svg`) — split platinum-titanium & emerald-cyan ergonomic cursor blades over a smoked-obsidian squircle engineered for crisp legibility from `512×512` down to `16×16` dark/light Windows taskbars. Regenerated `logo-512.png`, `logo-256.png`, `icon-64.png`, `icon-64.rgba`, 7-size `omnimouse.ico`, and Inno Setup 6 wizard banners (`wizard-banner.bmp`, `wizard-small.bmp`).

## [1.0.2] - 2026-12-22

### Fixed
- **Generic Win32 HID bridge hardening (`src/hid_generic.rs`):** Separated dedicated control handles from `FILE_FLAG_OVERLAPPED` `ReadFile` input handles (`WaitForMultipleObjects` + `CancelIoEx` + `GetOverlappedResult`), wrapped handles in `Arc<HandleGuard>` to prevent use-after-close across IPC workers, serialized `open`/`close`/`close_all` with `lifecycle_mu`, added zero-access fallback for OS-locked mouse-class control collections (e.g. Razer), tracked per-report-ID feature lengths for undeclared feature reports (e.g. Razer 90-byte report ID `0`), and computed per-report-ID body lengths.
- **Multi-device discovery & WebHID lifecycle (`ui/webhid-bridge.js`, `ui/universal.js`):** Grouped identical mice by physical interface path (`#1`, `#2`), coalesced concurrent `open()` calls and awaited in-flight opens in `close()`, added `selectionGen` stale-refresh guards, read capability hints from `status.ui`, merged overlapping lighting edits with rollback on failure, cleared empty-rescan counts/metadata, and hid Sentinel-only Performance controls in universal mode.
- **Persistence, hotplug & safety (`src/main.rs`, `src/hid_win.rs`, `ui/app.js`):** Persisted imported JSON backups via `save_state`, synced **Discard** back to disk, tracked `listener_alive` on Sentinel's `0x05` input listener so replugging restarts live DPI/polling sync, reset `last_switched_profile` when toggling auto-switch, guarded universal-mode `1–7`/`Ctrl+S`/`Ctrl+Q` shortcuts, clamped `active_stage`, escaped dynamic HTML strings (`escHtml`), redrew the polling canvas on resize, and updated leftover rebrand labels/backup filename (`omnimouse-backup-*.json`).

### Improved
- **WCAG 2.2 accessibility & polish:** Added unified `:focus-visible` rings across all controls (including `.om-range`), `aria-label` names on switches/sliders/color inputs/pins/icon buttons, `aria-current="page"` on active nav items, keyboard-accessible `<button>` macro slots, `aria-hidden` + focus restoration for the `Ctrl+K` Command Palette, two-step inline confirmation for destructive **Reset** and **Delete macro** actions, persistent dismissible error toasts (`role="alert"`) with hover-pause for success toasts, `text-wrap: balance/pretty`, tactile `:active` press scale, and `visibilitychange` + `prefers-reduced-motion` pausing for background `requestAnimationFrame` loops.
- **Build scripts & docs:** Resolved absolute paths in `scripts/bundle-openmouse-protocol.mjs`, added `#build-from-source` anchor + pinned commit + `esbuild` setup in `README.md`/`CONTRIBUTING.md`, and clarified automatic discovery metadata access in `SECURITY.md`.

## [1.0.1] - 2026-12-21

### Fixed
- **Universal mode telemetry scoping:** Hid `#sidebar-device-chip` and `#tb-batt-pill` under `.shell.is-universal` so Sentinel's battery/model telemetry never shows while controlling a different mouse.
- **Quick Preset typography balance:** Split each `.preset-meta` caption into two crisp `nowrap` lines so values and units (e.g. `1 mm LOD`) never break awkwardly across lines.

### Improved
- **Optical tracking & material accessibility:** Added `-0.02em` tracking on `h1` and `.fig-value` (`0` on `.fig-unit`), added `@media (prefers-reduced-transparency: reduce)` solid fallbacks for `.topbar` / `.cmd-backdrop`, and added `@media (prefers-contrast: more)` border/text contrast boosts.
- **Scroll-edge & staggered panel polish:** Added a subtle bottom fade mask on `.content` and gentle GPU-only `transform`/`opacity` staggered panel entrances (`prefers-reduced-motion` aware).

## [1.0.0] - 2026-12-21

### Added
- **Universal Multi-Mouse Architecture (65+ Brands):** Embedded OpenMouse's `@openmouse/protocol` (`7f0c253cb5211d6d6485e00cd11e147901dc8fed`, `AGPL-3.0-or-later`) offline into `ui/protocol/om-protocol.js` (`scripts/bundle-openmouse-protocol.mjs`) and connected it through a pure-Rust Win32 WebHID bridge (`src/hid_generic.rs` + `ui/webhid-bridge.js`) with real HID `ReportID` enumeration (`HidP_GetButtonCaps` / `HidP_GetValueCaps`), async non-blocking IPC, and `CancelIoEx`-backed `inputreport` streaming — zero Node.js at runtime and zero browser permission prompts.
- **Sidebar Multi-Device Switcher & Dynamic Capability Studio (`ui/universal.js`):** Auto-detects every connected mouse (`Cosmic Byte Sentinel M019`, any of 65+ OpenMouse brands including Logitech, Razer, SteelSeries, Pulsar, Lamzu, ATK, VGN, MCHOSE, Glorious, Keychron, Endgame Gear, HyperX, ASUS, Redragon, and more, plus generic Windows fallback mice). Dynamically renders only the controls each connected driver actually exposes (DPI / stages / X-Y, polling rate, LOD, debounce, motion sync, angle snapping, ripple control, hi-res/invert scroll, lighting zones).
- **Read-Only HID Diagnostics Exporter:** Generic fallback mice can export a safe read-only HID descriptor JSON for adding new verified drivers.
- **Seamless Legacy Config Migration:** Reads `%APPDATA%\omnimouse\state.json` and automatically migrates from `%APPDATA%\sentinel-control\state.json` on first run.

### Changed
- **Rebranded to OmniMouse (`omnimouse.exe` / `OmniMouse-Setup-1.0.0.exe`):** Original obsidian-titanium precision mouse + emerald-cyan orbital ring logo (`assets/logo.svg`, `ui/logo.svg`, 7-size `assets/omnimouse.ico`, updated Inno Setup banners), new repo name `w1tneess/omnimouse`, and updated `SECURITY.md`, `THIRD_PARTY_NOTICES.md`, `ARCHITECTURE.md`, and `README.md`.
- Kept the **Cosmic Byte Sentinel (`248A:5B2E/5B2F`)** on its physically verified native Rust `M019` backend and exact `437×828` cutout with zero regressions.
- Deferred loading of the `1.93 MB` `om-protocol.js` bundle in `ui/universal.js` so initial window paint is instant before background multi-device discovery completes.

## [0.5.1] - 2026-12-21

### Changed
- **Customized Cosmic Byte Sentinel Diamond Logo:** Vectorized and customized the official Cosmic Byte Sentinel Start Menu shortcut (`CB` diamond) into a sharp obsidian-titanium & luminous amber-gold emblem with a machined center precision spine (`assets/logo.svg`, `ui/logo.svg`, `logo-512.png`, `logo-256.png`, `icon-64.png`, `icon-64.rgba`, 7-size `sentinel.ico`, and amber-accented Inno Setup wizard banners).

## [0.5.0] - 2026-12-21

### Added
- **Windows Installer (`installer/sentinel-control.iss`):** Per-user Inno Setup 6 installer (`SentinelControl-Setup-0.5.0.exe`, no admin required by default, optional all-users dialog) with custom dark obsidian wizard banners, Start Menu shortcut, optional Desktop shortcut, clean Add/Remove Programs uninstaller, and `SHA256SUMS.txt` release checksums.
- **Complete GitHub Governance & Security Docs:** Added `SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `THIRD_PARTY_NOTICES.md`, and `.github/ISSUE_TEMPLATE/` (`bug_report.md`, `feature_request.md`).
- **One-Click UI Theme Match (`Match UI theme`):** Matches the app accent theme to your active mouse LED/DPI color, plus a subtle reminder when *Turn off LEDs while moving* is enabled.

### Changed
- **Upgraded Sentinel Control Brand Logo (`assets/logo.svg` & multi-size `sentinel.ico`):** Redesigned into a metallic-and-emerald obsidian emblem modeled directly after the Cosmic Byte Sentinel honeycomb shell, legible from `512×512` down to `16×16` taskbar/tray icons.

### Fixed
- **Mouse ↔ Software Color & DPI Sync:**
  - Fixed `ColorfulSteady` preview sampling (`6` stops skipped `multi_colors[3]` Yellow); now renders all `7` zones evenly left-to-right (`90deg`) matching the physical Sentinel diffuser layout (also aligned `ColorfulStreaming` and `Wave` to `90deg`).
  - Added resettable `ledEpoch` animation phase clock so LED effects restart cleanly when applied or edited.
  - Removed `.sentinel-wheel-layer` artificial saturation/brightness filter skew so wheel colors match DPI swatches accurately.
  - Synced active hardware DPI stage and polling rate from live `0x20` status reads on launch and whenever the physical mouse state changes (without fighting unsaved local edits).
  - Profile switches, Quick Presets, Command Palette switches, Reset, `.psf` Import, and JSON Import now write to the mouse immediately when **Auto-apply** is enabled, and writes while the wireless mouse is asleep display a wake reminder.
- Fixed `Colorful steady` text clipping in the Overview `LED mode` KPI card by switching `.fig-value.fig-text` to `display: block` at `16px`.

## [0.4.0] - 2026-12-21

### Added
- **Save to onboard memory & exit (`Ctrl+Q`):** Dedicated **Save & exit** button in the topbar and Command Palette flushes the active profile to the mouse's onboard memory and terminates cleanly with zero lingering background process.
- **JSON Backup Export / Import:** Local-only profile, macro, and rule backup export and validated/clamped import (`parse_and_validate_state_json`), with unit test coverage.
- **Live Macro Recorder & Timeline Editor:** Real-time `keydown` / `keyup` capture for keys and modifiers, inline per-event delay editing (`0–4095 ms`), event reordering (`↑ / ↓`), `Clear` action, and explicit safe finite-repeat (`1–255×`) guidance.
- **Opt-In Pure-Win32 System Tray (`src/tray_win.rs`):** Off by default to preserve zero-daemon behavior. When enabled, displays the embedded PE icon with a live battery `%` tooltip, optional low-battery warning balloon (`≤ 20%`, resets `≥ 30%` or charging), and Open / Refresh / Exit menu.
- **Opt-In Per-App Profile Auto-Switching:** Watches foreground `.exe` every 2 s via pure Win32 (`GetForegroundWindow` + `QueryFullProcessImageNameW`), applies matching user rules, and restores the chosen fallback profile when leaving matched apps (ignores `sentinel-control.exe`).
- **Polling-Rate Battery Impact Hints & Hardware Capabilities Panel:** Clear runtime tradeoff notes under the polling selector (`125–1000 Hz`) and an honest `M019` / `PMW3325` capabilities card listing unsupported firmware features instead of faking controls.

### Changed
- **Exact HD Studio-Remastered Sentinel Cutout (`437×828`):** Replaced the previous cutout with a sharp, 1:1 faithful studio remaster of the official Cosmic Byte Sentinel RGB Wireless product photo — matching every elongated vertical honeycomb cutout, front V-notch, slim DPI button, and full lower-palm diffuser matrix — with smoked-diffuser Off rendering and live 60fps mask-composited RGB + DPI wheel lighting (`386 KiB` embedded total; standalone `.exe` `2.38 MB`, `~26.7 MB` RAM).
- **Recalibrated Button Pins (`1–6`):** Adjusted pins `1`, `2`, `4`, `5`, and `6` to align dead-center with the exact `437×828` physical button geometry.

### Fixed
- Split `renderSystemLive()` from `renderSystemPage()` in `ui/app.js` so the 450 ms background snapshot tick only refreshes the HID list and packet log without interrupting rule input or select dropdown focus.
- Cached the system tray tooltip string in `src/main.rs` so `Shell_NotifyIconW(NIM_MODIFY)` only runs when status text changes.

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
