#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod ui;
#[cfg(windows)]
mod win32;

#[cfg(windows)]
fn main() {
    let code = match app::run() {
        Ok(code) => code,
        Err(err) => {
            app::log_line(&format!("error: {err}"));
            app::fatal(&err);
            1
        }
    };
    std::process::exit(code as i32);
}

#[cfg(not(windows))]
fn main() {
    eprintln!("CMRLauncher is a Windows program; on Linux run it with Proton or Wine.");
    std::process::exit(2);
}

#[cfg(windows)]
mod app {
    use std::fs;
    use std::path::{Path, PathBuf};

    use cmr_launcher::config::{self, Settings};
    use cmr_launcher::form;
    use cmr_launcher::instance;
    use cmr_launcher::registry::{self, Reads};
    use cmr_launcher::{Image, dgvoodoo, edition, fixes, hdpack, plan, prepare, runtime, wheel};
    use rea_launcher::cfg::ArgError;
    use rea_launcher::log::Log;
    use rea_launcher::{cfg, fsx, paths};
    use rea_launcher_win32::gpu::{self, Glx};
    use rea_launcher_win32::instance::{self as win32_instance, SecondStart, Window};
    use rea_launcher_win32::report::{self, Audience, Run};
    use rea_launcher_win32::{display, process, wine, xinput};

    use crate::{ui, win32};

    const EXE: &str = "Rally.exe";
    const HOOKS_DLL: &str = "cmrhooks.dll";
    const TITLE: &str = instance::WINDOW_TITLE;

    fn home() -> PathBuf {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("CMRLauncher")
    }

    pub fn log_line(line: &str) {
        Log::new(home().join("launcher.log")).line(line);
    }

    /// Who sees this run's messages (the SDK's rule): under Wine (cmr-play,
    /// the AppImage, Proton) a person even with `--no-window`.
    fn audience() -> Audience {
        let args: Vec<String> = std::env::args().skip(1).collect();
        report::audience(Run::from_args(&args, cmr_launcher::COMMAND_FLAGS))
    }

    /// An error the launcher stops on: a dialog whenever a person may be
    /// watching, and printed (cmr-play's log).
    pub fn fatal(text: &str) {
        report::fatal(TITLE, text, audience().mode());
    }

    /// Information or a warning, routed like [`fatal`].
    fn note(text: &str, warning: bool) {
        report::note(TITLE, text, audience().mode(), warning);
    }

    /// A `launcher.cfg` next to the exe wins (portable installs); otherwise
    /// the one in the launcher's home folder.
    fn settings_path() -> PathBuf {
        let portable = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join(config::FILE_NAME)));
        match portable {
            Some(p) if p.is_file() => p,
            _ => home().join(config::FILE_NAME),
        }
    }

    /// `Saved Games\Colin McRae Rally` (`FOLDERID_SavedGames`, falling back
    /// to `%USERPROFILE%\Saved Games`), Windows' usual place for game saves
    /// (inside the prefix under Wine/Proton).
    fn default_saves() -> PathBuf {
        rea_launcher_win32::known_folder::saved_games()
            .unwrap_or_else(|| home().join("Saved Games"))
            .join("Colin McRae Rally")
    }

    fn find_game(settings: &Settings) -> Result<PathBuf, String> {
        if let Some(g) = &settings.game {
            return Ok(g.clone());
        }
        // A launcher placed in the game folder needs no argument.
        if let Some(dir) = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            && dir.join(EXE).is_file()
        {
            return Ok(dir);
        }
        Err(format!(
            "Tell the launcher where the game is: run it once with\n\n  CMRLauncher --game <folder with {EXE}>\n\nThe folder is remembered."
        ))
    }

    /// `--settings` exit codes for cmr-play: closed without playing, or no
    /// window could be shown (play with the saved settings).
    const WINDOW_CLOSED: u32 = 3;
    const WINDOW_UNAVAILABLE: u32 = 4;
    /// `--check` found an executable the launcher doesn't know.
    const CHECK_FAILED: u32 = 1;

    /// The settings file's text: `None` on a first run (no file yet).
    /// A file that cannot be read is never written over.
    fn read_settings(path: &Path) -> Result<Option<String>, String> {
        cfg::read_file(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
    }

    pub fn run() -> Result<u32, String> {
        let mut args = std::env::args().skip(1).peekable();
        if args.peek().map(String::as_str) == Some("--controllers") {
            args.next();
            let seconds = args.next().and_then(|s| s.parse().ok()).unwrap_or(30);
            win32::controllers(seconds, &mut |line| log_line(line));
            note(
                &format!(
                    "Controller report written to {}",
                    home().join("launcher.log").display()
                ),
                false,
            );
            return Ok(0);
        }
        log_line(concat!("CMRLauncher ", env!("CARGO_PKG_VERSION")));
        let settings_path = settings_path();
        let args: Vec<String> = std::env::args().skip(1).collect();
        let given = args.len();
        let (cli, switches) = match Settings::parse_args(args.iter().cloned()) {
            Ok(parsed) => parsed,
            Err(ArgError::Help(_)) => {
                note(&config::usage(), false);
                return Ok(0);
            }
            Err(e) => {
                // Answered like a command: printed to the terminal, a
                // dialog (a short one) only when nobody sees it. As a play
                // run it was a modal box a script with a typo waited on.
                log_line(&format!("error: {e}"));
                let mode = report::audience(Run::bad_command_line(&args)).mode();
                let dialog = report::route_here(mode).dialog;
                report::fatal(
                    TITLE,
                    &config::bad_command_line(&e.to_string(), dialog),
                    mode,
                );
                return Ok(report::BAD_COMMAND_LINE as u32);
            }
        };
        let switch = |name: &str| switches.iter().any(|s| s == name);
        let settings_only = switch("--settings");
        let linux = switch("--linux");
        let no_window = switch("--no-window");
        let check_only = switch("--check");
        let other_options = given > switches.len() || check_only;
        // The settings window: shown when started without options (a
        // double click), or alone with --settings (Linux: cmr-play shows
        // it, then starts the game in gamescope). Any other option skips
        // it.
        let shows_window = settings_only || (!other_options && !no_window);
        // One launcher at a time, held until the game this run starts has
        // ended: a second start brings the window forward or says the game
        // runs (`instance`); a run without the window never just brings it
        // forward. --check takes the instance like any action: with the
        // window open it is refused (exit 5), not run alongside.
        let action = win32_instance::is_action(&args, instance::ACTIONS) || !shows_window;
        let mut instance_guard = match win32_instance::single(instance::NAME) {
            Ok(guard) => Some(guard),
            Err(running) => {
                let second = running.second_start(action, Window::Own(TITLE));
                log_line(second.log_line());
                // A play-time message: the player started a second copy
                // and must see why nothing happened (printed for --check).
                if let Some(text) = second.message(instance::GAME) {
                    fatal(&text);
                }
                return Ok(instance::second_start_exit(second.exit_code(), settings_only) as u32);
            }
        };
        let template = config::template();
        if shows_window {
            // A window under Wine draws through OpenGL: GLX, not Wine 11's
            // default EGL (software on NVIDIA boxes without egl-x11). On a
            // fresh prefix the setting only applies to the next process, so
            // the launcher runs itself once more and this first start gets
            // the window too.
            match gpu::prefer_glx_or_restart(instance_guard.take()) {
                Glx::Restarted { exit_code } => {
                    log_line("Wine: OpenGL through GLX (UseEGL=N) set; started again");
                    return Ok(exit_code);
                }
                Glx::Ready { instance, warning } => {
                    instance_guard = instance;
                    if let Some(warning) = warning {
                        log_line(&format!("warning: {warning}"));
                    }
                }
            }
            let read = read_settings(&settings_path);
            let text = match &read {
                Ok(text) => Ok(text.as_deref()),
                Err(why) => Err(why.as_str()),
            };
            // The player reporting a problem needs the exact executable's
            // SHA-256: log it as soon as the window opens, before Play, and
            // on close if they picked a folder without pressing Play (#10).
            let saved_game = match text {
                Ok(Some(text)) => Settings::parse_file(text).0.game,
                _ => None,
            };
            if let Some(game) = saved_game.as_ref()
                && let Some(line) = cmr_launcher::window::describe_game(&game.display().to_string())
            {
                log_line(&line);
            }
            match ui::show(&settings_path, text, &template, linux) {
                Ok(ui::Outcome::Play) => {
                    log_line("settings window: play");
                    if settings_only {
                        return Ok(0);
                    }
                }
                Ok(ui::Outcome::Closed { game }) => {
                    if let Some(line) =
                        cmr_launcher::window::describe_game_if_changed(saved_game.as_deref(), &game)
                    {
                        log_line(&line);
                    }
                    log_line("settings window: closed");
                    return Ok(if settings_only { WINDOW_CLOSED } else { 0 });
                }
                Err(e) => {
                    // No window possible (no OpenGL): play with the saved
                    // settings.
                    log_line(&format!("settings window unavailable: {e}"));
                    if settings_only {
                        return Ok(WINDOW_UNAVAILABLE);
                    }
                }
            }
        }
        // Unreadable (not missing): played with the defaults, never
        // written over.
        let (existing, writable) = match read_settings(&settings_path) {
            Ok(text) => (text, true),
            Err(e) => {
                log_line(&format!("warning: {e}; left as it is"));
                (None, false)
            }
        };
        let file_text = existing.as_deref().unwrap_or(&template);
        let (saved, warnings) = Settings::parse_file(file_text);
        for w in &warnings {
            log_line(&format!("warning: {w}"));
        }
        let settings = form::with_look(saved.clone(), cli, display::screen_size());

        let game = find_game(&settings)?;
        let exe_bytes = fs::read(game.join(EXE))
            .map_err(|e| format!("cannot read {}: {e}", game.join(EXE).display()))?;
        let digest = edition::sha256(&exe_bytes);
        let edition = match edition::identify(&exe_bytes) {
            Ok(e) => e,
            Err(digest) => {
                let text = edition::refusal(&digest);
                if check_only {
                    log_line(&format!("check: {text}"));
                    note(&text, true);
                    return Ok(CHECK_FAILED);
                }
                return Err(text);
            }
        };
        let image = Image::parse(&exe_bytes)?;
        log_line(&format!(
            "game: {} ({}) [sha256 {}]",
            game.display(),
            edition.name,
            edition::to_hex(&digest)
        ));
        if let Err(text) = runtime::check_installed(&game, edition.name) {
            if check_only {
                log_line(&format!("check: {}", text.replace('\n', " ")));
                note(&text, true);
                return Ok(CHECK_FAILED);
            }
            return Err(text);
        }
        let rt = settings
            .runtime
            .clone()
            .unwrap_or_else(|| home().join("Rally"));
        let wine = wine::is_wine();
        let hooks_path = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join(HOOKS_DLL)));
        let hooks_present = hooks_path.as_ref().is_some_and(|p| p.is_file());
        if check_only {
            let failed = |text: &str| {
                log_line(&format!("check: {}", text.replace('\n', " ")));
                note(text, true);
                Ok(CHECK_FAILED)
            };
            // The folder the game reads back from the registry (issue #5);
            // before the first start the runtime folder doesn't exist yet.
            let root = match registry::root_for(
                &rt.display().to_string(),
                win32::short_path_ahead(&rt).as_deref(),
            ) {
                Ok(root) => root,
                Err(text) => return failed(&text),
            };
            // Where the game will read it, and whether it will see it
            // (issue #6).
            let env = plan::Env {
                wine,
                hooks: hooks_present,
                axes: [0; 16],
            };
            let plan = plan::plan(&settings, &env);
            let reads = Reads::of(plan.hooks);
            let machine_matches = reads == Reads::Machine
                && registry::read_back(reads, &plan.registry(&root)).is_ok();
            if let Err(text) = registry::check(reads, wine, machine_matches) {
                return failed(&text);
            }
            let text = format!(
                "Ready to play.\n\nGame folder: {}\nVersion: {}\nThe game reads its folders from {}",
                game.display(),
                edition.name,
                reads.describe()
            );
            log_line(&format!("check: {}", text.replace('\n', " ")));
            note(&text, false);
            return Ok(0);
        }

        paths::check_separate(&game, &rt)?;
        // A launcher that was killed released the instance, but its game
        // may still run from this runtime copy: never sync under it.
        if !process::find_running(&rt.join(EXE)).is_empty() {
            let busy = SecondStart::Busy;
            log_line(busy.log_line());
            fatal(&busy.message(instance::GAME).unwrap_or_default());
            return Ok(busy.exit_code() as u32);
        }
        let report = runtime::sync(&game, &rt)
            .map_err(|e| format!("cannot prepare {}: {e}", rt.display()))?;
        log_line(&format!(
            "runtime: {} ({} files copied)",
            rt.display(),
            report.brought
        ));
        for w in &report.warnings {
            log_line(&format!("warning: {w}"));
        }
        runtime::check_installed(&rt, edition.name)?;
        // The player's saves live outside the runtime copy; the game reads
        // and writes its own `save` folder, kept in step before and after.
        let saves = settings.saves.clone().unwrap_or_else(default_saves);
        let rt_save = runtime::save_dir(&rt).map_err(|e| format!("cannot prepare saves: {e}"))?;
        let saves_state = rt.join(runtime::SAVES_STATE);
        let mirror = runtime::saves_mirror(&rt_save, &saves, &saves_state);
        let moved = mirror
            .before()
            .map_err(|e| format!("cannot prepare the saves: {e}"))?;
        log_line(&format!(
            "saves: {} ({} files in, {} out)",
            saves.display(),
            moved.to_runtime.len(),
            moved.to_saves.len()
        ));

        if let Ok(listing) = runtime::list(&game)
            && let Some((len, rel)) = runtime::longest_path(&rt, &listing)
            && len > runtime::MAX_GAME_PATH
        {
            log_line(&format!(
                "warning: {rel} is {len} characters below the runtime folder; the game opens at most {}",
                runtime::MAX_GAME_PATH
            ));
        }

        // What this launch does to the game, from the settings alone
        // (`plan`, tested and snapshotted on the host).
        let env = plan::Env {
            wine,
            hooks: hooks_present,
            axes: win32::centred_axes(),
        };
        let plan = plan::plan(&settings, &env);

        // The game reads its folder back into a 100-byte buffer: a longer
        // path is written as its short name (issue #5).
        let long = rt.display().to_string();
        let root = registry::root_for(&long, win32::short_path(&rt).as_deref())?;
        if root != long.trim_end_matches('\\') {
            log_line(&format!(
                "runtime folder path is {} characters (the game reads at most {}): registry paths use {root}",
                long.chars().count(),
                registry::MAX_PATH_CHARS
            ));
        }
        // With the hook library the game reads the player's own key (issue
        // #6); it is in the import table whenever plan.hooks (the fix cave
        // always exists: F9).
        let reads = Reads::of(plan.hooks);
        registry::write(reads, plan.registry(&root))?;
        // On native Windows pick the faster of two GPUs and mark Rally.exe
        // high-DPI aware (#7, #9).
        if !wine {
            let exe = rt.join(EXE);
            match gpu::prefer_fast_gpu(&exe)
                .map(|w| w.then_some("Windows: high-performance GPU for the game"))
            {
                Ok(Some(what)) => log_line(what),
                Ok(None) => {}
                Err(e) => log_line(&format!("warning: {e}")),
            }
            match gpu::prefer_high_dpi(&exe)
                .map(|w| w.then_some("Windows: high-DPI mode for the game (~ HIGHDPIAWARE)"))
            {
                Ok(Some(what)) => log_line(what),
                Ok(None) => {}
                Err(e) => log_line(&format!("warning: {e}")),
            }
        }
        log_line(&format!(
            "registry written and read back: {}; wine: {wine}",
            reads.describe()
        ));

        // Remember the game folder; the rest of the file stays as written.
        if writable && (existing.is_none() || saved.game.as_ref() != Some(&game)) {
            let text = config::set_key(file_text, "game", &game.display().to_string());
            if let Err(e) = fsx::write_atomic(&settings_path, text) {
                log_line(&format!(
                    "warning: cannot write {}: {e}",
                    settings_path.display()
                ));
            }
        }

        if plan.hooks_missing {
            log_line(&format!(
                "warning: {HOOKS_DLL} not found next to the launcher; the options that need it are off"
            ));
        }
        let skip = &plan.skip;
        if !skip.is_empty() {
            log_line(&format!(
                "fixes turned off by settings: {}",
                skip.join(", ")
            ));
        }
        // HD art (F27): the set for this resolution, read by the hook
        // library; the pack that comes with the launcher is installed into
        // the runtime folder once.
        let bundled = match (&plan.hd_art, hooks_path.as_ref().and_then(|p| p.parent())) {
            (Some(config::HdArt::Bundled), Some(dir)) => {
                let started = std::time::Instant::now();
                match hdpack::install(&dir.join("hd"), &rt.join("hd")) {
                    Ok(at) => {
                        log_line(&format!(
                            "HD art pack ready in {} ({} ms)",
                            at.display(),
                            started.elapsed().as_millis()
                        ));
                        at
                    }
                    Err(e) => {
                        log_line(&format!("warning: HD art pack: {e}"));
                        PathBuf::new()
                    }
                }
            }
            _ => PathBuf::new(),
        };
        if let Some(set) = plan.hd_set(&settings, &bundled) {
            if set.is_dir() {
                // SAFETY: set before the game starts; no other thread reads
                // the environment yet.
                unsafe { std::env::set_var("CMR_HD_ART", &set) };
                log_line(&format!("F27 HD art from {}", set.display()));
            } else {
                log_line(&format!(
                    "warning: hd_art: {} doesn't exist (run cmr-hd upscale, see docs/UPSCALING.md)",
                    set.display()
                ));
            }
        }
        let pads: Vec<u32> = xinput::pads().iter().map(|p| p.slot).collect();
        log_line(&if pads.is_empty() {
            "XInput pads: none (rumble and separate trigger pedals need an Xbox-style pad; on 8BitDo pads use X-input mode)".to_string()
        } else {
            format!("XInput pads: {pads:?}")
        });
        let launcher_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));
        if let Some(line) =
            dgvoodoo::sync(&game, &rt, &launcher_dir.join("dgvoodoo"), &settings, wine)?
        {
            log_line(&line);
        }
        // Wheel pedals (issue #11): the SDK's wheel layer, read by F21.
        let calibration = fs::read_to_string(settings_path.with_file_name(wheel::FILE)).ok();
        let ini = plan
            .wheel
            .as_ref()
            .map(|setup| wheel::runtime_ini(setup, calibration.as_deref()))
            .unwrap_or_default();
        log_line(&wheel::sync(
            &game,
            &rt,
            &launcher_dir,
            &ini,
            plan.wheel.is_some(),
        )?);
        // Every fix goes into the runtime copy's executable, built afresh
        // from the player's file on each start, and the hook library into
        // its import table: Windows loads it with the game. Nothing is
        // written into the running game (antivirus heuristics flag that).
        let hooks = hooks_path.as_deref().filter(|_| plan.hooks);
        if let Some(path) = hooks {
            fsx::install_copy(path, &rt.join(HOOKS_DLL))
                .map_err(|e| format!("cannot copy {HOOKS_DLL} into {}: {e}", rt.display()))?;
        }
        let (patched, writes) = cmr_launcher::patched_exe(
            &image,
            edition.fixes.cave_size(skip),
            hooks.map(|_| cmr_launcher::Hooks {
                dll: HOOKS_DLL,
                table: fixes::F13_TABLE,
                exports: &fixes::F13_EXPORTS,
            }),
            |cave| {
                let mut writes = prepare(&image, edition.fixes, skip, cave)?;
                for line in plan.fill(&mut writes, cave) {
                    log_line(&line);
                }
                Ok(writes)
            },
        )?;
        for w in &writes {
            log_line(&format!(
                "{} applied at 0x{:08x} ({} bytes)",
                w.write.fix,
                w.write.address,
                w.write.bytes.len()
            ));
        }
        if hooks.is_some() {
            log_line(&format!("{HOOKS_DLL} loads with the game (import table)"));
        }
        fsx::write_atomic(&rt.join(EXE), &patched).map_err(|e| {
            format!(
                "cannot write the game's copy {}: {e}",
                rt.join(EXE).display()
            )
        })?;
        let code = process::Launch::new(rt.join(EXE)).cwd(&rt).run()?;
        log_line(&format!("game exited with {code} (0x{code:08x})"));
        // The hook library writes crash.log in the game's folder on a crash.
        let crash = rt.join("crash.log");
        let crashed = match std::fs::read_to_string(&crash) {
            Ok(report) => {
                let trimmed = report.trim().to_string();
                log_line(&format!("the game crashed: {trimmed}"));
                let _ = std::fs::remove_file(&crash);
                Some(trimmed)
            }
            Err(_) => None,
        };
        if settings.rumble_strength() > 0 {
            xinput::stop_rumble();
        }
        match mirror.after() {
            Ok(copied) => log_line(&format!("saves: {} files written back", copied.len())),
            Err(e) => log_line(&format!(
                "warning: saves not written back to {}: {e}",
                saves.display()
            )),
        }
        // The next launcher may start once the saves are back.
        drop(instance_guard);
        if let Some(report) = crashed {
            fatal(&format!(
                "The game crashed ({report}).\n\nDetails were written to:\n{}",
                home().join("launcher.log").display()
            ));
        } else if code >= 0xC000_0000 {
            fatal(&format!(
                "The game exited unexpectedly with Windows error 0x{code:08X}.\n\nDetails were written to:\n{}",
                home().join("launcher.log").display()
            ));
        }
        Ok(code)
    }
}
