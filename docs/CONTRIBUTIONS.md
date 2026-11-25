# Contributions back

Fixes found while building this launcher that the community lacks, drafted
for PCGamingWiki, upstream projects, ProtonDB or the WineHQ AppDB
(`sdk/docs/playbooks/contribute-back.md`). These are public posts under the
owner's name: agents only draft them here; the owner reviews and posts.

| Id | Finding | Target (page or project) | Evidence | Status |
|---|---|---|---|---|
| C1 | Boot directly in 640×480 VESA SVGA mode (`0x101`) | PCGamingWiki: Hi-Octane | Tested in `dosbox-staging 0.83.1` (`DISPLAY: VESA 640x480 256-colour graphics mode 101h`); verified exact offsets in `EXEC/HIOCTANE.EXE` | draft |

## Drafts

### C1 — Start Hi-Octane (1995, MS-DOS) directly in 640×480 SVGA mode

Applies to `EXEC/HIOCTANE.EXE` (1995 6-track MS-DOS CD edition, SHA-256 `c046d0020441493160c1790c147acd4fd25c07fe0bad2bb4ecf2847a965e5d9c`).

Hi-Octane does not persist the 640×480 SVGA video mode in `CONFIG.DAT` and always initializes `ScreenMode = 1` (`320×200` VGA) at startup. To boot directly into `ScreenMode = 8` (`640×480` VESA `0x101`), change the two startup assignments in `EXEC/HIOCTANE.EXE`:

| File offset | Original bytes | Patched bytes | Effect |
|---|---|---|---|
| `0x35485` | `ba 01 00 00 00` | `ba 08 00 00 00` | `mov edx, 8` (initial global `ScreenMode`) |
| `0x354a4` | `66 c7 84 02 10 27 02 00 01 00` | `66 c7 84 02 10 27 02 00 08 00` | `mov word ptr [...], 8` (initial player `ScreenMode`) |

Source: [rea-hi-octane](https://github.com/akitaonrails/rea-hi-octane).
