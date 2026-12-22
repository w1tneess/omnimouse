# Third-Party Notices & Attributions

OmniMouse is licensed under the **GNU Affero General Public License v3.0 or later** ([`LICENSE`](LICENSE)).

## Bundled Protocol Engine

- **`@openmouse/protocol` (`ui/protocol/om-protocol.js`)** — Copyright OpenMouse Project contributors, licensed under the **GNU Affero General Public License v3.0 or later** (`AGPL-3.0-or-later`). Bundled unmodified from [`OpenMouse-Project/mouse-protocol`](https://github.com/OpenMouse-Project/mouse-protocol) commit `f9aa90ba090b27fc783e6294b8452fc0e115ded9` via [`scripts/bundle-openmouse-protocol.mjs`](scripts/bundle-openmouse-protocol.mjs).

## Bundled Assets

- **DM Sans Variable Font (`ui/fonts/DMSans-Variable.ttf`)** — Copyright The DM Sans Project Authors, licensed under the **SIL Open Font License 1.1** ([`ui/fonts/DM-Sans-OFL.txt`](ui/fonts/DM-Sans-OFL.txt)).

## Rust Dependencies

Compiled statically into `omnimouse.exe` via Cargo (`Cargo.toml` / `Cargo.lock`):

| Crate | License | Purpose |
| --- | --- | --- |
| `wry` | Apache-2.0 OR MIT | Native Windows WebView2 window embedding |
| `tao` | Apache-2.0 | Cross-platform native window & event loop |
| `http` | MIT OR Apache-2.0 | Custom offline protocol response types |
| `serde` / `serde_json` | MIT OR Apache-2.0 | Profile, macro, and IPC JSON serialization |
| `windows-sys` | MIT OR Apache-2.0 | Direct Win32 HID, Shell tray, GDI, DWM, and mouse settings bindings |

## Trademarks & Non-Affiliation

- **Cosmic Byte**, **Sentinel**, **Logitech**, **Razer**, **SteelSeries**, **Pulsar**, **Lamzu**, **ATK**, **Glorious**, **Keychron**, **PixArt**, and all other brand/product names referenced by `@openmouse/protocol` are trademarks of their respective owners.
- **Windows** and **WebView2** are trademarks of Microsoft Corporation.
- OmniMouse is an independent open-source project and is **not affiliated with, endorsed by, or sponsored by** any hardware manufacturer or the OpenMouse Project.
