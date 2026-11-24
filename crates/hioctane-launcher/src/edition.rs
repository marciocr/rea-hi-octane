//! Which builds of HIOCTANE.EXE this launcher knows, by SHA-256
//! (`rea_launcher::identify`).
//!
//! Every edition the owner has (retail, regional, extended, patched) gets
//! a row in [`EDITIONS`], from the hashes taken in Phase 2. Any other build
//! is refused with its digest and the link to the "unknown edition" issue
//! template, so players can report it (docs/STANDARDS.md, "Every edition").
//!
//! Supports both an extracted game folder (containing `EXEC/HIOCTANE.EXE`
//! or `HIOCTANE.EXE`) and a read-only `.iso` CD image.

use std::path::{Path, PathBuf};

use rea_launcher::identify::{self, Known};
use rea_launcher::paths;

use crate::iso;

/// The game's executable, as shipped (found in any letter case).
pub const GAME_EXE: &str = "HIOCTANE.EXE";

/// Relative path to the executable inside the CD / extracted folder.
pub const GAME_EXE_REL: &str = "EXEC/HIOCTANE.EXE";

/// Where players report a build the launcher does not know.
pub const UNKNOWN_EDITION_ISSUE: &str =
    "https://github.com/akitaonrails/rea-hi-octane/issues/new?template=unknown-edition.yml";

/// What the launcher knows about one build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edition {
    /// For the log and the window: e.g. "PC MS-DOS (6-track CD, 1995)".
    pub name: &'static str,
}

/// Every known build of [`GAME_EXE`].
pub static EDITIONS: &[Known<Edition>] = &[Known::new(
    "c046d0020441493160c1790c147acd4fd25c07fe0bad2bb4ecf2847a965e5d9c",
    Edition {
        name: "PC MS-DOS (6-track CD, 1995)",
    },
)];

/// The build of these exe bytes, or their digest when it is unknown.
pub fn identify(bytes: &[u8]) -> Result<&'static Edition, [u8; 32]> {
    identify::identify(bytes, EDITIONS)
}

/// The message for a build that is not in [`EDITIONS`]: what happened, the
/// SHA-256 and where to report it.
pub fn unknown_message(digest: &[u8; 32]) -> String {
    format!(
        "This {GAME_EXE} is not a build this launcher knows, so it was left alone.\n\n\
         SHA-256: {}\n\n\
         Please report it, with that SHA-256 and where your copy of the game came \
         from, so it can be supported:\n{UNKNOWN_EDITION_ISSUE}",
        identify::hex(digest)
    )
}

/// How the player's read-only game copy is supplied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceKind {
    /// Extracted game directory.
    Folder(PathBuf),
    /// Read-only `.iso` CD image.
    Iso(PathBuf),
}

/// The game's executable in a folder or ISO, and its known build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Path to `HIOCTANE.EXE` on disk, or `<iso>#EXEC/HIOCTANE.EXE`.
    pub exe: PathBuf,
    pub source: SourceKind,
    pub edition: &'static Edition,
}

/// Looks for [`GAME_EXE`] in `path` (either a game folder or a `.iso` image)
/// and identifies it. The error is a message for the player: no such path,
/// no exe, or an unknown build ([`unknown_message`]).
pub fn find(path: &Path) -> Result<Found, String> {
    if path.is_file() {
        let is_iso = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("iso"));
        if !is_iso {
            return Err(format!(
                "{} is a file, not a game folder or .iso image.",
                path.display()
            ));
        }
        let bytes = iso::read_file(path, GAME_EXE_REL).map_err(|error| {
            format!(
                "Cannot read {GAME_EXE_REL} from {}: {error}",
                path.display()
            )
        })?;
        return match identify(&bytes) {
            Ok(edition) => Ok(Found {
                exe: path.join(GAME_EXE_REL),
                source: SourceKind::Iso(path.to_path_buf()),
                edition,
            }),
            Err(digest) => Err(unknown_message(&digest)),
        };
    }

    if !path.is_dir() {
        return Err(format!(
            "There is no game folder or .iso image at {}.",
            path.display()
        ));
    }

    let exe = find_exe_in_folder(path).ok_or_else(|| {
        format!(
            "There is no {GAME_EXE_REL} or {GAME_EXE} in {}.",
            path.display()
        )
    })?;
    let digest = identify::sha256_file(&exe)
        .map_err(|error| format!("Cannot read {}: {error}", exe.display()))?;
    match identify::identify_digest(digest, EDITIONS) {
        Ok(edition) => Ok(Found {
            exe,
            source: SourceKind::Folder(path.to_path_buf()),
            edition,
        }),
        Err(digest) => Err(unknown_message(&digest)),
    }
}

fn find_exe_in_folder(dir: &Path) -> Option<PathBuf> {
    if let Some(exec_dir) = paths::find_ignoring_case(dir, "EXEC").filter(|p| p.is_dir())
        && let Some(exe) = paths::find_ignoring_case(&exec_dir, GAME_EXE).filter(|p| p.is_file())
    {
        return Some(exe);
    }
    paths::find_ignoring_case(dir, GAME_EXE).filter(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn every_known_build_has_its_own_digest() {
        for (i, known) in EDITIONS.iter().enumerate() {
            assert!(!known.value.name.is_empty());
            assert!(
                EDITIONS[i + 1..].iter().all(|k| k.sha256 != known.sha256),
                "{} is listed twice",
                known.value.name
            );
            assert_eq!(
                identify::identify_digest(known.sha256, EDITIONS),
                Ok(&known.value)
            );
        }
    }

    #[test]
    fn an_unknown_build_is_refused_with_its_digest_and_the_issue_link() {
        let digest = identify::sha256(b"not the game");
        assert_eq!(identify(b"not the game"), Err(digest));
        let message = unknown_message(&digest);
        assert!(message.contains(&identify::hex(&digest)), "{message}");
        assert!(message.contains(UNKNOWN_EDITION_ISSUE), "{message}");
        assert!(UNKNOWN_EDITION_ISSUE.starts_with("https://github.com/"));
    }

    #[test]
    fn unknown_synthetic_iso_is_refused_with_digest() {
        let root = std::env::temp_dir().join(format!("hioctane-iso-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let iso_path = root.join("test.iso");
        let payload = b"synthetic-unknown-exe";
        fs::write(&iso_path, crate::iso::tests::synthetic_iso(payload)).unwrap();

        let err = find(&iso_path).unwrap_err();
        let expected_hex = identify::hex(&identify::sha256(payload));
        assert!(err.contains(&expected_hex), "{err}");
        assert!(err.contains(UNKNOWN_EDITION_ISSUE), "{err}");

        fs::remove_dir_all(&root).unwrap();
    }
}
