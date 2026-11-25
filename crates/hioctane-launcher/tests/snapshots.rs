//! Golden snapshots (docs/STANDARDS.md, "Golden snapshots"): everything the
//! launcher produces, compared with the files in `tests/snapshots/`, so an
//! SDK bump or a refactor can't change it silently. A diff is reviewed like
//! code: it must match an intended change or an SDK Migration item.
//!
//! `REA_UPDATE_SNAPSHOTS=1 cargo test --test snapshots` rewrites them; the
//! SDK helper stores this crate's version as `<version>`, so a release bump
//! never breaks them.

use std::path::{Path, PathBuf};

use hioctane_launcher::config::{self, Cycles, Look, Music, Settings, Shader};
use hioctane_launcher::edition::SourceKind;
use hioctane_launcher::plan;

fn masked(text: &str) -> String {
    text.replace("HioctaneLauncher.exe", "<launcher>")
        .replace("HioctaneLauncher", "<launcher>")
        .replace("linux/hioctane-play", "linux/<id>-play")
        .replace("Hi-Octane", "<game>")
}

fn body(text: &str) -> &str {
    text.split_once("\n\n").map_or(text, |(_, rest)| rest)
}

#[test]
fn help() {
    rea_launcher::snapshot!("help.txt", masked(&config::usage()));
}

#[test]
fn the_launcher_cfg_template() {
    rea_launcher::snapshot!("launcher.cfg.txt", body(&config::template()));
}

#[test]
fn the_first_run_saves_the_recommended_look() {
    let text = config::first_run_text(Some((2560, 1440)));
    rea_launcher::snapshot!("first-run-2560x1440.cfg.txt", body(&text));
}

#[test]
fn the_first_run_on_steam_deck() {
    let text = config::first_run_text(Some((800, 1280)));
    rea_launcher::snapshot!("first-run-1280x800.cfg.txt", body(&text));
}

#[test]
fn every_look_on_every_screen() {
    let mut out = String::new();
    for screen in [
        None,
        Some((1920, 1080)),
        Some((2560, 1440)),
        Some((1280, 800)),
    ] {
        for look in Look::ALL {
            let name = screen.map_or("unknown".to_owned(), |(w, h)| format!("{w}x{h}"));
            let picture = look.picture(screen);
            out.push_str(&format!("{name} {}: {}\n", look.key(), picture.describe()));
        }
    }
    rea_launcher::snapshot!("looks.txt", out);
}

#[test]
fn plan_for_each_look_and_custom_options() {
    let mut out = String::new();
    let iso = SourceKind::Iso(PathBuf::from("/games/Hi-Octane.iso"));
    let rt = Path::new("/runtime/hioctane");

    for look in Look::ALL {
        let settings = Settings {
            look: Some(look),
            ..Settings::default()
        };
        let p = plan::plan(&settings, Some((1920, 1080)), &iso, rt);
        out.push_str(&format!(
            "=== look: {} (svga_patch={}) ===\n",
            look.key(),
            p.svga_patch
        ));
        out.push_str(&format!("args: {}\n", p.args.join(" ")));
        out.push_str("-- dosbox-staging.conf --\n");
        out.push_str(&p.dosbox_conf);
        out.push_str("-- DIG.INI --\n");
        out.push_str(&p.dig_ini.replace("\r\n", "<CRLF>\n"));
        out.push_str("-- MDI.INI --\n");
        out.push_str(&p.mdi_ini.replace("\r\n", "<CRLF>\n"));
    }

    let custom = Settings {
        shader: Some(Shader::Sharp),
        aspect: Some(false),
        cycles: Some(Cycles::Fixed50k),
        music: Some(Music::Off),
        vsync: Some(false),
        controller: Some(false),
        ..Settings::default()
    };
    let p = plan::plan(
        &custom,
        None,
        &SourceKind::Folder(PathBuf::from("/games/Hi-Octane")),
        rt,
    );
    out.push_str("=== custom ===\n");
    out.push_str(&format!("args: {}\n", p.args.join(" ")));
    out.push_str("-- dosbox-staging.conf --\n");
    out.push_str(&p.dosbox_conf);
    out.push_str("-- MDI.INI --\n");
    out.push_str(&p.mdi_ini.replace("\r\n", "<CRLF>\n"));

    rea_launcher::snapshot!("plans.txt", out);
}
