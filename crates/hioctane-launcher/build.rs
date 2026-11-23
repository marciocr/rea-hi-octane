//! The Windows executable's version information, icon and manifest
//! (rea-launcher-build): a named, versioned program with the launcher's
//! icon, instead of an anonymous one that antivirus heuristics distrust.
fn main() {
    rea_launcher_build::Resources::new(
        "HioctaneLauncher",
        "Launcher for Hi-Octane on modern systems",
    )
    .company("Marcio Carneiro")
    .file_name("HioctaneLauncher.exe")
    .icon("../../packaging/appimage/hioctane-launcher.png")
    .embed()
    .unwrap();
}
