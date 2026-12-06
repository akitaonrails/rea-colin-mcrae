//! Wheel pedals (issue #11). The game steers with a wheel through WinMM by
//! itself, but its throttle and brake come only from the hook library
//! (F21), which read XInput pads alone. The SDK's wheel layer,
//! `rea_dinput.dll` (`rea-launcher-dinput`), reads the wheel's pedals
//! through DirectInput after the calibration and hands them to
//! `cmrhooks.dll` through its `rea_dinput_pedals` export (an SDK release
//! newer than v0.12.9; with an older DLL the hook finds no export and the
//! pads keep working as before).
//!
//! On each start, when F21 runs and `wheel` isn't off, the DLL (shipped
//! next to `CMRLauncher.exe`) goes into the runtime folder with its
//! settings, [`FILE`]: the mode, the pedal inversions and the log from
//! `launcher.cfg`, and the pedal calibration when a `rea_wheel.ini` sits
//! beside `launcher.cfg` (written by a sibling launcher's Wheel tab, same
//! format). Without one, the layer takes the pedals' resting positions
//! once they have held for 2 s (the SDK's rest hold, from the first race;
//! they read released until then). Otherwise the launcher's copies are
//! taken out.

use std::fs;
use std::path::Path;

use rea_launcher::ledger::{Ledger, Outcome};
use rea_launcher::wheel::dinput::{HEADER, Mode, Profile, Setup};
use rea_launcher::wheel::rig;

use crate::config::Settings;

pub use rea_launcher::wheel::dinput::FILE;

/// The SDK's wheel layer, next to the launcher and in the runtime folder.
pub use rea_dinput::DLL;

/// The runtime folder's record of the files this module put there.
pub const OWNERSHIP_FILE: &str = ".cmr-launcher-wheel";

/// The layer's [`FILE`] for this run: the setup (`Settings::wheel_setup`), and the calibration
/// from `calibration` (the text of a [`FILE`] beside `launcher.cfg`).
pub fn runtime_ini(setup: &Setup, calibration: Option<&str>) -> String {
    let profile = calibration.and_then(Profile::from_cfg);
    rig::save("", setup, profile.as_ref(), HEADER)
}

/// Whether the layer goes into the game: `wheel` isn't off and F21 (the
/// hook that writes the pedals) runs.
pub fn wanted(settings: &Settings, f21: bool) -> bool {
    f21 && settings.wheel != Some(Mode::Off)
}

/// Puts [`DLL`] (from `bundled_dir`) and its [`FILE`] into `runtime` when
/// `want`, or takes the launcher's copies out. The `launcher.log` line.
pub fn sync(
    game: &Path,
    runtime: &Path,
    bundled_dir: &Path,
    ini: &str,
    want: bool,
) -> Result<String, String> {
    let mut ledger = Ledger::load(game, runtime, OWNERSHIP_FILE);
    let bundled = fs::read(bundled_dir.join(DLL)).ok();
    let error = |name: &'static str| {
        move |e: std::io::Error| {
            format!("wheel: cannot update {name} in {}: {e}", runtime.display())
        }
    };
    if !want || bundled.is_none() {
        let known: Vec<&[u8]> = bundled.as_deref().into_iter().collect();
        ledger.take_out(DLL, &known).map_err(error(DLL))?;
        ledger.take_out(FILE, &[]).map_err(error(FILE))?;
        return Ok(if want {
            format!("wheel: {DLL} not found next to the launcher; pedals from XInput pads only")
        } else {
            "wheel: off; pedals from XInput pads only".to_string()
        });
    }
    let dll = bundled.unwrap_or_default();
    for (name, bytes) in [(DLL, dll.as_slice()), (FILE, ini.as_bytes())] {
        if ledger.install(name, bytes, &[bytes]).map_err(error(name))? == Outcome::NotOurs {
            return Ok(format!(
                "wheel: {} is not the launcher's; left alone, pedals from XInput pads only",
                runtime.join(name).display()
            ));
        }
    }
    Ok(format!(
        "wheel: {DLL} and {FILE} ready (mode {}); a wheel's pedals drive with the pads'",
        Setup::from_cfg(ini).mode.key()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rea_launcher::wheel::{DeviceId, DeviceState};
    use std::path::PathBuf;

    fn temp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("cmr-wheel-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn settings(text: &str) -> Settings {
        Settings::parse_file(text).0
    }

    #[test]
    fn the_runtime_file_holds_the_settings_and_the_calibration() {
        let s = settings("wheel = on\nwheel_invert_brake = on\nwheel_log = on\n");
        let text = runtime_ini(&s.wheel_setup(), None);
        assert!(text.starts_with(&format!("# {HEADER}\n")), "{text}");
        let setup = Setup::from_cfg(&text);
        assert_eq!(setup.mode, Mode::On);
        assert!(setup.wheel.invert_brake && !setup.wheel.invert_accel && setup.log);
        assert_eq!(setup.wheel.device, "", "the layer picks the wheel");
        assert!(Profile::from_cfg(&text).is_none());

        // A sibling launcher's calibration of a Fanatec CSL DD, whose
        // pedals rest at the positive end (issue #11).
        let csl = DeviceId {
            name: "FANATEC CSL DD".into(),
            vid: 0x0eb7,
            pid: 0x0020,
            guid: "{csl}".into(),
        };
        let resting = DeviceState {
            axes: vec![0, 32_767, 32_767, 0, 32_767],
            buttons: vec![false; 8],
        };
        let calibration = Profile::guess(csl, &resting, None).to_cfg("", "");
        let text = runtime_ini(&settings("").wheel_setup(), Some(&calibration));
        assert_eq!(Setup::from_cfg(&text).mode, Mode::Auto);
        assert_eq!(Profile::from_cfg(&text), Profile::from_cfg(&calibration));
    }

    #[test]
    fn the_layer_goes_in_only_with_f21_and_the_wheel_not_off() {
        assert!(wanted(&settings(""), true));
        assert!(wanted(&settings("wheel = on\n"), true));
        assert!(!wanted(&settings("wheel = off\n"), true));
        assert!(!wanted(&settings(""), false));
    }

    #[test]
    fn installs_and_takes_out_its_files() {
        let root = temp("sync");
        let (game, rt, bundled) = (root.join("game"), root.join("rt"), root.join("launcher"));
        for d in [&game, &rt, &bundled] {
            fs::create_dir_all(d).unwrap();
        }
        let ini = runtime_ini(&settings("").wheel_setup(), None);
        // Not bundled: nothing goes in.
        let line = sync(&game, &rt, &bundled, &ini, true).unwrap();
        assert!(line.contains("not found"), "{line}");
        assert!(!rt.join(DLL).exists());

        fs::write(bundled.join(DLL), b"layer").unwrap();
        let line = sync(&game, &rt, &bundled, &ini, true).unwrap();
        assert!(line.contains("ready (mode auto)"), "{line}");
        assert_eq!(fs::read(rt.join(DLL)).unwrap(), b"layer");
        assert_eq!(fs::read_to_string(rt.join(FILE)).unwrap(), ini);

        // Rewritten with new settings, then taken out when off.
        let on = runtime_ini(&settings("wheel = on\n").wheel_setup(), None);
        sync(&game, &rt, &bundled, &on, true).unwrap();
        assert_eq!(fs::read_to_string(rt.join(FILE)).unwrap(), on);
        let line = sync(&game, &rt, &bundled, &on, false).unwrap();
        assert!(line.contains("off"), "{line}");
        assert!(!rt.join(DLL).exists() && !rt.join(FILE).exists());

        // A player's own DLL of that name stays.
        fs::write(rt.join(DLL), b"theirs").unwrap();
        let line = sync(&game, &rt, &bundled, &ini, true).unwrap();
        assert!(line.contains("not the launcher's"), "{line}");
        assert_eq!(fs::read(rt.join(DLL)).unwrap(), b"theirs");
        fs::remove_dir_all(root).unwrap();
    }
}
