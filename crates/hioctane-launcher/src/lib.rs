//! The Hi-Octane launcher: everything testable on the host lives in this
//! library; `main.rs` wires it to Linux/Windows, `dosbox-staging`, and the
//! settings window.
//!
//! - [`iso`]: minimal read-only ISO9660 reader for `EXEC/HIOCTANE.EXE`.
//! - [`edition`]: known builds of `HIOCTANE.EXE` (SHA-256), and refusal for
//!   unknown builds.
//! - [`config`]: the one option table behind `launcher.cfg`, the flags,
//!   `--help`, the template, and the window rows.
//! - [`plan`]: pure generator for `dosbox-staging.conf`, `DIG.INI`, `MDI.INI`,
//!   and emulator arguments.
//! - [`cli`]: what a command line asks for, and the `--check` report.
//! - [`form`]: the settings window's state as `launcher.cfg` text.
//! - [`runtime`]: the private `C:\HIOCTANE.CD` runtime and save mirror.
//! - [`palette`], [`ui`]: the settings window (`rea_launcher_ui`).

/// The settings window's title. It must differ from the game's own window
/// title: a second start brings this window forward
/// (`rea_launcher_win32::instance::Window::Own`), never the game's.
pub const WINDOW_TITLE: &str = "Hi-Octane Launcher";

/// The single-instance name: one launcher at a time per user session.
pub const INSTANCE: &str = "rea-hioctane-launcher";

pub mod cli;
pub mod config;
pub mod edition;
pub mod form;
pub mod iso;
pub mod palette;
pub mod patch;
pub mod plan;
pub mod runtime;
pub mod ui;
