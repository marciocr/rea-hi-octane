# Changelog

All notable changes to this project will be documented in this file.

## Unreleased

- Initial Hi-Octane launcher built on `rea-launcher-sdk` `v0.12.7` with native Linux/Windows support via DOSBox Staging.
- Pure-Rust read-only ISO9660 reader (`EXEC/HIOCTANE.EXE` SHA-256 identification for the 1995 6-track MS-DOS CD edition).
- Automatic generation of `dosbox-staging.conf` and Miles Sound System `DIG.INI` / `MDI.INI`, plus `C:\HIOCTANE.CD\SAVE\` mirroring.
- Settings window (`rea-launcher-ui`), CLI flags, golden snapshots, and headless `egui_kittest` coverage.
