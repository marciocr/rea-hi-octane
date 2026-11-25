# Changelog

All notable changes to this project will be documented in this file.

## Unreleased

- Add `svga` (`--svga`) runtime binary patch to boot Hi-Octane directly in 640×480 VESA SVGA mode (`ScreenMode = 8`), enabled by default in `Recommended` (`xbr3d` + `fixed_30k`) and `SteamDeck`.
- Default `Recommended` and `SteamDeck` looks to `fixed_20k` (`20000` cycles) so game speed stays normal under `core = dynamic`.
- Use `call hioctane.bat` in `[autoexec]` so `dosbox-staging` closes automatically when exiting the game.
- Add `xbr3d`, `xbr3`, and `crt_arcade` shaders plus `fixed_80k` CPU cycles with `core = dynamic` for smooth 640×480 SVGA mode.
- Default `Recommended` and `SteamDeck` looks to `OPL3.MDI` (`music = opl3`) to avoid the 1995 `MPU401.MDI` title-screen freeze; update `dosbox-staging.conf` keys for DOSBox Staging 0.83.1 (`cpu_cycles` + `cpu_cycles_protected`, `window_size`, `shader`, `memsize = 16`).
- Initial Hi-Octane launcher built on `rea-launcher-sdk` `v0.12.7` with native Linux/Windows support via DOSBox Staging.
- Pure-Rust read-only ISO9660 reader (`EXEC/HIOCTANE.EXE` SHA-256 identification for the 1995 6-track MS-DOS CD edition).
- Automatic generation of `dosbox-staging.conf` and Miles Sound System `DIG.INI` / `MDI.INI`, plus `C:\HIOCTANE.CD\SAVE\` mirroring.
- Settings window (`rea-launcher-ui`), CLI flags, golden snapshots, and headless `egui_kittest` coverage.
