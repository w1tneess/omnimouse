# Security Policy

## Supported Versions

Only the latest published release receives security updates and protocol/safety fixes.

| Version | Supported |
| --- | --- |
| `1.0.x` | Yes |
| `< 1.0.0` | No — please upgrade to the latest release |

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities (for example: arbitrary file write, malicious JSON import parsing, unintended HID device access, or WebView/IPC injection).

Instead, report vulnerabilities privately through **[GitHub Security Advisories](https://github.com/w1tneess/omnimouse/security/advisories/new)**. Include:

1. Affected version (`v1.0.x`, installer vs portable `.exe`).
2. Steps or minimal proof-of-concept to reproduce.
3. Expected vs. actual impact.

We aim to acknowledge reports within 72 hours and publish a fix or mitigation promptly.

## Security & Privacy Design

OmniMouse is built to minimize attack surface and keep full control on your machine:

- **100% offline & zero telemetry:** No cloud accounts, analytics, crash uploaders, auto-updaters, or outbound network requests.
- **Offline WebView asset server:** Embedded HTML/CSS/JS/font/image/protocol assets are served strictly from in-memory `include_bytes!` buffers via `http://app.localhost/` (`wry` custom protocol). No external scripts, CDNs, or remote fonts are loaded.
- **Scoped Win32 HID access:**
  - The native Cosmic Byte Sentinel backend (`src/hid_win.rs`) opens read/write handles only on `VID 0x248A / PID 0x5B2E,0x5B2F / UsagePage 0xFF00 / Usage 0x01`.
  - The generic Win32 WebHID bridge (`src/hid_generic.rs`) automatically opens read-only/zero-access metadata handles during device enumeration to inspect descriptors and match drivers. On startup, OmniMouse automatically selects the first discovered mouse (preferring Cosmic Byte Sentinel `M019` when present); read/write or feature-report handles for a pinned `@openmouse/protocol` driver (`7f0c253cb5211d6d6485e00cd11e147901dc8fed`) are opened for that active device and closed cleanly when switching devices or exiting.
- **No firmware flashing:** OmniMouse intentionally omits DFU/bootloader flashing commands to avoid any risk of bricking hardware.
- **Input validation & safety guards:**
  - Left-click protection on Sentinel button mapping.
  - Imported JSON backups are validated and clamped (`parse_and_validate_state_json`).
  - Macro uploads are bounded to slots `1–15`, `125` events, delays `0–4095 ms`, and safe finite-repeat mode (`1–255×`).
- **Least-privilege installer:** `OmniMouse-Setup-1.0.4.exe` installs per-user by default without requiring administrator elevation.

## Verifying Downloads

Every release publishes `SHA256SUMS.txt` alongside `OmniMouse-Setup-<ver>.exe` and the portable `omnimouse.exe`. Verify locally in PowerShell:

```powershell
Get-FileHash .\OmniMouse-Setup-1.0.4.exe -Algorithm SHA256
Get-FileHash .\omnimouse.exe -Algorithm SHA256
```

## SmartScreen Notice

Release binaries are currently **unsigned** open-source builds compiled from public source on Windows. Windows Defender SmartScreen may display an *"Unknown publisher"* warning until reputation builds or code signing is added. You can inspect the source, check CI logs, or compile locally with `cargo build --release --locked`.
