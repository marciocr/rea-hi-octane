<!--
  For agents: follows sdk/docs/playbooks/readme.md ("linux/README.md").
  Fill the TODOs, keep the headings, then run this file through the
  `humanizer` skill (wording only) and delete this comment.
-->

# Hi-Octane on Linux

The launcher is a Windows program (the same one as on Windows); on Linux
it runs through Wine or Proton. Three ways to play:

## The AppImage

```sh
chmod +x HioctaneLauncher-*-x86_64.AppImage
./HioctaneLauncher-*-x86_64.AppImage
```

It brings its own Wine, so nothing else needs to be installed. The
settings window opens: press **Browse…** and pick your game folder (your
Linux files are on drive `Z:`), choose a look and press **Play**. When
[gamescope](https://github.com/ValveSoftware/gamescope) is installed the
game runs in it; otherwise in a plain window. Its Wine prefix is
`~/.local/share/hioctane-launcher/prefix`.

## Steam (Proton)

1. Unzip the release, for example into `~/Games/hioctane-launcher`.
2. In Steam: **Games → Add a Non-Steam Game to My Library…** and pick
   `HioctaneLauncher.exe`.
3. **Properties → Compatibility**: force a Proton version.
4. Press **Play**, pick your game folder (under drive `Z:`), choose a look
   and press **Play**.

### Steam Deck

Follow the steps above in Desktop Mode, then play from Game Mode. The
window recommends the **Steam Deck** look and works with the controls.

<!-- TODO: say whether Game Mode has been verified. -->

## Your own Wine

`linux/hioctane-play` runs the launcher and the game in a private Wine prefix,
inside gamescope when it is installed. It needs `rea-play.sh` beside it
(the zip and the AppImage ship it) or in `../sdk/` (a repository checkout).

```sh
linux/hioctane-play             # the settings window, then the game
linux/hioctane-play --play      # the game with the saved settings, no window
linux/hioctane-play stop        # end the game
linux/hioctane-play status      # running or idle
```

Launcher options after `--play` apply to that run, for example
`linux/hioctane-play --play --look original`. When Wine and gamescope live in
a [distrobox](https://github.com/containers/distrobox), run it through the
container:

```sh
HIOCTANE_RUN="distrobox enter gaming --" linux/hioctane-play
```

## Environment

| Variable | Meaning |
|---|---|
| `HIOCTANE_PREFIX` | the Wine prefix (default `~/.local/share/hioctane-launcher/prefix`) |
| `HIOCTANE_LAUNCHER` | `HioctaneLauncher.exe` (default: beside the script, or one folder up) |
| `HIOCTANE_RUN` | a wrapper for wine and gamescope, e.g. `distrobox enter gaming --` |
| `HIOCTANE_GPU` | GPU environment instead of the detected one (empty: none) |

## Where things are

| What | Where |
|---|---|
| Settings (`launcher.cfg`) and log (`launcher.log`) | in the prefix, `drive_c/users/<you>/AppData/Local/HioctaneLauncher/` |
| The launcher's copy of the game | `…/AppData/Local/HioctaneLauncher/runtime` |
| Your saves | TODO |
| `hioctane-play`'s logs and lock | `~/.config/hioctane-launcher` |

## Troubleshooting

<!-- TODO: Linux-only problems found in testing, as bold symptom + fix. -->

- **Anything else:** run `HioctaneLauncher.exe --check` through the AppImage or
  `hioctane-play`, and look at `launcher.log` (see the table above).
