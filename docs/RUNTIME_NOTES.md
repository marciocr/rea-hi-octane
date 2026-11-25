# Runtime notes: Hi-Octane

What was verified in the real game, how, and what was not.

## Verification matrix

Status: ✅ verified · ⚠️ partly (see notes) · ❌ fails · — not yet checked.

### Editions

| Edition (SHA-256 prefix) | `--check` | Starts | Plays a session | Notes |
|---|---|---|---|---|
| PC MS-DOS 6-track CD (`c046d002`) | ✅ | — | — | `--check --game "...iso"` verified read-only; `dosbox-staging` not installed in dev environment |
| unknown file | ✅ (refused with SHA-256 and issue link) | — | — | Verified in `cli` and `edition` tests |

### Options and looks

| Option / look | Window → `launcher.cfg` → game file | Effect seen in game | Notes |
|---|---|---|---|
| Look: Original | ✅ | — | `dosbox-staging.conf` + `DIG.INI` + `MDI.INI` snapshot-tested |
| Look: Recommended | ✅ | — | `dosbox-staging.conf` + `DIG.INI` + `MDI.INI` snapshot-tested |
| Look: Steam Deck | ✅ | — | `dosbox-staging.conf` + `DIG.INI` + `MDI.INI` snapshot-tested |
| `resolution` | ✅ | — | Snapshot & unit tested |
| `shader` | ✅ | — | Snapshot & unit tested |
| `aspect` | ✅ | — | `egui_kittest` & unit tested |
| `cycles` | ✅ | — | Snapshot & unit tested |
| `music` | ✅ | — | Snapshot & unit tested |
| `vsync` | ✅ | — | `egui_kittest` & unit tested |
| `controller` | ✅ | — | Snapshot & unit tested |

### Platforms

| Platform | Status | Notes |
|---|---|---|
| Linux (native host) | ⚠️ | CLI, UI (`egui_kittest`), ISO9660 check, and tests verified; live `dosbox-staging` launch pending |
| Windows 11 / 10 | — | Cross-compile (`x86_64-pc-windows-gnu`) and `wine-test` pending (`mingw-w64-gcc` not installed) |
| Steam Deck, Game Mode | — | Pending |
| Multi-monitor / HiDPI / Ultrawide | — | Pending |

### Quitting and leftovers

| Quit path | Status | Leftover processes | Notes |
|---|---|---|---|
| Quit from the game's menu | — | — | `-exit` in `[autoexec]` exits DOSBox Staging when `hioctane.bat` returns |
| Window close button / Alt+F4 | — | — | Launcher spawns `dosbox-staging` via `rea_launcher_native::child::spawn_tied` |
| `hioctane-play stop` (SIGTERM) | — | — | Shell helper tests pass with fake processes |
| Ctrl+C on `hioctane-play` (SIGINT) | — | — | Shell helper tests pass with fake processes |
| Steam "Stop" | — | — | Pending |
| gamescope closed | — | — | Pending |
| Second launcher start while the game runs | — | — | Single-instance lock (`rea_launcher::instance::single` / `rea_launcher_win32::instance::single`) |

### Robustness

| Check | Status | Notes |
|---|---|---|
| Hostile paths (spaces, apostrophes, accents) for install, game and runtime | ✅ | Covered in `plan::tests`, `runtime::tests`, `tests/cli.rs`, `tests/edition.rs` |
| `launcher.cfg` saved in a Windows code page | ✅ | Handled by `rea_launcher::cfg` |
| Upgrade from an earlier release's files | — (no earlier release) | |
| Gamepad-only use of the window | — | `Joysticks` / `xinput` wired; hardware check pending |

## Log

- **2026-11-23**: Verified `--check` against `Hi-Octane (1995)(Electronic Arts)[!].iso` (read-only), all 44 unit/CLI/edition/egui_kittest/snapshot tests on Linux (`x86_64-unknown-linux-gnu`), and `sdk/scripts/launcher-check`.
- **2026-11-25 (3)**: Lowered default `Recommended` / `SteamDeck` cycles to `fixed_20k` (`20000`) after live testing showed `80000` cycles with `core = dynamic` ran the game too fast.
- **2026-11-25 (4)**: Added runtime `HIOCTANE.EXE` byte patch (`svga = on`, default in `Recommended` and `SteamDeck`) to boot directly in VESA 640×480 SVGA mode (`0x101`) with `xbr3d`. Verified `DISPLAY: VESA 640x480 256-colour graphics mode 101h` in headless `dosbox-staging 0.83.1`, and live gameplay confirmed `fixed_75k` (`75000` cycles) gives the best balance for 640×480 SVGA.
