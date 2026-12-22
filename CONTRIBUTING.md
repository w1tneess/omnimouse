# Contributing

Thank you for helping improve **OmniMouse**.

## Development Setup

- **OS:** Windows 10 (1809+) or Windows 11 with Microsoft Edge WebView2 Runtime (preinstalled on Windows 11).
- **Toolchain:** Stable Rust (`x86_64-pc-windows-msvc`) + Visual Studio Build Tools (C++ workload, includes Windows Kits `rc.exe` for PE icon embedding).
- **Optional:** [Inno Setup 6](https://jrsoftware.org/isinfo.php) to compile the Windows installer (`installer\sentinel-control.iss`).
- No Node.js, npm, Vite, or Electron build steps are required.

## Common Commands

```powershell
# Run unit tests (protocol layouts, status decode, DPI ladder, JSON validation)
cargo test --locked

# Build standalone optimized executable (target\release\omnimouse.exe)
cargo build --release --locked

# Optional: rebuild embedded @openmouse/protocol bundle (pinned commit; requires Node.js + esbuild)
git -C <path-to-OpenMouse-mouse-protocol> checkout 7f0c253cb5211d6d6485e00cd11e147901dc8fed
npx --yes esbuild --version
node scripts\bundle-openmouse-protocol.mjs <path-to-OpenMouse-mouse-protocol>

# Build Windows installer (requires Inno Setup 6)
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" installer\sentinel-control.iss
```

## Ground Rules for Hardware Protocol PRs

1. **Never guess HID bytes:** Every new opcode, payload length, or mode flag must be verified against official vendor binaries, USB/HID captures, or documented references (such as `OpenMouse-Project/mouse-protocol`).
2. **No unverified firmware flashing:** Do not add DFU/bootloader write paths.
3. **Add unit tests:** Pure protocol codecs in `src/protocol.rs` and validation logic in `src/profile.rs` should ship with tests.
4. **Stay zero-bloat & offline:** Avoid heavy runtime dependencies, telemetry, outbound network calls, or mandatory background daemons.

## Pull Request Checklist

- `cargo test --locked` passes with zero failures.
- `cargo build --release --locked` succeeds cleanly with zero warnings.
- `node --check ui/app.js` (if installed) reports no syntax errors.
- UI changes are tested across the Obsidian dark layout and respect `prefers-reduced-motion`.
- Relevant docs (`README.md`, `CHANGELOG.md`, `docs/PROTOCOL.md`, `docs/ARCHITECTURE.md`) are updated.

## Licensing

By submitting a contribution, you agree that it will be licensed under the **GNU Affero General Public License v3.0 or later** (`AGPL-3.0-or-later`), matching [`LICENSE`](LICENSE).
