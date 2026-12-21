# Runtime notes

Observations from running the user's own game. Each entry: date, setup, what
was seen. Static facts live in the parked reconstruction's documents (kept outside this repository) and local notes.

## 2026-12-21: issue #17, dynamic car body mud, dust and snow on HD twins (F27)

Reporter on Windows 11 23H2 observed that with the HD art pack enabled, seven
cars accumulated mud and dust during stages (Toyota Celica, Audi Quattro, Ford
RS200, Ford Escort Mk2, Seat Ibiza, Toyota Corolla and Ford Escort WRC) while
the other seven cars stayed spotless (Subaru Impreza, Mitsubishi Lancer, Ford
Escort Kit Car, Renault Maxi Megane, Peugeot 306 Maxi, VW Golf Kit Car and
Skoda Felicia).

Disassembly of `Rally.exe` (`0eb6ea96...`) confirmed that `0x454370..0x45464d`
loads each car's main body texture via `0x499ef0(bmp, flags)` with
`flags & 4 != 0`, which retains the `256x256` system-memory staging surface in
`*(rec + 0x1c)` and staging `IDirect3DTexture2*` in `*(rec + 0x20)`. During
driving (`0x458170`), `Rally.exe` splatters mud/dust/snow pixels directly into
`*(game_rec + 0x1c)` and uploads them to `*(game_rec + 0x18)` in `0x4585c0`
(`0x458637`), and restores clean pixels between stages in `0x4538b0`. The
seven spotless cars are the exact seven cars in `hd-pack-4` that have an
upscaled HD body twin (`512x512` or `1024x1024`), where `hd_set_render_state`
bound `twin_handle` without syncing `*(game_rec + 0x1c)` onto
`*(twin_rec + 0x1c)`.

`cmrhooks.dll` now seeds `Rally.exe`'s stage mud/dust/snow RGB shades
(`0x4f18b0..0x4f18d4`) and the original 8-bit car palette into `hd::to_8bit`
for `flags & 4 != 0` textures on palettized devices (dgVoodoo2), snapshots the
initial clean `game` and `twin` staging surfaces on load, checks a 64-bit
staging row checksum once per frame per car body twin, propagates dirtied
pixels and stage-clean restorations onto `twin`'s staging surface, uploads via
`IDirect3DTexture2::Load`, and regenerates `F18` mipmaps on `twin`'s GPU
texture. Pending visual confirmation on native Windows 11 + dgVoodoo2.


## 2026-12-07: speed units (F30), reported by the contributor (PR #13)

The `units` option (`mph`/`kmh`, Picture tab) patches three branches in
`FUN_0045f530` and `FUN_00464130`: the `MPH`/`KPH` inset at `0x45f604` and
the two `qmul(speed, 0x19c28)` km/h multipliers at `0x464244`/`0x464338`.
The addresses and the two gauge paths come from the parked reconstruction
(`rea.official-eu.race-hud-prepare`), and the bytes were checked against the
community-patched EU v1.5 executable (`75 3b` at `0x45f604`, `74 0e` at the
other two; on review, 2026-12-14, these are the only tests of the language
bits `[0xd3ca80]+0x18 & 7` in the file). The contributor ran the override in
the real game on 2026-12-07 (their desktop, AppImage Wine 11.21, Original
look: 640×480, no HD art) and reports the Rally School speeds correct. English with `units = kmh` shows the KPH inset and km/h numbers;
the number is the mph value times 1.609344, truncated (30 → 48, 50 → 80,
100 → 160). The Enhanced look's 1920×1080 stage is black on this host
without gamescope; that is the separate display-mode path, not F30.

Rally School is enough to compare the multiplier without a full stage: drive
at a steady speed, note the number with `units = mph`, then repeat at the
same speed with `units = kmh`. A number that changed by 1.8× would mean the
classic gauge's `speed * 180 / 100` was read as the display value rather
than the needle position; a label that stayed `MPH` would mean only the
multiplier branch took the patch. Neither happened in the contributor's run.

## 2026-12-06: issue #7, Direct3D 11 with fast video memory access — confirmed by the reporter on Windows 10

Issue #7's reporter (Windows 10, Radeon RX Vega 56, two monitors, 1920x1080
at 64 Hz, launcher 0.11.2) found that the menus draw normally with their
own `dgVoodoo.conf` holding `OutputAPI = d3d11_fl11_0` and, under
`[DirectX]`, `FastVideoMemoryAccess = true`; with the same file and
`FastVideoMemoryAccess = false` the menus stay broken (white 2D, the
640x480 front end in a corner), as they are with `bestavailable`
(Direct3D 12 on 2.87.6). Their in-race video (a GitHub upload) was not
opened by us; alt-tabbing sometimes stretches the picture over both
screens or leaves white lines at the right and bottom: not addressed yet.

`dgvoodoo::conf` now writes those two values for every GPU. Not AMD-only:
the launcher can't tell which adapter dgVoodoo presents on (issue #6 had
an RTX 4090 and a Radeon 780M in one PC), and feature level 11_0 is what
every Direct3D 11 GPU offers. The one Windows 11 + NVIDIA setup verified
before (2026-11-03) used `bestavailable` without fast video memory access;
it has not been re-run with the new file.

Checked headless under Wine 11 with the bundled dgVoodoo2 2.87.6
`DDraw.dll` and a probe reading `GetDeviceIdentifier`
(`.work/probe7/`, not committed): the generated file, with `VideoCard`
set to `geforce_ti_4800` so the result shows, is accepted (vendor 10de,
device 0280), and a bad `FastVideoMemoryAccess` value makes dgVoodoo
reject the whole file (vendor 0), so both keys are read and valid. A
probe of the 2D path (lock a video-memory surface, `Blt` it to the back
buffer, read it back) crashes in `CreateSurface` of the primary surface
under Wine for every configuration, old and new, with Wine's or DXVK's
Direct3D 11, so the 2D path itself is verified only by the reporter.

## 2026-12-02: issue #7 follow-up, `FullscreenAttributes = fake` on dual-monitor / 64 Hz Windows 10

Issue #7's reporter tested four configurations on Windows 10 (Radeon Vega 56,
dual monitors in *Extend these displays*, primary 1920x1080 at 64 Hz, desktop
scaling 100%, launcher 0.10.6 → 0.11.1):

1. `ScalingMode = stretched_ar` + `FullscreenAttributes = fake` (0.10.6): 640x480 white box at top-left.
2. No `ScalingMode` + `FullscreenAttributes = fake` (0.10.7, 0.11.1): 640x480 white box at top-left (`0x49893a` startup crash resolved by 0.11.1's `F15` `cmr_startup` registry redirect; clean exit 0).
3. Player's hand-edited `dgVoodoo.conf` with `FullscreenAttributes = empty`: dgVoodoo2 2.87.6 rejects `"empty"` as an unknown enum token and falls back to its built-in defaults (`FullscreenAttributes =` unset and no `ScalingMode`), which rendered the full 1920x1080 3D race (with dgVoodoo's default watermark and `ForceVerticalSync = false` tearing).

That isolates `FullscreenAttributes = fake` as the second independent trigger of the 640x480 top-left window on native Windows (alongside `ScalingMode = stretched_ar`): fake fullscreen keeps the desktop mode without switching display modes, leaving DirectDraw clipped to the initial 640x480 window on multi-monitor / 64 Hz setups. `dgvoodoo::conf` now omits `FullscreenAttributes = fake` on native Windows (matching `rea-colin-mcrae-4`) while keeping `ForceVerticalSync` and `dgVoodooWatermark = false`, and writes `[DirectXExt] ExtraEnumeratedResolutions = WxH` when a race resolution is set so `F10`/`F16`'s `SetDisplayMode` always finds the chosen resolution. Verified accepted by dgVoodoo2 2.87.6's `DDraw.dll` under headless Wine (`ddid.exe`).

## 2026-11-19: issue #7, a small window in the top-left corner on Windows — not verified on Windows

Two players' native Windows saw the game as a small window in the
top-left corner of a black screen with the launcher's own
`dgVoodoo.conf`: issue #7 (Windows 10, Radeon Vega 56, 1920x1080, launcher
0.10.5, official EU v1.5 `0eb6ea96…`; the music plays, the 640x480 box
stays white) and issue #6 (Windows 11, RTX 4090 with an idle Radeon 780M,
3840x2160, "presents as a small window in the top-left rather than filling
the screen"). With issue #7's own file the dgVoodoo watermark shows, and
`OutputAPI = d3d11_fl11_0`, `d3d11_fl10_1` and no `FullscreenAttributes`
changed nothing: dgVoodoo draws, so it is not the Direct3D 12 output.

The only file ever verified on Windows (2026-11-03) had no `ScalingMode`
line (dgVoodoo's default, `unspecified`). The generated file has had
`ScalingMode = stretched_ar` since the wrapper was bundled (v0.10.1,
`4a31663`), never run on Windows, and issue #7's test file kept it. The
generated file now leaves `ScalingMode` out, as the verified one did.
Pending: a player's confirmation on Windows.

Ruled out under Wine 11.22 in headless gamescope, with a probe that loads
the bundled `DDraw.dll` and reads `GetDeviceIdentifier`
(`.work/issue7/ddid.exe`): the generated file is parsed (its `VideoCard`
changes the reported vendor/device: `0000:0000` without a file,
`10de:0280` with `geforce_ti_4800`), with or without dgVoodoo's
`Version = 0x287` line and with the em dash in its first comment line. A
second probe with the game's window (`WS_EX_TOPMOST`, `WS_POPUP |
WS_SYSMENU`, desktop size, maximized; `SetCooperativeLevel(0x451)`,
`SetDisplayMode(640, 480, 16)`) kept 1920x1080 with `stretched_ar` and
shrank to 640x400 at the top left without it, the opposite of the two
Windows reports, so Wine's window handling doesn't predict Windows here;
dgVoodoo then crashes in `CreateSurface` under Wine, as before (THIN_APP_PLAN).

From the game (`46500c8e…`): the fullscreen flag `0x5022f4` is 1 and is only
ever read; the window is created at desktop size (`FUN_004987b0`), and
the fullscreen path never moves or resizes it (`FUN_00498020`:
`SetCooperativeLevel` with `DDSCL_FULLSCREEN | DDSCL_EXCLUSIVE |
DDSCL_ALLOWMODEX | DDSCL_MULTITHREADED`, `SetWindowPos` only in the dormant
windowed mode). Whatever makes the window 640x480 happens outside the game.
The class brush is `NULL_BRUSH`, so nothing paints the window when
dgVoodoo doesn't.

## 2026-11-09: issue #6, the registry key the game reads — fixed, verified headless; native Windows pending

A player's native Windows 11 (build 26300, launcher not elevated, runtime
folder of 19 characters) crashed at `0x49893a` like issue #5. `launcher.log`:
"registry written (HKCU VirtualStore)". The values were in
`HKCU\Software\Classes\VirtualStore\MACHINE\SOFTWARE\WOW6432Node\Codemasters\Rally\1.00`,
HKLM had none, and the game read nothing; with HKLM seeded by hand, or the
launcher elevated (it then writes HKLM), the game ran.

Cause: on access denied the launcher wrote the VirtualStore copy itself
(SDK `Key::machine_or_virtual_store`) and counted on UAC registry
virtualization to show it to the game. Microsoft documents virtualization
as an interim compatibility measure, only for 32-bit interactive processes
without `requestedExecutionLevel` in their manifest, and switchable off by
policy and per key ("Registry Virtualization", learn.microsoft.com). The
game as we start it qualifies as far as we can see: `Rally.exe` has no
manifest (resources: icons, group icon, version only), the runtime copy
gains only the `.rea` section and the `.reaimp` import (no resources), no
`Rally.exe.manifest` is copied, and it starts through a plain
`CreateProcessW` with no compatibility layer. Why it wasn't virtualized on
that machine is unknown (Task Manager's "UAC virtualization" column for
`Rally.exe` and the `EnableVirtualization` policy would tell); the point is
that the launcher depended on something it can't control or check, and
nothing read the values back.

How the game reads the key (`0x496740`, `0x496890`, `0x496b50`):
`RegOpenKeyExA(HKLM, "SOFTWARE", KEY_READ)`, then `Codemasters`, `Rally`,
`1.00`, each relative to the last handle, then `RegQueryValueExA`. It sets
`Initialised` through `RegOpenKeyA(HKLM, "Software")` … and
`RegSetValueExA` (`0x4bf359`). Fix: `cmrhooks.dll` points the
`RegOpenKeyA`/`RegOpenKeyExA` IAT slots (`0x4e6000`, `0x4e6008`) at hooks
that turn the first step, `HKLM` + `SOFTWARE`, into `HKCU` + `Software`.
The launcher writes `HKCU\Software\Codemasters\Rally\1.00` and reads it
back; without the hook library it writes HKLM and stops when it can't.

| Check | Result | Evidence |
| --- | --- | --- |
| New private prefix, no Codemasters key in HKLM (both views), HKCU or the VirtualStore; launcher 0.10.5 candidate, Wine 11.21, gamescope headless | VERIFIED: main menu after 30 s, closed with exit 0; afterwards only `HKCU\Software\Codemasters\Rally\1.00` exists (7 values, `Initialised` = 1 written by the game through the hook); `launcher.log`: "registry written and read back: HKCU\Software\Codemasters\Rally\1.00 …" | `.work/realgame/logs/nokey.log`, `shots/nokey-menu.png` |
| Control: that HKCU key deleted, the same runtime copy started directly | "page fault on read access to 00000018 at address 0049893A"; `crash.log` "crash 0xc0000005 at 0x0049893a": the game depends on the key the hook gives it | `nokey_control.log` |
| Native Windows 11, unelevated, no HKLM key | PENDING (needs a player's machine) | — |

## 2026-11-09: issue #5, a crash at 0x49893a on native Windows 11 — reproduced and fixed (headless)

A player's native Windows 11 (portable install, runtime in `…\_runtime\CMR`)
crashed before anything was drawn: 0xC0000005 at `0x49893a`, the same with
an untouched copy of the game and no launcher.

Cause (decomp of the official exe, `0eb6ea96…`): the game reads its paths
from `HKLM\SOFTWARE\Codemasters\Rally\1.00` into a 100-byte buffer
(`FUN_00496b50`). A longer value fails with "more data", the buffer is
cleared, and `HDPath` falls back to the developers' `c:\codemast\cmrally`.
`ini\loading.pal` (loaded at start-up by `FUN_00497be0` through
`FUN_00498910`) isn't there, the loader returns null and `FUN_00498910`
copies the palette from `null + 0x18`. The untouched copy crashed the same
way because it reads the same registry value. Not the exe variant: the
community F1-F5 behave like the launcher's (byte comparison of all 89
differing bytes) and not the graphics adapters.

| Check | Result | Evidence |
| --- | --- | --- |
| Runtime folder of 103 characters, launcher v0.10.3, Wine 11.21 headless | REPRODUCED: "Unhandled page fault on read access to 00000018 at address 0049893A", nothing drawn | `.work/realgame/logs/longpath_seh*.log` |
| Same folder of 47 characters | no fault, main menu | `shortpath_seh*.log` |
| 103 characters, fixed launcher (short name in the registry) | VERIFIED: no fault, main menu drawn; `launcher.log`: "registry paths use C:\users\player\AppData\Local\CMRL~TZU\RUNT~DDK\Rally" | `longpath_seh*.log`, `shots/longpath_seh-after30.png` |

Also from the report: on Windows the launcher rewrote a `dgVoodoo.conf` the
player put in the runtime copy; a player's own file is now kept.

## 2026-11-05: no injection (fixes in the runtime copy, hooks by import) — headless

Setup as on 2026-11-03: the owner's install (`EU v1.5, community-patched`,
`46500c8e…`), read-only; the release build with SDK v0.4.3 (local path at
first, then the tag); a new private prefix; `.work/realgame/run.sh`
(gamescope 3.17 headless, Wine 11.21, private null sink). The launcher now
writes `Rally.exe` in the runtime copy with the fixes in place, the fix
code in a `.rea` section and `cmrhooks.dll` in the import table.

| Check | Result | Evidence |
| --- | --- | --- |
| `add_section` on `Rally.exe` | FAILED first: no free header slot, a build stamp ("Colin Mcrae Rally EXECUTABLE Compiled on Jun 8 2000…") follows the section table. FIXED in the SDK: the table moves to free header space, the stamp stays | `launcher.log` "no free space for another section header" |
| 4K race, Enhanced look, HD art | VERIFIED: race reached; `cmrhooks.dll loads with the game (import table)`; hook statistics equal to v0.9.1's injected build on the same run (78 front-end twins, render-state hook "(not hooked)" in both) | `logs/race4k-new.hooks.log`, `logs/race4k-old.hooks.log` |
| Quit by window close (taskkill) | VERIFIED: all gone 4.4 s after; game exit 0 | `race4k.log` |
| Quit: Alt+F4 (XTest) | VERIFIED: all gone 3.3 s after the keys; exit 61536 (`SC_CLOSE`), as before | `altf4.log` |
| Final binaries (version info, icon, manifest) | VERIFIED: race and exit as above with the release `CMRLauncher.exe` and `cmrhooks.dll` | `race4k.log` |
| Leftovers | none of ours by `XDG_RUNTIME_DIR` or `WINEPREFIX` after every run | all logs |

An older launcher (v0.9.1) refuses a runtime copy the new one patched
("F6: game memory … does not match the executable"): the runtime sync
keeps the launcher-written `Rally.exe`. Deleting it from the runtime copy
lets the old version start again (CHANGELOG).

## 2026-11-03: native Windows 11 with dgVoodoo2 (a player's PC)

Setup: Windows 11 Pro (26300), RTX 5090, i9-14900K (hybrid: efficiency
cores on the highest CPU numbers), a 4K 144 Hz TV as the only display,
an Xbox Elite Series 2 on the Xbox Wireless Adapter. Official EU v1.5
(`0eb6ea96…`). The release zip's launcher and hooks, rebuilt from this
branch. Windows' own DirectDraw has no Ramp device, so the runtime folder
holds **dgVoodoo2 2.87.6** (`DDraw.dll`, `D3DImm.dll`, `dgVoodoo.conf`),
put there by hand: the launcher doesn't bundle a wrapper for Windows yet.
`dgVoodoo.conf` [DirectX]: `OutputAPI = bestavailable` (D3D12),
`VideoCard = internal3D`, `VRAM = 256`, `Mipmapping = appdriven`,
`Filtering = 16`, `KeepFilterIfPointSampled = true`; [General]
`FullScreenMode = true` with `FullscreenAttributes = fake` (exclusive
fullscreen trapped the player: no Alt+Tab), `CaptureMouse = false`.

Seen by the player in races and menus, unless marked as a demo-race check
(the attract mode, screenshots taken from the desktop):

- 4K races at 120 fps (cap), widescreen, draw distance 1.5x and 2x,
  smooth textures with mipmaps, eased view distance, HD art (HUD,
  pace notes, skies, panoramas), 16x anisotropic from dgVoodoo2.
- Before the fixes: any race resolution crashed in the menus; HD art
  crashed after the developer splash; entering a race with HD art
  crashed; HD skies drew black; smooth textures left scenery missing and
  parts of the car transparent; HD menus ran at about 20 fps.
- The car-selection screen's 3D car is not drawn at a race resolution
  (not in the game's own 640x480 picture, with or without HD art); with
  `--look original` it is drawn with wrong-palette (pink) textures.
  Open.
- Pads: WinMM gives a pad's input only to the foreground window. When
  the game starts unfocused (started from a shell), it finds no joystick,
  falls back to the keyboard and saves that (`cmRally.cfg` byte `0x24`:
  `06` joystick, `01` keyboard); the attract-mode demo saves it too.
- Driving feel (trigger motors through Windows.Gaming.Input): tuned with
  the player over three rounds on recorded stages. The car block fields
  it reads are in `crates/cmr-hooks/src/feel.rs`.
- A display that is off (the TV switched off) leaves no active display
  path: dgVoodoo2's `DirectDrawCreate` then fails with `E_OUTOFMEMORY`
  and the game dereferences null at `0x4a6015`. Not the launcher's.

## 2026-11-03: real-game verification of the SDK v0.4.1 build (headless)

Setup as on 2026-11-02 (below): the owner's install (`EU v1.5,
community-patched`, `46500c8e…`), read-only; the release build of branch
`sdk-update/v0.4.1` packaged with the HD art pack; `linux/cmr-play` of the
branch; a new private prefix; inside the `gaming` distrobox from `env -i`,
gamescope 3.17 headless, Wine 11.21, sound to a private null sink (the
supervisor checks the default output didn't move to it). The supervisor
finds our processes by testing one variable of each process
(`XDG_RUNTIME_DIR`, `WINEPREFIX`) without printing anything, and signals
only those. Every run ended with nothing of ours left and no defunct
entries of ours. Logs: `.work/realgame/logs/<scenario>*.log`;
screenshots: `.work/realgame/shots/`.

| Check | Result | Evidence |
| --- | --- | --- |
| Fresh prefix: settings window on the first start | VERIFIED: the launcher set `UseEGL=N`, started itself again (`launcher.log`: two starts, then "Wine: OpenGL through GLX (UseEGL=N) set; started again"), and the window drew at once | `fresh_window*.log`, `restart_close*.log`, `shots/fresh_window-play.png` |
| Second start, settings window open | VERIFIED: plain start brings it forward, exit 0; `--settings --linux` exit 5; `--no-window` says "The Colin McRae Rally launcher window is open. Use it there…", exit 5 | `fresh_window*.log`, `shots/fresh_window-nowindow-second.png` |
| `cmr-play` window while another launcher holds the prefix | VERIFIED: returns at once, exit 5, "another launcher (or its game) is already running; nothing started" (the local wait override is gone) | `window2*.log` |
| Steam Deck look, first run | VERIFIED: gamescope 1280×800 from `REA_LOOK_SIZES`, 5174 files copied, HD pack installed, fixes F6–F27 except F19/F22, menu | `deck41*.log`, `shots/deck41-menu.png` |
| Enhanced look (`REA_SCREEN=1920x1080`) | VERIFIED: gamescope 1920×1080, race resolution 1920×1080, menu | `enhanced41*.log`, `shots/enhanced41-menu.png` |
| Original look | VERIFIED: gamescope 640×480, menu | `original_*.log`, `menu_quit*.log` |
| Second start, game running | VERIFIED: `cmr-play --play` "already running", exit 5; `CMRLauncher.exe --no-window` shows "Colin McRae Rally is already running from this launcher…", exit 5 after OK | `deck41*.log`, `shots/deck41-second-start.png` |
| Launcher killed while its game runs | VERIFIED: the game kept running; the next start read the game folder, then refused Play (`process::find_running`) with the dialog, exit 5, nothing copied | `killed_launcher*.log`, `shots/killed_launcher-busy.png` |
| Play-time errors under `cmr-play` | VERIFIED: a missing folder and an unknown `Rally.exe` (SHA-256 and the report link) show a dialog in the game's display; OK ends everything | `errors*.log`, `shots/errors-*.png` |
| Quit: the game's own Quit | VERIFIED: all gone 2.4 s after Enter; exit 13; 1 save file written back | `menu_quit*.log` |
| Quit: WM_CLOSE (`wine taskkill`, no /f) | VERIFIED: all gone in 3.8 s, exit 0 (this run's game wrote no save file: "0 files written back") | `deck41*.log` |
| Quit: Alt+F4 (XTest) | VERIFIED: all gone 2.3 s after the keys; exit 61536 | `altf4*.log` |
| Quit: `cmr-play stop` | VERIFIED: all gone in 1.1 s, status idle | `enhanced41*.log` |
| Quit: SIGINT / SIGTERM to the waiting helper | VERIFIED: all gone in 1.1 s each, helper exit 143 | `original_int*.log`, `original_term*.log` |
| Quit: gamescope closed (SIGTERM) | VERIFIED: all gone in 1.1 s | `kill_gamescope*.log` |
| Settings window closed | VERIFIED: WM_CLOSE (no restart) 1.1 s; Alt+F4 on the restarted window 1.1 s | `window*.log`, `restart_close*.log` |

Notes:

- After the GLX restart there are two `CMRLauncher.exe` (the first waits
  for the second, without a window); `wine taskkill /im CMRLauncher.exe`
  then answered "Could not find process", while Alt+F4 on the window
  closed both. Players close the window, so nothing changes for them.
- The settings window looks as before (no README screenshot retaken).

Still pending from the list below: Play-time errors under the AppImage
and Proton, the window on Windows and on a Deck with a pad, a real
terminal's Ctrl+C, Steam's Stop button.

## Pending real-game checks (rea-launcher-sdk v0.3.3 migration, 2026-11-02)

Checked headless on 2026-11-02 (next section) unless listed here:

- Play-time errors under the AppImage and Proton (seen under `cmr-play`).
- The settings window on Windows and on a 1280×800 Deck, and pad
  navigation in it (needs a person and a pad).
- `cmr-play`'s Ctrl+C from a real terminal (SIGINT to the waiting helper
  was checked).
- Steam's Stop button (no Steam in the harness).
- A race at 4K with this build: the scripted keys reached the service
  screen, not the stage (the 60 fps at 4K below is from 2026-10-30).

## 2026-11-02: real-game verification of the SDK build (headless)

Setup: the owner's install (`EU v1.5, community-patched`, `46500c8e…`),
read-only; the release build of this branch (`CMRLauncher.exe`,
`cmrhooks.dll` linked with lld) with the HD art pack from
`dist/CMRLauncher-dev/hd`; `linux/cmr-play` with `CMR_PREFIX` and
`CMR_LAUNCHER` in `.work/realgame/`; everything inside the `gaming`
distrobox from `env -i` (private `HOME` and `XDG_RUNTIME_DIR`), gamescope
3.17 on its headless backend (a PATH shim adds `--backend headless`),
Wine 11.21, sound to a private PipeWire null sink. Supervisor:
`.work/realgame/rg.sh <scenario>` (scenarios in `scenarios.sh`), with a
deadline inside the box; after each run it looked for our processes by
`XDG_RUNTIME_DIR` and by `WINEPREFIX`, and for defunct entries. Every run
ended with none left. Logs: `.work/realgame/logs/<scenario>*.log`;
screenshots: `.work/realgame/shots/`.

| Check | Result | Evidence |
| --- | --- | --- |
| First run, Steam Deck look (`--look steam_deck`) | VERIFIED: 5174 files copied, HD pack installed (1.6 s), fixes F6–F27 except F19/F22, exactly the snapshot's list for this edition; `cmrhooks.dll loaded`; menu reached | `deck.launcher.log`, `shots/deck-menu.png` |
| Second run, Enhanced look | VERIFIED: 0 files copied, menu in ~35 s | `enhanced.log`, `shots/enhanced-menu.jpg` |
| Original look | VERIFIED: menu; with this branch's looks F7/F14/F21/F23 off | `original_*.log`, `killed_save.launcher.log` |
| gamescope size from the look (`cmr-play --look steam_deck`, no resolution) | FAILED before `0d7556b`: gamescope 640×480 with the race at 1280×800, the front end drawn with wrong colours. VERIFIED after: gamescope 1280×800, the game's window 1280×800, the menu clean | `shots/deck-menu.png`, `deck2.log`, `shots/deck2-menu.jpg` |
| The game's window title | VERIFIED: "Colin McRae Rally" (one mapped window, 640×480; 1280×800 with the Deck look) | `deck.log`, `deck2.log` |
| Second start, game running | VERIFIED: `cmr-play --play` says "already running", exit 0; `CMRLauncher.exe` itself shows "Colin McRae Rally is already running…" and exits 0 after OK (log: `GameRunning`) | `deck.log`, `shots/deck-second-start.png` |
| Second start, settings window open | VERIFIED: the second launcher raised the window (`WindowRaised`) and exited 0 at once | `window.log` |
| `cmr-play`'s window while another launcher holds the prefix | FAILED before `83dacbb`: hung 40 s (timeout) waiting for the other session's wineserver. VERIFIED after: returns at once ("nothing started") | `window2_old.log`, `window2.log` |
| Quit: the game's own Quit (main menu) | VERIFIED: all gone 3.1 s after Enter; game exit 13; `cmRally.cfg` written back | `menu_quit.log`, `shots/menu_quit-quit-left.jpg` |
| Quit: WM_CLOSE (`wine taskkill`, no /f) | VERIFIED: all gone in 4–5 s (taskkill itself included), exit 0, saves written back | `deck.log`, `deck2.log`, `lang.log` |
| Quit: Alt+F4 (XTest) | VERIFIED: all gone 3.2 s after the keys; exit 61536 (`SC_CLOSE`); no `cmRally.cfg` write on this path | `altf4.log` |
| Quit: `cmr-play stop` | VERIFIED: all gone in 1.7 s, status idle | `enhanced.log` |
| Quit: SIGINT / SIGTERM to the waiting helper (`CMR_WAIT=1`) | VERIFIED: all gone in 1.8 s / 1.4 s, helper exit 143 (the run's launcher is killed, so no write-back) | `original_int.log`, `original_term.log` |
| Quit: gamescope closed (SIGTERM) | VERIFIED: all gone in 1.5 s | `kill_gamescope.log` |
| Settings window closed (WM_CLOSE) | VERIFIED: "settings window: closed", gone in 1.5 s | `window.log` |
| Saves from 0.7 (folder with `cmRally.cfg` and `SAVESLOT0.cms`, no record) | VERIFIED: "2 files in, 0 out" at the first start; the game's `cmRally.cfg` came back after the run ("1 files written back") | `deck.launcher.log` |
| A session killed before its write-back | VERIFIED (simulated change of the runtime's slot, as a game write the kill never copied back): the next start copied it out ("0 files in, 1 out"), the saves folder got the newer slot | `killed_save.log` |
| Play-time errors under `cmr-play` | VERIFIED: a missing folder ("cannot read D:\Games\Nowhere\Rally.exe: Path not found") and an unknown `Rally.exe` (SHA-256 and the report link) show a dialog in the game's display; OK ends everything | `errors.log`, `shots/errors-*.png` |
| HD art pack (already in `dist/`) | VERIFIED: installed into the runtime, `F27 HD art from …\x2`; HD menu in the Deck look | `deck.launcher.log`, `shots/deck2-menu.jpg` |
| `language` | Rewriting the registry's `Language` to FRENCH (game already set up) and, separately, a fresh first setup (Initialised and Language removed) with `--language FRENCH`: the front end stayed English both times (`USE LEFT, RIGHT AND ENTER…`; `french.txt` has `UTILISEZ GAUCHE…`). The window control was removed (`f6f6205`) | `lang.log`, `lang2.log`, `shots/lang*-menu.jpg` |
| Front end at 4K (`--resolution 3840x2160`) | 76–90 fps in the menus, briefing and service screens (`CMRHOOKS_LOG`); a race wasn't reached by the scripted keys | `race4k.hooks.log`, `shots/race4k-*.jpg` |
| README screenshot | Retaken headless (1920×1080 gamescope, a `D:` drive for a neutral path) | `docs/images/launcher.jpg` |

Notes:

- The scripted harness's background job ignores SIGINT (POSIX), so the
  first SIGINT run "failed"; with `env --default-signal=INT` (as from a
  terminal) the helper ends as it should.
- The launcher's main thread shows as `main` in `/proc/<pid>/comm` (Rust
  names it); look for `CMRLauncher.exe` by command line.
- The settings window under Wine is 880×704 on a 1280×800 or 1920×1080
  screen.

## 2026-11-02: first Proton runs (GE-Proton 11-1, `proton run` outside Steam)

Setup: a hard-linked copy of the user's installed game with `Rally.exe`
replaced by the official EU v1.5 executable (`0eb6ea96…`); fresh prefix;
registry values from `THIN_APP_PLAN.md` R2 imported with `regedit /S`.

- Run with the default Windows version: the game loads `QMIXER.dll` from its
  folder, then shows its own "Wrong operating system" message box (the Win9x
  platform gate, `FUN_0049dcb0`) and exits.
- With `HKCU\Software\Wine\AppDefaults\Rally.exe\Version = win98`: no message
  box. Wine loads `wined3d`; a window titled "Colin McRae Rally" (1261x1390,
  not fullscreen) appeared on the real display. The 32-bit Vulkan loader was
  missing (wined3d falls back to OpenGL). Without the NVIDIA PRIME variables,
  OpenGL context queries failed with `GL_OUT_OF_MEMORY`; with them they
  didn't.
- On a private Xvfb display every captured frame was black. With extra
  tracing, Wine reported it could not find FreeType. Running Proton by hand
  outside Steam's runtime container is not a usable test harness. Next: run
  through the runtime container (`umu-launcher`, or Steam's
  `SteamLinuxRuntime` entry point).
- A CD-type drive letter (`dosdevices\r:` → a folder with `setup\game` →
  the game's `Game`, `HKLM\Software\Wine\Drives "r:"="cdrom"`) was added for
  the CD probe; not yet confirmed because of the black frames.

## 2026-11-02: test harness and the fix list

- Xvfb is unusable: Wine's `ddraw.dll` page-faults (`ddraw+0x2d6a0`, read of
  `0x102`) on its software OpenGL, with both the official and the patched
  exe. Steam's runtime container (`_v2-entry-point`) on Xvfb showed nothing at
  all, not even `winecfg`.
- Headless gamescope (`gamescope --backend headless`, `gaming` distrobox,
  NVIDIA PRIME variables) runs Wine 11.20 on the real GPU without showing
  anything on the user's desktop; `gamescopectl screenshot <path>` captures
  the composited frame. (X11 root grabs are black there.)
- The ChemicalFlood exe (`46500c8e…`) reached the Codemasters screen and then
  the service screen from the user's save, at 640x480.
- The official EU v1.5 exe with `win98` and a CD-type drive crashed at
  `0x4a69ff`: `IDirect3D2::CreateDevice` for the front end's 8-bit Ramp device
  failed and the game used the null device.
- `cmp` of the two exes: exactly 87 bytes in 5 places, the fixes F1-F5 in
  `THIN_APP_PLAN.md`.

## 2026-11-02: first launcher runs

- `CMRLauncher.exe --game <official EU v1.5 folder>` in a fresh Wine 11.20
  prefix (no registry, no drive or version settings): copied 5167 files,
  wrote HKLM, applied F1-F5 (cave allocated at `0x00290000`), the game showed
  the Codemasters screen at ~20 s and the main menu at ~40 s.
- The second launch copied 0 files and reached the menu again.
- Sound was recorded from a private PipeWire null sink (`PULSE_SINK`): music
  at the menu, peak 8608. An earlier run went to the user's speakers; the
  harness now always uses the null sink.

## 2026-11-02: driving

- Key input on the private display: XTest via `.work/rt/xkeys.py` (live
  command file). Wine's `+key` trace shows the presses arriving as the right
  virtual keys (`VK_UP` 0x26, `VK_LEFT` 0x25, Escape).
- The game polls keys by level (`GetAsyncKeyState`, in race `FUN_0049cfb0`
  with key codes from the control settings), so a held key carries into the
  next screen and very short or mid-animation presses get lost; 60 ms
  presses with a pause after each work best.
- With the save copied from the earlier distrobox setup, Up/arrows did
  nothing in the race (gear showed R) while Escape opened the pause menu: its
  control settings select another device for player 1. A fresh save
  (no `save\` folder in the source) used the keyboard: the car drove (21 mph
  in first, steering left into a fence) in New Zealand stage 1.
- The game starts fine without a `save\` folder.
- Stage loads under Wine's default Windows version: New Zealand (800x600 from
  the old save, 640x480 fresh) and Greece.

## 2026-11-02: Proton in Steam's runtime container

- Harness: `.work/rt/run-gs-proton.sh` runs
  `SteamLinuxRuntime_sniper/_v2-entry-point --verb=waitforexitandrun --
  GE-Proton11-1/proton waitforexitandrun CMRLauncher.exe` inside headless
  gamescope in the `gaming` distrobox. It must start from `$HOME`: from a
  host path bwrap tries to enter `/run/host/...` and fails.
- First runs: the launcher worked (registry, copy, F1-F5) but the game died
  with c0000005 at `0x4a69fc`. Proton log: `wined3d_caps_gl_ctx_create Failed
  to find a suitable pixel format`, then `d3d_device_create ... the current
  DirectDrawRenderer does not support this`. `renderer=vulkan` gave the same
  refusal (no Direct3D 1-7 device on that backend here).
- Cause: inside the distrobox, `/usr/lib32/libnvidia-glsi.so.615.78.08` is a
  bind mount of the host's 64-bit `/usr/lib/libnvidia-glsi.so.615.78.08`;
  pressure-vessel's i386 capsule rejects it, so the 32-bit NVIDIA GLX/EGL
  libs are dropped. `PRESSURE_VESSEL_GRAPHICS_PROVIDER=/` didn't help.
- `PROTON_USE_WOW64=1` (32-bit code on 64-bit Unix libraries) fixed it:
  menus, stage, driving at 42 mph in first. Plain Wine 11.20 in the distrobox
  already runs this way.
- Under Proton the legal/Codemasters screen is black for its ~30 s; Enter
  skips it.

## 2026-11-02: save folder, menu input

- From a source folder without `save\`, the game ran but never wrote
  `save\cmRally.cfg`: it creates files with `OpenFile`, which doesn't create
  folders (the installer made it). The launcher now creates `save` in the
  runtime folder when no folder of that name exists; the next run wrote
  `cmRally.cfg` (7.7 KB).
- Idling 30 s on the main menu, the selected item never changed, so no
  connected device (an 8BitDo pad and a Moonlander keyboard's joystick
  interface are visible to Wine) drives the menu by itself. The menu's
  odd jumps come from the game polling key levels during its ring animation.

## 2026-11-02: first runs on the developer's desktop

- Wine 11.20 on Hyprland (XWayland), two 4K monitors, DP-2 rotated to
  portrait and listed first by XWayland, so Wine takes it as the main screen.
- The game crashed at start (`AddAttachedSurface`, read of `0x102`). Trace:
  Wine enumerated every mode as height x width (`480x640x16`, ...); the
  mode callback `0x4a66b0` keeps only widths 320..800 and heights 240..600,
  so no 16-bit mode survived, the selector read an empty slot and called
  `SetDisplayMode(0x80000000, 0, 16)`; the primary chain then failed and the
  game attached a null surface. The headless runs never saw it (gamescope
  offers landscape modes only).
- A Wine virtual desktop (`explorer /desktop=`) inherits the rotation and
  crashed the same way. gamescope (`-w 640 -h 480 -f -S fit`) works: the
  game fills the monitor at 4:3.
- The window procedure swallows `WM_CLOSE`; Super+W on the gamescope window
  left the game running and Hyprland flagged gamescope as not responding.
  Fix F6 sets the quit flag on `WM_CLOSE`: closing now ends the game in
  about a second (or when a load finishes) through its normal teardown.
- Played by the user: menus, a New Zealand stage, driving. One screenshot
  showed trees drawn over the hills; not seen again (R16).

## 2026-11-02: gamepads

- Pad: 8BitDo Ultimate 2 (USB). A desktop key mapper (AntiMicroX, from
  another project) was turning pad presses into keys; that is what made the
  pad "work" in KEYBOARD mode (stick as arrows, Start as Enter). With it
  stopped, the pad does nothing in KEYBOARD mode, as expected.
- `CMRLauncher --controllers` (WinMM, the game's API): one device "Wine
  joystick driver", 5 axes, 10 buttons, POV. Left stick X/Y; right stick U
  (across) and R (up = low); both triggers on Z (R2 low, L2 high); A/B/X/Y =
  buttons 2/1/4/3 on this pad (Nintendo order), L1 5, R1 6, Select 7,
  Start 8, L3 9, R3 10. A virtual Xbox 360 pad (uinput, `.work/rt/vpad.py`)
  maps the same way with A/B = 1/2.
- Control Setup has three screens: CONTROL METHOD / CONTROLLER TYPE, then
  ANALOGUE SETUP (steering, acceleration, braking: analogue or digital;
  force feedback), then BUTTON SETUP (handbrake 5, gear up 6, gear down 4,
  camera 3 by default). Settings reach `cmRally.cfg` only when leaving
  Options.
- The front end reads only the keyboard while player 1 is on the keyboard;
  once player 1 is on a pad, the pad drives the menus.
- Relay trace (`joyGetPosEx` only): the game polls every pad many times per
  frame; about 2% of reads returned `JOYERR_UNPLUGGED` (0xa7) with the pad
  connected. With JOYSTICK 2 chosen, the saved player block read device 0
  (keyboard) with type 2 (analogue): the clamp described under F8. A memory
  dump (winedbg) showed record 0 at type 2 with key codes in its axis
  slots; the car circled in reverse at ~21 mph with no input and ignored
  the keyboard. With F9 the same save starts normally.
- An F8 build that left the fix memory read-only crashed (0xC0000005) on
  the first probe; the fix memory now stays writable.
- Left-stick steering and L2 braking seen in a race with the virtual pad;
  R2 and right-stick throttle not yet confirmed (the scripted navigation
  into races is unreliable; a real-pad test is next).
- Real pad, user test with F7-F9: settings already on JOYSTICK 1 / ANALOGUE
  (all three analogue). A full stage driven normally with analog steering,
  triggers and right stick; menus follow the pad; no visual glitches.
  Clicking RUN JOYSTICK PANEL by accident still hangs the game (C6).


## Game updates run on a timer thread (2026-10-29)

In a race the game's update handlers (state machine column A, via
`0x443db0`) run on a multimedia-timer thread (`timeSetEvent` in `0x4a7790`,
callback `0x4a7920`) when the profile field `[0xd3ca80]+0x14` is 0, as on
the test setup; rendering stays on the main thread. Layout code such as the
results pages' `0x42e320` runs on that thread, so anything that changes what
the game sees (F13's screen size) has to hold for both threads. Read from
the running game with the harness scripts `.work/rt/peek.py`/`peekptr.py`
(`/proc/<pid>/mem`); `.work/rt/poke.py 0x514468 1` forces the stage end for
tests.

## Camera hiccups from a lock (2026-10-30)

The owner saw short car/camera hiccups in races and, twice, the camera
jumping to the car's roof and animating back. The lock F13 used to keep the
update thread away from 3D drawing made about 40% of updates wait 2-9 ms
(update gaps up to 49 ms instead of 40, measured with `CMRHOOKS_LOG`): the
game draws in-between frames by time, so a late update made the car and
camera run ahead and snap back. F13 now has no lock: the display state holds
640x480 for the whole race and the 3D code's eight screen-size reads (plus
F11's) call a stub that, for the main thread inside 3D work, returns a copy
of the display state with the real size (`F13_VIEW`, `cmr_3d_begin`). Update
gaps went back to 41 ms. `CMRHOOKS_LOG=<windows path>` writes the update and
frame timing every 5 s.

## Focus loss and the game's windowed mode (2026-10-30, E6)

Another window taking focus (Alt-Tab) is safe under Wine at 1024x768:
mid-race the game pauses itself and returns at its pause menu with the
picture intact; in the menus it carries on. On focus return the window
procedure (`WM_ACTIVATEAPP`) calls `0x498380`, which restores every lost
surface and reloads the textures.

Setting the fullscreen flag `0x5022f4` to 0 at start (the game's dormant
windowed mode) gives a blank screen: that path skips the mode switch but
still draws 16-bit pixels into a desktop-format back buffer, and its present
only waits for vertical blank without copying anything to the window.

A crash during a run is now reported in `launcher.log` ("the game crashed:
code, module+offset, registers"), from `crash.log` written by the hook
library's crash handler. A forced crash (display pointer `0x502518` zeroed
mid-race) logged `0xc0000005 at Rally.exe+0x9e40a`.

## GPU rendering and two slow paths (2026-10-30)

Under Wine 11 the owner's game rendered on llvmpipe: Wine draws OpenGL
through EGL on X11, and the container's NVIDIA EGL has no X11 platform
(egl-x11), so Mesa's software driver took over. `UseEGL = N` (GLX) puts it on
the GPU (wined3d reports the RTX 5090); the launcher sets it under Wine.

On the GPU the race ran at 24 fps at 4K (49 at 1440p, 38 at 1800p: cost in
step with the pixel count). Stack samples showed Wine converting depth
values pixel by pixel; the game's depth test `0x49fa70` locks the whole
depth buffer each frame to read one pixel. Turning the test off gave 60;
F26 reads just that pixel and keeps 60 at 4K with 16 or 24-bit depth.

The menus (E5) wrote the enlarged picture straight into the visible screen
and skipped the flip. Under GLX inside a gamescope window those writes
were shown only now and then (menu frozen while its sounds played); they
now go into the back buffer and the game flips as always. Same speed.

## Threads and rumble (2026-10-30, 0.2.1)

The race update runs on a multimedia-timer thread, 25 times a second,
while the main thread draws. The game was written for one-core PCs, where
an update interrupted the drawing and finished before it went on; on a
multi-core CPU they run side by side, so the drawing can read the car and
camera halfway through an update. The hook library pins both threads to
one core (the highest the process may use) on their first call: no lock,
no waiting; at 4K the race keeps 60 fps and 40-41 ms between updates.
Wine's renderer and audio threads keep every core.

Rumble: impacts arrive at 21-42 % severity; at Medium (60 %) the motors got
12-25 %, below what a pad's motors turn at. With a 30 % minimum and a
square-root curve the same impacts give 55-64 %. XInput accepted every send.

## Control Setup, RUN JOYSTICK PANEL and Proton legal splash (2026-12-01)

Disassembly of the EU v1.5 front-end menu handlers (`0x4ccb50..0x4cee90`) and
start-up flow (`0x4c1d60..0x4c30e0`) explained three remaining quirks:

1. **Control Setup / Analogue Setup / Button Setup keyboard and pad exit (C3,
   F28):** `Analogue Setup` (`0xd41278`) has `parent = 0xd4bf80` (`Settings`)
   on purpose because `Button Setup`'s `OK` handler (`0x4cdc30` at
   `0x4cdd18..0x4cdd25`) writes `OK.submenu = menu.parent->parent` so
   confirming an analogue pad's buttons returns straight to `Settings`. Escape
   and pad Back failed on all three screens because `0x4ccb50` (`0x4ccbc1`)
   called `0x4ba920` with `back_enable = 0` (`[esi+0x0f]`) instead of `1`, and
   `0x4ccbaf` tested `0xd9050e` (set on entering button capture at `0x4cdc10`
   and never cleared by `0x4cec30`). In addition, `0x4cee30` searched the
   active menu for item key `0x12` (`RUN JOYSTICK PANEL`) and on `Analogue
   Setup` and `Button Setup` ran `edi = -1`, probing 16 WinMM joysticks every
   frame and writing `[esi+0x30/+0x34]`. F28 passes `back_enable = 1`, checks
   the live capture state `[0xd90518] == 4`, cancels capture on `VK_ESCAPE`
   (`0x1b`) at `0x4cec53` instead of binding Escape as a driving key, and
   skips `0x4cee30` when `edi < 0`.
2. **Button Setup capture edges (C4, F28 + F7 + F23):** `0x4cec30` at
   `0x4ced37` only masked `dl & 3` (Left/Right), letting Up/Down (`0x4`/`0x8`)
   from sticks, `F7` triggers or `F23` POV hat bind onto driving-button slots.
   During `[0xd90518] == 4`, `F7` now skips Z/R folding, `cmr_pad_buttons`
   holds POV directions off `flags` and collapses shared physical buttons
   (such as `A = 1` in Modern layout feeding both Menu Select bit 0 and
   Handbrake bit 4) to their highest bit while still rejecting multi-button
   chords, and `F28` rejects direction bits on slots `4..7` and on active
   analogue throttle (`[0xd90522]`) or brake (`[0xd90523]`) slots.
3. **Codemasters/legal splash black under Proton and gamescope (F29):**
   `0x4c2fb0` (called from `0x4c1e5f`) blits the legal BMP into the primary
   and back DirectDraw surfaces and returns without calling `0x498660`
   (`Flip`). Under GPU-backed `wined3d` (Proton, or Wine with `UseEGL = N`)
   inside `gamescope`, DirectDraw surface writes without `Flip` never present
   a frame. F29 calls `0x498660` right after `0x4c2fb0` across Original,
   Enhanced and Steam Deck looks.

Verified headlessly under `gamescope --backend headless` (private PipeWire
null sink, zero leftover processes):

- **Wine 11 (`f24_c3`, `--look original`):** Codemasters/legal splash
  rendered cleanly; navigated `OPTIONS -> Settings -> Controller 1 -> Control
  Setup -> RUN JOYSTICK PANEL` (`F24` returned immediately and moved focus to
  `OK`, exercising C6); entered `Button Setup`, opened capture on `LEFT`,
  pressed `Escape` (`LEFT` kept `LEFT`, capture cancelled), and pressed
  `Escape` step by step back through `Control Setup -> Settings -> Main Menu`.
- **GE-Proton 11-1 inside `SteamLinuxRuntime_sniper` (`proton_splash`,
  `PROTON_USE_WOW64=1`, `--look original`):** `launcher.log` confirmed pure
  1998 controller/rumble defaults (`F7`, `F21`, `F22`, `F23` off) with `F24`,
  `F28` and `F29` applied; captured screenshots showed the full Codemasters
  copyright splash (`proton_splash-splash2.png`), first-run language screen
  and Main Menu.
