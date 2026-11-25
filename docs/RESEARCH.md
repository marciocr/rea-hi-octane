# Research: Hi-Octane

What the community already solved, found before writing any fix
(rea-launcher-sdk `docs/STANDARDS.md`, "Research before building"), and
what the game's own files showed (read in place from the ISO). Keep
observations, inferences and decisions apart.

## Where we looked

- [x] PCGamingWiki / DOSBox Staging compatibility notes (speed, aspect ratio, controllers)
- [x] GitHub: "Hi-Octane" (`jopadan/hioctane`, `woalexan/hi-octane202x`, `movAX13h/HiOctaneTools`)
- [x] VOGONS (audio configuration with Miles Sound System `SETSOUND.EXE`, multiplayer/patch discussions)
- [x] `akitaonrails/rea-screamer-trilogy` (DOSBox Staging pattern in the REA launcher family)

## Community projects

| Project | What it fixes | Licence | Maintained | Game version it needs | Decision |
|---|---|---|---|---|---|
| [DOSBox Staging](https://www.dosbox-staging.org/) | Accurate MS-DOS emulation, fixed CPU cycles, FluidSynth MIDI, OPL3, 4:3 aspect correction, CRT/sharp shaders, modern gamepads | GPL-2.0-or-later | yes | Any MS-DOS PC build | Configure: generate `dosbox-staging.conf` and launch via `rea_launcher_native::child::spawn_tied` |
| [jopadan/hioctane](https://github.com/jopadan/hioctane) | Open-source C++ engine reimplementation | Open source | partial | Original data files | Not used: launcher targets the original DOS binary |
| [woalexan/hi-octane202x](https://github.com/woalexan/hi-octane202x) | Modern source-port experiment | Open source | partial | Original data files | Not used: launcher targets the original DOS binary |
| [movAX13h/HiOctaneTools](https://github.com/movAX13h/HiOctaneTools) | Level/asset inspection and modding tools | Open source | no | Original data files | Not used: modding tool, not a runtime fix |
| 640×480 SVGA startup patch | Boots directly in 640×480 VESA SVGA (`ScreenMode = 8`) instead of 320×200 VGA | MIT OR Apache-2.0 | yes | 1995 6-track CD (`c046d002...`) | Our own (draft C1) |

## Owner decisions

| Date | Decision | Why |
|---|---|---|
| 2026-11-23 | Native Linux + Windows DOSBox Staging launcher | Game is 32-bit DOS/4GW (`LE` executable), not a Win32 PE binary; runs natively via `dosbox-staging` without Wine |

## Editions

| Build | Source | HIOCTANE.EXE SHA-256 | Size | Notes |
|---|---|---|---|---|
| PC MS-DOS (6-track CD, 1995) | `Hi-Octane (1995)(Electronic Arts)[!].iso` | `c046d0020441493160c1790c147acd4fd25c07fe0bad2bb4ecf2847a965e5d9c` | 32-bit LE (DOS/4GW) | `MAPS/LEVEL0-1.DAT`..`LEVEL0-6.DAT` |

Additional file digests observed in `Hi-Octane (1995)(Electronic Arts)[!].iso` (read-only):
- `EXEC/INTRO.EXE`: `dd532ef36572f6ecc0fee204d4f512a1a8498d90735cc657555c52a0e024f998`
- `DOS4GW.EXE`: `b8265123ac8a189637448618409ef3ecd2e9f3e1a47062c685a02240f688dec1`
- `SETSOUND.EXE`: `c0fb26dd02e5489268fbc051540c953cc16f29b4f4e42deeab05eb1eaf0e773f`
- `HIOCTANE.BAT`: `ce9f88571ef8539506731f61279d16f0faa91e6a408cb58e8bea90196bf0af61` (`@exec\hioctane.exe %1 %2 %3 %4`)

## The game's files (static analysis)

- **Executable format:** MS-DOS 32-bit Linear Executable (`LE`) for DOS/4GW (`EXEC/HIOCTANE.EXE`).
- **Renderer:** Software 256-colour VGA (`320x200`) and VESA SVGA (`640x480`).
- **Input:** Keyboard and DOS analog joystick (`JOYSTICK` calibration/reinit strings in `HIOCTANE.EXE`).
- **Audio:** Miles Sound System (`AIL3`) reading `C:\HIOCTANE.CD\SOUND\DIG.INI` and `C:\HIOCTANE.CD\SOUND\MDI.INI` (`SB16.DIG`, `MPU401.MDI`, `OPL3.MDI`, etc.).
- **DRM, disc checks:** Expects CD-ROM drive (`D:\`) with `HIOCTANE.BAT` and `DATA/`, `MAPS/`, `OBJECTS/`, `SOUND/`.
- **Files it writes:** `C:\HIOCTANE.CD\SAVE\`, `C:\HIOCTANE.CD\SCRSHOTS\`, `C:\HIOCTANE.CD\FLICS\`, and `C:\HIOCTANE.CD\SOUND\{DIG,MDI}.INI`.
- **Intro videos:** `DATA/INTRO.DAT` played via `EXEC/INTRO.EXE` (`-s` switch).

## Old-game trouble spots

| Spot | Applies? | Finding | Fixed by |
|---|---|---|---|
| Timers and frame pacing on fast CPUs | yes | Magic Carpet-derived engine runs uncapped on fast CPUs | `cpu_cycles` and `cpu_cycles_protected` (`15000` / `30000` / `50000`) in `dosbox-staging.conf` |
| Multi-core affinity | no | Single-threaded DOS/4GW under DOSBox Staging | N/A |
| DirectSound3D / EAX audio | no | Uses Miles Sound System (`AIL3`) in DOS; unpatched 1995 `MPU401.MDI` (1896 bytes) freezes on the title screen | Default to `OPL3.MDI` (`music = opl3`, `mididevice = none`); keep `midi` as opt-in |
| CD audio | no | Digital SFX (`SOUND.DAT`) and MIDI (`MUSIC.DAT`) | Generated `DIG.INI` / `MDI.INI` |
| Intro-video codecs | no | DOS `INTRO.EXE` + `INTRO.DAT` | Handled by DOSBox Staging |
| Resolution and aspect tables | yes | 320×200 and 640×480 are 4:3 | `aspect = true` and `glshader` (`crt-auto` / `sharp` / `none`) |
| Focus loss | — | Needs real-game check under `dosbox-staging` | Pending |

## The problems the launcher will solve

1. Read-only support for both `.iso` CD images (via pure-Rust ISO9660 reader) and extracted game folders.
2. Exact edition identification by SHA-256 of `EXEC/HIOCTANE.EXE`.
3. Private `C:\HIOCTANE.CD` runtime folder with atomic config generation (`dosbox-staging.conf`, `DIG.INI`, `MDI.INI`) and save mirroring (`rea_launcher::saves`).
4. Fixed CPU cycles presets (`15k`, `30k`, `50k`) to prevent speedups on modern CPUs.
5. Pre-configured Miles Sound System audio (Sound Blaster 16 + General MIDI FluidSynth or OPL3) without running `SETSOUND.EXE`.
6. 4:3 aspect ratio correction, CRT/Sharp shaders, and gamepad support via `dosbox-staging`.
7. Native Linux and Windows settings window (`rea-launcher-ui`) and CLI parity (`--game`, `--look`, `--check`, `--settings`, `--no-window`).
