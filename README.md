<div align="center">

<img src="assets/icon.svg" width="128" height="128" alt="IProLaunch logo" />

# IProLaunch

**A small CLI/TUI launcher for running Windows apps and games through Proton on Linux, without going through Steam.**

[![Latest Release](https://img.shields.io/github/v/release/krakerz/IProLaunch?style=for-the-badge&logo=github&label=Release&color=7EC8E3)](https://github.com/krakerz/IProLaunch/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/krakerz/IProLaunch/total?style=for-the-badge&label=Downloads&color=4A5A6A)](https://github.com/krakerz/IProLaunch/releases)
[![Platform](https://img.shields.io/badge/Linux-x86__64-3DDC84?style=for-the-badge&logo=linux&logoColor=white)](https://github.com/krakerz/IProLaunch/releases/latest)
[![License](https://img.shields.io/github/license/krakerz/IProLaunch?style=for-the-badge&color=5C7CFA)](LICENSE)

[Preview](#preview) • [Features](#features) • [Dependencies](#dependencies) • [Installation](#installation) • [Building](#building-from-source) • [Usage](#usage) • [FAQ](#faq)

</div>

## Description

IProLaunch — short for **Instant Proton Launch** — wraps [`umu-launcher`](https://github.com/Open-Wine-Components/umu-launcher) (`umu-run`) so you can launch any Windows `.exe` through Proton from outside Steam. Steam's own Proton integration only covers games added to your Steam library; IProLaunch provides per-game configuration, log retention, quick-launch commands for Steam non-Steam-game shortcuts or `binfmt_misc`, and an optional headless virtual desktop for Sunshine streaming.

> [!NOTE]
> Steam is **not** required to use IProLaunch — only `umu-run` on `$PATH`. Optional integrations for Steam, Sunshine, and desktop file managers are included.

## Preview

<p align="center">
  <img src=".github/readme-images/preview-library.png" width="800" alt="IProLaunch Library tab showing sandboxed game profiles" />
  <br />
  <sub><em>Library tab — manage profiles, quick-search, launch, edit, run winetricks, or share to Steam/Desktop/Sunshine</em></sub>
</p>

| Config | Sunshine |
| :---: | :---: |
| ![IProLaunch Config tab](.github/readme-images/preview-config.png) | ![IProLaunch Sunshine tab](.github/readme-images/preview-sunshine.png) |
| Global defaults, gamescope settings, logging, and desktop integration | Headless Sway virtual desktop and streaming defaults |

## Features

- **Global config with per-game overrides**: Configure Proton version, prefix mode, Windows version, `winearch` (`win32`/`win64`), environment variables, DLL overrides, and launch wrappers globally, then override any setting per profile.
- **Two prefix strategies**: Use one shared prefix or one per profile keyed by slug (renaming a profile moves its prefix directory after confirmation). Per-game Proton and Windows version overrides apply in per-slug mode.
- **Game library**: Every launched `.exe` automatically gets an editable profile, or you can register one without launching via `iprolaunch add <exe>`. `integrate install` adds a file-manager right-click "Add to IProLaunch Library" action (KDE, GNOME/Cinnamon/MATE, XFCE); both it and `add` copy a ready-to-paste quick-launch command to the clipboard.
- **Quick launch & nested gamescope**: Launch by name, slug, or raw `.exe` path (`iprolaunch "<name-or-slug>"`). Flags `-f`/`-w`/`-b` wrap the launch in a nested `gamescope` session (fullscreen, stretch-to-fill, borderless; combinable and remembered per game, with output/nested dimensions, refresh, filter, scaler, mouse-grab, and adaptive sync configurable via `gamescope_settings`). Automatically skips gamescope when already running inside Game Mode (see FAQ).
- **Wrapper commands**: `defaults.launch_wrapper` (global default or profile override) runs the entire launch through an external wrapper such as `gamemoderun`, `mangohud`, or a frame-generation layer.
- **Per-launch logging**: Configurable retention and shared or per-profile log folders, filtering out known Steam-overlay `LD_PRELOAD` noise. On a failed launch, `logging.auto_open` opens the log in a new terminal window; `logging.auto_open_scope` controls whether this triggers for TUI launches only (`tui-only`, default) or all launches (`always`).
- **Proton detection & GAMEID matching**: `proton list` and `config init` detect installed Proton builds across native/Flatpak Steam, official Steam installs, and distro packages. Automatic GAMEID matching against the [umu-database](https://umu.openwinecomponents.org) enables protonfixes when available.
- **Process tree cleanup**: `Ctrl+C` and `iprolaunch running kill` stop the entire sandboxed game tree.
- **Full TUI & Gamepad navigation**: Run `iprolaunch` with no arguments for Running games (with quick-kill), Library (launch/add/edit/delete, `f` quick-search, `p` to run `winetricks` against the game's prefix), Config, Sunshine, and Help (`?`). Gamepad input works out of the box alongside keyboard controls, with automatic legend switching.
- **Share & Add-to (`s`)**:
  - **Steam**: Add a game live as a non-Steam-game shortcut via Steam's own importer (`steam://addnonsteamgame/`) with no `shortcuts.vdf` editing or restart required. Refuses duplicates if the game is already in Steam.
  - **Desktop shortcut**: Add or update an app-launcher `.desktop` entry under `~/.local/share/applications/iprolaunch/` with the game's cover as its icon.
  - **Sunshine**: Add or update a game in Sunshine via its REST API (prompts once for Sunshine credentials, then caches them). Sunshine games run in fullscreen gamescope by default (configurable globally or per profile).
  - Library rows show status markers: `D` (desktop shortcut), `SU` (Sunshine), `S` (Steam), and `!` (missing `.exe`).
- **Headless Sunshine virtual desktop**: Built-in Sway virtual desktop for [Sunshine](https://github.com/LizardByte/Sunshine) game streaming. Isolates streamed input devices from the host desktop (Hyprland, Sway, KDE), keeps host audio active, dynamically matches client resolution/refresh/audio, and fetches cover art (profile Steam app ID override, SteamGridDB, or Steam store).
- **Desktop integration & self-update**: `iprolaunch integrate install` registers as the default handler for `.exe`/`.bat`/`.cmd`/`.msi`, installs an app-menu entry, and installs file-manager right-click actions (backing up prior defaults for `integrate uninstall`). The Config tab also includes a signature-verified "check for update" action against GitHub Releases.

## Dependencies

### Runtime

**Required:**

- [`umu-launcher`](https://github.com/Open-Wine-Components/umu-launcher) (`umu-run` on `$PATH`) — launches Windows executables through Proton.
- **A Proton build** — auto-managed by default (`defaults.proton = "system"` via `umu-run`), or a locally installed build detected by `iprolaunch proton list`.

**Optional** (each unlocks a specific feature and degrades gracefully if missing):

- [`gamescope`](https://github.com/ValveSoftware/gamescope) — `-f`/`-w`/`-b` flags and Sunshine `gamescope` wrapping.
- `winetricks` — Library `p` action (also uses system `wine` when `proton = "system"`).
- `xdg-utils` (`xdg-mime`) — `integrate install`/`uninstall`.
- `desktop-file-utils` (`update-desktop-database`) — desktop entry database refresh.
- `gtk-update-icon-cache` — icon-cache refresh after `integrate install`.
- `kbuildsycoca6` or `kbuildsycoca5` — refreshes KDE/Dolphin's service menu after `context-menu install`.
- `wl-copy`/`wl-paste` (Wayland) or `xclip` (X11) — clipboard integration (`c`, `add`, right-click action).
- `steam` — live non-Steam-game import via `steam://addnonsteamgame/`.
- **Sunshine virtual desktop** (`iprolaunch sunshine service`) — `sunshine`, `sway`, `swaymsg`, `pactl`, `systemctl`, plus `hyprctl` on Hyprland or `busctl` on KDE.
- **GUI mode (`-gm`)** — Wayland or X11 session with OpenGL.

### Build

- **Rust toolchain**: Rust >= 1.85 (required for Rust 2024 edition), plus `rustfmt` and `clippy` if running formatting/lint checks.
- **`libudev` development headers** (`libudev.pc`, required by `gilrs` for gamepad support on Linux).
  - Debian/Ubuntu:
    ```sh
    sudo apt-get install -y libudev-dev
    ```
  - Other distributions: install the package providing `libudev.pc` and `libudev` development headers.

## Installation

1. Download the latest `iprolaunch-v<version>.tar.gz` release archive (and optional `.sig` signature) from [GitHub Releases](https://github.com/krakerz/IProLaunch/releases).
2. Extract the archive and place the `iprolaunch` binary on your `$PATH` (for example, `~/.local/bin/iprolaunch`).
3. To update later, use **"check for update"** in the TUI's Config tab, which downloads and verifies the release signature before replacing the running binary (restart to apply).

## Building from source

Ensure you have the [Build dependencies](#build) installed, then run:

```sh
git clone https://github.com/krakerz/IProLaunch.git && cd IProLaunch && cargo build --release
```

The compiled binary is written to `target/release/iprolaunch`.

## Usage

### Quick start

```sh
# Launch the TUI (Running, Library, Config, Sunshine, Help)
iprolaunch

# Launch an exe directly (creates a library profile on first run)
iprolaunch run ~/Games/EldenRing/Game/eldenring.exe

# Quick-launch an existing profile by name or slug
iprolaunch "eldenring#1"
```

### CLI reference

```sh
# Register an exe as a library profile without launching it
iprolaunch add ~/Games/EldenRing/Game/eldenring.exe

# Run with one-off overrides or extra forwarded args
iprolaunch run --proton GE-Proton9-20 --env WINEDLLOVERRIDES="winhttp=n,b" ~/Games/game.exe -- --dx11

# Library management
iprolaunch library list
iprolaunch library search elden
iprolaunch library add-to-steam "eldenring#1" [--gamescope]
iprolaunch library add-desktop "eldenring#1"
iprolaunch library remove-desktop "eldenring#1"

# Quick-launch wrapped in nested gamescope (-f fullscreen, -w stretch-to-fill, -b borderless)
iprolaunch -f "eldenring#1"
iprolaunch -w "eldenring#1"
iprolaunch -b "eldenring#1"

# Open the TUI in its own window (for Steam Game Mode)
iprolaunch -gm 1920x1200

# Inspect or stop running launches
iprolaunch running list
iprolaunch running kill "eldenring#1"

# Proton builds and global config
iprolaunch proton list
iprolaunch config init
iprolaunch config show

# Desktop integration & file-manager right-click actions
iprolaunch integrate install
iprolaunch integrate uninstall
iprolaunch context-menu install [kde|gnome|xfce]
iprolaunch context-menu uninstall [kde|gnome|xfce]

# Sunshine virtual desktop & systemd service management
iprolaunch sunshine install-service
iprolaunch sunshine service [--sunshine <bin>]
iprolaunch sunshine prep <do|undo> [slug]
```

### Game Mode (-gm)

Add `iprolaunch` itself as a non-Steam game with `-gm` (`--gamemode`) to run the full TUI in its own window without a terminal:

```text
Target:         ~/.local/bin/iprolaunch
Launch Options: -gm 1920x1200
```

- **Size**: Set to your display resolution (for example, `1280x800` on a Steam Deck); omitting the size opens fullscreen. In Steam Game Mode, set the shortcut's **Properties → Game Resolution** to **Native** so gamescope does not upscale from a lower resolution.
- **Zoom**: `Ctrl+-` / `Ctrl+=` (`Ctrl+0` resets), or hold **View** and press **LT** / **RT** on a gamepad. The zoom level is remembered.
- **Controller**: Set the shortcut's Controller Layout to **Gamepad** (see the TUI's Help tab for the button map).
- While a game or `winetricks` runs, the window displays its output; press `Enter` (or `B`) to return.

For a single game, point the Steam shortcut at `iprolaunch "<name-or-slug>"` instead.

### Streaming with Sunshine

Sunshine is expected to run on the same machine as IProLaunch (`[sunshine].host` defaults to `localhost`; pointing `host` at another machine is unsupported, and self-signed TLS certificates are only accepted if `insecure_tls = true`).

1. In the TUI's **Sunshine** tab, select **setup sunshine service** (or run `iprolaunch sunshine install-service`). This configures Sunshine's systemd user drop-in to run `iprolaunch sunshine service`, sets `audio_sink` to the stream sink, installs a WirePlumber rule so the stream sink is not remembered as a game's default output (restart WirePlumber once to apply), and updates existing Sunshine entries. Then select **restart sunshine**.
2. Add games to Sunshine from the Library tab using `s` (Share/Add-to).
3. Adjust default stream resolution, refresh rate, borderless mode, and audio channels in the **Sunshine** tab, or override them per game in the profile editor.
4. Cover art is resolved in order: per-profile Steam app ID override, SteamGridDB (if `[steamgriddb].api_key` is set), then the Steam store by exact name. Covers are cached locally.

Games run in a dedicated Sway virtual desktop with streamed input devices isolated from the host on Hyprland, Sway, and KDE, while keeping the host PC's audio output active.

### Configuration

- **Global config**: `~/.config/iprolaunch/config.toml` (created with defaults on first run; see [`config/config.example.toml`](config/config.example.toml)).
  - Sections: `[defaults]`, `[logging]`, `[gamedb]`, `[env]`, `[winedlloverride]`, `[sunshine]`, `[steamgriddb]`.
  - Notable options include `defaults.winearch` (`win32`/`win64`), `defaults.launch_wrapper`, `logging.auto_open_scope` (`tui-only`/`always`), `sunshine.borderless`, and `gamescope_settings` (`output_width`, `output_height`, `refresh`, `nested_width`, `nested_height`, `filter`, `scaler`, `borderless`, `grab_cursor`, `adaptive_sync`).
- **Per-game overrides**: `~/.config/iprolaunch/profiles/<slug>/profile.toml` (editable via the Library tab's `e` key or directly). Supports prefix mode, Proton version, prefix path, Windows version, `winearch`, `gamescope` / `gamescope_settings`, `logging`, `env`, `[winedlloverride]`, `args`, `launch_wrapper`, `title`, and `gameid` (pins a `UMU_ID`, or `umu-default` to disable game-specific fixes).

### Injecting env vars or a wrapper tool

#### Via Steam Launch Options

Once a game is added to Steam, its Launch Options behave like any Steam non-Steam-game shortcut. Anything using `%command%` passes down through `iprolaunch` → `umu-run` → Proton → the game.

A wrapper tool must come **before** `%command%`, and flags or slugs meant for `iprolaunch` must come **after** `%command%`:

```sh
~/lsfg %command% "-f" "app"
```

Plain environment variables can be placed directly before `%command%`:

```sh
LSFG_MULTIPLIER=2 %command% "-f" "app"
```

#### Native to IProLaunch

To apply a wrapper regardless of how a game is launched (`run`, quick-launch, or Steam shortcut), set `defaults.launch_wrapper` globally or per profile:

```toml
[defaults]
launch_wrapper = "gamemoderun"
```

The command is whitespace-split (no shell-quoting support), and a leading `~/` is expanded.

## FAQ

**Do I need Steam installed?**
No — `iprolaunch` only requires `umu-run` on `$PATH`.

**Can I still add a game to Steam as a non-Steam game?**
Yes — use Library `s` or `iprolaunch library add-to-steam "<name-or-slug>"`, or point a manual shortcut at `iprolaunch "<name-or-slug>"`. For the full TUI in Game Mode, use `iprolaunch -gm`.

**Can I make `.exe` files run through IProLaunch when executed directly (e.g. via `binfmt_misc`)?**
Yes — `iprolaunch <path>` launches a raw path just like `iprolaunch run <path>`. `scripts/binfmt-override-install.sh` can retarget your distro's Windows-exe `binfmt_misc` handler to `iprolaunch` (backs up the original first, and `scripts/binfmt-override-uninstall.sh` reverses it). Both require `sudo` and are meant to be inspected and run manually (`--help` for details). The `.exe` file itself must have `+x` permission for the kernel to invoke `binfmt_misc`.

**Why does `-f`/`-w`/`-b` fail or get skipped in Steam Game Mode?**
`gamescope`'s own WSI layer disables its swapchain hook when nested inside another `gamescope` session, which Steam Game Mode always is. IProLaunch detects when it is already running inside `gamescope` and automatically skips nested `gamescope` wrapping instead of crashing.

**Does it need internet access?**
Only to auto-fetch the `umu-database` (re-checked every 7 days by default via `[gamedb].update_interval_days`), download a Proton build via `umu-run` when `proton = "system"`, or fetch covers/updates on demand. Launches still work offline.

**After `integrate uninstall`, `.exe` files open with something else again — is that a bug?**
No — `integrate install` backs up the previous default handler and `integrate uninstall` restores it (or leaves it unset if none was configured before).

## Credits

- [`umu-launcher`](https://github.com/Open-Wine-Components/umu-launcher) — Proton/runtime execution via `umu-run`.
- [LutrisToSunshine](https://github.com/Arbitrate3280/LutrisToSunshine) — design basis for the headless Sunshine virtual desktop.

---

### Notes

Built and maintained with the help of AI.
