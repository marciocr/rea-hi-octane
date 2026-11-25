//! The settings window, on `rea_launcher_ui` (native on both Linux and Windows).
//!
//! [`draw`] is the whole window as a function of [`Window`], so the
//! headless tests below drive the real widgets (egui_kittest) on the host
//! and under `sdk/scripts/wine-test`; [`show`] wraps it in `eframe`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use rea_launcher::cfg::{OptionSpec, spec};
use rea_launcher::fsx;
use rea_launcher_ui::eframe;
use rea_launcher_ui::egui::{self, Align2, Rect, RichText, TextureHandle, pos2, vec2};
use rea_launcher_ui::pad::{self, Nav, PadNav};
use rea_launcher_ui::spec::{mark_rendered, spec_path_row, spec_row};
use rea_launcher_ui::theme::{self, body, condensed};
use rea_launcher_ui::widgets::{self, Crop, LookCard};
use rea_launcher_ui::window::{Layout, SIZE, WindowFit};

use crate::config::{self, Cycles, Look, Music, OPTIONS, Shader};
use crate::edition;
use crate::form::Form;
use crate::palette::{ACCENT, BASE, ERROR, INK, METRICS, MUTED, PALETTE, PANEL};

/// Width of the hero image strip.
pub const PHOTO_W: f32 = 280.0;

/// Optional hero JPEG slot (never taken from game files).
pub const HERO_JPEG: Option<&[u8]> = None;

/// The image's credit (author, licence), shown under it when the licence
/// asks for attribution.
pub const HERO_CREDIT: &str = "";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tab {
    Play,
    Picture,
}

impl Tab {
    pub const NAMES: [(Tab, &'static str); 2] = [(Tab::Play, "Play"), (Tab::Picture, "Picture")];

    /// The next (`by` = 1) or previous (-1) tab, wrapping (pad LB/RB).
    pub fn step(self, by: isize) -> Tab {
        let at = Tab::NAMES
            .iter()
            .position(|(tab, _)| *tab == self)
            .unwrap_or(0) as isize;
        let len = Tab::NAMES.len() as isize;
        Tab::NAMES[(at + by).rem_euclid(len) as usize].0
    }
}

/// What the game-source check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Check {
    Empty,
    /// A known edition, by name.
    Found(&'static str),
    /// Why the path cannot be played (an unknown edition names its
    /// SHA-256 and the issue link).
    Problem(String),
}

/// Checks a game folder or `.iso` path as typed or picked.
pub fn check_game(path: &str) -> Check {
    let path = path.trim();
    if path.is_empty() {
        return Check::Empty;
    }
    match edition::find(Path::new(path)) {
        Ok(found) => Check::Found(found.edition.name),
        Err(problem) => Check::Problem(problem),
    }
}

/// The window's state.
pub struct Window {
    pub form: Form,
    pub tab: Tab,
    /// The screen the window opened on, for the looks.
    pub screen: Option<(u32, u32)>,
    /// Started by the Linux helper.
    pub linux: bool,
    pub check: Check,
    /// The path text [`Window::check`] is for.
    checked: String,
    /// The folder/ISO picker.
    pub pick: fn() -> Option<PathBuf>,
    pub hero: Option<TextureHandle>,
    /// A message that replaces the status line (a failed save).
    pub error: Option<String>,
    /// Play was pressed while ready: the caller saves and closes.
    pub play: bool,
}

impl Window {
    /// The window over a `launcher.cfg` text.
    pub fn new(text: &str, screen: Option<(u32, u32)>) -> Window {
        let form = Form::from_text(text);
        let checked = form.get("game").to_owned();
        Window {
            check: check_game(&checked),
            checked,
            form,
            tab: Tab::Play,
            screen,
            linux: false,
            pick: || None,
            hero: None,
            error: None,
            play: false,
        }
    }

    /// A known edition is chosen and every value can be saved.
    pub fn ready(&self) -> bool {
        matches!(self.check, Check::Found(_)) && self.form.problems().is_empty()
    }

    /// Play (the plate, Enter or the pad's Start): only when ready; else
    /// back to the Play tab, where the reason is shown.
    pub fn press_play(&mut self) {
        if self.ready() {
            self.play = true;
        } else {
            self.tab = Tab::Play;
        }
    }

    fn refresh_check(&mut self) {
        if self.form.get("game") != self.checked {
            self.checked = self.form.get("game").to_owned();
            self.check = check_game(&self.checked);
        }
    }
}

fn row(key: &str) -> &'static OptionSpec {
    spec::find(OPTIONS, key).unwrap_or_else(|| panic!("no option row {key}"))
}

/// The whole window, filling `ui`.
pub fn draw(ui: &mut egui::Ui, w: &mut Window) {
    w.refresh_check();
    let full = ui.max_rect();
    ui.painter().rect_filled(full, 0.0, BASE);
    let layout = Layout::new(full, PHOTO_W);
    draw_hero(ui, layout.photo, w.hero.as_ref());
    ui.scope_builder(egui::UiBuilder::new().max_rect(layout.body), |ui| {
        ui.add(
            egui::Label::new(RichText::new("Hi-Octane").font(condensed(38.0)).color(INK)).wrap(),
        );
        status(ui, w);
        ui.add_space(6.0);
        widgets::tabs_bar(ui, &Tab::NAMES, &mut w.tab);
        ui.add_space(14.0);
        widgets::tab_body(ui, w.tab, |ui| match w.tab {
            Tab::Play => play_tab(ui, w),
            Tab::Picture => picture_tab(ui, w),
        });
    });
    let hint = "Your game folder or ISO is never changed. Settings are saved when you press Play.";
    if widgets::footer(ui, layout.footer, hint, w.ready()).clicked() {
        w.press_play();
    }
}

fn draw_hero(ui: &mut egui::Ui, rect: Rect, hero: Option<&TextureHandle>) {
    let painter = ui.painter();
    if hero.is_none() {
        painter.rect_filled(rect, 0.0, PANEL);
    }
    widgets::hero_image(painter, rect, hero, Crop::Center, BASE);
    if !HERO_CREDIT.is_empty() {
        painter.text(
            pos2(rect.left() + 20.0, rect.bottom() - 20.0),
            Align2::LEFT_BOTTOM,
            HERO_CREDIT,
            body(11.0),
            MUTED,
        );
    }
}

fn status(ui: &mut egui::Ui, w: &Window) {
    let problems = w.form.problems();
    let (text, color) = match (&w.error, &w.check) {
        (Some(error), _) => (error.clone(), ERROR),
        (None, Check::Found(_)) if !problems.is_empty() => (problems.join(" "), ERROR),
        (None, Check::Found(_)) => ("Ready. Press Play or Enter.".to_owned(), MUTED),
        (None, _) => (
            "First, show the launcher where your game folder or .iso is.".to_owned(),
            MUTED,
        ),
    };
    ui.label(RichText::new(text).font(body(14.0)).color(color));
}

fn play_tab(ui: &mut egui::Ui, w: &mut Window) {
    widgets::heading(ui, "Game");
    if spec_path_row(ui, row("game"), w.form.value_mut("game"), w.pick).changed() {
        w.error = None;
    }
    let (note, color) = match &w.check {
        Check::Empty => (
            format!(
                "Enter or pick the game folder or .iso containing {}.",
                edition::GAME_EXE
            ),
            MUTED,
        ),
        Check::Found(name) => (format!("Found {name}."), ACCENT),
        Check::Problem(problem) => (problem.clone(), ERROR),
    };
    ui.add(egui::Label::new(RichText::new(note).font(body(13.0)).color(color)).selectable(true));
    ui.add_space(12.0);

    widgets::heading(ui, row("look").label);
    // The cards are the `look` option's window control.
    mark_rendered(ui.ctx(), "look");
    ui.add_space(6.0);
    let recommended = Look::recommended(w.screen);
    let gap = 10.0;
    let count = Look::ALL.len() as f32;
    let width = (ui.available_width() - (count - 1.0) * gap) / count;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for look in Look::ALL {
            let note = look_note(look, w.screen);
            let card = LookCard {
                title: look.label(),
                note: &note,
                selected: w.form.look() == Some(look),
                badge: (look == recommended).then_some("For this screen"),
                ..LookCard::default()
            };
            if widgets::look_card(ui, vec2(width, 96.0), &card).clicked() {
                w.form.choose_look(look, w.screen);
            }
        }
    });
    widgets::note(ui, row("look").description);
}

/// A look card's note: its values in plain words.
fn look_note(look: Look, screen: Option<(u32, u32)>) -> String {
    let picture = look.picture(screen);
    let size = match picture.resolution {
        Some(rea_launcher::cfg::Resolution::Size(w, h)) => format!("{w}×{h}"),
        Some(_) => "Original size".to_owned(),
        None => "Current size".to_owned(),
    };
    let shader = match picture.shader {
        Some(Shader::Xbr3d) => "xBR 3D",
        Some(Shader::Xbr3) => "xBR Lv3",
        Some(Shader::Crt) => "CRT",
        Some(Shader::CrtArcade) => "Arcade CRT",
        Some(Shader::Sharp) => "Sharp",
        Some(Shader::None) | None => "Unfiltered",
    };
    let cycles = match picture.cycles {
        Some(Cycles::Fixed15k) => "15k",
        Some(Cycles::Fixed20k) => "20k",
        Some(Cycles::Fixed30k) => "30k",
        Some(Cycles::Fixed50k) => "50k",
        Some(Cycles::Fixed75k) => "75k",
        Some(Cycles::Fixed80k) => "80k",
        None => "auto",
    };
    let music = match picture.music {
        Some(Music::Midi) => "MIDI",
        Some(Music::Opl3) => "OPL3",
        Some(Music::Off) | None => "No music",
    };
    let mode = if picture.svga.unwrap_or(true) {
        "640×480"
    } else {
        "320×200"
    };
    format!("{size}, {mode}, {shader}, {cycles} cycles, {music}.")
}

/// Every option row that is not on the Play tab and has a window control.
fn picture_tab(ui: &mut egui::Ui, w: &mut Window) {
    let mut changed = false;
    for row in OPTIONS
        .iter()
        .filter(|row| !row.launcher_only && !matches!(row.key, "game" | "look"))
    {
        changed |= spec_row(ui, row, w.form.value_mut(row.key)).changed();
        ui.add_space(10.0);
    }
    if changed {
        w.form.picture_edited(w.screen);
    }
}

/// How the window ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Play was pressed; the settings are saved.
    Play,
    /// Closed without Play.
    Closed,
}

struct App<'a> {
    window: Window,
    fit: WindowFit,
    path: PathBuf,
    text: String,
    pad: PadNav,
    #[cfg(not(windows))]
    joysticks: rea_launcher_ui::pad::joystick::Joysticks,
    pending: Vec<Nav>,
    outcome: &'a mut Outcome,
}

/// Shows the settings window natively (Linux or Windows) and saves to `path`
/// when Play is pressed.
pub fn show(
    path: &Path,
    saved: Option<&str>,
    linux: bool,
    screen: Option<(u32, u32)>,
) -> Result<Outcome, String> {
    #[cfg(windows)]
    let (fit, resolved_screen) = {
        let scale = rea_launcher_win32::display::wine_dpi_scale();
        let scr = screen.or_else(rea_launcher_win32::display::screen_size);
        let fit = WindowFit::new(SIZE, rea_launcher_win32::wine::is_wine(), scr, scale)
            .with_native_fit(true);
        (fit, scr)
    };
    #[cfg(not(windows))]
    let (fit, resolved_screen) = (WindowFit::new(SIZE, false, screen, 1.0), screen);

    let options = fit.native_options(crate::WINDOW_TITLE);
    let text = saved.map_or_else(|| config::first_run_text(resolved_screen), str::to_owned);
    let mut outcome = Outcome::Closed;
    eframe::run_native(
        crate::WINDOW_TITLE,
        options,
        Box::new(|cc| {
            theme::install_with(&cc.egui_ctx, &PALETTE, &METRICS);
            let mut window = Window::new(&text, resolved_screen);
            window.linux = linux;
            #[cfg(windows)]
            {
                window.pick = || {
                    rea_launcher_win32::dialog::pick_folder("Choose the folder with HIOCTANE.EXE")
                };
            }
            window.hero = HERO_JPEG.and_then(|jpeg| widgets::load_jpeg(&cc.egui_ctx, "hero", jpeg));
            Ok(Box::new(App {
                window,
                fit,
                path: path.to_path_buf(),
                text: text.clone(),
                pad: PadNav::default(),
                #[cfg(not(windows))]
                joysticks: rea_launcher_ui::pad::joystick::Joysticks::new(),
                pending: Vec::new(),
                outcome: &mut outcome,
            }))
        }),
    )
    .map_err(|error| error.to_string())?;
    Ok(outcome)
}

impl App<'_> {
    fn save_and_close(&mut self, ctx: &egui::Context) {
        let text = self.window.form.save(&self.text);
        match fsx::write_atomic(&self.path, text) {
            Ok(()) => {
                *self.outcome = Outcome::Play;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Err(error) => {
                self.window.error = Some(format!("Cannot save the settings: {error}"));
            }
        }
    }
}

impl eframe::App for App<'_> {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        #[cfg(windows)]
        let buttons = rea_launcher_win32::xinput::buttons();
        #[cfg(not(windows))]
        let buttons = self.joysticks.buttons();
        let navs = self.pad.update(buttons);
        pad::inject(ctx, raw, &navs);
        self.pending.extend(navs);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.fit.first_frame(&ctx);
        for nav in std::mem::take(&mut self.pending) {
            match nav {
                Nav::Play => self.window.press_play(),
                Nav::NextTab => self.window.tab = self.window.tab.step(1),
                Nav::PreviousTab => self.window.tab = self.window.tab.step(-1),
                _ => {}
            }
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Enter))
            && !ctx.egui_wants_keyboard_input()
        {
            self.window.press_play();
        }
        draw(ui, &mut self.window);
        if std::mem::take(&mut self.window.play) {
            self.save_and_close(&ctx);
        }
        ctx.request_repaint_after(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{self, Settings};
    use crate::palette::{METRICS, PALETTE};
    use egui::Role;
    use rea_launcher::cfg::Resolution;
    use rea_launcher_ui::spec::rendered_keys;
    use rea_launcher_ui::testing::{self, Harness, Queryable};

    fn open(text: &str) -> Harness<'static, Window> {
        testing::harness(
            &PALETTE,
            &METRICS,
            Window::new(text, Some((1920, 1080))),
            draw,
        )
    }

    fn flags(args: &[&str]) -> Settings {
        let args = args.iter().map(|arg| (*arg).to_owned());
        config::parse_args(args).unwrap().0
    }

    #[test]
    fn the_window_has_a_control_for_every_option_and_no_other() {
        let mut ui = open("");
        ui.get_by_role_and_label(Role::Tab, "Picture").click();
        ui.run();
        spec::assert_parity(OPTIONS, &rendered_keys(&ui.ctx));
    }

    #[test]
    fn a_look_card_saves_what_its_flag_sets() {
        let mut ui = open("");
        ui.get_by_label("Steam Deck").click();
        ui.run();
        let saved = ui.state().form.settings();
        assert_eq!(saved.look, Some(Look::SteamDeck));
        let screen = ui.state().screen;
        let flag = flags(&["--look", "steam_deck"]);
        assert_eq!(saved.picture(screen), flag.picture(screen));
        assert_eq!(
            saved.picture(screen).resolution,
            Some(Resolution::Size(1280, 800))
        );
        assert!(testing::checked(&ui.get_by_label("Steam Deck")));
    }

    #[test]
    fn the_vsync_and_aspect_switches_save_what_their_flags_set() {
        let mut ui = open("vsync = on\naspect = on\n");
        ui.get_by_role_and_label(Role::Tab, "Picture").click();
        ui.run();
        ui.get_by_role_and_label(Role::Switch, "Keep 4:3 aspect")
            .click();
        ui.run();
        let vsync = ui.get_by_role_and_label(Role::Switch, "VSync");
        vsync.scroll_to_me();
        ui.run();
        ui.get_by_role_and_label(Role::Switch, "VSync").click();
        ui.run();
        let saved = ui.state().form.settings();
        assert_eq!(saved.vsync, Some(false));
        assert_eq!(saved.aspect, Some(false));
        let flag = flags(&["--vsync", "off", "--aspect", "off"]);
        assert_eq!(saved.vsync, flag.vsync);
        assert_eq!(saved.aspect, flag.aspect);
    }

    #[test]
    fn a_size_the_option_refuses_says_what_it_needs() {
        let mut ui = open("");
        ui.state_mut().form = Form::from_text("resolution = huge\n");
        ui.get_by_role_and_label(Role::Tab, "Picture").click();
        ui.run();
        assert!(ui.query_by_label_contains("Resolution: needs").is_some());
    }

    #[test]
    fn play_waits_for_a_known_game_and_an_unknown_one_is_refused() {
        let mut ui = open("");
        assert!(testing::disabled(
            &ui.get_by_role_and_label(Role::Button, "Play")
        ));

        let dir = std::env::temp_dir().join(format!("hioctane-ui-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(edition::GAME_EXE), b"not the game").unwrap();
        *ui.state_mut().form.value_mut("game") = dir.display().to_string();
        ui.run();
        let digest = rea_launcher::identify::hex(&rea_launcher::identify::sha256(b"not the game"));
        assert!(
            ui.query_by_label_contains(&digest).is_some(),
            "the SHA-256 is shown"
        );
        assert!(
            ui.query_by_label_contains(edition::UNKNOWN_EDITION_ISSUE)
                .is_some()
        );
        let play = ui.get_by_role_and_label(Role::Button, "Play");
        assert!(testing::disabled(&play));
        play.click();
        ui.run();
        assert!(!ui.state().play);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tabs_step_and_wrap() {
        assert_eq!(Tab::Play.step(1), Tab::Picture);
        assert_eq!(Tab::Play.step(-1), Tab::Picture);
        assert_eq!(Tab::Picture.step(1), Tab::Play);
    }
}
