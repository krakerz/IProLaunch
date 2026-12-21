# Changelog

## [Unreleased]

## [1.48.2] — 2026-12-21
### Fixed
- Stream audio sink cleanup and reload now parse `pactl list short modules` instead of `pactl -f json list modules`, because PipeWire 1.6+ omits `index` in JSON module output (which caused duplicate `module-null-sink` loads and leaked sinks after streams ended).

## [1.48.1] — 2026-11-28

### Fixed
- A profile that fails to load is now shown in the Library status line (or on stderr for CLI commands) instead of being skipped silently.
- Warnings about a skipped input device or an unwritable Windows-version marker are now printed instead of being lost.

### Security
- Dependencies updated past two published advisories.

## [1.48.0] — 2026-11-15

### Added
- `insecure_tls` under `[sunshine]` to accept a remote Sunshine host's self-signed certificate.

### Changed
- A Sunshine host other than localhost now needs a trusted certificate unless `insecure_tls = true` is set.
- Renaming a profile's slug also renames its cached cover.
- A profile that fails to load is reported in the log instead of silently disappearing from the library.

### Fixed
- An unreadable `config.toml` is reported as an error instead of being replaced with defaults.
- A failed game-database refresh no longer delays every launch while offline, and a bad response no longer replaces the cached database.
- Two launches of the same game in the same second no longer overwrite each other's log.
- Renaming a prefix folder onto an existing empty folder is refused.
- A corrupt Steam `shortcuts.vdf` no longer crashes the Steam indicator.
- A hung compositor or PipeWire no longer freezes the virtual desktop setup; helper commands time out after 5 seconds.
- An unreadable or malformed Thunar `uca.xml` is left untouched instead of being overwritten, and a backup is kept before the first change.

### Security
- Releases are signed, and self-update refuses any download whose signature does not match the key built into IProLaunch.
- Self-update checks the download's SHA-256 against GitHub's, only downloads from this project's release page, and rejects a symlinked binary inside the archive.
- Self-update and the release check have timeouts and a download size limit.
- Cover downloads only accept HTTPS URLs to named hosts and reject oversized images.
- `config.toml`, which holds the SteamGridDB key, is now readable only by its owner.
- Game IDs and titles from the umu database are validated before use.
- Input device names are escaped fully in sway commands.
- Resolution and frame rate requested by a streaming client are bounded.
- The Steam add-game marker file no longer follows a symlink in the temp directory.
- TLS and terminal UI libraries updated past all published advisories.
- The Sunshine service drop-in escapes the binary paths it writes.
- Integrations refuse to install from a binary path containing control characters.

## [1.47.1] — 2026-11-06

### Fixed
- The windows-version setting used the system Wine instead of the profile's Proton, which could break a fresh prefix pinned to an older Proton.

## [1.47.0] — 2026-11-05

### Added
- Sunshine service setup installs a WirePlumber rule so games played through Sunshine aren't remembered on the stream sink (restart WirePlumber once to apply).

### Fixed
- Games played through Sunshine could later play their desktop audio on the stream sink.
- A stream audio sink left behind after a stream is now removed automatically once nothing is streaming or running from Sunshine.

## [1.46.0] — 2026-10-31

### Added
- Library share popup option to add a game as a desktop shortcut, so it shows up in app launchers; shortcuts live in `~/.local/share/applications/iprolaunch/` and use the game's cover as the icon.
- `library add-desktop` and `library remove-desktop` commands.
- `D` marker in the Library for games with a desktop shortcut.

### Changed
- Renaming a slug moves the game's desktop shortcut, deleting a profile removes it, and `integrate uninstall` removes all of them.

### Fixed
- The Library's `S` marker could stay missing after adding a game to Steam until a manual refresh.

## [1.45.0] — 2026-10-17

### Added
- GAMEID field in the profile editor: search the umu-database and pick a game, or choose None (umu-default) for a too-generic exe; picking a game also fills an empty title; also settable as `gameid` in `profile.toml`.

### Changed
- A game title that matches several umu-database IDs now uses the standalone entry, or umu-default when there isn't exactly one.

### Fixed
- Sunshine games launched without gamescope had no X display.
- Old log files are renamed along with a profile's slug, so log pruning still finds them.

## [1.44.0] — 2026-10-16

### Changed
- Sunshine service setup now uses its own systemd drop-in and leaves your `override.conf` alone; restoring only reverts `audio_sink` instead of the whole `sunshine.conf`.
- Adding or syncing a game in Sunshine keeps your own prep commands, custom cover image and other edits to that entry.
- New games whose exe is named like a command (`Config.exe`, `Run.exe`, …) get a `-game` slug suffix, and slug renames reject command names.
- Renaming a slug warns when the game's Steam or Sunshine entry still points at the old one.
- The release archive now includes `README.md`.

### Fixed
- `config.example.toml` and hand-written partial configs failed to load with "missing field".
- A `profile.toml` with a typo could be overwritten by a fresh default profile on the next launch by path.
- Profile edits made while its game was running were reverted when the game exited, and a deleted or renamed profile came back.
- Launching a game by slug, from the Library, Steam or Sunshine, now always uses that exact profile, even when its target path uses `~/`, a symlink, or is shared with another profile.
- Pruning one game's logs could delete the logs of a same-named sibling such as `game-2`, and `keep = 0` deleted the log that was just written.
- Log noise filtering skipped non-UTF-8 logs and could leave NUL gaps in them.
- Config and profile saves are now atomic, so a crash can't leave an empty file.
- `run --prefix` with a relative or `~/` path didn't work.
- `-gm` in a game's own arguments was rewritten to `--gamemode`.
- `config show` printed the Sunshine token and SteamGridDB key.
- The TUI and `-gm` window stopped responding to SIGTERM after the first launch.
- Community Proton builds from a Flatpak or Debian Steam install failed with "PROTONPATH is not valid".
- A failed launch's log could open in two terminal windows, and a `$PAGER` with flags didn't work.
- A `WINEPREFIX` exported in your shell made the prefix look permanently busy.
- Gamepad presses made during a game were replayed in the TUI afterwards, which could delete or relaunch a game.
- Gamepad buttons typed stray letters into text fields and quick-search.
- The `-gm` window no longer opens a terminal for a failed launch's log, no longer freezes on an internal error, no longer starts blank, and reports startup errors.
- The `-gm` output view mangled CRLF lines, split CJK characters and cut off long lines.
- The Running tab rescanned processes about 30 times a second while idle.
- After deleting or killing an entry in a filtered list, actions silently did nothing until the selection moved.
- Popups crashed the TUI on terminals narrower than 20 columns, and narrow Library rows were one column too wide.
- CJK names didn't scroll or truncate correctly in lists.
- Prefix/log path fields are trimmed and prefix paths can't be blank; numeric overrides must be positive.
- Renaming an env or DLL-override key onto an existing one silently overwrote it.
- Opening the Proton picker on a build that's no longer installed switched the setting to "system".
- A target path edited in the profile editor is stored canonical and can't duplicate another profile's.
- The Sunshine service could spin a CPU core after PipeWire restarted, and failed to restart after a crash because of a stale Wayland socket.
- Host input devices disabled for streaming were never re-enabled.
- Sunshine games could pick up stale host-session variables such as `GAMESCOPE_WAYLAND_DISPLAY`.
- A stale audio module id could unload an unrelated PipeWire module.
- An unreachable Sunshine host or cover source froze the TUI instead of timing out.
- A SteamGridDB error stopped the Steam cover fallback.
- A transient lookup error when adding to Sunshine created a duplicate entry.
- Binary paths with spaces broke Sunshine and Steam shortcut detection.
- Desktop entries, launchers and Steam/context-menu integration pointed at a missing binary after an in-app update until restart.
- Integration files are escaped correctly for paths containing quotes, `$`, `%` or `&`.
- Installing desktop integration on a fresh XFCE profile hid Thunar's built-in custom actions.
- `library add-to-steam` hung until Steam exited when Steam wasn't already running.
- The GNOME-family "Add to IProLaunch Library" script did nothing in Nemo and Caja and globbed names with brackets.
- The binfmt override dropped other entries from multi-entry vendor files, failed on re-run after a custom `--entry`, and uninstall could leave the registration active.
- `mimeapps.list` and Thunar's `uca.xml` are written atomically.

## [1.43.2] — 2026-10-15

### Fixed
- Exes with generic names like `Launcher.exe` no longer get matched to an unrelated game and its Proton fixes.

## [1.43.1] — 2026-10-13

### Fixed
- Gamepad presses no longer register twice on Steam Deck in Game Mode: controllers Steam already re-exposes through its virtual gamepad are now skipped, like SDL games do.

## [1.43.0] — 2026-10-13

### Added
- Game Mode window text zoom with Ctrl+- / Ctrl+= or View + LT / RT, remembered between launches.

## [1.42.0] — 2026-10-13

### Added
- `iprolaunch --gamemode [WIDTHxHEIGHT]` (`-gm`) opens the TUI in its own window, so Steam Game Mode no longer needs a terminal emulator.
- Self-update restarts the Sunshine service when IProLaunch runs it, so it picks up the new version.

## [1.41.0] — 2026-10-07

### Added
- Sunshine tab in the TUI for the streaming virtual desktop's settings.
- Built-in headless Sway virtual desktop for Sunshine streams (`iprolaunch sunshine service`).
- Stream resolution, refresh and audio channels follow the connecting client, with fixed-mode and per-game overrides.
- Streamed mouse/keyboard are kept off the host desktop on Hyprland, Sway and KDE, with no manual compositor config needed.
- Game audio is routed into the stream automatically, including after the game pauses or reopens its audio.
- `iprolaunch sunshine install-service` sets Sunshine's systemd service up to use it.
- Sunshine tab has a service section to set up, restart or restore Sunshine's service and audio sink setting.
- Host PC keeps its own audio output while a stream runs (`keep_host_audio`).
- Sunshine tab can update every game already in Sunshine (launch command, prep commands, covers) and refetch their covers.
- Games in the Sunshine virtual desktop never get window borders or title bars.
- Ctrl+V and terminal paste work in every text field and quick-search.
- Covers fall back to Steam's official artwork when SteamGridDB has no match, and work without a SteamGridDB key.
- Per-game Steam app ID override for covers in the profile editor.
- Library shows "SU" for games added to Sunshine.
- Stream cursor hides automatically while you play with a controller (`cursor = "auto"`).

### Changed
- Sunshine's gamescope setting is now a single on/off switch (fullscreen with the game stretched to fill), on by default; the separate Sunshine borderless setting is gone.
- Sunshine's gamescope setting moved from the Config tab to the Sunshine tab.
- Games added to Sunshine now use IProLaunch's own prep commands, and setup updates games already added.

## [1.40.0] — 2026-09-24

### Added
- New `winearch` setting (global and per-profile, `win32`/`win64`) controls a prefix's architecture — passed through as `WINEARCH` on every launch. Only takes effect at prefix creation; the TUI warns to delete/recreate the prefix after changing it, and a per-profile override only applies in that profile's own per-slug prefix mode.
- New `sunshine.borderless` setting (global and per-profile override) bakes `-b`/`--borderless` into a game's Sunshine app entry, independent of its normal desktop-launch borderless setting — same pattern as the existing `sunshine.gamescope`.

### Fixed
- A fresh prefix always came up `win64` regardless of the configured `winearch` — the windows-version/winetricks setup step that actually creates a new prefix wasn't passing `WINEARCH` through.
- Auto-opening a failed launch's log in a new terminal could silently do nothing and leave a zombie process behind — `xdg-terminal-exec` succeeding at merely spawning didn't mean it actually found a terminal, and wezterm's `start` subcommand doesn't reuse an already-running instance the way `wezterm cli spawn` does.
- Config tab and profile editor field lists had misaligned value columns — a hardcoded label-padding width didn't account for several labels (including the new `winearch` one) being longer than it, so those rows' values started at the wrong column.

## [1.39.0] — 2026-09-24

### Added
- Winetricks now falls back to the distro's own system Wine when `proton` is `"system"` (no pinned build), instead of failing outright.

## [1.38.0] — 2026-09-23

### Added
- The status-bar message (e.g. "profile saved", "refreshed") now auto-clears after 5 seconds instead of permanently hiding the key-hint legend shown in its place.

### Fixed
- Dismissing the "Press Enter to return" prompt with a gamepad button other than B could replay that same press once back in the TUI — pressing A right after a launch finished could immediately relaunch the selected game. Gamepad dismissal is now B-only.

## [1.37.0] — 2026-09-23

### Added
- A gamepad D-pad direction held down now auto-repeats smoothly, so scrolling through a long list/settings screen no longer needs pressing it one row at a time.
- The "Press Enter to return" prompt after a launch/winetricks/update/desktop-integration action now also accepts any gamepad button, no keyboard needed.

## [1.36.2] — 2026-09-23

### Fixed
- Confirm/delete/update/rename and Share/add popup titles no longer clip silently on a narrow terminal — they now scroll like every other popup title.
- The env/wine-DLL-override map entry editor's key and value inputs now scroll to keep the cursor in view once the typed text outgrows the popup, matching the main text-input popup.

## [1.36.1] — 2026-09-22

### Fixed
- Adding a game to Steam, or killing a running game from the Running tab, could corrupt the TUI's own rendered screen with stray text from the spawned process.

## [1.36.0] — 2026-09-20

### Added
- Launch logs now filter out known Steam-overlay `LD_PRELOAD` noise instead of passing it through verbatim.

### Fixed
- `defaults.windows-version` was reapplied via `winetricks` on every single launch even when it hadn't changed; now only reapplies when the effective version for that prefix actually differs from last time.

## [1.35.1] — 2026-09-20

### Fixed
- Editing a text field (e.g. `target-path`) with wide characters (CJK, etc.) in it rendered past the popup's own right border instead of staying within it.

## [1.35.0] — 2026-09-17

### Added
- Library `s` is now a Share/Add-to popup — Steam (as before) plus a new "Add to Sunshine" option, registering the game with a locally running Sunshine game-streaming server via its own REST API. Prompts for your Sunshine username/password the first time and caches the login.
- An app added to Sunshine now also gets the same resolution-switch `prep-cmd` every LutrisToSunshine-managed app already has, when that setup is detected and enabled.
- New `sunshine.gamescope` setting (global + per-profile override): bakes `-f`/`-w` into a Sunshine app's own launch command, independent of that game's normal desktop-launch gamescope setting. Defaults to none.
- Re-adding a game already in Sunshine now updates its existing entry in place instead of creating a duplicate.

### Fixed
- The Config tab's "check for update" row showed a doubled `v` (e.g. "vv1.2.3") in its finished-update message.

## [1.34.0] — 2026-09-17

### Added
- A failed launch's log now opens in its own new terminal window instead of blocking the invoking terminal — detected from the desktop's own configured terminal (KDE/XFCE/GNOME, plus the freedesktop `xdg-terminal-exec` tool when present), falling back to a handful of common terminal emulators; skipped entirely if none can be found.
- `logging.auto_open_scope` (global + per-profile override): whether that new-terminal auto-open fires for every launch, or only ones started from the TUI (the default).

## [1.33.0] — 2026-09-15

### Changed
- `defaults.windows-version` (and its per-profile override) is now a fixed cycle (winxp/win7/win8/win81/win10/win11) instead of free text — matches the exact set of Windows versions winetricks itself supports for this, so there's no way to type a value winetricks would silently reject.

### Fixed
- `defaults.windows-version` actually applies again in `single` prefix mode — it was silently being dropped entirely unless a profile's own resolved prefix mode was `per-slug`, so a global setting like `win11` never reached the shared prefix at all, leaving it on whatever version the prefix already had (reported as still showing `winxp`).

## [1.32.0] — 2026-09-14

### Added
- Config tab's Desktop integration table gained a "check for update" row — manually checks GitHub for a newer release and, if one exists, downloads and installs it over the running binary (restart to apply).

### Fixed
- Auto-creating a profile for a `.exe` no longer checks only the storage slug for a collision, leaving the display name unchecked — after renaming a profile's slug (which deliberately leaves its name alone), a later same-stemmed exe could land on a slug that was free while still landing on a name another profile already had, showing as two visibly-identical entries in the Library.
- An `.exe` whose filename is made up entirely of non-ASCII characters (e.g. a Japanese title) no longer produces an empty slug — it now falls back to `"app"` like a missing filename already did. An empty slug used to write that profile's `profile.toml` directly into the profiles folder itself instead of its own subfolder, invisible to the Library and silently overwritten by the next same-shaped exe.

## [1.31.0] — 2026-09-14

### Added
- Profile editor's env/winedlloverride editor now shows the corresponding global values below it, read-only — context for what's being overridden, without them being part of the editable list. Auto-scrolls vertically when there isn't room to show every global entry at once.

### Fixed
- Proton detection now checks every Steam library folder (parsed from `steamapps/libraryfolders.vdf`), not just the main Steam root — official Proton builds installed to a secondary drive's library were silently invisible to `proton list`/the picker before.

## [1.30.1] — 2026-09-14

### Fixed
- Text-input popups (target-path, etc.) now scroll horizontally to keep the cursor in view — a buffer wider than the box used to just get silently clipped from the left, so the cursor (and anything typed past it) could scroll off-screen entirely.

## [1.30.0] — 2026-09-14

### Added
- Profile editor: `defaults.prefix_mode` override — forces one profile into its own per-slug prefix (or explicitly back to the shared one), regardless of the global default. Once a profile's own effective mode is per-slug this way, its `proton`/`windows-version` overrides apply too, same as they already do when the *global* default is per-slug.

### Fixed
- Renaming a profile's slug in the editor now checks that profile's own effective prefix mode (global default or its own override) to decide whether to offer moving its real prefix directory — previously checked only the global default, so a profile individually opted into per-slug silently wouldn't get its prefix moved on rename.

## [1.29.0] — 2026-09-09

### Added
- README: a screenshot of the TUI's Library tab, right below the ASCII wordmark.

## [1.28.1] — 2026-09-09

### Fixed
- `LICENSE` had a project-specific copyright notice prepended before the actual GPLv3 text, making it look non-standard — reverted to the pure, unmodified text (verified byte-for-byte against gnu.org's own copy). The copyright notice now lives in a short new README "License" section instead.

## [1.28.0] — 2026-09-08

### Changed
- Relicensed from MIT to GNU GPLv3 (or later). `Cargo.toml` now declares `license = "GPL-3.0-or-later"`; `LICENSE` is now bundled into the release archive too, since conveying the binary requires including a copy of the license.

## [1.27.0] — 2026-09-08

### Added
- `iprolaunch library search <query>` — lists profiles whose name or exe path contains `query` (case-insensitive substring each), the same matching the TUI's quick-search (`f`) uses.

## [1.26.0] — 2026-09-07

### Added
- Running/Library: a real column-aligned table layout (headers, per-column widths) on a wide-enough terminal, replacing the old single concatenated-and-padded line per row. Only the selected row's overflowing cell marquee-scrolls, independently per column, instead of the whole line. Falls back to the previous single-line-per-row layout (whole-row marquee) below a derived minimum width.

### Fixed
- Library `r` now also re-scans Steam shortcut status (the `S` marker), not just the profile list — it never did before, so a shortcut added/removed outside the brief post-`s`-add refresh (or that refresh simply running before Steam finished writing `shortcuts.vdf`) could stay stale indefinitely, even after retrying with `r` as already documented.
- Confirm delete/winetricks/prefix-rename popups: sized to their own content instead of a fixed percentage of the terminal — fixes both excess blank space below a short prompt on a tall terminal, and body text getting silently truncated (no wrapping) on a narrow one.

## [1.25.0] — 2026-09-07

### Added
- Library quick-search (`f`) also matches against a profile's full exe path, not just its name.
- Library list: a per-row `!` marker (alongside the existing `S`) when a profile's exe no longer exists at its saved path — checked on refresh only.

### Fixed
- Library quick-search: pressing Esc while typing (before locking it) left the search box stuck active, silently swallowing every other key (`a`/`e`/`d`/`r`/...) until the TUI was restarted.
- Confirm delete/winetricks/prefix-rename popups: the y/confirm hint is now part of the title (always renders on the border) instead of the last line of the body — a short terminal clipped the body first, hiding it.

## [1.24.0] — 2026-09-07

### Added
- Release archive now bundles `scripts/` (the `binfmt_misc` override scripts).

### Changed
- README compacted: Features/FAQ trimmed to point at the scripts' own `--help` instead of repeating their internals.

## [1.23.0] — 2026-09-07

### Added
- `scripts/binfmt-override-install.sh`/`binfmt-override-uninstall.sh`: retarget the system's `binfmt_misc` Windows-exe handler (e.g. `DOSWin`) at iprolaunch instead of `wine` directly, so a `+x` `.exe` executed directly routes through iprolaunch — backs up the original first, masks it via a same-named `/etc/binfmt.d/` override (survives reboots), restarts `systemd-binfmt.service`, and verifies; uninstall reverts and re-verifies against the backup before deleting it.
- `binfmt-override-install.sh --bin PATH`: points the override at an iprolaunch binary anywhere on disk, not just `$PATH`. Safe to re-run — updates an existing install's interpreter in place instead of refusing.
- iprolaunch now self-reports its own resolved binary path to `~/.config/iprolaunch/bin-path` on every run — `binfmt-override-install.sh` uses it automatically (ahead of `$PATH`) so it stays correct even after the binary moves, no `--bin` needed.

## [1.22.0] — 2026-09-07

### Added
- `iprolaunch <path-to-exe>` now works the same as `iprolaunch run <path>` when the path doesn't match a known name/slug — lets a `binfmt_misc` registration (or a plain `./game.exe`) launch straight through iprolaunch instead of requiring the `run` subcommand explicitly.

## [1.21.1] — 2026-09-07

### Fixed
- Steam library `logo_1280w.png`/`.svg`: re-cropped to the actual artwork (was padded into an oversized fixed canvas SteamGridDB rejected) — transparent, natural aspect ratio, no fixed canvas.

## [1.21.0] — 2026-09-07

### Added
- `defaults.launch_wrapper` (global default + per-profile override): runs the entire launch through an external command (`gamemoderun`, `mangohud`, a frame-generation layer's own wrapper script), regardless of how the game's launched — the native equivalent of a Steam Launch Options wrapper + `%command%`.
- README: documented injecting env vars or a wrapper tool through a Steam shortcut's own Launch Options (confirmed working end-to-end), and the equivalent native `launch_wrapper` config.

### Changed
- Gamepad: R3 now edits the selected profile instead of running winetricks (winetricks still works from a keyboard's `p`, just lost its dedicated button).

## [1.20.1] — 2026-09-07

### Fixed
- Gamepad: retries reconnecting every ~2s while none is detected — Steam Input's virtual controller on a Steam Deck could otherwise go undetected for the rest of the session after Steam recreated it for a different app/game.

## [1.20.0] — 2026-09-06

### Added
- Library `s`: adds a game to Steam as a non-Steam-game shortcut live, via Steam's own "Add a Non-Steam Game" importer (no `shortcuts.vdf` editing, no Steam restart) — optionally bakes in this game's own gamescope flags; shows under its title or name (no internal "#N" suffix); a per-row marker shows what's already added; re-adding an already-added game is refused rather than creating a duplicate.
- `iprolaunch library add-to-steam <name-or-slug> [--gamescope]` — the CLI equivalent.
- Gamepad: LT triggers Library's `s`.

### Fixed
- Any gamescope wrap (`-f`/`-w`/`-b`, a profile's remembered default, or one baked into a Steam shortcut) now automatically skips itself when already running under gamescope (Steam Game Mode always is) instead of crashing with "Gamescope WSI Layer Error".

### Changed
- Library title bar (and its shortcut legend) now marquee-scrolls when too long for the terminal instead of being cut off.

## [1.19.5] — 2026-09-06

### Added
- Configurable gamescope upscale strategy (`-S`/`--scaler`) and adaptive-sync/VRR toggle (`--adaptive-sync`), global default + per-profile override, alongside the existing upscale-filter setting.

## [1.19.4] — 2026-09-06

### Added
- Configurable gamescope output size, refresh rate, nested render resolution, upscale filter, borderless mode, and relative-mouse-mode (global default + per-profile override) — fixes `-m`/`-w` producing a small window instead of filling the screen on a normal desktop.
- `-b`: wraps a launch in a nested `gamescope -b`/`--borderless` session, combinable with `-f`/`-w`.

### Changed
- `-m` renamed to `-w` (long flag `--maximize` unchanged) — frees up `-m` for a future flag.
- README/CLI help: `-f`/`-w`/`-b` documented as not working from inside Steam Game Mode itself (a real gamescope limitation, not an overlay conflict) — only from a non-gamescope session (Desktop Mode, a bare console/SSH).

## [1.19.3] — 2026-09-06

### Fixed
- Launching a second, different game in `single` prefix mode while one was already running could hang forever — now skips the redundant wait automatically.

## [1.19.2] — 2026-09-06

### Fixed
- Killing one game while two ran concurrently in `single` prefix mode killed both — kill/liveness now key on a per-launch id instead of the shared prefix.

## [1.19.1] — 2026-09-06

### Fixed
- CI: install `libudev-dev` before building — needed by the gamepad backend.

## [1.19.0] — 2026-09-06

### Added
- TUI: gamepad navigation (D-pad, face buttons, shoulders, triggers) alongside the keyboard, via `gilrs`.
- Shortcut legends switch to gamepad captions automatically while a controller is in use, and back for the keyboard.

## [1.18.0] — 2026-09-06

### Added
- TUI Library: `p` runs `winetricks` against the selected game's own prefix.

## [1.17.2] — 2026-09-06

### Fixed
- A launch's working directory is now the target exe's own folder, not iprolaunch's.

## [1.17.1] — 2026-09-06

### Fixed
- TUI: a locked quick-search filter now still shows the tab's full shortcut legend.

## [1.17.0] — 2026-09-06

### Added
- `defaults.gamescope` (global/per-profile): remembers `-f`/`-m` per game.
- README: added a Requirements section for external tools.

### Changed
- A profile's `proton` override now only applies in per-slug prefix mode.

## [1.16.0] — 2026-09-06

### Added
- `-f`/`-m`: wrap a launch in a nested `gamescope` session (real fullscreen / stretch-to-fill).

### Changed
- TUI quick-search: Enter now locks the filter instead of immediately launching/killing.
- Bare `iprolaunch` now fails with a clear message when there's no controlling terminal.

## [1.15.1] — 2026-09-06

### Changed
- TUI Library: hides "last launched" entirely instead of showing "never".

## [1.15.0] — 2026-09-06

### Added
- TUI Library: `c` copies a ready-to-paste quick-launch command to the clipboard.
- `iprolaunch add <exe>`: registers a profile without launching it.
- `context-menu install`/`uninstall`: file-manager right-click "Add to IProLaunch Library" action (KDE/GNOME family/XFCE).
- `add`/the context-menu action also copy the quick-launch command to the clipboard.
- TUI: Help (and a new `?` popup) can scroll.
- TUI: status bar shows global key hints when idle.

### Changed
- A freshly-added profile's exe has its execute bit cleared automatically.
- Clipboard copying shells out to `wl-copy`/`xclip` instead of a Rust clipboard crate.

## [1.14.1] — 2026-09-06

### Fixed
- A Proton build under a system-wide `compatibilitytools.d` is now stored/used by absolute path instead of its bare name.

## [1.14.0] — 2026-09-06

### Added
- `integrate install`: adds an app/start-menu entry and a real app icon.
- Project icon/logo finalized.

## [1.13.0] — 2026-09-06

### Added
- TUI: `f` quick-searches Running/Library by name.

## [1.12.0] — 2026-09-06

### Changed
- `logging.mode = "each"` now saves inside each profile's own folder.

## [1.11.0] — 2026-09-06

### Changed
- `defaults.prefix_mode`'s per-exe strategy renamed to per-slug, fixing a prefix-collision gap between same-named exes.
- TUI profile editor: renaming a slug in per-slug mode now confirms first if it would also move a prefix.

## [1.10.0] — 2026-09-06

### Added
- TUI profile editor: `slug` and `name` are now editable.
- Release workflow: draft release body links to the full CHANGELOG.

## [1.9.1] — 2026-09-06

### Changed
- README opens with the same ASCII wordmark as the TUI header.

## [1.9.0] — 2026-09-06

### Added
- TUI text inputs: cursor movement, insert, and delete, not just append-only.
- `integrate`: also registers `.msi` as a default handler.

### Changed
- Marquee scroll waits 2s before moving and resets on selection change.

### Fixed
- `integrate install`'s backup now tops up missing mimetypes instead of skipping the capture entirely.

## [1.8.0] — 2026-09-06

### Added
- TUI: a too-long selected row or popup title now marquee-scrolls instead of clipping.

## [1.7.0] — 2026-09-06

### Added
- Proton scan checks every real install location (Flatpak, official Steam, system-wide).
- TUI profile editor: `target-path` is now editable.
- TUI Library: shows each game's last 2 parent directories; right-aligns "last launched".
- Config tab: desktop integration is its own table (status/location/setup/reapply/uninstall).

### Changed
- `last_launched`'s date format changed to `DD-Mon-YYYY`.

## [1.6.0] — 2026-09-06

### Added
- TUI: full per-game profile editor (Library `e`).
- TUI Library: `r` (refresh) and `d` (delete profile, with confirmation).

### Changed
- `last_launched` time format changed to `HH:MM:SS`.

## [1.5.0] — 2026-09-06

### Added
- TUI: add-by-path now prompts for a title afterward.

### Fixed
- Friendlier error when config/profile TOML fails to parse.

## [1.4.0] — 2026-09-06

### Added
- TUI Config tab: desktop integration row (install/uninstall in place).
- `integrate install` now backs up the prior default handler; `uninstall` restores it.

### Fixed
- `integrate uninstall` now actually restores the prior default instead of leaving no handler.

## [1.3.0] — 2026-09-06

### Added
- `integrate install`/`uninstall`: registers IProLaunch as the default `.exe` handler via `xdg-mime`.

## [1.2.0] — 2026-09-06

### Added
- TUI: manage global `env`/`winedlloverride` entries directly.
- Profile `args`: extra launch args always forwarded.

### Fixed
- A detached launch no longer risks a hanging pager when `auto_open` fires on failure.

## [1.1.0] — 2026-09-06

### Added
- Ctrl+C/SIGTERM during `run` now stops the sandboxed game tree, not just iprolaunch.
- `proton list` subcommand.
- `config init`: interactively pick a default Proton build.
- Automatic GAMEID lookup against the community umu-database.
- Full TUI: running list, library, config editor, help, ASCII header.
- `winedlloverride` section (global + per-profile).

## [1.0.0] — 2026-09-06

### Added
- `run` subcommand: launch an exe, auto-creating its profile.
- `library list` subcommand.
- Quick launch by profile name or slug.
- `config show` subcommand.
- Global config with per-profile overrides, prefix modes, log retention.
- On-the-fly env overrides on quick launch.
- `running list`/`running kill` subcommands.
- `windows-version` is now applied via `winetricks`.
- Post-launch summary reports whether ProtonFixes applied a fix.
- `LICENSE` (MIT).

### Changed
- `last_launched` stored as `DD-MM-YYYY, HH-MM-SS` instead of TOML datetime.
- All timestamps use local time instead of UTC.
