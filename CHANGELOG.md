# Changelog

What changed for players, release by release. Releases up to 0.7.0 are
described on the GitHub releases page.

## Unreleased

## [0.13.3] - 2026-12-27

### Fixed

- Single-language installs (such as English-only copies missing
  `language\french.txt`, `german.txt`, `spanish.txt` or `italian.txt`) no
  longer crash with `0xC0000005` at `Rally.exe+0x0009b0e4` right after the
  Codemasters logo. `Rally.exe` (`0x004c1e64..0x004c1ec5`) loads all five
  language slots without null-checking slots 1..4; `runtime::sync` now fills
  missing language files inside the private runtime copy from the installed
  language file without modifying the read-only game folder, and
  `check_installed` rejects folders missing every `language\*.txt` file
  ([#18](https://github.com/akitaonrails/rea-colin-mcrae/issues/18)).

## [0.13.2] - 2026-12-21

### Fixed

- Cars with HD body textures (`hd-pack-4`: Subaru Impreza, Mitsubishi Lancer,
  Ford Escort Kit Car, Renault Maxi Megane, Peugeot 306 Maxi, VW Golf Kit Car
  and Skoda Felicia) now accumulate mud, gravel dust and snow during stages and
  clean back to crisp HD decals between stages, matching the seven non-HD cars.
  `cmrhooks.dll` (`F27`) previously bound the static HD body twin without
  propagating the dirt pixels `Rally.exe` paints into the `256x256` staging
  surface (`*(rec + 0x1c)`, `flags & 4 != 0`) or seeding stage mud shades into
  8-bit palettized HD car textures on dgVoodoo2
  ([#17](https://github.com/akitaonrails/rea-colin-mcrae/issues/17)).

## [0.13.1] - 2026-12-19

### Changed

- Updated `rea-launcher-sdk` to `v0.16.0`, resolving the default `Saved Games`
  folder through `SHGetKnownFolderPath` (`FOLDERID_SavedGames`).

### Fixed

- Fixed a `0xC0000005` crash at `0x00499840` in `Rally.exe` after the
  Championship end-of-rally / `"Congratulations"` transition when front-end HD
  artwork (`FE_TWINS`) reloaded or drew a 2D surface record whose arena slot
  had already been released by `0x00499A30`, and bypassed 3D texture-staging
  calls (`flags & 0x10 != 0`) in `cmr_hd_load_2d` while clearing front-end
  twin pairs during races
  ([#15](https://github.com/akitaonrails/rea-colin-mcrae/issues/15)).

## [0.13.0] - 2026-12-14

### Added

- Speed units: a new `units` option (`mph` or `kmh`, Picture tab) overrides the
  race HUD's language default, so English gameplay can show km/h (and the
  other languages can show mph) in both the common and classic gauges.

### Changed

- Updated `rea-launcher-sdk` to `v0.14.2`.

### Fixed

- On Windows 10 and 11, `cmrhooks.dll` now loads with the game, so a race
  resolution above 640x480 fills the screen instead of a small window in the
  top-left corner, with the menus and HUD scaled. The SDK's import edit left
  the hook's address slot empty on disk; Wine loaded the DLL anyway, Windows
  skipped it (rea-launcher-sdk v0.14.2,
  [#7](https://github.com/akitaonrails/rea-colin-mcrae/issues/7),
  [#14](https://github.com/akitaonrails/rea-colin-mcrae/issues/14)).
- Refused incomplete game folders (such as a bare patch executable or an
  unextracted disc `Setup` folder) when `qmixer.dll` or `ini\loading.pal` is
  missing alongside `Rally.exe`, instead of starting the game into a startup
  `0xC0000005` crash
  ([#12](https://github.com/akitaonrails/rea-colin-mcrae/issues/12)).
- Restored `cmrhooks.dll`'s unhandled-exception `crash.log` handler inside
  `WinMain` after Windows `ShimEng` / CRT startup and wrote `crash.log` next to
  the runtime `Rally.exe` regardless of the current working directory
  ([#12](https://github.com/akitaonrails/rea-colin-mcrae/issues/12)).
- Replaced the UTF-8 em dash in the generated `dgVoodoo.conf` comment header
  with plain ASCII while continuing to recognize files written by earlier
  releases.

## [0.12.1] - 2026-12-07

### Changed

- Updated `rea-launcher-sdk` to `v0.14.1`.

### Fixed

- On Windows, when starting `Rally.exe` fails with `os error 740`
  (`ERROR_ELEVATION_REQUIRED`, from a Windows compatibility rule or installer
  heuristic), the launcher now retries once with `__COMPAT_LAYER=RunAsInvoker`
  in the child's environment while keeping `HIGHDPIAWARE`. If Windows still
  refuses to start the game because `"Run this program as an administrator"`
  is turned on in `Properties -> Compatibility`, the error says which file to
  uncheck ([#12](https://github.com/akitaonrails/rea-colin-mcrae/issues/12)).
- Corrected the Polish eXtra Klasyka (2003) v1.5 `Rally.exe` SHA-256 listed in
  `docs/RESEARCH.md` and `docs/CONTRIBUTIONS.md` to match `edition.rs`.

## [0.12.0] - 2026-12-06

### Added

- Wheel pedals ([#11](https://github.com/akitaonrails/rea-colin-mcrae/issues/11)):
  throttle and brake now also come from a DirectInput wheel's pedals
  (Fanatec, Logitech, Thrustmaster…), through the SDK's wheel layer
  `rea_dinput.dll`, shipped and installed into the runtime folder. New
  options `wheel` (auto/on/off), `wheel_invert_throttle`,
  `wheel_invert_brake` and `wheel_log`, and a **Wheel** section in the
  Controls tab. A `rea_wheel.ini` calibration next to `launcher.cfg` is used
  when present.

### Changed

- Updated `rea-launcher-sdk` to `v0.13.0`, whose wheel layer has the pedal
  export the wheel pedals above need. Without a `rea_wheel.ini`, the layer
  uses the shared `wheel.ini` the rea arcade hubs and RAD Mobile's wheel
  wizard write (also under Wine on Linux, through `cmr-play`), and it finds
  pedals that read all zeros until they move (a Fanatec CSL DD standing
  still)
  ([akitaonrails/rea-launcher-sdk#5](https://github.com/akitaonrails/rea-launcher-sdk/issues/5)).

### Fixed

- On Windows, the menus could be white or stuck at 640x480 in a corner of the screen (seen on a Radeon RX Vega 56 with two monitors): the generated `dgVoodoo.conf` now draws through Direct3D 11 (`OutputAPI = d3d11_fl11_0`) with `FastVideoMemoryAccess = true`, the setting the reporter confirmed, for every graphics card. A `dgVoodoo.conf` you wrote yourself is still used as it is; delete it to get the new one ([#7](https://github.com/akitaonrails/rea-colin-mcrae/issues/7)).

## [0.11.2] - 2026-12-02

### Changed

- Updated `rea-launcher-sdk` to `v0.12.9`.

### Fixed

- On Windows 10 and 11 setups where `dgVoodoo.conf`'s `FullscreenAttributes = fake`
  left the game inside a 640×480 window in the top-left corner (such as
  dual-monitor *Extend these displays* or non-60 Hz desktop modes, [#7](https://github.com/akitaonrails/rea-colin-mcrae/issues/7)),
  the generated `dgVoodoo.conf` now uses normal fullscreen (`FullscreenAttributes`
  unset) while keeping vsync and hiding the watermark, and advertises the chosen
  race resolution through `[DirectXExt] ExtraEnumeratedResolutions` so DirectDraw
  always finds it.
- When you pick an unrecognised `Rally.exe` in the settings window and close the
  window without pressing Play, `launcher.log` now records the executable's byte
  size and full 64-character SHA-256 ([#10](https://github.com/akitaonrails/rea-colin-mcrae/issues/10)).

## [0.11.1] - 2026-12-01

### Changed

- Updated `rea-launcher-sdk` to `v0.12.8`.

### Fixed

- On Windows 10 and 11 with desktop scaling above 100% (such as 150%–300% on
  1440p and 4K displays), the intro and menus no longer sit inside a small
  box in the top-left corner while 3D stages fill the screen ([#7](https://github.com/akitaonrails/rea-colin-mcrae/issues/7),
  [#9](https://github.com/akitaonrails/rea-colin-mcrae/issues/9)): the
  launcher sets `~ HIGHDPIAWARE` on the runtime copy of `Rally.exe` unless
  you chose a compatibility mode yourself, and `cmrhooks.dll` enables native
  Per-Monitor-V2 DPI awareness at the start of `WinMain` before the game
  queries `GetSystemMetrics` and creates its window.
- On Windows 10 systems where Windows' Application Compatibility shim engine
  (`ShimEng`) overwrote `Rally.exe`'s registry IAT slots after
  `DLL_PROCESS_ATTACH`, `cmrhooks.dll` now re-applies its `HKCU` registry
  redirect at the start of `WinMain` (`F15`) before the game opens its
  `Codemasters\Rally\1.00` key ([#7](https://github.com/akitaonrails/rea-colin-mcrae/issues/7)).

## [0.11.0] - 2026-12-01

### Changed

- Choosing the **Original (1998)** look (`--look original` or `look = original`
  in `launcher.cfg`) now keeps the 1998 gamepad button order and turns trigger
  and road rumble off unless you override them yourself, matching a pure 1998
  baseline.

### Fixed

- In the game's own **Control Setup**, **Analogue Setup** and **Button Setup**
  screens, pressing `Escape` or the pad's Back button now backs out step by
  step instead of getting stuck, and pressing `Escape` while binding a control
  cancels the prompt instead of binding the `Escape` key (`F28`).
- Binding buttons in the game's **Button Setup** screen no longer picks up
  stray stick, trigger or D-pad directions on driving-button slots (`F28`,
  `F7`, `cmrhooks.dll`).
- The Codemasters copyright screen at start-up now shows under Proton and
  gamescope instead of staying black until the menus load (`F29`).

## [0.10.7] - 2026-11-27

### Added

- Recognized the Polish eXtra Klasyka (2003) v1.5 `Rally.exe` (`5f060a81…`, verified identical at all patch sites to Official EU v1.5; [#8](https://github.com/akitaonrails/rea-colin-mcrae/issues/8)).

## [0.10.6] - 2026-11-21

### Changed

- Replaced placeholder launcher icon with custom high-contrast 256×256 CMR 1/2.0 rally artwork for Windows executable and Linux AppImage shortcuts.

### Fixed

- On Windows the game could show up as a small window in the top-left
  corner of a black screen instead of filling it
  ([#7](https://github.com/akitaonrails/rea-colin-mcrae/issues/7)). The
  launcher's `dgVoodoo.conf` asked dgVoodoo2 for `ScalingMode =
  stretched_ar`, which the setup verified on Windows never had; it now
  leaves the scaling at dgVoodoo2's default, like that setup. A
  `dgVoodoo.conf` you wrote yourself is still used as it is.

## [0.10.5] - 2026-11-09

### Fixed

- On Windows without administrator rights the game could still crash at
  start-up (0xC0000005 at `0x49893a`) although `--check` said "Ready to
  play" ([#6](https://github.com/akitaonrails/rea-colin-mcrae/issues/6)).
  The launcher wrote the game's folders into the per-user VirtualStore copy
  of `HKLM\SOFTWARE\Codemasters\Rally\1.00` and counted on Windows to
  show it to the game, which it doesn't always do. Now the game's settings
  live in `HKCU\Software\Codemasters\Rally\1.00` and `cmrhooks.dll`
  gives that key to the game, so no administrator rights are needed and a
  key left by an old install can't win. The game's own language and
  first-run state come over from where it read them before. The launcher
  reads the values back before starting the game and stops with the reason
  if they aren't what the game will see; it never writes the VirtualStore
  and never asks for administrator rights.

## [0.10.4] - 2026-11-09

### Fixed

- The game no longer crashes before showing anything (0xC0000005 at
  `0x49893a`) when the launcher's copy of the game is in a folder with a
  path longer than 99 characters, as a portable install deep in a folder
  can be ([#5](https://github.com/akitaonrails/rea-colin-mcrae/issues/5)).
  The game can only read that many characters of its own folder from the
  registry; the launcher now gives it Windows' short name for the folder,
  and `--check` says when a folder can't work instead of "Ready to play".
- On Windows a `dgVoodoo.conf` you put in the launcher's copy of the game is
  used as it is; the launcher only rewrites its own.
- The README no longer says to set up dgVoodoo2 by hand: the launcher
  brings it.

## [0.10.3] - 2026-11-07

### Changed

- Updated rea-launcher-sdk to v0.4.4: the AppImage's portable Wine is now
  11.21, which fixes the startup crash on machines that cannot reserve
  ~64 GiB of address space (16 GB handhelds).

## [0.10.2] - 2026-11-07

### Fixed

- An unknown `Rally.exe` now shows its SHA-256 under the message on the
  Play tab, with a **Copy SHA-256** button, like a known edition does, so it
  can be pasted into the report form instead of retyped (issue #4). The
  window also says the game was found but the version is unknown, instead of
  asking for the game folder again.
- The README explains the keyboard: the game plays with it, how to pick it
  in the game's Options, and that the launcher's pad fixes only raise the
  throttle or the brake while a pad's trigger is pressed (issue #3).

## [0.10.1] - 2026-11-06

### Fixed

- Native Windows 10 and 11 now work out of the box without installing
  anything by hand:
  - **dgVoodoo2 2.87.6 (`DDraw.dll` and `D3DImm.dll`) is now bundled** in
    `dgvoodoo/` and installed into the runtime folder (`%LOCALAPPDATA%\CMRLauncher\Rally`)
    with a generated `dgVoodoo.conf` whenever the launcher runs on Windows.
    Previously, Windows 10 and 11's built-in `ddraw.dll` failed DirectDraw /
    `IDirect3D2` initialization or high-resolution mode switches and the game
    exited immediately after pressing Play unless the player had placed
    dgVoodoo2 into the runtime folder by hand.
  - **Legacy Windows DirectPlay is no longer required to start the game.**
    `Rally.exe` statically imported `DPLAYX.dll`, which is absent on Windows
    10 and 11 unless the legacy `DirectPlay` Windows Feature is enabled. The
    runtime copy now detaches the static `DPLAYX.dll` import and loads
    `<SystemDir>\dplayx.dll` dynamically only when it is installed on the
    system, falling back cleanly for single-player when it is not.
  - **Crash and fatal Windows exit codes are now reported in a dialog**
    pointing to `%LOCALAPPDATA%\CMRLauncher\launcher.log`, and the crash
    handler is installed as soon as `cmrhooks.dll` attaches (before `WinMain`
    starts) instead of waiting for the first race update.

## [0.10.0] - 2026-11-05

### Added

- Driving feel on the pad, with rumble on: the triggers shake when the
  wheels spin (right) and when braking hard, pulsing when the wheels lock
  (left); the pad knocks at each gear change, on landings (small jumps
  too) and on bumps, and buzzes faintly on rough ground and at the rev
  limiter. Trigger motors are reached through Windows.Gaming.Input; without
  it (Wine) the two main motors still work through XInput.
- `trigger_rumble` and `road_rumble` (Controls tab, `--trigger-rumble`,
  `--road-rumble`): switch the trigger feel or the road buzz off. Both on
  unless set off.

### Fixed

- The exact `Rally.exe` SHA-256 is written to `launcher.log` as soon as the
  settings window opens, and the Play tab shows it with a Copy button for an
  issue report, whether or not Play was pressed (issue #2).
- Native Windows with dgVoodoo2:
  - Any race resolution crashed in the menus: the front end locked
    images the game had already released. Their pixels are now copied
    while the game draws from them.
  - HD art crashed after the developer splash: the game's BMP reader steps
    24-bit rows by the width rounded to 4 pixels, so HD images of other
    widths were read sheared and past their end. They are laid out its way.
  - Entering a race with HD art crashed: on a device with palettized
    textures the texture loader copies an unset palette size for 24-bit
    images. Such HD textures (skies, panoramas) are now made 8-bit with
    their own palette; they had drawn black.
  - HD textures over 4096 pixels (the x4 sky) use the x2 picture.
  - With smooth textures, scenery went missing and parts of the car
    transparent: the mipmap levels of palettized textures were never
    filled. They are now.
- The HD menus ran near 20 fps at 4K: composing them is spread over helper
  threads (the game's own thread is pinned to one core, often an
  efficiency core on hybrid CPUs). About 80 fps now.

## [0.9.2] - 2026-11-05

A player's antivirus flagged the launcher on Windows. These changes make it
look like what it is, so antivirus programs are less likely to flag it.

### Changed

- The launcher no longer writes into the running game. It used to start
  the game paused and change it in memory, the way some malware does. Now
  each start writes the fixes into the launcher's own copy of the game
  (your game folder stays untouched), and Windows loads `cmrhooks.dll`
  with the game. Everything plays as before: checked in the real game
  with a race at 4K, the HD art, Alt+F4 and closing the window.
- `CMRLauncher.exe` and `cmrhooks.dll` now say what they are: name,
  version, publisher and the launcher's icon, as shown in Windows'
  Properties and Task Manager.
- If you go back to an older version later, delete `Rally.exe` from the
  launcher's copy of the game first (`%LOCALAPPDATA%\CMRLauncher\Rally`), or
  the older version refuses to start the game.
- Built on rea-launcher-sdk v0.4.3.

## [0.9.1] - 2026-11-03

From a test of the launcher on native Windows 10
([rea-launcher-sdk#1](https://github.com/akitaonrails/rea-launcher-sdk/issues/1)).

### Changed

- Updated rea-launcher-sdk to v0.4.2.
- `--check` while the settings window is open says to use the window and
  exits with 5, like every other option; before, it ran the check next to
  the window. While the game runs it says the game is already running,
  also with 5.

### Fixed

- A mistyped flag or a bad value (`--bogus-flag`, `--look invalid`) from
  a terminal is printed with the options and exits with 2 at once. Before,
  a message box taller than a 768-pixel screen opened too, and a script
  waited until someone pressed OK. Started without a terminal, it shows a
  short message that points to `--help`.
- The README says how to get past SmartScreen's "Windows protected your
  PC" for the unsigned launcher, and lists every registry entry the
  launcher writes, with how to remove them.

## [0.9.0] - 2026-11-03

### Changed

- Updated rea-launcher-sdk to v0.4.1.
- A second start that can't bring the open window forward says the game
  is already running and exits with 5 (it exited with 0). A start with
  options while the settings window is open asks you to use the window,
  also with 5. `cmr-play` reports both as "already running".
- Under `cmr-play`, an error in the settings-window run no longer shows
  a dialog of its own; the window or `cmr-play` reports it.

### Fixed

- Play is refused while the game from the launcher's copy still runs,
  even if the launcher that started it was killed; before, a second
  game could start over the same files.
- On a fresh Wine prefix the settings window opens at the first start
  (the launcher starts itself once more with OpenGL through GLX).

## [0.8.0] - 2026-11-02

### Added

- `--look original|enhanced|steam_deck` (and `look =` in `launcher.cfg`):
  every picture setting of that look at once; picture flags given with it
  win.
- `--scaler` sets the Linux scaler for one run, like every other option,
  and `cmr-play --play --scaler fsr --resolution 1280x720` uses it for
  gamescope without changing `launcher.cfg`.
- One launcher at a time: a second start brings the open window forward,
  or says the game is already running.
- An unknown `Rally.exe` is refused with its SHA-256 and a link to report
  it.

### Changed

- Built on [rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk)
  v0.3.3: the runtime copy, the saves mirror, `launcher.cfg` editing, the
  settings window's widgets, the Linux helper, packaging and CI are the
  shared code of the rea launchers.
- Saves: a save changed on one side since the last run wins. A session
  that ended before its saves were copied back (a crash, a killed game) no
  longer has those saves overwritten at the next start.
- Errors that stop the launcher show a dialog under `cmr-play`, the
  AppImage and Proton too; `--help` and `--check` print to the terminal.
- `--check` exits 1 for a `Rally.exe` it doesn't know.
- The settings window: every option has a one-line description; control
  borders and texts meet WCAG AA contrast; screen readers get every
  control's name, state and description; Play says why it is disabled.
- `launcher.log` is capped at 1 MiB.
- The first-run `launcher.cfg` lists every option commented out, with its
  values; files written by 0.7 read unchanged.
- The AppImage is named `CMRLauncher-<version>-x86_64.AppImage`.
- The looks carry the pad pedals: Original 1998 drives with the left
  stick only, as the game did; Enhanced and Steam Deck use the triggers
  and right stick. `gamepad_axes` and `close_quits` lose their window
  controls and stay as advanced `launcher.cfg` keys and flags; closing the
  window quits in every look. The pad's rumble and button layout share
  the Controls tab (the Buttons tab is gone).
- `language` has no window control any more: in the real game, rewriting
  the registry's `Language` changed nothing (the game keeps its own). The
  key stays, seeded into the registry when missing (advanced).

### Fixed

- Windows builds link with LLD (GNU ld 2.47 could leave imports
  unresolved).
- The runtime/game folder overlap check works on Windows paths under
  Wine (case, `\\?\` prefixes).
- The settings window opened a `launcher.cfg` with `look = enhanced` or
  `steam_deck` on the Original look, and Play then saved Original: it
  now opens on the file's look and saves that look's values.
- `cmr-play`: a look (`look =` in `launcher.cfg` or `--look`) with no
  resolution next to it left gamescope at 640×480 while the race was
  drawn at the look's size (Steam Deck 1280×800 in a 640×480 screen).
  gamescope now gets the look's size: Steam Deck 1280×800, Enhanced the
  screen, Original 640×480; `--resolution` still wins.
- `cmr-play`: a second start refused because another launcher holds the
  prefix no longer waits for that launcher's game to end before it
  returns.
- The settings window over a `launcher.cfg` that exists but can't be read
  (permissions, a lock) treated it as a first run, and Play wrote the
  template over it. The file is now left as it is, the window says so,
  and the run plays with the defaults, as without the window.
