# Architecture

OmniMouse is a single-binary pure-Rust Windows desktop application (`wry` + `tao` over Windows WebView2 + direct `windows-sys` Win32 APIs). All HTML, CSS, JavaScript, the self-hosted **DM Sans Variable** font, and the pinned offline `@openmouse/protocol` bundle (`ui/protocol/om-protocol.js`, 65+ brands) are compiled straight into the executable via `include_str!` / `include_bytes!` and served offline via `http://app.localhost/`. Zero Node.js or npm is required at runtime.

## Module Layout

| File | Responsibility |
| --- | --- |
| `build.rs` | Compiles `assets/omnimouse.ico` via Windows Kits `rc.exe` into the executable's PE icon resource (zero external crates). |
| `assets/logo.svg` / `omnimouse.ico` | Original OmniMouse orbital precision emblem and multi-resolution Windows icon (`16–256 px`). |
| `installer/sentinel-control.iss` | Inno Setup 6 Windows installer definition producing `OmniMouse-Setup-<ver>.exe` with custom wizard banners (`installer/assets/*.bmp`), per-user default install, Start Menu/Desktop shortcuts, and clean uninstaller. |
| `scripts/bundle-openmouse-protocol.mjs` | Reproducible `esbuild` script bundling `OpenMouse-Project/mouse-protocol` (`7f0c253cb5211d6d6485e00cd11e147901dc8fed`) into `ui/protocol/om-protocol.js`. |
| `src/main.rs` | `tao` native window (`1260×820`, min `980×650`), Windows 11 dark titlebar, embedded RGBA window icon, `wry` custom protocol asset server, async `GhidCall` RPC dispatch, `Save & exit`, opt-in tray/auto-switch orchestration, and 450 ms UI state push loop. |
| `src/hid_generic.rs` | Generic Win32 WebHID bridge enumerating every connected HID collection with real `ReportID` lists (`HidP_GetButtonCaps` / `HidP_GetValueCaps`), async open/close, `HidD_SetFeature` / `HidD_GetFeature` / `WriteFile` / `HidD_SetOutputReport`, and `CancelIoEx`-backed `inputreport` streaming threads. |
| `src/tray_win.rs` | Opt-in pure-Win32 `Shell_NotifyIconW` tray icon loading embedded PE icon resource ID `1`, live deduplicated battery tooltip, low-battery warning balloon, and Open / Refresh / Exit popup menu. |
| `src/protocol.rs` | Pure, unit-tested protocol codec for Cosmic Byte Sentinel (`M019` / `PMW3325`): 59-step DPI ladder, 33-byte `0x0C` framing, all 10 LED modes, buttons, chunked macros, `0x20` status decoder, and `0x05` input-event decoder. |
| `src/hid_win.rs` | Dedicated native Win32 HID worker for Cosmic Byte Sentinel (`248A:5B2E/5B2F`), `ApplyAndExit`, foreground `.exe` lookup, 3-second battery/link polling, passive `0x05` input listener, and ring-buffered hex packet logger. |
| `src/win_mouse.rs` | Universal Win32 mouse settings (`SystemParametersInfoW`, `GetDoubleClickTime`/`SetDoubleClickTime`, `SwapMouseButton`). |
| `src/profile.rs` | Profile/macro/rule/theme JSON persistence (`%APPDATA%\omnimouse\state.json`, auto-migrating legacy `sentinel-control\state.json`), validated/clamped JSON backup export/import, presets, and `.psf` importer. |
| `ui/webhid-bridge.js` | Standard W3C `HIDDevice` shim over Rust IPC plus `discoverMice()` driver scoring/ranking. |
| `ui/universal.js` | Sidebar multi-device switcher, deferred `om-protocol.js` loader, dynamic capability-driven UI for 65+ OpenMouse brands, and read-only HID diagnostics JSON exporter. |
| `ui/index.html` / `styles.css` / `app.js` | Full desktop shell, verified Sentinel 7-tab studio, 6 themes, `Ctrl+K` Command Palette, live macro recorder, and Polling Rate oscilloscope. |
| `ui/mouse/sentinel-*.png` | Clean studio-remastered Cosmic Byte Sentinel cutout (`437×828`) with honeycomb RGB & wheel masks (`386 KiB` embedded). |
| `ui/fonts/DMSans-Variable.ttf` | Self-hosted DM Sans variable font (SIL OFL 1.1; license in `ui/fonts/DM-Sans-OFL.txt`). |

## Threading Model

- **Main / Event Loop Thread (`tao` + `wry`):** Hosts the WebView, renders at native 60fps GPU smoothness, and dispatches typed `IpcMessage` JSON commands to the HID worker.
- **HID Worker Thread (`sentinel-hid-worker`):** Owns the read/write HID handle, processes queued `HidCommand` messages with `60 ms` write pacing, rescans every `3 s` on disconnect, and records `TX`/`RX`/`ERR`/`INFO` entries.
- **Input Listener Thread (`sentinel-input-events`):** Passively reads report ID `0x05` on the notification collection to keep active DPI/polling state synced when hardware buttons are pressed.
- **UI Tick Thread (`sentinel-ui-tick`):** Sends a lightweight wake signal every `450 ms` to push updated snapshots, logs, live events, and toasts to the WebView.
- **Opt-In Tray Thread (`sentinel-tray`, only when enabled):** Owns a hidden Win32 message-only window and `Shell_NotifyIconW` icon; exits and calls `NIM_DELETE` immediately when disabled or closed.

## Safety Guards

- **No unprompted writes:** Hardware writes only happen on explicit **Apply to mouse** (or section Apply button) clicks, unless **Auto-apply** is enabled by the user.
- **Left-click protection:** Button assignment refuses to overwrite the last remaining `Left Click` (`10 01 00`) binding.
- **Bounded inputs:** Debounce clamps to even `0–30 ms`, sleep timeout to `3–10 min`, macro slots to `1–15`, events to `125`, and delays to `0–4095 ms`.
