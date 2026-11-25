//! `launcher.cfg`, the command line and `--help`, from one option table
//! (`rea_launcher::cfg::spec`, docs/STANDARDS.md "Settings window and CLI").
//!
//! [`OPTIONS`] names every setting once: its key, its flag (`--vsync` for
//! `vsync`), the values it takes, and the label and description the window
//! and `--help` show. The parser, `--help`, the first-run template and the
//! window rows all come from it, and the window's parity test fails when a
//! row has no control or a control has no row.

use std::path::PathBuf;

use rea_launcher::cfg::{
    self, ArgError, KeyStyle, Kind, OptionSpec, Rejected, Resolution, Value, spec,
};
use rea_launcher::display;

/// The settings file, next to the exe (portable) or in the launcher's
/// AppData / XDG config folder.
pub const FILE_NAME: &str = "launcher.cfg";

/// Flags spell keys with hyphens: `--shader` is `shader`.
pub const STYLE: KeyStyle = KeyStyle::Underscore;

/// The launcher's own switches: they take no value and never reach
/// `launcher.cfg`.
pub const SWITCHES: &[&str] = &["--settings", "--no-window", "--check", "--linux"];

/// Looks, as `(value, label)` for the option table.
pub const LOOKS: &[(&str, &str)] = &[
    ("original", "Original"),
    ("recommended", "Recommended"),
    ("steam_deck", "Steam Deck"),
];

/// DOSBox Staging shaders, as `(value, label)`.
pub const SHADERS: &[(&str, &str)] = &[
    ("xbr3d", "xBR 3D (Smooth edges)"),
    ("xbr3", "xBR Lv3 (Strong smooth)"),
    ("crt", "CRT monitor"),
    ("crt_arcade", "Arcade CRT (Sharp)"),
    ("sharp", "Sharp pixels"),
    ("none", "Unfiltered"),
];

/// Fixed CPU cycles presets, as `(value, label)`.
pub const CYCLES: &[(&str, &str)] = &[
    ("fixed_75k", "75000 fixed (640x480 SVGA Recommended)"),
    ("fixed_20k", "20000 fixed (320x200 VGA Normal speed)"),
    ("fixed_30k", "30000 fixed (Balanced)"),
    ("fixed_50k", "50000 fixed (High-res SVGA)"),
    ("fixed_80k", "80000 fixed (Fast SVGA)"),
    ("fixed_15k", "15000 fixed (Classic Pentium)"),
];

/// Music driver presets for Miles Sound System (`MDI.INI`), as `(value, label)`.
pub const MUSIC: &[(&str, &str)] = &[
    ("midi", "General MIDI (FluidSynth)"),
    ("opl3", "Sound Blaster OPL3 FM"),
    ("off", "Off"),
];

/// The smallest and largest window/display sizes offered.
pub const MIN_SIZE: (u32, u32) = (640, 480);
pub const MAX_SIZE: (u32, u32) = (7680, 4320);

/// Every option: `launcher.cfg` key, flag and window control.
pub const OPTIONS: &[OptionSpec] = &[
    OptionSpec::new(
        "game",
        Kind::Path,
        "Game folder or ISO",
        "The folder with your installed game or its .iso image. It is only read, never changed.",
    ),
    OptionSpec::new(
        "look",
        Kind::Choice(LOOKS),
        "Look",
        "Sets the picture, speed and audio options at once: as the game shipped, \
         recommended for your screen, or for the Steam Deck. Options set after it win.",
    ),
    OptionSpec::new(
        "resolution",
        Kind::Size {
            min: MIN_SIZE,
            max: MAX_SIZE,
            aliases: cfg::ORIGINAL,
        },
        "Resolution",
        "The game's window or display size, or original for the size it shipped with.",
    )
    .with_example("1920x1080"),
    OptionSpec::new(
        "shader",
        Kind::Choice(SHADERS),
        "Shader",
        "How DOSBox Staging scales the 4:3 picture: crisp pixels, a CRT mask, or unfiltered.",
    ),
    OptionSpec::new(
        "aspect",
        Kind::Toggle,
        "Keep 4:3 aspect",
        "Keeps the original 4:3 proportions with side bars instead of stretching to widescreen.",
    ),
    OptionSpec::new(
        "cycles",
        Kind::Choice(CYCLES),
        "CPU speed",
        "Fixed DOSBox CPU cycles so Hi-Octane's physics and frame pacing stay stable.",
    ),
    OptionSpec::new(
        "music",
        Kind::Choice(MUSIC),
        "Music",
        "Music driver written to MDI.INI: General MIDI via FluidSynth, OPL3 FM, or off.",
    ),
    OptionSpec::new(
        "vsync",
        Kind::Toggle,
        "VSync",
        "Waits for the screen's refresh: no tearing, slightly more input delay.",
    ),
    OptionSpec::new(
        "controller",
        Kind::Toggle,
        "Controller",
        "Enables DOS joystick emulation in DOSBox Staging for modern gamepads.",
    ),
    OptionSpec::new(
        "svga",
        Kind::Toggle,
        "Start in 640x480 SVGA",
        "Starts Hi-Octane directly in 640x480 SVGA mode instead of 320x200 VGA \
         (patches the private runtime copy only).",
    ),
    OptionSpec::new(
        "runtime",
        Kind::Path,
        "Runtime folder",
        "Where the launcher keeps its private copy of C:\\HIOCTANE.CD and dosbox-staging.conf.",
    )
    .launcher_only(),
    OptionSpec::new(
        "dosbox",
        Kind::Path,
        "DOSBox Staging",
        "Path to the dosbox-staging executable. Default: bundled or dosbox-staging on PATH.",
    )
    .launcher_only(),
];

/// Comment lines at the top of a new `launcher.cfg`.
const HEADING: &str = "Settings for HioctaneLauncher (Hi-Octane).\n\
    Every key is also a command-line flag: resolution = 1920x1080 is --resolution 1920x1080.\n\
    A key left commented out keeps the default.";

/// A look: a named set of option values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Look {
    /// The game as it shipped.
    Original,
    /// The launcher's pick for the player's screen.
    Recommended,
    SteamDeck,
}

impl Look {
    pub const ALL: [Look; 3] = [Look::Original, Look::Recommended, Look::SteamDeck];

    /// The `launcher.cfg` value.
    pub fn key(self) -> &'static str {
        match self {
            Look::Original => "original",
            Look::Recommended => "recommended",
            Look::SteamDeck => "steam_deck",
        }
    }

    pub fn from_key(key: &str) -> Option<Look> {
        Look::ALL.into_iter().find(|look| look.key() == key)
    }

    /// The window's card title (the option table's label for the value).
    pub fn label(self) -> &'static str {
        LOOKS
            .iter()
            .find(|(key, _)| *key == self.key())
            .map_or("", |(_, label)| label)
    }

    /// The look recommended on `screen`: Steam Deck on a Deck's screen.
    pub fn recommended(screen: Option<(u32, u32)>) -> Look {
        if display::is_steam_deck(screen) {
            Look::SteamDeck
        } else {
            Look::Recommended
        }
    }

    /// The look's values on `screen`.
    pub fn picture(self, screen: Option<(u32, u32)>) -> Picture {
        match self {
            Look::Original => Picture {
                resolution: Some(Resolution::Original),
                shader: Some(Shader::None),
                aspect: Some(true),
                cycles: Some(Cycles::Fixed15k),
                music: Some(Music::Opl3),
                vsync: Some(false),
                controller: Some(true),
                svga: Some(false),
            },
            Look::Recommended => {
                let (w, h) = screen.and_then(display::landscape).unwrap_or((1920, 1080));
                Picture {
                    resolution: Some(Resolution::Size(w, h)),
                    shader: Some(Shader::Xbr3d),
                    aspect: Some(true),
                    cycles: Some(Cycles::Fixed75k),
                    music: Some(Music::Opl3),
                    vsync: Some(true),
                    controller: Some(true),
                    svga: Some(true),
                }
            }
            Look::SteamDeck => {
                let (w, h) = display::STEAM_DECK_SCREEN;
                Picture {
                    resolution: Some(Resolution::Size(w, h)),
                    shader: Some(Shader::Sharp),
                    aspect: Some(true),
                    cycles: Some(Cycles::Fixed75k),
                    music: Some(Music::Opl3),
                    vsync: Some(true),
                    controller: Some(true),
                    svga: Some(true),
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shader {
    Xbr3d,
    Xbr3,
    Crt,
    CrtArcade,
    Sharp,
    None,
}

impl Shader {
    pub fn key(self) -> &'static str {
        match self {
            Shader::Xbr3d => "xbr3d",
            Shader::Xbr3 => "xbr3",
            Shader::Crt => "crt",
            Shader::CrtArcade => "crt_arcade",
            Shader::Sharp => "sharp",
            Shader::None => "none",
        }
    }

    pub fn from_key(key: &str) -> Option<Shader> {
        match key {
            "xbr3d" => Some(Shader::Xbr3d),
            "xbr3" => Some(Shader::Xbr3),
            "crt" => Some(Shader::Crt),
            "crt_arcade" => Some(Shader::CrtArcade),
            "sharp" => Some(Shader::Sharp),
            "none" => Some(Shader::None),
            _ => None,
        }
    }

    pub fn dosbox_glshader(self) -> &'static str {
        match self {
            Shader::Xbr3d => "scaler/xbr-lv2-3d",
            Shader::Xbr3 => "scaler/xbr-lv3",
            Shader::Crt => "crt-auto",
            Shader::CrtArcade => "crt-auto-arcade-sharp",
            Shader::Sharp => "sharp",
            Shader::None => "nearest",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cycles {
    Fixed75k,
    Fixed20k,
    Fixed30k,
    Fixed50k,
    Fixed80k,
    Fixed15k,
}

impl Cycles {
    pub fn key(self) -> &'static str {
        match self {
            Cycles::Fixed75k => "fixed_75k",
            Cycles::Fixed20k => "fixed_20k",
            Cycles::Fixed30k => "fixed_30k",
            Cycles::Fixed50k => "fixed_50k",
            Cycles::Fixed80k => "fixed_80k",
            Cycles::Fixed15k => "fixed_15k",
        }
    }

    pub fn from_key(key: &str) -> Option<Cycles> {
        match key {
            "fixed_75k" => Some(Cycles::Fixed75k),
            "fixed_20k" => Some(Cycles::Fixed20k),
            "fixed_30k" => Some(Cycles::Fixed30k),
            "fixed_50k" => Some(Cycles::Fixed50k),
            "fixed_80k" => Some(Cycles::Fixed80k),
            "fixed_15k" => Some(Cycles::Fixed15k),
            _ => None,
        }
    }

    pub fn dosbox_cycles(self) -> &'static str {
        match self {
            Cycles::Fixed75k => "75000",
            Cycles::Fixed20k => "20000",
            Cycles::Fixed30k => "30000",
            Cycles::Fixed50k => "50000",
            Cycles::Fixed80k => "80000",
            Cycles::Fixed15k => "15000",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Music {
    Midi,
    Opl3,
    Off,
}

impl Music {
    pub fn key(self) -> &'static str {
        match self {
            Music::Midi => "midi",
            Music::Opl3 => "opl3",
            Music::Off => "off",
        }
    }

    pub fn from_key(key: &str) -> Option<Music> {
        match key {
            "midi" => Some(Music::Midi),
            "opl3" => Some(Music::Opl3),
            "off" => Some(Music::Off),
            _ => None,
        }
    }
}

/// The picture, speed, audio and input options for one run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Picture {
    pub resolution: Option<Resolution>,
    pub shader: Option<Shader>,
    pub aspect: Option<bool>,
    pub cycles: Option<Cycles>,
    pub music: Option<Music>,
    pub vsync: Option<bool>,
    pub controller: Option<bool>,
    pub svga: Option<bool>,
}

impl Picture {
    /// The values as `(key, launcher.cfg text)`, for the window and the log.
    pub fn values(&self) -> [(&'static str, Option<String>); 8] {
        [
            ("resolution", self.resolution.map(|r| r.to_string())),
            ("shader", self.shader.map(|s| s.key().to_owned())),
            ("aspect", self.aspect.map(|on| cfg::on_off(on).to_owned())),
            ("cycles", self.cycles.map(|c| c.key().to_owned())),
            ("music", self.music.map(|m| m.key().to_owned())),
            ("vsync", self.vsync.map(|on| cfg::on_off(on).to_owned())),
            (
                "controller",
                self.controller.map(|on| cfg::on_off(on).to_owned()),
            ),
            ("svga", self.svga.map(|on| cfg::on_off(on).to_owned())),
        ]
    }

    /// One line for `launcher.log`.
    pub fn describe(&self) -> String {
        self.values()
            .iter()
            .map(|(key, value)| format!("{key} {}", value.as_deref().unwrap_or("(default)")))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The settings from `launcher.cfg` and the command line. `None` is unset.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    pub game: Option<PathBuf>,
    pub look: Option<Look>,
    pub resolution: Option<Resolution>,
    pub shader: Option<Shader>,
    pub aspect: Option<bool>,
    pub cycles: Option<Cycles>,
    pub music: Option<Music>,
    pub vsync: Option<bool>,
    pub controller: Option<bool>,
    pub svga: Option<bool>,
    pub runtime: Option<PathBuf>,
    pub dosbox: Option<PathBuf>,
}

impl Settings {
    /// One checked value from the file or a flag.
    pub fn apply(&mut self, key: &str, value: Value) -> Result<(), Rejected> {
        let path = |text: &str| (!text.is_empty()).then(|| PathBuf::from(text));
        match (key, value) {
            ("game", Value::Text(text)) => self.game = path(text),
            ("runtime", Value::Text(text)) => self.runtime = path(text),
            ("dosbox", Value::Text(text)) => self.dosbox = path(text),
            ("look", Value::Choice(choice)) => {
                let look = Look::from_key(choice).ok_or(Rejected::Unknown)?;
                // A look sets all of its values; options after it win.
                self.look = Some(look);
                self.resolution = None;
                self.shader = None;
                self.aspect = None;
                self.cycles = None;
                self.music = None;
                self.vsync = None;
                self.controller = None;
                self.svga = None;
            }
            ("resolution", Value::Size(resolution)) => self.resolution = Some(resolution),
            ("shader", Value::Choice(choice)) => {
                self.shader = Some(Shader::from_key(choice).ok_or(Rejected::Unknown)?);
            }
            ("aspect", Value::Toggle(on)) => self.aspect = Some(on),
            ("cycles", Value::Choice(choice)) => {
                self.cycles = Some(Cycles::from_key(choice).ok_or(Rejected::Unknown)?);
            }
            ("music", Value::Choice(choice)) => {
                self.music = Some(Music::from_key(choice).ok_or(Rejected::Unknown)?);
            }
            ("vsync", Value::Toggle(on)) => self.vsync = Some(on),
            ("controller", Value::Toggle(on)) => self.controller = Some(on),
            ("svga", Value::Toggle(on)) => self.svga = Some(on),
            _ => return Err(Rejected::Unknown),
        }
        Ok(())
    }

    /// These settings with the command line's on top: a flag wins over the
    /// file, and `--look` replaces the file's picture options.
    pub fn merged(mut self, flags: Settings) -> Settings {
        if flags.look.is_some() {
            self.look = flags.look;
            self.resolution = None;
            self.shader = None;
            self.aspect = None;
            self.cycles = None;
            self.music = None;
            self.vsync = None;
            self.controller = None;
            self.svga = None;
        }
        self.game = flags.game.or(self.game);
        self.runtime = flags.runtime.or(self.runtime);
        self.dosbox = flags.dosbox.or(self.dosbox);
        self.resolution = flags.resolution.or(self.resolution);
        self.shader = flags.shader.or(self.shader);
        self.aspect = flags.aspect.or(self.aspect);
        self.cycles = flags.cycles.or(self.cycles);
        self.music = flags.music.or(self.music);
        self.vsync = flags.vsync.or(self.vsync);
        self.controller = flags.controller.or(self.controller);
        self.svga = flags.svga.or(self.svga);
        self
    }

    /// The picture for this run: the look's values, then the options set
    /// on their own.
    pub fn picture(&self, screen: Option<(u32, u32)>) -> Picture {
        let base = self
            .look
            .map(|look| look.picture(screen))
            .unwrap_or_default();
        Picture {
            resolution: self.resolution.or(base.resolution),
            shader: self.shader.or(base.shader),
            aspect: self.aspect.or(base.aspect),
            cycles: self.cycles.or(base.cycles),
            music: self.music.or(base.music),
            vsync: self.vsync.or(base.vsync),
            controller: self.controller.or(base.controller),
            svga: self.svga.or(base.svga),
        }
    }
}

/// Reads `launcher.cfg` text; the warnings name each line it could not use.
pub fn parse_file(text: &str) -> (Settings, Vec<String>) {
    let mut settings = Settings::default();
    let warnings = spec::parse_file(text, FILE_NAME, OPTIONS, |key, value| {
        settings.apply(key, value)
    });
    (settings, warnings)
}

/// Reads the command line: the settings its flags set, and the switches
/// (`--no-window`, …) in the order given.
pub fn parse_args(
    args: impl IntoIterator<Item = String>,
) -> Result<(Settings, Vec<String>), ArgError> {
    let mut settings = Settings::default();
    let switches = spec::parse_args(args, STYLE, OPTIONS, SWITCHES, |key, value| {
        settings.apply(key, value)
    })?;
    Ok((settings, switches))
}

/// A new `launcher.cfg`: every option commented out, with its description.
pub fn template() -> String {
    spec::template(HEADING, OPTIONS)
}

/// The first run's `launcher.cfg`: the template with the recommended look's
/// values saved explicitly, which is how the default becomes the
/// recommended experience (STANDARDS "The game's own settings stay the
/// game's").
pub fn first_run_text(screen: Option<(u32, u32)>) -> String {
    let look = Look::recommended(screen);
    let mut text = set(&template(), "look", look.key());
    for (key, value) in look.picture(screen).values() {
        if let Some(value) = value {
            text = set(&text, key, &value);
        }
    }
    text
}

/// [`spec::set_key`] for the row of `key`.
pub fn set(text: &str, key: &str, value: &str) -> String {
    match spec::find(OPTIONS, key) {
        Some(row) => spec::set_key(text, row, value),
        None => cfg::set_key(text, key, value),
    }
}

/// `--help`.
pub fn usage() -> String {
    format!(
        "HioctaneLauncher {version}: plays your own copy of Hi-Octane on modern Windows and Linux via DOSBox Staging.\n\
         \n\
         Usage: HioctaneLauncher [options]\n\
         \n\
         Without options the settings window opens; Play saves them and starts the game.\n\
         \n\
         Options (each is also a {FILE_NAME} key):\n\
         {options}\n\
         Launcher switches:\n  \
           --settings   only the settings window (exit 0 after Play, 3 when closed)\n  \
           --no-window  play with the saved settings and these options, no window\n  \
           --check      check the game folder or .iso and its edition, then exit (see launcher.log)\n  \
           --linux      started by the Linux helper (linux/hioctane-play)\n  \
           --help       this text\n",
        version = env!("CARGO_PKG_VERSION"),
        options = spec::usage(OPTIONS, STYLE),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_template_parses_to_nothing_and_lists_every_option() {
        let text = template();
        assert_eq!(parse_file(&text), (Settings::default(), Vec::new()));
        for row in OPTIONS {
            assert!(text.contains(&format!("#{} =", row.key)), "{}", row.key);
        }
    }

    #[test]
    fn the_first_run_saves_the_recommended_look_explicitly() {
        let (settings, warnings) = parse_file(&first_run_text(Some((2560, 1440))));
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(settings.look, Some(Look::Recommended));
        assert_eq!(settings.resolution, Some(Resolution::Size(2560, 1440)));
        assert_eq!(settings.shader, Some(Shader::Xbr3d));
        assert_eq!(settings.aspect, Some(true));
        assert_eq!(settings.cycles, Some(Cycles::Fixed75k));
        assert_eq!(settings.music, Some(Music::Opl3));
        assert_eq!(settings.vsync, Some(true));
        assert_eq!(settings.controller, Some(true));
        assert_eq!(settings.svga, Some(true));

        let deck = parse_file(&first_run_text(Some((800, 1280)))).0;
        assert_eq!(deck.look, Some(Look::SteamDeck));
        assert_eq!(deck.resolution, Some(Resolution::Size(1280, 800)));
        assert_eq!(deck.shader, Some(Shader::Sharp));
        assert_eq!(deck.svga, Some(true));
    }

    #[test]
    fn a_look_sets_its_values_and_later_options_win() {
        let (settings, _) = parse_file("resolution = 800x600\nlook = original\nvsync = on\n");
        assert_eq!(
            settings.picture(None),
            Picture {
                resolution: Some(Resolution::Original),
                shader: Some(Shader::None),
                aspect: Some(true),
                cycles: Some(Cycles::Fixed15k),
                music: Some(Music::Opl3),
                vsync: Some(true),
                controller: Some(true),
                svga: Some(false),
            }
        );
        let unset = Settings::default().picture(None);
        assert_eq!(unset, Picture::default(), "unset keeps defaults");
    }

    #[test]
    fn flags_win_over_the_file_and_a_look_flag_replaces_its_values() {
        let (file, _) = parse_file("game = C:\\Games\\Old\nresolution = 800x600\nvsync = on\n");
        let (flags, _) = parse_args(["--look".into(), "steam_deck".into()]).unwrap();
        let merged = file.clone().merged(flags);
        assert_eq!(merged.game, file.game);
        assert_eq!(
            merged.picture(None).resolution,
            Some(Resolution::Size(1280, 800))
        );
        let (flags, _) = parse_args(["--vsync".into(), "off".into()]).unwrap();
        let merged = file.merged(flags);
        assert_eq!(merged.vsync, Some(false));
        assert_eq!(merged.resolution, Some(Resolution::Size(800, 600)));
    }

    #[test]
    fn bad_lines_are_reported_and_kept() {
        let (settings, warnings) = parse_file("vsync = maybe\nfps = 60\nresolution = 1280x720\n");
        assert_eq!(settings.resolution, Some(Resolution::Size(1280, 720)));
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(warnings[0].contains("on or off"), "{warnings:?}");
        assert!(warnings[1].contains("unknown setting"), "{warnings:?}");
    }
}
