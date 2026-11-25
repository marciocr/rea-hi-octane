# Hi-Octane Launcher

Play **your own copy** of Hi-Octane (1995) on Windows 10/11, the Steam Deck
and Linux via DOSBox Staging. Point the launcher at your `.iso` image or
extracted game folder and press **Play**: audio, CPU speed, 4:3 aspect ratio
and saves are configured for you without modifying your original copy.

This project contains no game files: you need your own copy of the game.

> **Work in progress.** Build, CLI, ISO9660 detection, golden snapshots and
> headless UI tests are verified on Linux; live `dosbox-staging` gameplay
> and Windows cross-builds are pending
> ([docs/RUNTIME_NOTES.md](docs/RUNTIME_NOTES.md)). Reports are welcome at
> <https://github.com/akitaonrails/rea-hi-octane/issues>.

## Problems this launcher solves

| Problem | What the launcher does |
| --- | --- |
| Patching or writing into the game folder risks the copy you own. | Your `.iso` or game folder is only read; DOSBox Staging writes only to a private `C:\HIOCTANE.CD` folder. |
| Hi-Octane runs far too fast on modern CPUs. | Sets fixed CPU cycles (`15000`, `30000`, or `50000`) in `dosbox-staging.conf`. |
| Manual `SETSOUND.EXE` setup is required for sound and music. | Generates Miles Sound System `DIG.INI` (Sound Blaster 16) and `MDI.INI` (General MIDI FluidSynth or OPL3) automatically. |
| 4:3 DOS resolutions stretch on widescreen displays. | Enables `aspect = true` and offers `crt-auto` or `sharp` shaders in DOSBox Staging. |
| Save files live inside the emulator's `C:` drive. | Mirrors `C:\HIOCTANE.CD\SAVE\` to a dedicated saves folder outside the runtime. |

## Screenshots

Screenshots of the settings window will be added once captured in a live
desktop session (`docs/RUNTIME_NOTES.md`).

## What you need

Your own PC MS-DOS copy of **Hi-Octane**: either the `.iso` disc image or
an extracted folder containing `EXEC/HIOCTANE.EXE`. Also have
[DOSBox Staging](https://www.dosbox-staging.org/) installed (on `PATH`, or
set via `--dosbox`).

The launcher knows each supported `HIOCTANE.EXE` by its fingerprint
(SHA-256). Another version is refused with its code and a link to the
[unknown version](https://github.com/akitaonrails/rea-hi-octane/issues/new?template=unknown-edition.yml)
form, so it can be added. Report the code, never the game's files.

## Download and install

Download from the
[latest release](https://github.com/akitaonrails/rea-hi-octane/releases/latest):

- **Windows, Steam Deck and Proton:** `HioctaneLauncher-<version>.zip`
- **Linux:** `HioctaneLauncher-<version>-x86_64.AppImage`

### Windows

1. Unzip `HioctaneLauncher-<version>.zip` anywhere outside the game folder.
2. Run `HioctaneLauncher.exe` and follow [First run](#first-run). The launcher
   isn't signed, so Windows may say "Windows protected your PC" the first
   time: choose *More info*, then *Run anyway*.

### Steam Deck

1. In Desktop Mode, unzip the release or use the Linux binary, then in Steam
   choose *Games → Add a Non-Steam Game to My Library…*.
2. In Game Mode, start it: the window works with the controls and
   recommends the **Steam Deck** look.

### Linux: AppImage

```sh
chmod +x HioctaneLauncher-*-x86_64.AppImage
./HioctaneLauncher-*-x86_64.AppImage
```

### Linux: Steam (Proton)

Add `HioctaneLauncher.exe` as a non-Steam game if running the Windows build
under Proton, or add the native Linux binary directly.

### Linux: your own Wine

Run `linux/hioctane-play` from the unzipped release if using the Windows
build under Wine:

```sh
linux/hioctane-play            # the settings window, then the game
linux/hioctane-play --play     # the game with the saved settings, no window
linux/hioctane-play stop       # end the game
linux/hioctane-play status     # running or idle
```

Options and more: [linux/README.md](linux/README.md).

## First run

1. In the window's **Play** tab, enter or pick the path to your Hi-Octane
   folder or `.iso` image.
2. Pick a look: **Recommended** suits most screens.
3. Press **Play** (or Enter, or Start on a gamepad).

## The settings window

The **Play** tab lets you choose your game folder or `.iso` and pick one of
three looks (**Original**, **Recommended**, **Steam Deck**). The
**Picture** tab lets you adjust resolution, shader, 4:3 aspect ratio, CPU
cycles, music driver, VSync and controller emulation individually.

| Look | What it sets | When to pick it |
| --- | --- | --- |
| **Original** | Original size, unfiltered, 4:3 aspect, 15k cycles, OPL3 FM, VSync off, controller on | To play it as in its day |
| **Recommended** | Screen size (or 1920×1080), 640×480 SVGA, xBR 3D shader, 4:3 aspect, 75k cycles, OPL3 FM, VSync on, controller on | Most screens (picked on the first run) |
| **Steam Deck** | 1280×800, 640×480 SVGA, Sharp shader, 4:3 aspect, 75k cycles, OPL3 FM, VSync on, controller on | The Steam Deck (picked on a Deck) |
| **Custom** | Any change in the Picture tab | |

The window works with a gamepad (d-pad moves, A changes the focused
setting, LB/RB switch tabs, Start plays) and with the keyboard alone (Tab
moves, arrows pick, Ctrl+Tab switches tabs, Enter plays).

## Options

Every option has the same name in the window, in `launcher.cfg` (with
underscores) and on the command line (with hyphens); `HioctaneLauncher
--help` lists them.

| `launcher.cfg` / flag | In the window | Values | Unset | What it changes |
| --- | --- | --- | --- | --- |
| `game` / `--game` | Play: Game folder or ISO | a folder or `.iso` | asked on the first run | The folder or `.iso` with `HIOCTANE.EXE`; only read. Remembered. |
| `look` / `--look` | Play: Look | `original`, `recommended`, `steam_deck` | the recommended look | Sets picture, speed and audio options at once; options set after it win. |
| `resolution` / `--resolution` | Picture: Resolution | `WIDTHxHEIGHT`, `original` | default | DOSBox Staging window/display size. |
| `shader` / `--shader` | Picture: Shader | `xbr3d`, `xbr3`, `crt`, `crt_arcade`, `sharp`, `none` | `crt` | Scaling shader in DOSBox Staging (`xbr3d` / `xbr3` smooth 3D/2D edges, `crt` / `crt_arcade` emulate CRT scanlines). |
| `aspect` / `--aspect` | Picture: Keep 4:3 aspect | `on`, `off` | `on` | Keeps 4:3 proportions with side bars. |
| `cycles` / `--cycles` | Picture: CPU speed | `fixed_75k`, `fixed_20k`, `fixed_30k`, `fixed_50k`, `fixed_80k`, `fixed_15k` | `fixed_75k` | Fixed CPU cycles (`fixed_75k` for 640×480 SVGA, `fixed_20k` for 320×200 VGA). |
| `music` / `--music` | Picture: Music | `midi`, `opl3`, `off` | `opl3` | Music driver in `MDI.INI` and DOSBox MIDI device (`opl3` avoids the 1995 `MPU401.MDI` title-screen freeze). |
| `vsync` / `--vsync` | Picture: VSync | `on`, `off` | `on` | Waits for screen refresh. |
| `controller` / `--controller` | Picture: Controller | `on`, `off` | `on` | Enables DOS joystick emulation in DOSBox Staging. |
| `svga` / `--svga` | Picture: Start in 640x480 SVGA | `on`, `off` | `on` | Boots directly in 640×480 SVGA mode instead of 320×200 VGA (patches the private runtime copy only). |
| `runtime` / `--runtime` | — (file and flag only) | a folder | `runtime` beside `launcher.log` | Where the launcher keeps `C:\HIOCTANE.CD` and `dosbox-staging.conf`. |
| `dosbox` / `--dosbox` | — (file and flag only) | a path | `dosbox-staging` on `PATH` | Path to the `dosbox-staging` executable. |

The launcher's own switches:

- `--no-window`: play with the saved settings, no window.
- `--check`: check the game folder or `.iso` without playing (exit 0 ready, 1 not).
- `--settings`: only the settings window (exit 0 Play pressed, 3 closed without Play, 4 no window possible).
- `--linux`: started by `hioctane-play` or the AppImage.
- `--help`: every option and its values.

A bad flag or value exits with 2 and a message naming what it takes.

## Where things live

| What | Windows | Linux |
| --- | --- | --- |
| Settings (`launcher.cfg`) and log (`launcher.log`) | `%LOCALAPPDATA%\HioctaneLauncher\` | `~/.local/share/hioctane-launcher/` |
| Private `C:\HIOCTANE.CD` runtime | `%LOCALAPPDATA%\HioctaneLauncher\runtime` | `~/.local/share/hioctane-launcher/runtime` |
| Your saves | `%LOCALAPPDATA%\HioctaneLauncher\saves` | `~/.local/share/hioctane-launcher/saves` |

A `launcher.cfg` next to `HioctaneLauncher` is used instead (a portable
install).

## Troubleshooting

- **"This HIOCTANE.EXE is not a build this launcher knows"**: open the
  [unknown version](https://github.com/akitaonrails/rea-hi-octane/issues/new?template=unknown-edition.yml)
  form with the SHA-256 code shown and where your copy comes from.
- **"Cannot start dosbox-staging"**: install
  [DOSBox Staging](https://www.dosbox-staging.org/) or pass `--dosbox /path/to/dosbox-staging`.
- **Anything else:** run `HioctaneLauncher --check`, then open a
  [bug report](https://github.com/akitaonrails/rea-hi-octane/issues/new?template=bug-report.yml)
  with `launcher.log` attached (remove personal paths). Never attach game
  files.

## Known limitations

- Not yet verified in a live `dosbox-staging` session, on native Windows,
  or on Steam Deck; see [docs/RUNTIME_NOTES.md](docs/RUNTIME_NOTES.md).

## Uninstall

1. **Back up your saves first** (`%LOCALAPPDATA%\HioctaneLauncher\saves` on
   Windows or `~/.local/share/hioctane-launcher/saves` on Linux).
2. Delete the launcher binary/folder (or AppImage).
3. Delete `%LOCALAPPDATA%\HioctaneLauncher` (Windows) or
   `~/.local/share/hioctane-launcher` (Linux).

Your original `.iso` or game folder was never changed.

## For developers

```sh
cargo fmt --all --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets -- -D warnings
for t in linux/tests/*.sh packaging/tests/*.sh; do sh "$t"; done
sdk/scripts/launcher-check
```

Rules for contributors and coding agents: [AGENTS.md](AGENTS.md).
Community research: [docs/RESEARCH.md](docs/RESEARCH.md); runtime checks:
[docs/RUNTIME_NOTES.md](docs/RUNTIME_NOTES.md).

## Built on rea-launcher-sdk

Shared launcher core, `launcher.cfg` option table, settings window widgets,
packaging and CI come from
[rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk), pinned
by tag in `Cargo.toml` and vendored in `sdk/`.

## Contributing

- **About Hi-Octane** (versions, DOSBox settings, this README): issues and
  pull requests here.
- **Shared code** (`sdk/` or `rea_launcher*` crates): issues and pull
  requests at [rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk/issues).
- Never attach game files (executables, ISOs, saves, data) to an issue.

## Credits

- [DOSBox Staging](https://www.dosbox-staging.org/) (GPL-2.0-or-later) for
  MS-DOS emulation, shaders, and FluidSynth MIDI.
- The Barlow fonts by Jeremy Tribby (SIL Open Font License).
- [rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk).

Full list with licences: [THIRD_PARTY.md](THIRD_PARTY.md).

## Legal

Hi-Octane is © 1995 Bullfrog Productions / Electronic Arts. This project is
not affiliated with or endorsed by them, contains no game files, and only
runs a copy you own.
Our code is MIT OR Apache-2.0 ([LICENSE-MIT](LICENSE-MIT),
[LICENSE-APACHE](LICENSE-APACHE)); bundled components keep their own
licences ([THIRD_PARTY.md](THIRD_PARTY.md)).
