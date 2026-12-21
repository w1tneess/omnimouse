# Architecture

Sentinel Control is a single-binary pure-Rust Windows desktop application (`wry` + `tao` over Windows WebView2 + direct `windows-sys` Win32 APIs). All HTML, CSS, JavaScript, and the self-hosted **DM Sans Variable** font are compiled straight into the executable via `include_str!` / `include_bytes!` and served offline via `http://app.localhost/`. No Node.js, npm, or Vite build step is required.

## Module Layout

| File | Responsibility |
| --- | --- |
| `build.rs` | Compiles `assets/sentinel.ico` via Windows Kits `rc.exe` into the executable's PE icon resource (zero external crates). |
| `assets/logo.svg` / `sentinel.ico` | Master geometric Sentinel emblem and multi-resolution Windows icon (`16–256 px`). |
| `src/main.rs` | `tao` native window (`1240×800`, min `960×640`), Windows 11 dark titlebar (`DWMWA_USE_IMMERSIVE_DARK_MODE`), embedded RGBA window icon, `wry` custom protocol asset server, JSON IPC bridge (`window.ipc.postMessage` ↔ `evaluate_script`), and 450 ms UI state push loop. |
| `src/protocol.rs` | Pure, unit-tested protocol codec for Cosmic Byte Sentinel (`M019` / `PMW3325`): 59-step DPI ladder, 33-byte `0x0C` framing, all 10 LED modes, buttons, chunked macros, `0x20` status decoder, and `0x05` input-event decoder. |
| `src/hid_win.rs` | Direct Win32 HID enumeration (`SetupDi*`, `HidD_*`, `HidP_GetCaps`), background worker thread owning device handles, command queue (`mpsc`), 3-second battery/link polling, passive `0x05` input-report listener, and ring-buffered hex packet logger. |
| `src/win_mouse.rs` | Universal Win32 mouse settings (`SystemParametersInfoW`, `GetDoubleClickTime`/`SetDoubleClickTime`, `SwapMouseButton`). |
| `src/profile.rs` | Profile/macro/theme JSON persistence (`%APPDATA%\sentinel-control\state.json`), presets, and UTF-16LE importer for official Sentinel `.psf` files (`%APPDATA%\GamingMouseData20230410B\config\`). |
| `ui/index.html` | 7-page desktop layout (`Overview`, `DPI stages`, `LED lighting`, `Performance`, `Buttons`, `Macros`, `Windows & HID`), collapsible sidebar, topbar, floating pending-changes bar, and toast stack. |
| `ui/styles.css` | OpenMouse-inspired obsidian design tokens, 6 themes, specular card sheen, inset wells, sliding segmented controls, 36×20 switches, accent-filled range sliders, reduced-motion guard, and hover-gated micro-interactions. |
| `ui/mouse/sentinel-*.png` | Clean transparent cutout of the real Cosmic Byte Sentinel paired with separate honeycomb RGB and scroll-wheel DPI light-pipe masks (`133 KB` total, embedded via `include_bytes!`). |
| `ui/app.js` | Real Sentinel photo stage with live 60fps mask-composited RGB simulation across all 10 hardware modes, interactive frosted-glass button pins (`1–6`), `Ctrl+K` Command Palette, ambient phosphor ASCII field canvas, Polling Rate oscilloscope canvas, and IPC state binding. |
| `ui/fonts/DMSans-Variable.ttf` | Self-hosted DM Sans variable font (SIL OFL 1.1; license in `ui/fonts/DM-Sans-OFL.txt`). |

## Threading Model

- **Main / Event Loop Thread (`tao` + `wry`):** Hosts the WebView, renders at native 60fps GPU smoothness, and dispatches typed `IpcMessage` JSON commands to the HID worker.
- **HID Worker Thread (`sentinel-hid-worker`):** Owns the read/write HID handle, processes queued `HidCommand` messages with `60 ms` write pacing, rescans every `3 s` on disconnect, and records `TX`/`RX`/`ERR`/`INFO` entries.
- **Input Listener Thread (`sentinel-input-events`):** Passively reads report ID `0x05` on the notification collection to keep active DPI/polling state synced when hardware buttons are pressed.
- **UI Tick Thread (`sentinel-ui-tick`):** Sends a lightweight wake signal every `450 ms` to push updated snapshots, logs, live events, and toasts to the WebView.

## Safety Guards

- **No unprompted writes:** Hardware writes only happen on explicit **Apply to mouse** (or section Apply button) clicks, unless **Auto-apply** is enabled by the user.
- **Left-click protection:** Button assignment refuses to overwrite the last remaining `Left Click` (`10 01 00`) binding.
- **Bounded inputs:** Debounce clamps to even `0–30 ms`, sleep timeout to `3–10 min`, macro slots to `1–15`, events to `125`, and delays to `0–4095 ms`.
