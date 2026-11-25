//! HioctaneLauncher: native Linux and Windows launcher for Hi-Octane (1995)
//! running via DOSBox Staging.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::Command;

use hioctane_launcher::cli::{self, Invocation, Mode};
#[cfg(not(windows))]
use hioctane_launcher::edition;
#[cfg(not(windows))]
use hioctane_launcher::palette::{METRICS, PALETTE};
use hioctane_launcher::{config, plan, runtime, ui};
use rea_launcher::log::Log;
use rea_launcher::{cfg, fsx};
#[cfg(windows)]
use rea_launcher_win32::report::{self, Mode as Says, Run};
#[cfg(not(windows))]
use rea_launcher_win32::report::{Audience, Mode as Says, Run};

const TITLE: &str = "Hi-Octane";

fn main() {
    std::process::exit(run());
}

fn home() -> PathBuf {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("HioctaneLauncher")
    }
    #[cfg(not(windows))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
            PathBuf::from(xdg).join("hioctane-launcher")
        } else if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            PathBuf::from(home)
                .join(".local/share")
                .join("hioctane-launcher")
        } else {
            std::env::temp_dir().join("hioctane-launcher")
        }
    }
}

fn settings_path() -> PathBuf {
    let portable = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(config::FILE_NAME)));
    match portable {
        Some(path) if path.is_file() => path,
        _ => home().join(config::FILE_NAME),
    }
}

struct Out {
    log: Log,
    says: Says,
}

impl Out {
    fn say(&self, text: &str) {
        #[cfg(windows)]
        {
            let route = report::route_here(self.says);
            if route.print {
                println!("{text}");
            }
            if route.dialog {
                rea_launcher_win32::dialog::message(
                    TITLE,
                    text,
                    rea_launcher_win32::dialog::Icon::Info,
                );
            }
        }
        #[cfg(not(windows))]
        {
            let _ = self.says;
            println!("{text}");
        }
    }

    fn fail(&self, text: &str) {
        self.log.line(&format!("error: {text}"));
        #[cfg(windows)]
        {
            report::fatal(TITLE, text, self.says);
        }
        #[cfg(not(windows))]
        {
            let mode = match self.says {
                Says::Command { interactive } => {
                    rea_launcher_ui::report::Mode::Command { interactive }
                }
                Says::Play { interactive } => rea_launcher_ui::report::Mode::Play { interactive },
            };
            let link = text.contains(edition::UNKNOWN_EDITION_ISSUE).then_some(
                rea_launcher_ui::report::Link {
                    label: "Report this edition",
                    url: edition::UNKNOWN_EDITION_ISSUE,
                },
            );
            let msg = rea_launcher_ui::report::Message {
                title: TITLE,
                text,
                link,
                details: None,
            };
            rea_launcher_ui::report::fatal(&PALETTE, &METRICS, &msg, mode);
        }
    }

    fn warn(&self, message: &str) {
        self.log.line(&format!("warning: {message}"));
    }
}

fn run() -> i32 {
    let log = Log::new(home().join("launcher.log"));
    log.line(concat!("HioctaneLauncher ", env!("CARGO_PKG_VERSION")));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let parsed = cli::parse(args.iter().cloned());
    let run_flags = match &parsed {
        Ok(invocation) => invocation.run(),
        Err(_) => Run::bad_command_line(&args),
    };
    #[cfg(windows)]
    let audience = report::audience(run_flags);
    #[cfg(not(windows))]
    let audience = Audience::of(run_flags, false);
    let out = Out {
        log,
        says: audience.mode(),
    };
    let invocation = match parsed {
        Ok(invocation) => invocation,
        Err(error) => {
            out.fail(&error);
            return cli::USAGE_ERROR;
        }
    };
    match run_mode(&out, invocation) {
        Ok(code) => code,
        Err(error) => {
            out.fail(&error);
            cli::REFUSED
        }
    }
}

#[cfg(windows)]
fn single_instance(
    out: &Out,
    invocation: &Invocation,
) -> Result<rea_launcher_win32::instance::Guard, i32> {
    use rea_launcher_win32::instance::{self, Window};
    match instance::single(hioctane_launcher::INSTANCE) {
        Ok(guard) => Ok(guard),
        Err(running) => {
            let second = running.second_start(
                invocation.is_action(),
                Window::Own(hioctane_launcher::WINDOW_TITLE),
            );
            out.log.line(second.log_line());
            if let Some(text) = second.message(TITLE) {
                out.fail(&text);
            }
            Err(second.exit_code())
        }
    }
}

#[cfg(not(windows))]
fn single_instance(
    out: &Out,
    _invocation: &Invocation,
) -> Result<rea_launcher::instance::Guard, i32> {
    match rea_launcher::instance::single(hioctane_launcher::INSTANCE) {
        Ok(guard) => Ok(guard),
        Err(running) => {
            let msg = format!("{TITLE} is already running ({running}).");
            out.fail(&msg);
            Err(cli::REFUSED)
        }
    }
}

fn run_mode(out: &Out, invocation: Invocation) -> Result<i32, String> {
    if invocation.mode == Mode::Help {
        out.say(&config::usage());
        return Ok(cli::OK);
    }
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut instance = match single_instance(out, &invocation) {
        Ok(guard) => Some(guard),
        Err(code) => return Ok(code),
    };
    let path = settings_path();

    if let Mode::Window { settings_only } = invocation.mode {
        #[cfg(windows)]
        {
            match rea_launcher_win32::gpu::prefer_glx_or_restart(instance.take()) {
                rea_launcher_win32::gpu::Glx::Restarted { exit_code } => {
                    out.log
                        .line("settings window: GLX set on a fresh prefix, started again");
                    return Ok(exit_code as i32);
                }
                rea_launcher_win32::gpu::Glx::Ready {
                    instance: guard,
                    warning,
                } => {
                    instance = guard;
                    if let Some(warning) = warning {
                        out.warn(&warning);
                    }
                }
            }
        }
        let screen = screen_size();
        let saved = cfg::read_file(&path).ok().flatten();
        match ui::show(&path, saved.as_deref(), invocation.linux, screen) {
            Ok(ui::Outcome::Play) if settings_only => return Ok(cli::OK),
            Ok(ui::Outcome::Play) => {}
            Ok(ui::Outcome::Closed) if settings_only => return Ok(cli::WINDOW_CLOSED),
            Ok(ui::Outcome::Closed) => return Ok(cli::OK),
            Err(error) => {
                out.warn(&format!("settings window unavailable: {error}"));
                if settings_only {
                    return Ok(cli::WINDOW_UNAVAILABLE);
                }
            }
        }
    }

    let screen = screen_size();
    let existing = cfg::read_file(&path)
        .map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    let first_run = existing.is_none();
    let text = existing.unwrap_or_else(|| config::first_run_text(screen));
    let (saved, warnings) = config::parse_file(&text);
    for warning in &warnings {
        out.warn(warning);
    }
    let settings = saved.clone().merged(invocation.flags);
    let cwd = std::env::current_dir().unwrap_or_default();
    let (game, found) = cli::check(&settings, &cwd)?;
    out.log.line(&format!(
        "game: {} ({}, {})",
        game.display(),
        found.edition.name,
        found.exe.display()
    ));
    if invocation.mode == Mode::Check {
        out.say(&cli::check_report(&game, &found));
        return Ok(cli::OK);
    }

    let runtime_dir = settings
        .runtime
        .clone()
        .unwrap_or_else(|| home().join("runtime"));
    let plan = plan::plan(&settings, screen, &found.source, &runtime_dir);
    runtime::prepare(&found.source, &runtime_dir, &plan)?;
    runtime::prepare_executable(&found, &runtime_dir, plan.svga_patch)?;
    out.log.line(&format!(
        "runtime: {}, svga_patch: {}, picture: {}",
        runtime_dir.display(),
        plan.svga_patch,
        settings.picture(screen).describe()
    ));

    let saves_dir = home().join("saves");
    let rt_saves = runtime::runtime_saves(&runtime_dir);
    let state_file = runtime_dir.join(".hioctane-saves.state");
    let mirror = runtime::save_mirror(&rt_saves, &saves_dir, &state_file);
    if let Err(error) = mirror.before() {
        out.warn(&format!("save sync before launch failed: {error}"));
    }

    if first_run || saved.game.as_ref() != Some(&game) {
        let updated = config::set(&text, "game", &game.display().to_string());
        fsx::write_atomic(&path, updated)
            .map_err(|error| format!("Cannot save {}: {error}", path.display()))?;
    }

    let dosbox = settings
        .dosbox
        .clone()
        .unwrap_or_else(|| PathBuf::from("dosbox-staging"));
    let mut cmd = Command::new(&dosbox);
    cmd.args(&plan.args).current_dir(&runtime_dir);
    let mut child = rea_launcher_native::child::spawn_tied(&mut cmd).map_err(|error| {
        format!(
            "Cannot start {} (is DOSBox Staging installed?): {error}",
            dosbox.display()
        )
    })?;
    let status = child
        .wait()
        .map_err(|error| format!("Waiting for DOSBox Staging failed: {error}"))?;
    let code = status.code().unwrap_or(1);
    out.log.line(&format!("dosbox-staging exited with {code}"));

    if let Err(error) = mirror.after() {
        out.warn(&format!("save sync after exit failed: {error}"));
    }
    drop(instance);
    Ok(code)
}

fn screen_size() -> Option<(u32, u32)> {
    #[cfg(windows)]
    {
        rea_launcher_win32::display::screen_size()
    }
    #[cfg(not(windows))]
    {
        None
    }
}
