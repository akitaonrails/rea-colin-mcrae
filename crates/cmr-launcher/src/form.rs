//! What the settings window shows and saves (E13), kept apart from the
//! drawing so it can be tested on any host.
//!
//! The window offers one choice first, the look: the original 1998 game,
//! an enhanced preset that fits the player's screen, or custom values. The
//! preset is never stored: the file keeps the individual settings (as the
//! command line and older launchers read them) and the look is worked out
//! from them when the window opens.

use std::path::PathBuf;

use rea_launcher::display::{STEAM_DECK_SCREEN, landscape};

use rea_launcher::wheel::dinput::Mode;

use crate::config::{self, HdArt, Scaler, Settings, TextureFilter, Units};

/// The picture settings the look presets cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Picture {
    /// `None`: the game's own sizes.
    pub resolution: Option<(u32, u32)>,
    pub widescreen: bool,
    /// Q16, 1.0 (`0x10000`) is the game's own.
    pub draw_distance: u32,
    pub texture_filter: TextureFilter,
    pub fps_limit: Option<u32>,
    pub vsync: Option<bool>,
    pub smooth_distance: bool,
    /// HD art (the pack that comes with the launcher, or a folder).
    pub hd_art: bool,
    /// The pad's triggers and right stick as pedals (`gamepad_axes`, F7):
    /// not a picture value, but part of what a look means (owner decision
    /// 2026-11-02). It has no control of its own; the key stays for the
    /// file and the command line.
    pub gamepad_axes: bool,
}

const ONE: u32 = 0x10000;

impl Picture {
    /// The game as it was.
    pub const ORIGINAL: Picture = Picture {
        resolution: None,
        widescreen: false,
        draw_distance: ONE,
        texture_filter: TextureFilter::Original,
        fps_limit: None,
        vsync: None,
        smooth_distance: false,
        hd_art: false,
        gamepad_axes: false,
    };

    /// The recommended look for a screen: its own size (on its long side
    /// first, as gamescope and a rotated monitor give the game a landscape
    /// screen), widescreen when it is wider than 4:3, smooth textures, a
    /// longer view eased between sections, and vsync.
    pub fn enhanced(screen: Option<(u32, u32)>) -> Picture {
        let resolution = screen.and_then(landscape);
        Picture {
            resolution,
            widescreen: resolution.is_some_and(|(w, h)| w * 3 > h * 4),
            draw_distance: ONE * 3 / 2,
            texture_filter: TextureFilter::Smooth,
            fps_limit: None,
            vsync: Some(true),
            smooth_distance: true,
            hd_art: true,
            gamepad_axes: true,
        }
    }
}

impl Picture {
    /// The Steam Deck's screen (1280x800, 16:10) with a light load for its
    /// battery: smooth textures, a slightly longer view, 60 frames a second.
    pub const STEAM_DECK: Picture = Picture {
        resolution: Some(STEAM_DECK_SCREEN),
        widescreen: true,
        draw_distance: ONE * 5 / 4,
        texture_filter: TextureFilter::Smooth,
        fps_limit: Some(60),
        vsync: Some(true),
        smooth_distance: true,
        hd_art: true,
        gamepad_axes: true,
    };
}

/// The look to recommend on a screen: Steam Deck on a Deck, else Enhanced.
pub fn recommended(screen: Option<(u32, u32)>) -> Look {
    if rea_launcher::display::is_steam_deck(screen) {
        Look::SteamDeck
    } else {
        Look::Enhanced
    }
}

impl Look {
    /// The look a `look` value (`config::LOOKS`) names.
    pub fn from_key(key: &str) -> Option<Look> {
        match key {
            "original" => Some(Look::Original),
            "enhanced" => Some(Look::Enhanced),
            "steam_deck" => Some(Look::SteamDeck),
            _ => None,
        }
    }

    /// The look's picture on a screen; `None` for Custom.
    pub fn picture(self, screen: Option<(u32, u32)>) -> Option<Picture> {
        match self {
            Look::Original => Some(Picture::ORIGINAL),
            Look::Enhanced => Some(Picture::enhanced(screen)),
            Look::SteamDeck => Some(Picture::STEAM_DECK),
            Look::Custom => None,
        }
    }
}

impl Picture {
    /// These picture values as settings: every picture key set (Original's
    /// as the game's own: unset, or `original`).
    pub fn settings(&self) -> Settings {
        Settings {
            resolution: Some(self.resolution.unwrap_or(config::ORIGINAL)),
            widescreen: Some(self.widescreen),
            draw_distance: (self.draw_distance != ONE).then_some(self.draw_distance),
            texture_filter: Some(self.texture_filter),
            fps_limit: Some(self.fps_limit.unwrap_or(0)),
            vsync: self.vsync,
            smooth_distance: Some(self.smooth_distance),
            hd_art: Some(if self.hd_art {
                HdArt::Bundled
            } else {
                HdArt::Off
            }),
            gamepad_axes: Some(self.gamepad_axes),
            ..Settings::default()
        }
    }
}

/// The settings a run uses: the file's over the look it names; then a
/// `--look` from the command line over those; then the other flags
/// (`sdk/docs/STANDARDS.md`: "Looks have a --look flag that sets all of
/// the look's values").
pub fn with_look(file: Settings, args: Settings, screen: Option<(u32, u32)>) -> Settings {
    let effective = args.look.or(file.look).and_then(Look::from_key);
    let picture = |look: Option<&str>| {
        look.and_then(Look::from_key)
            .and_then(|l| l.picture(screen))
            .map(|p| p.settings())
    };
    let mut base = match picture(file.look) {
        Some(look) => look.merged(file),
        None => file,
    };
    if let Some(look) = picture(args.look) {
        // A folder of HD art the file names stays chosen.
        let folder = matches!(base.hd_art, Some(HdArt::Folder(_))).then(|| base.hd_art.clone());
        base = base.merged(look);
        if let Some(folder) = folder.filter(|_| base.hd_on()) {
            base.hd_art = folder;
        }
    }
    let mut out = base.merged(args);
    // Original 1998 leaves pad buttons and synthesized rumble feel untouched
    // unless `launcher.cfg` or a flag explicitly chose them.
    if effective == Some(Look::Original) {
        out.buttons = out.buttons.or(Some(config::ORIGINAL_BUTTONS));
        out.trigger_rumble = out.trigger_rumble.or(Some(false));
        out.road_rumble = out.road_rumble.or(Some(false));
    }
    out
}

/// The pad button layouts (see `config::MODERN_BUTTONS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Original,
    Modern,
    Custom,
}

/// The game's pad buttons the window offers, by index (0-based), in the
/// order shown.
pub const ACTIONS: [(usize, &str); 7] = [
    (4, "Handbrake"),
    (5, "Gear up"),
    (3, "Gear down"),
    (2, "Change view"),
    (7, "Pause"),
    (0, "Select (menus)"),
    (1, "Back (menus)"),
];

/// Pad buttons by their WinMM number, named as on Xbox-style pads.
pub const PAD_BUTTONS: [(u8, &str); 10] = [
    (1, "A"),
    (2, "B"),
    (3, "X"),
    (4, "Y"),
    (5, "LB"),
    (6, "RB"),
    (7, "Back"),
    (8, "Start"),
    (9, "LS"),
    (10, "RS"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Original,
    Enhanced,
    SteamDeck,
    Custom,
}

/// Everything the window edits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    pub game: String,
    pub saves: String,
    /// The game's language (`None`: the game keeps its own).
    pub language: Option<String>,
    /// The race HUD's speed units (`None`: by the game's language).
    pub units: Option<Units>,
    pub picture: Picture,
    /// Remembered so a look picked by name stays picked even when its
    /// values match another (and "Custom" stays open while editing).
    pub look: Look,
    pub rumble: u32,
    /// The trigger and road feel (`trigger_rumble`, `road_rumble`): on
    /// unless the file says off.
    pub trigger_rumble: bool,
    pub road_rumble: bool,
    /// Closing the window quits (`close_quits`, F6): on in every look
    /// (STANDARDS "Clean exit"); no control, an older file's value is kept.
    pub close_quits: bool,
    pub scaler: Scaler,
    /// For the game's pad buttons 1..8, the physical button (0: its own).
    pub buttons: [u8; 8],
    pub layout: Layout,
    /// A folder `hd_art` names instead of the bundled pack, kept as is.
    pub hd_folder: Option<String>,
    /// Wheel pedals (`wheel`, issue #11): auto unless set.
    pub wheel: Mode,
    pub wheel_invert_throttle: bool,
    pub wheel_invert_brake: bool,
}

/// Choices offered for each picture setting, with their labels.
pub const DISTANCES: [(u32, &str); 6] = [
    (ONE, "1×"),
    (ONE * 5 / 4, "1.25×"),
    (ONE * 3 / 2, "1.5×"),
    (ONE * 2, "2×"),
    (ONE * 5 / 2, "2.5×"),
    (ONE * 3, "3×"),
];
pub const FRAME_RATES: [(Option<u32>, &str); 5] = [
    (None, "Original"),
    (Some(30), "30"),
    (Some(60), "60"),
    (Some(120), "120"),
    (Some(144), "144"),
];
pub const RUMBLES: [(u32, &str); 4] = [(0, "Off"), (30, "Light"), (60, "Medium"), (100, "Strong")];
/// `choices` with `current` added (labelled by `label`) when no chip has
/// it: a value saved from the file or the command line is shown, and kept.
pub fn with_value<T: PartialEq + Clone>(
    choices: &[(T, String)],
    current: &T,
    label: impl Fn(&T) -> String,
) -> Vec<(T, String)> {
    let mut out = choices.to_vec();
    if !out.iter().any(|(v, _)| v == current) {
        out.push((current.clone(), label(current)));
    }
    out
}

/// Race resolutions offered: the game's own, the screen's (when it is not
/// already listed), then common sizes.
pub fn resolutions(screen: Option<(u32, u32)>) -> Vec<(Option<(u32, u32)>, String)> {
    let common = [(1920, 1080), (2560, 1440), (3840, 2160)];
    let mut out = vec![(None, "Original".to_string())];
    if let Some(s) = screen.and_then(landscape)
        && !common.contains(&s)
    {
        out.push((Some(s), format!("Screen {}×{}", s.0, s.1)));
    }
    for (w, h) in common {
        let label = match h {
            1080 => "1080p",
            1440 => "1440p",
            _ => "4K",
        };
        out.push((Some((w, h)), label.to_string()));
    }
    out
}

impl Form {
    /// The window's starting state for saved settings on a screen.
    pub fn new(s: &Settings, screen: Option<(u32, u32)>) -> Form {
        let path = |p: &Option<PathBuf>| {
            p.as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default()
        };
        let picture = Picture {
            resolution: s.race_resolution(),
            widescreen: s.widescreen == Some(true),
            draw_distance: s.draw_distance.unwrap_or(ONE),
            texture_filter: s.texture_filter.unwrap_or(TextureFilter::Original),
            fps_limit: s.fps_cap(),
            vsync: s.vsync,
            smooth_distance: s.smooth_distance == Some(true),
            hd_art: s.hd_on(),
            gamepad_axes: s.gamepad_axes != Some(false),
        };
        Form {
            game: path(&s.game),
            saves: path(&s.saves),
            language: s.language.clone(),
            units: s.units,
            picture,
            look: Form::look_of(&picture, screen),
            rumble: s.rumble_strength(),
            trigger_rumble: s.trigger_rumble != Some(false),
            road_rumble: s.road_rumble != Some(false),
            close_quits: s.close_quits != Some(false),
            scaler: s.scaler.unwrap_or(Scaler::Linear),
            buttons: s.buttons.unwrap_or(config::DEFAULT_BUTTONS),
            layout: Form::layout_of(&s.buttons.unwrap_or(config::DEFAULT_BUTTONS)),
            hd_folder: match &s.hd_art {
                Some(config::HdArt::Folder(dir)) => Some(dir.display().to_string()),
                _ => None,
            },
            wheel: s.wheel.unwrap_or_default(),
            wheel_invert_throttle: s.wheel_invert_throttle == Some(true),
            wheel_invert_brake: s.wheel_invert_brake == Some(true),
        }
    }

    /// The form for a first run (no settings file yet): the template's
    /// settings with the Steam Deck look, which suits the HD art and runs
    /// lightly everywhere (owner decision, see `AGENTS.md`).
    pub fn first_run(screen: Option<(u32, u32)>) -> Form {
        let mut form = Form::new(&Settings::default(), screen);
        form.set_look(Look::SteamDeck, screen);
        form
    }

    /// The layout these buttons make.
    pub fn layout_of(buttons: &[u8; 8]) -> Layout {
        match *buttons {
            config::ORIGINAL_BUTTONS => Layout::Original,
            config::MODERN_BUTTONS => Layout::Modern,
            _ => Layout::Custom,
        }
    }

    /// Picks a layout; Custom keeps the current buttons to edit.
    pub fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
        match layout {
            Layout::Original => self.buttons = config::ORIGINAL_BUTTONS,
            Layout::Modern => self.buttons = config::MODERN_BUTTONS,
            Layout::Custom => {}
        }
    }

    /// The physical button that presses the game's button `k` (0-based).
    pub fn pad_button(&self, k: usize) -> u8 {
        match self.buttons[k] {
            0 => k as u8 + 1,
            b => b,
        }
    }

    /// Sets the physical button for the game's button `k`.
    pub fn set_pad_button(&mut self, k: usize, button: u8) {
        if self.pad_button(k) != button {
            // Spell out every button, so the others keep what they show.
            for i in 0..8 {
                self.buttons[i] = self.pad_button(i);
            }
            self.buttons[k] = button;
            self.layout = Form::layout_of(&self.buttons);
        }
    }

    /// The look these picture values make on a screen.
    /// The pedals don't count: a file's own `gamepad_axes` (an advanced
    /// key) wins over its look without making it Custom.
    pub fn look_of(picture: &Picture, screen: Option<(u32, u32)>) -> Look {
        let is = |look: Picture| {
            *picture
                == Picture {
                    gamepad_axes: picture.gamepad_axes,
                    ..look
                }
        };
        if is(Picture::ORIGINAL) {
            Look::Original
        } else if is(Picture::enhanced(screen)) {
            Look::Enhanced
        } else if is(Picture::STEAM_DECK) {
            Look::SteamDeck
        } else {
            Look::Custom
        }
    }

    /// Picks a look; Original sets the 1998 picture and controls, Enhanced
    /// and Steam Deck set theirs, Custom keeps the current values to edit.
    pub fn set_look(&mut self, look: Look, screen: Option<(u32, u32)>) {
        self.look = look;
        match look {
            Look::Original => {
                self.picture = Picture::ORIGINAL;
                self.set_layout(Layout::Original);
                self.trigger_rumble = false;
                self.road_rumble = false;
            }
            Look::Enhanced | Look::SteamDeck => {
                self.picture = match look {
                    Look::Enhanced => Picture::enhanced(screen),
                    _ => Picture::STEAM_DECK,
                };
                if self.layout == Layout::Original {
                    self.set_layout(Layout::Modern);
                }
                self.trigger_rumble = true;
                self.road_rumble = true;
            }
            Look::Custom => {}
        }
    }

    /// The settings file with this form's values written in; every other
    /// line (comments, keys the window doesn't show) is kept.
    pub fn save(&self, text: &str) -> String {
        let p = &self.picture;
        // The window saves every value on its own; a `look =` line would
        // win over them on the next read.
        let mut t = config::clear_key(text, "look");
        let mut put = |key: &str, value: Option<String>| {
            t = match &value {
                Some(v) => config::set_key(&t, key, v),
                None => config::clear_key(&t, key),
            };
        };
        let path = |s: &str| Some(s.trim().to_string()).filter(|s| !s.is_empty());
        put("game", path(&self.game));
        put("saves", path(&self.saves));
        put("language", self.language.clone());
        put("units", self.units.map(|u| u.key().into()));
        put("resolution", p.resolution.map(|(w, h)| format!("{w}x{h}")));
        put("widescreen", p.widescreen.then(|| "true".into()));
        put(
            "draw_distance",
            (p.draw_distance != ONE).then(|| config::factor_value(p.draw_distance)),
        );
        put("fps_limit", p.fps_limit.map(|f| f.to_string()));
        put("vsync", p.vsync.map(|v| v.to_string()));
        put(
            "texture_filter",
            match p.texture_filter {
                TextureFilter::Original => None,
                TextureFilter::Smooth => Some("smooth".into()),
                TextureFilter::Sharp => Some("sharp".into()),
            },
        );
        put("smooth_distance", p.smooth_distance.then(|| "true".into()));
        put(
            "hd_art",
            p.hd_art
                .then(|| self.hd_folder.clone().unwrap_or_else(|| "on".into())),
        );
        put("rumble", (self.rumble > 0).then(|| self.rumble.to_string()));
        // On is the default: only off is written.
        put(
            "trigger_rumble",
            (!self.trigger_rumble).then(|| "false".into()),
        );
        put("road_rumble", (!self.road_rumble).then(|| "false".into()));
        // On is the default: only off is written.
        put("gamepad_axes", (!p.gamepad_axes).then(|| "false".into()));
        put("close_quits", (!self.close_quits).then(|| "false".into()));
        put("scaler", Some(self.scaler.key().into()));
        put(
            "buttons",
            (self.buttons != config::DEFAULT_BUTTONS).then(|| config::buttons_value(&self.buttons)),
        );
        // Auto and off are the defaults: only what differs is written.
        put(
            "wheel",
            (self.wheel != Mode::Auto).then(|| self.wheel.key().into()),
        );
        put(
            "wheel_invert_throttle",
            self.wheel_invert_throttle.then(|| "true".into()),
        );
        put(
            "wheel_invert_brake",
            self.wheel_invert_brake.then(|| "true".into()),
        );
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Option<(u32, u32)> = Some((2560, 1440));

    fn form(text: &str) -> Form {
        Form::new(&Settings::parse_file(text).0, SCREEN)
    }

    /// The looks carry the pad pedals (owner decision 2026-11-02): the
    /// 1998 game drove with the left stick only; the others use triggers.
    /// Closing the window quits in every look (STANDARDS "Clean exit").
    #[test]
    fn the_looks_set_the_gamepad_pedals() {
        let run = |text: &str| with_look(Settings::parse_file(text).0, Settings::default(), SCREEN);
        assert_eq!(run("look = original\n").gamepad_axes, Some(false));
        assert_eq!(run("look = enhanced\n").gamepad_axes, Some(true));
        assert_eq!(run("look = steam_deck\n").gamepad_axes, Some(true));
        for look in ["original", "enhanced", "steam_deck"] {
            assert_ne!(
                run(&format!("look = {look}\n")).close_quits,
                Some(false),
                "{look}"
            );
        }
        // Given on its own, the advanced key wins over the file's look.
        assert_eq!(
            run("look = original\ngamepad_axes = on\n").gamepad_axes,
            Some(true)
        );
        // The window: picking Original saves the pedals off, Enhanced on.
        let mut f = form("");
        f.set_look(Look::Original, SCREEN);
        let orig = Settings::parse_file(&f.save("")).0;
        assert_eq!(orig.gamepad_axes, Some(false));
        assert_eq!(orig.buttons, Some(config::ORIGINAL_BUTTONS));
        assert_eq!(orig.trigger_rumble, Some(false));
        assert_eq!(orig.road_rumble, Some(false));
        f.set_look(Look::Enhanced, SCREEN);
        let enh = Settings::parse_file(&f.save("")).0;
        assert_ne!(enh.gamepad_axes, Some(false));
        assert_eq!(enh.buttons, None);
        assert_ne!(enh.trigger_rumble, Some(false));
        assert_ne!(enh.road_rumble, Some(false));
    }

    #[test]
    fn original_look_defaults_to_pure_1998_controls_unless_overridden() {
        let file = |t: &str| Settings::parse_file(t).0;
        let cli = |a: &[&str]| {
            Settings::parse_args(a.iter().map(|s| s.to_string()))
                .unwrap()
                .0
        };
        for s in [
            with_look(file("look = original\n"), Settings::default(), SCREEN),
            with_look(Settings::default(), cli(&["--look", "original"]), SCREEN),
            with_look(
                file("resolution = 1920x1080\nrumble = 60\n"),
                cli(&["--look", "original"]),
                SCREEN,
            ),
        ] {
            assert_eq!(s.gamepad_axes, Some(false));
            assert_eq!(s.buttons, Some(config::ORIGINAL_BUTTONS));
            assert_eq!(s.button_map(), [0; 12]);
            assert_eq!(s.trigger_rumble, Some(false));
            assert_eq!(s.road_rumble, Some(false));
        }
        // Explicit overrides in launcher.cfg or CLI flags still win.
        let cfg_override = with_look(
            file("look = original\nbuttons = modern\ntrigger_rumble = on\nroad_rumble = on\n"),
            Settings::default(),
            SCREEN,
        );
        assert_eq!(cfg_override.buttons, Some(config::MODERN_BUTTONS));
        assert_eq!(cfg_override.trigger_rumble, Some(true));
        assert_eq!(cfg_override.road_rumble, Some(true));

        let file_kept = with_look(
            file("buttons = 3,2,1,4,5,6,7,8\ntrigger_rumble = on\nroad_rumble = on\n"),
            cli(&["--look", "original"]),
            SCREEN,
        );
        assert_eq!(file_kept.buttons, Some([3, 2, 1, 4, 5, 6, 7, 8]));
        assert_eq!(file_kept.trigger_rumble, Some(true));
        assert_eq!(file_kept.road_rumble, Some(true));

        let cli_override = with_look(
            file("look = original\n"),
            cli(&[
                "--buttons",
                "modern",
                "--trigger-rumble",
                "on",
                "--road-rumble",
                "on",
            ]),
            SCREEN,
        );
        assert_eq!(cli_override.buttons, Some(config::MODERN_BUTTONS));
        assert_eq!(cli_override.trigger_rumble, Some(true));
        assert_eq!(cli_override.road_rumble, Some(true));
    }

    /// A launcher.cfg from 0.7 with the advanced keys set by hand keeps
    /// them through the window, and its look isn't turned into Custom.
    #[test]
    fn advanced_keys_from_an_older_file_are_kept() {
        let old = "resolution = original\ngamepad_axes = true\nclose_quits = false\n";
        let f = form(old);
        assert_eq!(f.look, Look::Original);
        let (s, _) = Settings::parse_file(&f.save(old));
        assert_ne!(s.gamepad_axes, Some(false));
        assert_eq!(s.close_quits, Some(false));
    }

    #[test]
    fn a_new_player_starts_with_the_original_game() {
        let f = form(&config::template());
        assert_eq!(f.look, Look::Original);
        // With nothing set the pedals keep their default, on; the
        // Original look itself turns them off.
        assert_eq!(
            f.picture,
            Picture {
                gamepad_axes: true,
                ..Picture::ORIGINAL
            }
        );
        assert!(f.close_quits);
        assert_eq!(f.rumble, 0);
    }

    #[test]
    fn enhanced_fits_the_screen() {
        let p = Picture::enhanced(Some((2560, 1440)));
        assert_eq!(p.resolution, Some((2560, 1440)));
        assert!(p.widescreen);
        // A rotated monitor still gives a landscape race; 4:3 is not wide.
        assert_eq!(
            Picture::enhanced(Some((1440, 2560))).resolution,
            Some((2560, 1440))
        );
        assert!(!Picture::enhanced(Some((1600, 1200))).widescreen);
        // Odd sizes are made even; a tiny or unknown screen keeps 640x480.
        assert_eq!(
            Picture::enhanced(Some((1366, 769))).resolution,
            Some((1366, 768))
        );
        assert_eq!(Picture::enhanced(Some((640, 480))).resolution, None);
        assert_eq!(Picture::enhanced(None).resolution, None);
    }

    #[test]
    fn the_look_is_worked_out_from_the_saved_values() {
        let mut f = form(&config::template());
        f.set_look(Look::Enhanced, SCREEN);
        let saved = f.save(&config::template());
        assert_eq!(form(&saved).look, Look::Enhanced);
        // One value off the preset: custom.
        let tweaked = config::set_key(&saved, "draw_distance", "2");
        assert_eq!(form(&tweaked).look, Look::Custom);
        // Back to the original removes every picture key.
        let mut g = form(&saved);
        g.set_look(Look::Original, SCREEN);
        let back = g.save(&saved);
        assert_eq!(form(&back).look, Look::Original);
        let (s, warnings) = Settings::parse_file(&back);
        assert!(warnings.is_empty(), "{warnings:?}");
        let pedals_off = Settings {
            gamepad_axes: Some(false),
            ..Settings::default()
        };
        assert_eq!(s.skipped_fixes(), pedals_off.skipped_fixes());
    }

    #[test]
    fn the_steam_deck_look_and_its_recommendation() {
        let mut f = form(&config::template());
        f.set_look(Look::SteamDeck, SCREEN);
        assert_eq!(f.picture.resolution, Some((1280, 800)));
        assert_eq!(form(&f.save(&config::template())).look, Look::SteamDeck);
        assert_eq!(recommended(Some((1280, 800))), Look::SteamDeck);
        assert_eq!(
            recommended(Some((800, 1280))),
            Look::SteamDeck,
            "the Deck's panel is portrait"
        );
        assert_eq!(recommended(SCREEN), Look::Enhanced);
        assert_eq!(recommended(None), Look::Enhanced);
    }

    #[test]
    fn custom_keeps_the_values_to_edit() {
        let mut f = form(&config::template());
        f.set_look(Look::Enhanced, SCREEN);
        f.set_look(Look::Custom, SCREEN);
        assert_eq!(f.picture, Picture::enhanced(SCREEN));
    }

    #[test]
    fn saving_keeps_comments_and_round_trips_every_field() {
        let mut f = form(&config::template());
        f.game = r"D:\Games\CMR".into();
        f.saves = r"Z:\home\me\saves".into();
        f.picture = Picture {
            resolution: Some((1920, 1080)),
            widescreen: true,
            draw_distance: ONE * 5 / 4,
            texture_filter: TextureFilter::Sharp,
            fps_limit: Some(144),
            vsync: Some(false),
            smooth_distance: true,
            hd_art: true,
            gamepad_axes: false,
        };
        f.rumble = 30;
        f.close_quits = false;
        f.scaler = Scaler::Fsr;
        let saved = f.save(&config::template());
        assert!(saved.contains("# Colin McRae Rally launcher settings."));
        let mut back = form(&saved);
        assert_eq!(back.look, Look::Custom);
        back.look = f.look;
        assert_eq!(back, f);
        let (_, warnings) = Settings::parse_file(&saved);
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    #[test]
    fn button_layouts_round_trip_and_custom_edits_spell_out_every_button() {
        let mut f = form(&config::template());
        assert_eq!(f.layout, Layout::Modern, "the default");
        assert_eq!(f.pad_button(4), 1, "modern handbrake on A");
        f.set_layout(Layout::Original);
        let saved = f.save(&config::template());
        assert!(
            saved.contains("buttons = original"),
            "a choice away from the default is written"
        );
        assert_eq!(form(&saved).layout, Layout::Original);
        assert_eq!(
            form(&saved).pad_button(4),
            5,
            "handbrake on its own button 5"
        );

        let mut g = form(&saved);
        g.set_pad_button(2, 3); // change view on X: what it is already
        assert_eq!(g.layout, Layout::Original, "no change");
        g.set_pad_button(2, 4); // change view on Y
        assert_eq!(g.layout, Layout::Custom);
        assert_eq!(g.buttons, [1, 2, 4, 4, 5, 6, 7, 8]);
        let saved = g.save(&config::template());
        assert!(saved.contains("buttons = 1,2,4,4,5,6,7,8"));
        assert_eq!(form(&saved).buttons, g.buttons);
        // Back to the default removes the key.
        g.set_layout(Layout::Modern);
        assert_eq!(Settings::parse_file(&g.save(&saved)).0.buttons, None);
    }

    #[test]
    fn every_scaler_is_offered_and_round_trips() {
        assert_eq!(config::SCALERS.len(), Scaler::ALL.len());
        for scaler in Scaler::ALL {
            assert!(config::SCALERS.iter().any(|(key, _)| *key == scaler.key()));
            let mut f = form(&config::template());
            f.scaler = scaler;
            let saved = f.save(&config::template());
            assert!(saved.contains(&format!("scaler = {}", scaler.key())));
            let (s, warnings) = Settings::parse_file(&saved);
            assert!(warnings.is_empty(), "{warnings:?}");
            assert_eq!(s.scaler, Some(scaler));
        }
        // gamescope's own filter names (`-F`)
        let keys: Vec<_> = Scaler::ALL.iter().map(|s| s.key()).collect();
        assert_eq!(keys, ["nearest", "pixel", "fsr", "linear"]);
        assert!(Settings::parse_file("scaler = blurry").1.len() == 1);
    }

    #[test]
    fn a_look_sets_every_picture_value_and_given_values_win() {
        let file = |t: &str| Settings::parse_file(t).0;
        let cli = |a: &[&str]| {
            Settings::parse_args(a.iter().map(|s| s.to_string()))
                .unwrap()
                .0
        };
        // `look = enhanced` in the file, one value of its own on top.
        let s = with_look(
            file("look = enhanced\ndraw_distance = 2\n"),
            Settings::default(),
            SCREEN,
        );
        assert_eq!(s.race_resolution(), Some((2560, 1440)));
        assert_eq!(s.draw_distance, Some(ONE * 2));
        assert!(s.hd_on() && s.widescreen == Some(true));
        // `--look original` beats the file's picture values...
        let s = with_look(
            file("resolution = 1920x1080\nhd_art = on\nrumble = 60\n"),
            cli(&["--look", "original"]),
            SCREEN,
        );
        assert_eq!(s.race_resolution(), None);
        assert!(!s.hd_on());
        let rumble_only = Settings {
            rumble: Some(60),
            gamepad_axes: Some(false),
            ..Settings::default()
        };
        assert_eq!(s.skipped_fixes(), rumble_only.skipped_fixes());
        // ...but not the flags given with it, nor what isn't a picture.
        let s = with_look(
            Settings::default(),
            cli(&["--look", "steam_deck", "--fps-limit", "30"]),
            SCREEN,
        );
        assert_eq!(s.race_resolution(), Some((1280, 800)));
        assert_eq!(s.fps_cap(), Some(30));
        // A look's values read back as that look in the window.
        let s = with_look(Settings::default(), cli(&["--look", "enhanced"]), SCREEN);
        assert_eq!(Form::new(&s, SCREEN).look, Look::Enhanced);
        // A folder of HD art stays the one chosen.
        let s = with_look(
            file("hd_art = D:\\hd\n"),
            cli(&["--look", "enhanced"]),
            SCREEN,
        );
        assert_eq!(s.hd_art, Some(HdArt::Folder("D:\\hd".into())));
        // Saving from the window drops the look line.
        let saved = Form::new(&s, SCREEN).save("look = enhanced\n");
        assert_eq!(Settings::parse_file(&saved).0.look, None);
    }

    #[test]
    fn the_screen_size_is_offered_once() {
        let r = resolutions(Some((2560, 1600)));
        assert_eq!(r[1], (Some((2560, 1600)), "Screen 2560×1600".to_string()));
        let listed = resolutions(Some((1920, 1080)));
        assert_eq!(
            listed
                .iter()
                .filter(|(r, _)| *r == Some((1920, 1080)))
                .count(),
            1
        );
        assert_eq!(resolutions(None).len(), 4);
    }

    #[test]
    fn a_first_run_starts_with_the_steam_deck_look_and_smooth_scaling() {
        let f = Form::first_run(SCREEN);
        assert_eq!(f.look, Look::SteamDeck);
        assert_eq!(f.picture, Picture::STEAM_DECK);
        assert_eq!(f.scaler, Scaler::Linear);
        // Saved and read back, it is still the Steam Deck look.
        assert_eq!(form(&f.save(&config::template())).look, Look::SteamDeck);
        // A settings file that chose another look keeps it.
        let mut f = form(&config::template());
        f.set_look(Look::Original, SCREEN);
        assert_eq!(form(&f.save(&config::template())).look, Look::Original);
    }
}
