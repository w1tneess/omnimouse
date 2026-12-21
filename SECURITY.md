# Security Policy

## Supported Versions

Only the latest published release receives security updates and protocol/safety fixes.

| Version | Supported |
| --- | --- |
| `0.5.x` | Yes |
| `< 0.5.0` | No — please upgrade to the latest release |

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities (for example: arbitrary file write, malicious JSON import parsing, unintended HID device access, or WebView/IPC injection).

Instead, report vulnerabilities privately through **[GitHub Security Advisories](https://github.com/w1tneess/sentinel-control/security/advisories/new)**. Include:

1. Affected version (`v0.5.x`, installer vs portable `.exe`).
2. Steps or minimal proof-of-concept to reproduce.
3. Expected vs. actual impact.

We aim to acknowledge reports within 72 hours and publish a fix or mitigation promptly.

## Security & Privacy Design

Sentinel Control is built to minimize attack surface and keep full control on your machine:

- **100% offline & zero telemetry:** No cloud accounts, analytics, crash uploaders, auto-updaters, or outbound network requests.
- **Offline WebView asset server:** Embedded HTML/CSS/JS/font/image assets are served strictly from in-memory `include_bytes!` buffers via `http://app.localhost/` (`wry` custom protocol). No external scripts, CDNs, or remote fonts are loaded.
- **Scoped Win32 HID access:** Read/write `CreateFileW` handles are opened only on exact verified Cosmic Byte Sentinel vendor-defined collections (`VID 0x248A`, `PID 0x5B2E` or `0x5B2F`, `UsagePage 0xFF00`, `Usage 0x01`, `FeatureReportByteLength >= 33`). All other HID mice are enumerated read-only.
- **No firmware flashing:** Sentinel Control intentionally omits DFU/bootloader flashing commands to avoid any risk of bricking hardware.
- **Input validation & safety guards:**
  - Button mapping refuses to remove the last remaining **Left Click** binding.
  - Imported JSON backups are validated and clamped (`parse_and_validate_state_json`) for profile count, lift-off distance (`1`/`2 mm`), even debounce (`0–30 ms`), sleep timeout (`3–10 min`), and Left Click presence.
  - Macro uploads are strictly bounded to slots `1–15`, `125` events, delays `0–4095 ms`, and safe finite-repeat mode (`1–255×`).
- **Least-privilege installer:** The Windows installer (`SentinelControl-Setup-0.5.0.exe`) installs per-user by default without requiring administrator elevation.

## Verifying Downloads

Every release publishes `SHA256SUMS.txt` alongside `SentinelControl-Setup-<ver>.exe` and the portable `sentinel-control.exe`. Verify locally in PowerShell:

```powershell
Get-FileHash .\SentinelControl-Setup-0.5.0.exe -Algorithm SHA256
Get-FileHash .\sentinel-control.exe -Algorithm SHA256
```

## SmartScreen Notice

Release binaries are currently **unsigned** open-source builds compiled from the public source on Windows. Windows Defender SmartScreen may display an *"Unknown publisher"* warning until reputation builds or code signing is added. You can always inspect the source, check CI logs, or compile locally with `cargo build --release --locked`.
