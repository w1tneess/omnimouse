# Third-Party Notices & Attributions

Sentinel Control is licensed under the **GNU Affero General Public License v3.0 or later** ([`LICENSE`](LICENSE)).

## Bundled Assets

- **DM Sans Variable Font (`ui/fonts/DMSans-Variable.ttf`)** — Copyright The DM Sans Project Authors, licensed under the **SIL Open Font License 1.1** ([`ui/fonts/DM-Sans-OFL.txt`](ui/fonts/DM-Sans-OFL.txt)).

## Rust Dependencies

Compiled statically into `sentinel-control.exe` via Cargo (`Cargo.toml` / `Cargo.lock`):

| Crate | License | Purpose |
| --- | --- | --- |
| `wry` | Apache-2.0 OR MIT | Native Windows WebView2 window embedding |
| `tao` | Apache-2.0 | Cross-platform native window & event loop |
| `http` | MIT OR Apache-2.0 | Custom offline protocol response types |
| `serde` / `serde_json` | MIT OR Apache-2.0 | Profile, macro, and IPC JSON serialization |
| `windows-sys` | MIT OR Apache-2.0 | Direct Win32 HID, Shell tray, GDI, DWM, and mouse settings bindings |

Transitive dependency licenses can be inspected via `cargo metadata` or `Cargo.lock`.

## Protocol & Design References

- UI aesthetic and HID protocol cross-checks reference the open-source **[OpenMouse Project](https://github.com/OpenMouse-Project)** (`openmouse`, `Desktop`, and `mouse-protocol` / `@openmouse/protocol/kmart`).

## Trademarks & Non-Affiliation

- **Cosmic Byte** and **Sentinel** are trademarks of their respective owners. The app icon (`assets/logo.svg`) is a custom vector stylization inspired by the official Cosmic Byte Sentinel `CB` diamond mark for identification on the user's own hardware.
- **PixArt** and **PMW3325** are trademarks of PixArt Imaging Inc.
- **Windows** and **WebView2** are trademarks of Microsoft Corporation.
- Sentinel Control is an independent community project and is **not affiliated with, endorsed by, or sponsored by** Cosmic Byte, PixArt, or the OpenMouse Project.
