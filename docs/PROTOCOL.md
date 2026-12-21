# Cosmic Byte Sentinel HID Protocol Reference

Verified against the locally installed `CosmicByteSentinel.exe` (v1.0.0.1, `ZY-M293`), live traffic from a connected `248A:5B2F` (`M019` / `PMW3325`) mouse, and cross-checked with OpenMouse's [`@openmouse/protocol/kmart`](https://github.com/OpenMouse-Project/mouse-protocol).

## Transport

- **USB Vendor ID:** `0x248A`
- **USB Product IDs:** `0x5B2E` (wired USB), `0x5B2F` (2.4 GHz wireless receiver)
- **Command Collection:** `UsagePage = 0xFF00`, `Usage = 0x01`, `FeatureReportByteLength = 33`
- **Live Notification Collection:** `UsagePage = 0x0001`, `Usage = 0x00`, `InputReportByteLength = 33`
- **Transfer Mechanism:** `HidD_SetFeature` (33 bytes) → wait `10–12 ms` → `HidD_GetFeature` (33 bytes) for queries; `60 ms` pacing between consecutive writes.

## Feature Report Framing (`Report ID 0x0C`)

All feature reports are fixed 33 bytes (1-byte report ID + 32-byte payload):

| Offset | Field | Notes |
| --- | --- | --- |
| `0` | Report ID | Always `0x0C` |
| `1` | Header | Always `0x01` |
| `2` | Command | Command opcode (`0x04`–`0x20`) |
| `3` | Status | `0x00` on request; `0x00` = OK on reply |
| `4` | Sequence | Wrapping 8-bit counter |
| `5` | Chunk | `0x01` for single-packet writes; `(idx << 4) \| total` for macros |
| `6` | Length | Payload byte count (`0..=26`) |
| `7..33` | Data | Command payload, zero-padded |

## Command Opcodes

| Opcode | Name | Payload Layout |
| --- | --- | --- |
| `0x04` | Button Assignment | `[key_index (0..=5), type, b1, b2]` (4 bytes) |
| `0x05` | DPI Stages | `[(active+1)<<4 \| enabled_count, enabled_mask, 6× u16 LE wire codes, 0,0,0,0]` (18 bytes) |
| `0x06` | DPI Colors | `8 × [R, G, B]` (24 bytes; stages 0–5 active, 6–7 padded `0xFF`) |
| `0x07` | Polling Rate | `[interval_ms]`: `1` = 1000 Hz, `2` = 500 Hz, `4` = 250 Hz, `8` = 125 Hz (1 byte) |
| `0x08` | LED Lighting | `[mode, (brightness_1_4 << 4) \| speed_1_3, ...mode_payload]` (variable) |
| `0x09` | Lift-Off Distance | `[lod_mm (1 or 2), 0x00]` (**2 bytes**, verified in `CosmicByteSentinel.exe`) |
| `0x0A` | Debounce Time | `[ms]` (even values `0..=30`, 1 byte) |
| `0x0B` | Power / Sleep | `[idle_minutes (3..=10), lights_off_on_move (0\|1)]` (2 bytes) |
| `0x0C` | Motion Wakeup | `[enabled (0\|1)]` (1 byte) |
| `0x0E` | Macro Upload | Chunked; `[slot (1..=15), ...up to 25 bytes of 3-byte events]` |
| `0x0F` | Wake / Ping | `[0xFF]` (1 byte) |
| `0x20` | Status Query | Read-only (length `0`); reply decoded below |

### Status Reply (`0x20`, payload offsets excluding report ID)

| Payload Offset | Meaning |
| --- | --- |
| `1` | Echoed opcode (`0x20`) |
| `2` | Status (`0x00` = OK) |
| `7..11` | ASCII model signature — **`"M019"`** for Cosmic Byte Sentinel |
| `11` | Optional alphanumeric firmware tag byte |
| `14` | Sensor code (`0x25` = PixArt PMW3325, `0x70` = PAW3370, etc.) |
| `15` | `((active_stage + 1) << 4) \| (enabled_count & 0x0F)` |
| `16` | Polling interval (`1/2/4/8`, or `0xFF` when unavailable/sleeping) |
| `17` | Battery percent (`0..=100`) |
| `18` | Charge state (`0` = on battery, `1` = charging, `2` = full → report `100%`) |
| `20` | Link state (`1` = awake/linked, `0` = sleeping/idle) |

Sample live capture from `248A:5B2F`:

```text
0C 01 20 00 01 01 10 00 4D 30 31 39 25 01 00 25 12 FF 5C 00 FF 01 00 00 ...
```

Decodes to: `model="M019"`, `sensor=0x25 (PMW3325)`, `active_stage=0`, `enabled_count=2`, `battery=92%`, `charge_state=0`, `linked=true`.

## PMW3325 DPI Ladder

59 discrete entries (wire code is `index + 1`, range `1..=59`):

- `200` to `5,000` DPI in `100` DPI increments (indices `0..=48`, codes `1..=49`)
- `5500, 6000, 6400, 7000, 7500, 8000, 8500, 9000, 9500, 10000` (indices `49..=58`, codes `50..=59`)

## LED Lighting Modes (`0x08`)

Every lighting payload begins with `[mode, level]` where `level = ((brightness + 1) << 4) | (speed + 1)` (`brightness` `0..=3` → `1..=4`, `speed` `0..=2` → `1..=3`). Disassembly of `CosmicByteSentinel.exe` (`0x430B13..0x431484`) confirms exact `0x08` report framing (`pkt[5]=0x01`, `pkt[6]=len`), brightness in the high nibble (`0x9BA255`), speed in the low nibble (`0x9BA24B`), and `R, G, B` byte order unpacked from Win32 `COLORREF` (`0x00BBGGRR`).

| Mode ID | Name | Extra Payload | Total Data Len |
| --- | --- | --- | --- |
| `0` | Off / None | — | 2 |
| `1` | Colorful Streaming | `[direction (0\|1)]` | 3 |
| `2` | Breathing | `[count (1..=7), count × RGB]` | `3 + 3×count` |
| `3` | Steady | `[R, G, B]` | 5 |
| `4` | Neon | — | 2 |
| `5` | Tail | — | 2 |
| `6` | Colorful Steady | `7 × [R, G, B]` | 23 |
| `7` | Flicker | `2 × [R, G, B]` | 8 |
| `8` | Tailing | — | 2 |
| `9` | Wave | — | 2 |

## Button Mapping (`0x04`)

Sentinel-specific indices verified against `default0.psf` (note that Forward and Backward are reversed compared to Delux M800 Pro `M802`):

| Index | Physical Button | Default Action Code |
| --- | --- | --- |
| `0` | Left Button | `10 01 00` |
| `1` | Right Button | `10 02 00` |
| `2` | Middle Button | `10 04 00` |
| `3` | **Forward** | `10 10 00` |
| `4` | **Backward** | `10 08 00` |
| `5` | DPI Loop | `40 01 00` |

## Live Input Report Events (`Report ID 0x05`)

When the user presses the physical DPI or polling button on the mouse, the device emits an input report on the notification collection (`buf[0] == 0x05 && buf[1] == 0x06`):

- `buf[3]`: polling interval (`8` → 125 Hz, `4` → 250 Hz, `2` → 500 Hz, `1` → 1000 Hz)
- `buf[4]`: `active_stage + 1`
