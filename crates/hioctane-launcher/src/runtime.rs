//! The private runtime environment (`rea_launcher::runtime`, `rea_launcher::saves`).
//!
//! Hi-Octane's CD or game folder is read-only. DOSBox Staging mounts it as `D:`,
//! while `C:` is a private writable directory `<runtime>/c_drive/` holding
//! `HIOCTANE.CD/{SOUND,SAVE,SCRSHOTS,FLICS}`, generated `DIG.INI`/`MDI.INI`,
//! and `dosbox-staging.conf`. Every launcher-owned write is a whole-file swap
//! (`rea_launcher::fsx`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rea_launcher::runtime::{Policy, Stamp};
use rea_launcher::saves::{FirstRun, Mirror};
use rea_launcher::{fsx, paths};

use crate::edition::{self, Found, GAME_EXE_REL, SourceKind};
use crate::iso;
use crate::patch;
use crate::plan::Plan;

/// The runtime's record of what it brought over.
pub const MANIFEST: &str = ".hioctane-manifest";

/// What Hi-Octane does with its files if a folder is synced.
pub struct GamePolicy;

impl Policy for GamePolicy {
    /// Static read-only assets that may be hard-linked when synced.
    fn link(&self, rel: &str) -> bool {
        let upper = rel.to_ascii_uppercase();
        upper.starts_with("DATA/")
            || upper.starts_with("MAPS/")
            || upper.starts_with("OBJECTS/")
            || (upper.starts_with("SOUND/")
                && (upper.ends_with(".DAT") || upper.ends_with(".SBK") || upper.ends_with(".GUS")))
    }

    /// Files the game writes: saves, screenshots, flics.
    fn game_written(&self, rel: &str, _source: Stamp) -> bool {
        let upper = rel.to_ascii_uppercase();
        upper.starts_with("C_DRIVE/HIOCTANE.CD/SAVE/")
            || upper.starts_with("C_DRIVE/HIOCTANE.CD/SCRSHOTS/")
            || upper.starts_with("C_DRIVE/HIOCTANE.CD/FLICS/")
    }

    /// Files the launcher owns and regenerates on every launch.
    fn owned(&self, rel: &str, _source: Stamp) -> bool {
        let upper = rel.to_ascii_uppercase();
        upper == "DOSBOX-STAGING.CONF"
            || upper == "C_DRIVE/HIOCTANE.CD/HIOCTANE.EXE"
            || upper == "C_DRIVE/HIOCTANE.CD/SOUND/DIG.INI"
            || upper == "C_DRIVE/HIOCTANE.CD/SOUND/MDI.INI"
    }
}

/// Checks that `runtime` does not overlap `source`, creates the `C:\HIOCTANE.CD`
/// directory layout, and writes `dosbox-staging.conf`, `DIG.INI`, and `MDI.INI`.
pub fn prepare(source: &SourceKind, runtime: &Path, plan: &Plan) -> Result<(), String> {
    let check_base = match source {
        SourceKind::Folder(dir) => dir.as_path(),
        SourceKind::Iso(iso) => iso.parent().unwrap_or(iso.as_path()),
    };
    paths::check_separate(check_base, runtime)?;
    write_plan(runtime, plan)
        .map_err(|error| format!("Cannot prepare {}: {error}", runtime.display()))
}

fn write_plan(runtime: &Path, plan: &Plan) -> io::Result<()> {
    let cd_root = runtime.join("c_drive").join("HIOCTANE.CD");
    for sub in ["SOUND", "SAVE", "SCRSHOTS", "FLICS"] {
        fs::create_dir_all(cd_root.join(sub))?;
    }
    fsx::write_atomic(&runtime.join("dosbox-staging.conf"), &plan.dosbox_conf)?;
    fsx::write_atomic(&cd_root.join("SOUND").join("DIG.INI"), &plan.dig_ini)?;
    fsx::write_atomic(&cd_root.join("SOUND").join("MDI.INI"), &plan.mdi_ini)?;
    Ok(())
}

/// Places a patched copy of `HIOCTANE.EXE` in `<runtime>/c_drive/HIOCTANE.CD/HIOCTANE.EXE`
/// when `svga_patch` is true, verifying the exact build identity first.
pub fn prepare_executable(found: &Found, runtime: &Path, svga_patch: bool) -> Result<(), String> {
    if !svga_patch {
        return Ok(());
    }
    let mut bytes = match &found.source {
        SourceKind::Iso(iso_path) => iso::read_file(iso_path, GAME_EXE_REL).map_err(|error| {
            format!(
                "Cannot read {GAME_EXE_REL} from {}: {error}",
                iso_path.display()
            )
        })?,
        SourceKind::Folder(_) => fs::read(&found.exe)
            .map_err(|error| format!("Cannot read {}: {error}", found.exe.display()))?,
    };
    let identified =
        edition::identify(&bytes).map_err(|digest| edition::unknown_message(&digest))?;
    if identified != found.edition {
        return Err("Executable edition changed before patching.".to_owned());
    }
    patch::apply_svga_start(&mut bytes)
        .map_err(|error| format!("Cannot apply 640x480 SVGA patch: {error:?}"))?;
    let dest = runtime
        .join("c_drive")
        .join("HIOCTANE.CD")
        .join("HIOCTANE.EXE");
    fsx::write_atomic(&dest, &bytes)
        .map_err(|error| format!("Cannot write {}: {error}", dest.display()))?;
    Ok(())
}

/// Returns the runtime save folder (`<runtime>/c_drive/HIOCTANE.CD/SAVE`).
pub fn runtime_saves(runtime: &Path) -> PathBuf {
    runtime.join("c_drive").join("HIOCTANE.CD").join("SAVE")
}

/// Builds a [`Mirror`] between `<runtime>/c_drive/HIOCTANE.CD/SAVE` and
/// `saves_dir` using `<runtime>/.hioctane-saves.state`.
pub fn save_mirror<'a>(
    runtime_saves_dir: &'a Path,
    saves_dir: &'a Path,
    state_file: &'a Path,
) -> Mirror<'a> {
    Mirror::folder(
        runtime_saves_dir,
        saves_dir,
        state_file,
        FirstRun::NewerWins,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Settings;
    use crate::plan::plan;

    #[test]
    fn prepares_c_drive_and_writes_configs_without_touching_source() {
        let root = std::env::temp_dir().join(format!("hioctane-rt-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let game = root.join("Jogos d'Ação");
        let rt = root.join("runtime");
        fs::create_dir_all(&game).unwrap();
        let source = SourceKind::Folder(game.clone());
        let p = plan(&Settings::default(), Some((1920, 1080)), &source, &rt);

        prepare(&source, &rt, &p).unwrap();
        assert!(rt.join("dosbox-staging.conf").is_file());
        assert!(rt.join("c_drive/HIOCTANE.CD/SOUND/DIG.INI").is_file());
        assert!(rt.join("c_drive/HIOCTANE.CD/SOUND/MDI.INI").is_file());
        assert!(rt.join("c_drive/HIOCTANE.CD/SAVE").is_dir());

        // A runtime inside the game folder is refused.
        assert!(prepare(&source, &game.join("runtime"), &p).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn save_mirror_round_trips_player_saves() {
        let root = std::env::temp_dir().join(format!("hioctane-saves-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let rt_saves = root.join("rt_saves");
        let player_saves = root.join("saves");
        let state = root.join("saves.state");
        fs::create_dir_all(&rt_saves).unwrap();
        fs::create_dir_all(&player_saves).unwrap();

        fs::write(player_saves.join("CHAMP0.DAT"), b"player-save").unwrap();
        let mirror = save_mirror(&rt_saves, &player_saves, &state);
        let moved = mirror.before().unwrap();
        assert_eq!(moved.to_runtime, vec!["CHAMP0.DAT"]);
        assert_eq!(
            fs::read(rt_saves.join("CHAMP0.DAT")).unwrap(),
            b"player-save"
        );

        fs::write(rt_saves.join("CHAMP0.DAT"), b"updated-in-game").unwrap();
        let back = mirror.after().unwrap();
        assert_eq!(back, vec!["CHAMP0.DAT"]);
        assert_eq!(
            fs::read(player_saves.join("CHAMP0.DAT")).unwrap(),
            b"updated-in-game"
        );

        fs::remove_dir_all(&root).unwrap();
    }
}
