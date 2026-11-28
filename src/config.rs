use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

pub fn project_dirs() -> Result<ProjectDirs> {
    ProjectDirs::from("", "", "iprolaunch").context("could not determine home directory")
}

pub fn expand_home(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/")
        && let Some(dirs) = directories::UserDirs::new()
    {
        return dirs.home_dir().join(rest);
    }
    PathBuf::from(path)
}

/// Context message for a TOML parse failure on the global `config.toml`.
/// `toml`'s own error (attached below this by `.with_context`, as "Caused
/// by") already points at the exact line/column with a caret and a
/// diagnosis like `expected \`"\`, \`'\``, but that phrasing assumes TOML
/// familiarity — this adds a plain-English common-fix hint and an escape
/// hatch, found necessary after a real manually-edited `config.toml` (an
/// unquoted string value) broke every subcommand with just the raw parser
/// error (see project NOTES.md, 2026-09-06).
fn config_parse_error_context(path: &std::path::Path) -> String {
    format!(
        "parsing {} — TOML syntax error (see below for the exact line). Common fix: text values need quotes, e.g. `KEY = \"value\"` not `KEY = value`. If you're stuck, delete this file and run `iprolaunch config init` to regenerate the defaults (this loses any manual edits in it)",
        path.display()
    )
}

/// Same as `config_parse_error_context`, but for a per-game `profile.toml` —
/// `config init` only regenerates the global config, so the escape hatch
/// here is just deleting the broken file (iprolaunch recreates a fresh,
/// default profile for that exe the next time it's launched).
fn profile_parse_error_context(path: &std::path::Path) -> String {
    format!(
        "parsing {} — TOML syntax error (see below for the exact line). Common fix: text values need quotes, e.g. `KEY = \"value\"` not `KEY = value`. If you're stuck, delete this file — iprolaunch recreates a fresh profile for that exe the next time you launch it (this loses any manual edits in it)",
        path.display()
    )
}

/// Local wall-clock time, falling back to UTC if the local offset can't be
/// determined (`time`'s detection can fail on some platforms/thread states).
pub fn now_local() -> time::OffsetDateTime {
    let now = time::OffsetDateTime::now_utc();
    now.to_offset(time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC))
}

/// Three-letter month name for `Profile::mark_launched_now`'s
/// `DD-Mon-YYYY` date — `time::Month`'s own `Display` spells out the full
/// name ("September"), not the abbreviation this format wants.
fn month_abbrev(m: time::Month) -> &'static str {
    match m {
        time::Month::January => "Jan",
        time::Month::February => "Feb",
        time::Month::March => "Mar",
        time::Month::April => "Apr",
        time::Month::May => "May",
        time::Month::June => "Jun",
        time::Month::July => "Jul",
        time::Month::August => "Aug",
        time::Month::September => "Sep",
        time::Month::October => "Oct",
        time::Month::November => "Nov",
        time::Month::December => "Dec",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PrefixMode {
    Single,
    /// One prefix per profile, keyed by that profile's own (already-
    /// disambiguated) slug — see `prefix::resolve`. `alias` accepts an
    /// existing `config.toml`'s `"per-exe"` (this variant's old name and
    /// serialized form, before prefixes were keyed by slug instead of a
    /// freshly re-derived-from-the-exe-path value that never got
    /// disambiguated the way a profile's own slug does) so a config
    /// written by an older build keeps loading; re-saving rewrites it to
    /// `"per-slug"`.
    #[serde(rename = "per-slug", alias = "per-exe")]
    PerSlug,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogMode {
    /// All profiles' logs in one shared place — `logging.path` if set,
    /// else `~/.config/iprolaunch/logs/` (see `Config::log_dir`).
    Single,
    /// Each profile's logs live inside that profile's own folder
    /// (`~/.config/iprolaunch/profiles/<slug>/logs/`) — not under a shared
    /// logs root at all, and not affected by `logging.path` (that only
    /// applies to `Single`) — see `logging::LogSession::start`.
    Each,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordMode {
    All,
    Errors,
    Off,
}

/// Whether (and how) to wrap a launch in a nested `gamescope` session —
/// see `launch::GamescopeMode` for what `Fullscreen`/`Maximize` actually
/// pass to `gamescope` itself. Lets `iprolaunch <slug>` remember the same
/// choice `-f`/`-m` would set for one launch, without retyping it —
/// `-f`/`-m` on the command line still win when actually passed (see
/// `launch::run`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum GamescopeSetting {
    #[default]
    None,
    Fullscreen,
    Maximize,
}

/// `-F`/`--filter` (gamescope's upscaler filter) — real gamescope option
/// values, confirmed against the actually-installed `gamescope --help`
/// (3.16.25), not guessed. Always `Option`-wrapped (both globally and per
/// profile) rather than baking in its own "none" variant like
/// `GamescopeSetting` does — there's no sensible global default to fall
/// back to, "don't pass `-F` at all, let gamescope pick" is the only
/// reasonable unset state at any level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GamescopeFilter {
    Linear,
    Nearest,
    Fsr,
    Nis,
    Pixel,
}

/// `-S`/`--scaler` (gamescope's own upscale-strategy option) — real
/// gamescope option values, confirmed against the actually-installed
/// `gamescope --help` (3.16.25), not guessed. Pairs with `filter` (both only
/// matter when the output and nested resolutions differ); same
/// always-`Option`-wrapped treatment for the same reason — no sensible
/// non-`None` global default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GamescopeScaler {
    Auto,
    Integer,
    Fit,
    Fill,
    Stretch,
}

/// A prefix's bit-ness — passed straight through as the `WINEARCH` env var
/// on every launch (see `launch::run`). Only actually *decided* the moment a
/// prefix is first created; changing it against an already-existing prefix
/// does nothing (wine keeps whatever arch that prefix was created with, or
/// on some builds errors outright on the mismatch) — the TUI warns about
/// this whenever the value changes (see `tui::config::cycle_field`/
/// `tui::profile_editor::cycle_field`), since there's no way to convert an
/// existing prefix in place; it has to be deleted and recreated.
///
/// `Win32` is increasingly unsupported: Wine's WoW64 rewrite (the
/// architecture every current Proton/GE-Proton build is based on) dropped
/// the ability to create a pure 32-bit-only prefix at all — attempting it
/// against a build that has already made that jump fails outright with
/// "WINEARCH is set to 'win32' but this is not supported in wow64 mode".
/// Only an older, pre-rewrite Proton/GE-Proton build still honors it.
/// `Win64`'s WoW64 layer already runs 32-bit *and* 64-bit Windows binaries
/// side by side — `Win32` is never needed just to run a 32-bit game, only
/// for the narrower case of wanting a prefix with no 64-bit support at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WineArch {
    Win32,
    #[default]
    Win64,
}

impl WineArch {
    /// The exact `WINEARCH` value.
    pub fn as_str(self) -> &'static str {
        match self {
            WineArch::Win32 => "win32",
            WineArch::Win64 => "win64",
        }
    }
}

/// The Windows version a prefix reports itself as — passed straight through
/// to `winetricks -q <verb>` (see `launch::apply_windows_version`), so each
/// variant's `#[serde(rename)]` is the exact winetricks verb, confirmed
/// against the actually-installed winetricks' own `w_metadata win* settings`
/// entries, not guessed. Deliberately scoped to the handful of versions
/// actually relevant to launching a game via Proton today — not winetricks'
/// full historical verb list, which also covers win95/98/me/2k/2k3/2k8/2k8r2/
/// 3.1/2.0, never a sensible choice here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WindowsVersion {
    WinXp,
    Win7,
    Win8,
    Win81,
    #[default]
    Win10,
    Win11,
}

/// Whether `logging.auto_open`'s new-terminal spawn (see `terminal` module)
/// fires only for a launch triggered from the TUI, or for every launch
/// regardless of how iprolaunch was invoked. Defaults to `TuiOnly`: a launch
/// from the TUI already has a window (the TUI itself, switchable back to
/// from Steam/the desktop the same way the game's own window is) for the
/// user to return to, so popping a second one for the log is unsurprising —
/// but a launch with no TUI involved at all (a Steam shortcut, a
/// `binfmt_misc`/file-manager double-click, gamescope Game Mode) has no
/// guarantee a spawned terminal window would even get focus, or that
/// there's a keyboard attached to use it, so that stays opt-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum AutoOpenScope {
    #[default]
    TuiOnly,
    Always,
}

impl WindowsVersion {
    /// The exact winetricks verb for this version.
    pub fn as_str(self) -> &'static str {
        match self {
            WindowsVersion::WinXp => "winxp",
            WindowsVersion::Win7 => "win7",
            WindowsVersion::Win8 => "win8",
            WindowsVersion::Win81 => "win81",
            WindowsVersion::Win10 => "win10",
            WindowsVersion::Win11 => "win11",
        }
    }
}

/// Extra `gamescope` launch settings, layered the same way at both the
/// global and per-profile level (each field independently `None` = "don't
/// pass this flag, let gamescope use its own default" — there's no
/// sensible non-`None` global default for a screen resolution, so unlike
/// most of `Defaults`' other fields this can't just always have a real
/// value). `output_*` is gamescope's own `-W`/`-H` (the real display size —
/// gamescope only auto-detects this when it owns the display directly,
/// e.g. bare DRM/KMS or Steam Game Mode's own outer instance; nested inside
/// an existing desktop session it defaults to a small fixed window instead,
/// a real reported bug this exists to fix). `nested_*` is `-w`/`-h` (the
/// game's own internal render resolution — lets it render lower than the
/// output and have gamescope upscale, `filter` picks how).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GamescopeSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nested_width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nested_height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<GamescopeFilter>,
    /// Gamescope's own `-S`/`--scaler` — how it upscales when `filter` is
    /// engaged (nested/output resolutions differ). Config-only, no CLI flag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scaler: Option<GamescopeScaler>,
    /// Gamescope's own `-b`/`--borderless` — merged with the CLI `-b` flag
    /// at launch time (either one turns it on for that launch, see
    /// `launch::run`); `None`/`Some(false)` both mean "don't pass it".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub borderless: Option<bool>,
    /// Gamescope's own `--force-grab-cursor` ("always use relative mouse
    /// mode instead of flipping dependent on cursor visibility") — real
    /// option, confirmed against the actually-installed `gamescope --help`
    /// (3.16.25). Config-only, no CLI flag (distinct from `-g`/`--grab`,
    /// which grabs the *keyboard* — a different, not-yet-exposed option).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grab_cursor: Option<bool>,
    /// Gamescope's own `--adaptive-sync` (VRR) — simple bool toggle, same
    /// pattern as `borderless`/`grab_cursor`. Config-only, no CLI flag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adaptive_sync: Option<bool>,
}

impl GamescopeSettings {
    /// Field-by-field merge: the profile's own value wins when set, else
    /// falls back to the global default — same pattern as every other
    /// per-profile override in `Config::effective`.
    fn merge(self, profile: Self) -> Self {
        Self {
            output_width: profile.output_width.or(self.output_width),
            output_height: profile.output_height.or(self.output_height),
            refresh: profile.refresh.or(self.refresh),
            nested_width: profile.nested_width.or(self.nested_width),
            nested_height: profile.nested_height.or(self.nested_height),
            filter: profile.filter.or(self.filter),
            scaler: profile.scaler.or(self.scaler),
            borderless: profile.borderless.or(self.borderless),
            grab_cursor: profile.grab_cursor.or(self.grab_cursor),
            adaptive_sync: profile.adaptive_sync.or(self.adaptive_sync),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Defaults {
    pub proton: String,
    pub prefix_mode: PrefixMode,
    pub prefix_path: String,
    pub prefixes_root: String,
    #[serde(rename = "windows-version", default)]
    pub windows_version: WindowsVersion,
    #[serde(default)]
    pub winearch: WineArch,
    #[serde(default)]
    pub gamescope: GamescopeSetting,
    #[serde(default, skip_serializing_if = "is_default_gamescope_settings")]
    pub gamescope_settings: GamescopeSettings,
    /// A command to run the whole launch *through* — `<wrapper> <what
    /// iprolaunch would otherwise have run directly>`, e.g. `gamemoderun`,
    /// `mangohud`, or a frame-generation layer's own wrapper script.
    /// Distinct from both `env` (values, not a command to exec) and a
    /// profile's `args` (appended *after* the target exe, forwarded to the
    /// exe itself — this instead wraps the *entire* invocation, including
    /// `gamescope` when that's also active). Mirrors what a Steam Launch
    /// Options wrapper prefix + `%command%` already does for a game added
    /// to Steam (see README's "Injecting env vars or a wrapper tool via a
    /// Steam shortcut") — this is the same idea, native to iprolaunch, so
    /// it applies the same way regardless of how the game's launched
    /// (`run`, quick-launch, or a Steam shortcut pointed back at
    /// `iprolaunch <slug>`). Split on whitespace at launch time (see
    /// `launch::wrapper_argv`) — no shell quoting support, matching how
    /// `args` is already parsed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_wrapper: Option<String>,
}

fn is_default_gamescope_settings(s: &GamescopeSettings) -> bool {
    *s == GamescopeSettings::default()
}

impl Default for Defaults {
    fn default() -> Self {
        Self {
            proton: "system".into(),
            prefix_mode: PrefixMode::Single,
            prefix_path: "~/.local/share/iprolaunch/prefix".into(),
            prefixes_root: "~/.local/share/iprolaunch/prefixes".into(),
            windows_version: WindowsVersion::default(),
            winearch: WineArch::default(),
            gamescope: GamescopeSetting::None,
            gamescope_settings: GamescopeSettings::default(),
            launch_wrapper: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Logging {
    pub mode: LogMode,
    /// Blank => `<config dir>/logs`. Only consulted when `mode == Single`.
    #[serde(default)]
    pub path: String,
    pub keep: u32,
    pub record: RecordMode,
    pub auto_open: bool,
    #[serde(default)]
    pub auto_open_scope: AutoOpenScope,
}

impl Default for Logging {
    fn default() -> Self {
        Self {
            mode: LogMode::Single,
            path: String::new(),
            keep: 3,
            record: RecordMode::Errors,
            auto_open: true,
            auto_open_scope: AutoOpenScope::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GameDb {
    /// Days between automatic re-downloads of the umu-database CSV.
    pub update_interval_days: u32,
}

impl Default for GameDb {
    fn default() -> Self {
        Self {
            update_interval_days: 7,
        }
    }
}

/// Sunshine's own local REST API — used by the Library's Share/Add-to popup
/// to register a game with a running Sunshine install (see `sunshine.rs`).
/// `host`/`port`/`username`/`auth_token` are inherently global (one Sunshine
/// server, one login) — `gamescope` is the one field here with its own
/// per-profile override (`ProfileDefaults::sunshine_gamescope`), since a
/// streamed session often wants different framing than that same game's
/// normal desktop launch (see `Config::effective_sunshine_gamescope`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Sunshine {
    pub host: String,
    pub port: u16,
    /// Skip TLS certificate verification for a non-loopback `host` (loopback
    /// always skips it, for Sunshine's self-signed certificate).
    #[serde(default)]
    pub insecure_tls: bool,
    /// Remembered only so a re-login (after `auth_token` goes stale) doesn't
    /// need it retyped — never the password itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// The cached `Basic <base64>` auth header from the last successful
    /// `sunshine::login` — not the raw password, but still a live credential
    /// (equivalent to it, being reversible base64), so this is only ever
    /// written after a real successful login, never guessed/pre-filled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth_token: Option<String>,
    /// Run Sunshine games in gamescope, fullscreen with the game's window
    /// stretched to fill it (`-f -w`). Independent of `Defaults::gamescope`,
    /// which is for normal desktop launches.
    #[serde(
        default = "default_true",
        deserialize_with = "sunshine_gamescope_compat"
    )]
    pub gamescope: bool,
    #[serde(default)]
    pub resolution_mode: ResolutionMode,
    /// Used in `fixed` mode, and as the fallback when the client's own
    /// values are missing from the prep-cmd environment.
    #[serde(default = "default_stream_width")]
    pub width: u32,
    #[serde(default = "default_stream_height")]
    pub height: u32,
    #[serde(default = "default_stream_refresh")]
    pub refresh: u32,
    /// Upper bound on whatever refresh the client asks for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_cap: Option<u32>,
    #[serde(default = "default_stream_scale")]
    pub scale: f64,
    /// PipeWire/Pulse sink the game plays into; Sunshine's own `audio_sink`
    /// must name the same sink to capture it.
    #[serde(default = "default_stream_audio_sink")]
    pub audio_sink: String,
    #[serde(default)]
    pub audio_channels: AudioChannels,
    /// Disable Sunshine's virtual input devices on the host desktop for the
    /// stream's duration, so streamed input only reaches the virtual desktop.
    #[serde(default = "default_true")]
    pub input_isolation: bool,
    /// Exact host device names to isolate; empty = auto-detect Sunshine's
    /// own (`libvirtualhid-*`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input_match: Vec<String>,
    #[serde(default)]
    pub cursor: CursorMode,
    /// Keep the host's own default audio output while streaming, instead of
    /// letting Sunshine switch the whole PC to its stream sink.
    #[serde(default = "default_true")]
    pub keep_host_audio: bool,
    /// The virtual desktop's Sway IPC socket name, under `$XDG_RUNTIME_DIR`.
    #[serde(default = "default_stream_socket")]
    pub socket_name: String,
}

/// `sunshine.gamescope` was `"none" | "fullscreen" | "maximize"` before it
/// became a bool; old values still load (`none` = off, the rest = on).
#[derive(Deserialize)]
#[serde(untagged)]
enum SunshineGamescopeValue {
    Bool(bool),
    Legacy(GamescopeSetting),
}

impl From<SunshineGamescopeValue> for bool {
    fn from(v: SunshineGamescopeValue) -> bool {
        match v {
            SunshineGamescopeValue::Bool(b) => b,
            SunshineGamescopeValue::Legacy(s) => s != GamescopeSetting::None,
        }
    }
}

fn sunshine_gamescope_compat<'de, D: serde::Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    SunshineGamescopeValue::deserialize(d).map(Into::into)
}

fn optional_sunshine_gamescope_compat<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<bool>, D::Error> {
    Option::<SunshineGamescopeValue>::deserialize(d).map(|v| v.map(Into::into))
}

fn default_stream_width() -> u32 {
    1920
}
fn default_stream_height() -> u32 {
    1080
}
fn default_stream_refresh() -> u32 {
    60
}
fn default_stream_scale() -> f64 {
    1.0
}
fn default_stream_audio_sink() -> String {
    "iprolaunch-stream".to_string()
}
fn default_stream_socket() -> String {
    "iprolaunch-sunshine.sock".to_string()
}
fn default_true() -> bool {
    true
}

impl Default for Sunshine {
    fn default() -> Self {
        Self {
            host: "localhost".to_string(),
            port: 47990,
            insecure_tls: false,
            username: None,
            auth_token: None,
            gamescope: true,
            resolution_mode: ResolutionMode::default(),
            width: default_stream_width(),
            height: default_stream_height(),
            refresh: default_stream_refresh(),
            refresh_cap: None,
            scale: default_stream_scale(),
            audio_sink: default_stream_audio_sink(),
            audio_channels: AudioChannels::default(),
            input_isolation: true,
            input_match: Vec::new(),
            cursor: CursorMode::default(),
            keep_host_audio: true,
            socket_name: default_stream_socket(),
        }
    }
}

/// The virtual desktop's mouse cursor in the stream. `auto` hides it after a
/// few seconds without mouse movement, e.g. while playing with a controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum CursorMode {
    #[default]
    Auto,
    Hidden,
    Visible,
}

impl CursorMode {
    /// Sway's `seat * hide_cursor` idle timeout in ms (0 = never hide).
    pub fn hide_timeout_ms(self) -> u32 {
        match self {
            CursorMode::Auto => 3000,
            CursorMode::Hidden => 1,
            CursorMode::Visible => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ResolutionMode {
    #[default]
    MatchClient,
    Fixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AudioChannels {
    #[default]
    #[serde(rename = "match-client")]
    MatchClient,
    #[serde(rename = "stereo")]
    Stereo,
    #[serde(rename = "5.1")]
    Surround51,
    #[serde(rename = "7.1")]
    Surround71,
}

impl AudioChannels {
    pub fn count(self) -> Option<u32> {
        match self {
            AudioChannels::MatchClient => None,
            AudioChannels::Stereo => Some(2),
            AudioChannels::Surround51 => Some(6),
            AudioChannels::Surround71 => Some(8),
        }
    }
}

/// The display mode one stream's virtual desktop should use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamMode {
    pub width: u32,
    pub height: u32,
    pub refresh: u32,
}

/// SteamGridDB (cover art for Sunshine apps). Free key from
/// steamgriddb.com → Preferences → API.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SteamGridDb {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub defaults: Defaults,
    #[serde(default)]
    pub logging: Logging,
    #[serde(default)]
    pub gamedb: GameDb,
    #[serde(default)]
    pub sunshine: Sunshine,
    #[serde(default)]
    pub steamgriddb: SteamGridDb,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// One line per DLL: `dllname = "n,b"` (Wine's own mode syntax — `n`
    /// native, `b` builtin, comma-separated fallback order, or `d`
    /// disabled). Joined with `;` into a single `WINEDLLOVERRIDES` value at
    /// launch — see `Effective::winedlloverride` / `launch::run`.
    #[serde(default)]
    pub winedlloverride: BTreeMap<String, String>,
}

impl Config {
    fn path() -> Result<PathBuf> {
        Ok(project_dirs()?.config_dir().join("config.toml"))
    }

    /// Loads `config.toml`, writing out the documented defaults on first run.
    pub fn load_or_init() -> Result<Self> {
        let path = Self::path()?;
        let raw = match fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                let cfg = Self::default();
                cfg.save()?;
                return Ok(cfg);
            }
            Err(err) => {
                return Err(err).with_context(|| format!("reading {}", path.display()));
            }
        };
        toml::from_str(&raw).with_context(|| config_parse_error_context(&path))
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        }
        let raw = toml::to_string_pretty(self)?;
        write_atomic_private(&path, raw.as_bytes())
    }

    /// Resolves the log directory, applying the single-mode path override.
    pub fn log_dir(&self) -> Result<PathBuf> {
        if self.logging.mode == LogMode::Single && !self.logging.path.is_empty() {
            return Ok(expand_home(&self.logging.path));
        }
        Ok(project_dirs()?.config_dir().join("logs"))
    }

    /// Whether a game's Sunshine app runs in gamescope: the profile's own
    /// `sunshine_gamescope` override if set, else the global setting.
    pub fn effective_sunshine_gamescope(&self, profile: Option<&Profile>) -> bool {
        profile
            .and_then(|p| p.defaults.sunshine_gamescope)
            .unwrap_or(self.sunshine.gamescope)
    }

    /// Resolves the virtual desktop's mode for one stream. `client` is the
    /// (width, height, fps) Sunshine reported for the connecting client, if any.
    pub fn effective_stream_mode(
        &self,
        profile: Option<&Profile>,
        client: Option<(u32, u32, u32)>,
    ) -> StreamMode {
        let s = &self.sunshine;
        let pd = profile.map(|p| &p.defaults);
        let mode = pd
            .and_then(|pd| pd.sunshine_resolution_mode)
            .unwrap_or(s.resolution_mode);
        let fixed = StreamMode {
            width: pd.and_then(|pd| pd.sunshine_width).unwrap_or(s.width),
            height: pd.and_then(|pd| pd.sunshine_height).unwrap_or(s.height),
            refresh: pd.and_then(|pd| pd.sunshine_refresh).unwrap_or(s.refresh),
        };
        let mut out = match (mode, client) {
            (ResolutionMode::MatchClient, Some((width, height, refresh))) => StreamMode {
                width,
                height,
                refresh,
            },
            _ => fixed,
        };
        if let Some(cap) = s.refresh_cap {
            out.refresh = out.refresh.min(cap);
        }
        out
    }

    /// Merges this global config with an optional profile override.
    pub fn effective(&self, profile: Option<&Profile>) -> Effective {
        let d = &self.defaults;
        let l = &self.logging;
        let (pd, pl, penv, pwdo) = match profile {
            Some(p) => (
                Some(&p.defaults),
                Some(&p.logging),
                Some(&p.env),
                Some(&p.winedlloverride),
            ),
            None => (None, None, None, None),
        };

        // A profile can force itself into (or out of) `PerSlug` mode
        // regardless of the global default — e.g. one game that needs
        // isolating from an otherwise-shared prefix. Resolved first since
        // `proton`/`windows_version` below key off *this*, not `d.prefix_mode`
        // directly — that's what makes a profile's own Proton/Windows-version
        // override apply the moment *it* (not necessarily the global
        // default) resolves to `PerSlug`.
        let prefix_mode = pd.and_then(|pd| pd.prefix_mode).unwrap_or(d.prefix_mode);

        // A profile's own proton override only means anything when it owns
        // its own prefix — in `Single` mode every profile shares one
        // prefix, so letting one profile silently launch it with a
        // different Proton version than the rest risks corrupting/
        // confusing that shared prefix's contents (same reasoning as
        // `windows_version` below, which has the identical restriction).
        let proton = if prefix_mode == PrefixMode::PerSlug {
            pd.and_then(|pd| pd.proton.clone())
                .unwrap_or_else(|| d.proton.clone())
        } else {
            d.proton.clone()
        };
        let prefix_path = pd
            .and_then(|pd| pd.prefix_path.clone())
            .unwrap_or_else(|| d.prefix_path.clone());
        // A profile's own windows-version override only means anything when
        // it owns its own prefix (same restriction/reasoning as `proton`
        // above) — but the *global* default always applies to whichever
        // prefix this launch actually uses, shared or not.
        let windows_version = if prefix_mode == PrefixMode::PerSlug {
            pd.and_then(|pd| pd.windows_version)
                .unwrap_or(d.windows_version)
        } else {
            d.windows_version
        };
        // Same restriction as `proton`/`windows_version` above, for the same
        // reason — only more so: two profiles sharing one prefix but
        // resolving to a *different* architecture wouldn't just look wrong,
        // it'd corrupt (or simply refuse to boot) that shared prefix.
        let winearch = if prefix_mode == PrefixMode::PerSlug {
            pd.and_then(|pd| pd.winearch).unwrap_or(d.winearch)
        } else {
            d.winearch
        };
        let gamescope = pd.and_then(|pd| pd.gamescope).unwrap_or(d.gamescope);
        let gamescope_settings = d
            .gamescope_settings
            .merge(pd.map_or_else(GamescopeSettings::default, |pd| pd.gamescope_settings));
        let launch_wrapper = pd
            .and_then(|pd| pd.launch_wrapper.clone())
            .or_else(|| d.launch_wrapper.clone());

        let keep = pl.and_then(|pl| pl.keep).unwrap_or(l.keep);
        let record = pl.and_then(|pl| pl.record).unwrap_or(l.record);
        // auto_open only means anything when something is actually being recorded.
        let auto_open =
            record != RecordMode::Off && pl.and_then(|pl| pl.auto_open).unwrap_or(l.auto_open);
        let auto_open_scope = pl
            .and_then(|pl| pl.auto_open_scope)
            .unwrap_or(l.auto_open_scope);

        let mut env = self.env.clone();
        if let Some(penv) = penv {
            env.extend(penv.clone());
        }

        let mut winedlloverride = self.winedlloverride.clone();
        if let Some(pwdo) = pwdo {
            winedlloverride.extend(pwdo.clone());
        }

        Effective {
            proton,
            prefix_mode,
            prefix_path,
            prefixes_root: d.prefixes_root.clone(),
            windows_version,
            winearch,
            gamescope,
            gamescope_settings,
            launch_wrapper,
            log_mode: l.mode,
            keep,
            record,
            auto_open,
            auto_open_scope,
            env,
            winedlloverride,
        }
    }
}

/// Fully-resolved settings for one launch (global defaults + profile overrides applied).
#[derive(Debug, Clone)]
pub struct Effective {
    pub proton: String,
    pub prefix_mode: PrefixMode,
    pub prefix_path: String,
    pub prefixes_root: String,
    pub windows_version: WindowsVersion,
    pub winearch: WineArch,
    pub gamescope: GamescopeSetting,
    pub gamescope_settings: GamescopeSettings,
    pub launch_wrapper: Option<String>,
    pub log_mode: LogMode,
    pub keep: u32,
    pub record: RecordMode,
    pub auto_open: bool,
    pub auto_open_scope: AutoOpenScope,
    pub env: BTreeMap<String, String>,
    pub winedlloverride: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfileDefaults {
    /// Forces this profile into its own `PerSlug` prefix (or explicitly
    /// back to the shared `Single` one) regardless of what
    /// `defaults.prefix_mode` says globally — e.g. one game that needs
    /// isolating from an otherwise-shared prefix, without moving every
    /// other profile to per-slug mode too. `None` means "inherit the
    /// global setting", same as every other override here. See
    /// `Config::effective` for how this also gates `proton`/
    /// `windows_version`/`winearch` below — those only apply once *this
    /// profile's* resolved mode (not necessarily the global one) is
    /// `PerSlug`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix_mode: Option<PrefixMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proton: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix_path: Option<String>,
    #[serde(rename = "windows-version", skip_serializing_if = "Option::is_none")]
    pub windows_version: Option<WindowsVersion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub winearch: Option<WineArch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gamescope: Option<GamescopeSetting>,
    #[serde(default, skip_serializing_if = "is_default_gamescope_settings")]
    pub gamescope_settings: GamescopeSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_wrapper: Option<String>,
    /// This profile's own override of `sunshine.gamescope`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "optional_sunshine_gamescope_compat"
    )]
    pub sunshine_gamescope: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sunshine_resolution_mode: Option<ResolutionMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sunshine_width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sunshine_height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sunshine_refresh: Option<u32>,
    /// Steam app ID to take official cover art from, skipping the name lookup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steam_appid: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfileLogging {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<RecordMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_open: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_open_scope: Option<AutoOpenScope>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    /// User-facing label shown in the game library — independent of the folder slug.
    pub name: String,
    #[serde(rename = "target-path")]
    pub target_path: String,
    /// The game's real title: names its Steam/Sunshine entries, drives cover
    /// search, and is the auto GAMEID lookup query (see
    /// `gamedb::lookup_gameid`). Separate from `name`, which is often an
    /// auto-generated slug like `eldenring#1`. Blank/absent falls back to the
    /// exe's file stem for the lookup, a weaker signal. Picking a game in the
    /// TUI GAMEID picker fills it when unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// GAMEID override. Unset = look it up in the umu-database at launch;
    /// `"umu-default"` = force no game-specific fixes; anything else = that
    /// UMU_ID verbatim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gameid: Option<String>,
    /// `DD-Mon-YYYY, HH:MM:SS`, local time — see `Profile::mark_launched_now`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_launched: Option<String>,
    /// Extra args always forwarded to this exe (e.g. `["--dx11"]`), prepended
    /// to whatever's passed on the command line (`run ... -- extra`, or
    /// quick-launch trailing args) rather than replacing them. A `Vec`, not
    /// one free-text string — an arg containing a space (e.g. a path) has no
    /// ambiguity this way, unlike splitting a string on whitespace would.
    /// No global equivalent (unlike `env`/`winedlloverride`): the same flags
    /// rarely make sense across different games, so this is profile-only.
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub defaults: ProfileDefaults,
    #[serde(default)]
    pub logging: ProfileLogging,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Per-DLL override for this game, merged over the global table (same
    /// per-key precedence as `env`) — see `Config::winedlloverride`.
    #[serde(default)]
    pub winedlloverride: BTreeMap<String, String>,
}

/// The part of a display name before its last literal `#` — safe to split on
/// since `#` is this app's own auto-disambiguator marker, never otherwise
/// used in a name (unlike `-` in a slug, which can't be split the same way).
/// Shared by the TUI profile editor's `Name` field (edits just the base
/// text) and `Profile::display_title` (a Steam shortcut shouldn't show the
/// internal "#N" suffix either).
pub fn name_base(name: &str) -> &str {
    name.rsplit_once('#').map_or(name, |(base, _)| base)
}

impl Profile {
    pub fn profiles_dir() -> Result<PathBuf> {
        Ok(project_dirs()?.config_dir().join("profiles"))
    }

    /// The nicest name available for showing this profile somewhere that
    /// isn't the Library list itself (which wants the real disambiguated
    /// `name`, "#N" included, to tell two same-named profiles apart at a
    /// glance) — `title` (the real game title, when set) if there is one,
    /// else `name` with its "#N" suffix stripped. Used for a Steam
    /// shortcut's own displayed name (see `steam_shortcut.rs`) — showing
    /// "ktsysview#1" there would be a meaningless internal detail to a
    /// user browsing their Steam library.
    pub fn display_title(&self) -> &str {
        self.title
            .as_deref()
            .unwrap_or_else(|| name_base(&self.name))
    }

    /// Sets `last_launched` to now (local time), formatted
    /// `DD-Mon-YYYY, HH:MM:SS`. A plain formatted string rather than TOML's
    /// native datetime type, so the profile file reads in the user's
    /// preferred layout at a glance.
    pub fn mark_launched_now(&mut self) {
        let now = now_local();
        self.last_launched = Some(format!(
            "{:02}-{}-{}, {:02}:{:02}:{:02}",
            now.day(),
            month_abbrev(now.month()),
            now.year(),
            now.hour(),
            now.minute(),
            now.second()
        ));
    }

    /// Whether this profile's name or exe path contains `needle_lower`
    /// (case-insensitive substring each — `needle_lower` must already be
    /// lowercased by the caller, since callers typically check many
    /// profiles against the same one query and shouldn't re-lowercase it
    /// every time). Shared by the TUI's quick-search (`f`) and the CLI's
    /// `library search`, so both use identical matching semantics.
    pub fn matches_query(&self, needle_lower: &str) -> bool {
        self.name.to_lowercase().contains(needle_lower)
            || self.target_path.to_lowercase().contains(needle_lower)
    }

    pub fn load(slug: &str) -> Result<Self> {
        let path = Self::profiles_dir()?.join(slug).join("profile.toml");
        let raw =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        toml::from_str(&raw).with_context(|| profile_parse_error_context(&path))
    }

    pub fn save(&self, slug: &str) -> Result<()> {
        let dir = Self::profiles_dir()?.join(slug);
        fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
        let raw = toml::to_string_pretty(self)?;
        write_atomic(&dir.join("profile.toml"), raw.as_bytes())
    }

    /// Lists `(slug, Profile)` for every profile on disk, printing each skipped one to stderr.
    pub fn load_all() -> Result<Vec<(String, Profile)>> {
        let (profiles, failures) = Self::load_all_reporting()?;
        for (path, err) in &failures {
            eprintln!("iprolaunch: skipping profile {}: {err:#}", path.display());
        }
        Ok(profiles)
    }

    /// Like `load_all`, but returns the profiles that failed to load (their
    /// `profile.toml` path and the error) instead of printing them. Folders
    /// without a `profile.toml` are skipped silently.
    #[expect(
        clippy::type_complexity,
        reason = "keeps the load result and failures together"
    )]
    pub fn load_all_reporting() -> Result<(Vec<(String, Profile)>, Vec<(PathBuf, anyhow::Error)>)> {
        let dir = Self::profiles_dir()?;
        if !dir.exists() {
            return Ok((Vec::new(), Vec::new()));
        }
        let mut out = Vec::new();
        let mut failures = Vec::new();
        for entry in fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let slug = entry.file_name().to_string_lossy().into_owned();
            let path = dir.join(&slug).join("profile.toml");
            // A stray folder (e.g. `logs/`) isn't a profile; only a real profile.toml can fail.
            if !path.exists() {
                continue;
            }
            match Self::load(&slug) {
                Ok(profile) => out.push((slug, profile)),
                Err(err) => failures.push((path, err)),
            }
        }
        Ok((out, failures))
    }
}

/// Writes via a sibling temp file + rename, so a crash mid-write never leaves
/// a truncated file behind (an empty `config.toml` fails every command).
/// Follows a symlinked target (dotfile setups) and keeps its permissions.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    write_atomic_impl(path, bytes, false)
}

/// Like `write_atomic`, but the result is always mode 0600 (files holding secrets).
pub(crate) fn write_atomic_private(path: &Path, bytes: &[u8]) -> Result<()> {
    write_atomic_impl(path, bytes, true)
}

fn write_atomic_impl(path: &Path, bytes: &[u8], private: bool) -> Result<()> {
    use std::os::unix::fs::OpenOptionsExt;

    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let tmp = target.with_file_name(format!(".{name}.tmp"));
    let res = (|| -> std::io::Result<()> {
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        if private {
            opts.mode(0o600);
        }
        let mut f = opts.open(&tmp)?;
        std::io::Write::write_all(&mut f, bytes)?;
        if private {
            f.set_permissions(fs::Permissions::from_mode(0o600))?;
        } else if let Ok(meta) = fs::metadata(&target) {
            f.set_permissions(meta.permissions())?;
        }
        f.sync_all()?;
        fs::rename(&tmp, &target)
    })();
    if res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    res.with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_config_and_partial_configs_load() {
        let example: Config = toml::from_str(include_str!("../config/config.example.toml"))
            .expect("config/config.example.toml must load");
        assert_eq!(example.sunshine.port, 47990);
        let partial: Config =
            toml::from_str("[defaults]\nproton = \"system\"\n[sunshine]\nwidth = 1280\n").unwrap();
        assert_eq!(partial.defaults.prefix_mode, PrefixMode::Single);
        assert_eq!(partial.logging.keep, 3);
        assert_eq!(partial.sunshine.host, "localhost");
        assert_eq!(partial.sunshine.width, 1280);
    }

    #[test]
    fn name_base_splits_on_the_last_hash() {
        assert_eq!(name_base("game#1"), "game");
        assert_eq!(name_base("no-hash-here"), "no-hash-here");
        assert_eq!(name_base("weird#name#2"), "weird#name"); // last '#' only
    }

    #[test]
    fn gameid_is_omitted_when_none_and_round_trips_when_set() {
        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        assert!(!toml::to_string(&profile).unwrap().contains("gameid"));

        profile.gameid = Some("umu-271590".to_string());
        let back: Profile = toml::from_str(&toml::to_string(&profile).unwrap()).unwrap();
        assert_eq!(back.gameid.as_deref(), Some("umu-271590"));
    }

    #[test]
    fn display_title_prefers_title_then_falls_back_to_name_base() {
        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        assert_eq!(profile.display_title(), "game");

        profile.title = Some("A Real Game Title".to_string());
        assert_eq!(profile.display_title(), "A Real Game Title");
    }

    #[test]
    fn matches_query_checks_both_name_and_target_path() {
        // Mixed-case name/path on purpose: proves the haystack side is
        // lowercased internally, regardless of the profile's own real
        // casing — `needle_lower` itself is the caller's job to lowercase
        // (see the doc comment), not tested here.
        let profile = Profile {
            name: "EldenRing#1".into(),
            target_path: "/a/b/c/Downloads/EldenRing.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        assert!(profile.matches_query("elden")); // name
        assert!(profile.matches_query("downloads")); // path only, not the name
        assert!(!profile.matches_query("nonexistent"));
    }

    #[test]
    fn windows_version_global_default_applies_regardless_of_prefix_mode() {
        let mut cfg = Config::default();
        cfg.defaults.prefix_mode = PrefixMode::Single;
        assert_eq!(
            cfg.effective(None).windows_version,
            cfg.defaults.windows_version
        );

        cfg.defaults.prefix_mode = PrefixMode::PerSlug;
        assert_eq!(
            cfg.effective(None).windows_version,
            cfg.defaults.windows_version
        );
    }

    #[test]
    fn profile_proton_override_is_ignored_outside_per_slug_mode() {
        let mut cfg = Config::default();
        cfg.defaults.proton = "system".into();
        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        profile.defaults.proton = Some("GE-Proton10-34".into());

        cfg.defaults.prefix_mode = PrefixMode::Single;
        assert_eq!(cfg.effective(Some(&profile)).proton, "system");

        cfg.defaults.prefix_mode = PrefixMode::PerSlug;
        assert_eq!(cfg.effective(Some(&profile)).proton, "GE-Proton10-34");
    }

    #[test]
    fn profile_windows_version_override_is_ignored_outside_per_slug_mode() {
        let mut cfg = Config::default();
        cfg.defaults.windows_version = WindowsVersion::Win10;
        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        profile.defaults.windows_version = Some(WindowsVersion::WinXp);

        cfg.defaults.prefix_mode = PrefixMode::Single;
        assert_eq!(
            cfg.effective(Some(&profile)).windows_version,
            WindowsVersion::Win10
        );

        cfg.defaults.prefix_mode = PrefixMode::PerSlug;
        assert_eq!(
            cfg.effective(Some(&profile)).windows_version,
            WindowsVersion::WinXp
        );
    }

    #[test]
    fn winearch_global_default_applies_regardless_of_prefix_mode() {
        let mut cfg = Config::default();
        cfg.defaults.prefix_mode = PrefixMode::Single;
        assert_eq!(cfg.effective(None).winearch, cfg.defaults.winearch);

        cfg.defaults.prefix_mode = PrefixMode::PerSlug;
        assert_eq!(cfg.effective(None).winearch, cfg.defaults.winearch);
    }

    #[test]
    fn profile_winearch_override_is_ignored_outside_per_slug_mode() {
        let mut cfg = Config::default();
        cfg.defaults.winearch = WineArch::Win64;
        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        profile.defaults.winearch = Some(WineArch::Win32);

        cfg.defaults.prefix_mode = PrefixMode::Single;
        assert_eq!(cfg.effective(Some(&profile)).winearch, WineArch::Win64);

        cfg.defaults.prefix_mode = PrefixMode::PerSlug;
        assert_eq!(cfg.effective(Some(&profile)).winearch, WineArch::Win32);
    }

    #[test]
    fn sunshine_gamescope_profile_override_wins() {
        let cfg = Config::default();
        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        assert!(cfg.effective_sunshine_gamescope(Some(&profile)));
        profile.defaults.sunshine_gamescope = Some(false);
        assert!(!cfg.effective_sunshine_gamescope(Some(&profile)));
    }

    #[test]
    fn legacy_sunshine_gamescope_values_still_load() {
        let on: Sunshine =
            toml::from_str("host = \"h\"\nport = 1\ngamescope = \"maximize\"\nborderless = false")
                .unwrap();
        assert!(on.gamescope);
        let off: Sunshine = toml::from_str("host = \"h\"\nport = 1\ngamescope = \"none\"").unwrap();
        assert!(!off.gamescope);
        let new: Sunshine = toml::from_str("host = \"h\"\nport = 1\ngamescope = false").unwrap();
        assert!(!new.gamescope);
        let p: ProfileDefaults = toml::from_str("sunshine_gamescope = \"fullscreen\"").unwrap();
        assert_eq!(p.sunshine_gamescope, Some(true));
    }

    fn stream(width: u32, height: u32, refresh: u32) -> StreamMode {
        StreamMode {
            width,
            height,
            refresh,
        }
    }

    #[test]
    fn stream_mode_matches_the_client_and_falls_back_to_fixed() {
        let cfg = Config::default();
        assert_eq!(
            cfg.effective_stream_mode(None, Some((2560, 1600, 120))),
            stream(2560, 1600, 120)
        );
        assert_eq!(
            cfg.effective_stream_mode(None, None),
            stream(1920, 1080, 60)
        );
    }

    #[test]
    fn stream_mode_fixed_ignores_the_client_and_refresh_cap_clamps() {
        let mut cfg = Config::default();
        cfg.sunshine.resolution_mode = ResolutionMode::Fixed;
        cfg.sunshine.refresh_cap = Some(90);
        cfg.sunshine.refresh = 144;
        assert_eq!(
            cfg.effective_stream_mode(None, Some((2560, 1600, 120))),
            stream(1920, 1080, 90)
        );
    }

    #[test]
    fn profile_can_pin_a_fixed_stream_resolution() {
        let cfg = Config::default();
        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        profile.defaults.sunshine_resolution_mode = Some(ResolutionMode::Fixed);
        profile.defaults.sunshine_width = Some(1280);
        profile.defaults.sunshine_height = Some(720);
        assert_eq!(
            cfg.effective_stream_mode(Some(&profile), Some((3840, 2160, 60))),
            stream(1280, 720, 60)
        );
    }

    #[test]
    fn sunshine_section_without_the_new_keys_still_parses() {
        let cfg: Sunshine = toml::from_str("host = \"localhost\"\nport = 47990\n").unwrap();
        assert_eq!(cfg.width, 1920);
        assert!(cfg.input_isolation);
        assert_eq!(cfg.audio_sink, "iprolaunch-stream");
        assert!(cfg.gamescope);
    }

    #[test]
    fn profile_prefix_mode_override_wins_over_the_global_default_either_direction() {
        let mut cfg = Config::default();
        cfg.defaults.prefix_mode = PrefixMode::Single;
        cfg.defaults.proton = "system".into();
        let mut profile = Profile {
            name: "battle-net#1".into(),
            target_path: "/tmp/battle-net.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };

        // No override yet — inherits the global Single default.
        assert_eq!(
            cfg.effective(Some(&profile)).prefix_mode,
            PrefixMode::Single
        );

        // This profile opts itself into PerSlug even though the global
        // default stays Single — and, as a direct consequence of the same
        // mechanism, its own proton override (previously inert, since
        // `d.prefix_mode` was Single) now applies too.
        profile.defaults.prefix_mode = Some(PrefixMode::PerSlug);
        profile.defaults.proton = Some("GE-Proton10-34".into());
        let effective = cfg.effective(Some(&profile));
        assert_eq!(effective.prefix_mode, PrefixMode::PerSlug);
        assert_eq!(effective.proton, "GE-Proton10-34");

        // And the reverse: a profile can also explicitly opt back to
        // Single even when the *global* default is PerSlug.
        cfg.defaults.prefix_mode = PrefixMode::PerSlug;
        profile.defaults.prefix_mode = Some(PrefixMode::Single);
        assert_eq!(
            cfg.effective(Some(&profile)).prefix_mode,
            PrefixMode::Single
        );
    }

    #[test]
    fn gamescope_defaults_to_none_and_a_profile_override_wins() {
        let cfg = Config::default();
        assert_eq!(cfg.effective(None).gamescope, GamescopeSetting::None);

        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        profile.defaults.gamescope = Some(GamescopeSetting::Fullscreen);
        assert_eq!(
            cfg.effective(Some(&profile)).gamescope,
            GamescopeSetting::Fullscreen
        );
    }

    #[test]
    fn launch_wrapper_profile_override_wins_over_global_default() {
        let mut cfg = Config::default();
        assert_eq!(cfg.effective(None).launch_wrapper, None);

        cfg.defaults.launch_wrapper = Some("gamemoderun".to_string());
        assert_eq!(
            cfg.effective(None).launch_wrapper,
            Some("gamemoderun".to_string())
        );

        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        assert_eq!(
            cfg.effective(Some(&profile)).launch_wrapper,
            Some("gamemoderun".to_string())
        );

        profile.defaults.launch_wrapper = Some("~/lsfg".to_string());
        assert_eq!(
            cfg.effective(Some(&profile)).launch_wrapper,
            Some("~/lsfg".to_string())
        );
    }

    #[test]
    fn gamescope_settings_merge_per_field_profile_wins_when_set() {
        let mut cfg = Config::default();
        cfg.defaults.gamescope_settings.output_width = Some(1920);
        cfg.defaults.gamescope_settings.output_height = Some(1080);
        cfg.defaults.gamescope_settings.filter = Some(GamescopeFilter::Fsr);

        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        // Nothing overridden yet — every field falls back to the global default.
        let effective = cfg.effective(Some(&profile));
        assert_eq!(effective.gamescope_settings.output_width, Some(1920));
        assert_eq!(effective.gamescope_settings.output_height, Some(1080));
        assert_eq!(
            effective.gamescope_settings.filter,
            Some(GamescopeFilter::Fsr)
        );
        assert_eq!(effective.gamescope_settings.refresh, None);

        // Override just one field — the rest still fall back to the global default.
        profile.defaults.gamescope_settings.output_width = Some(1280);
        let effective = cfg.effective(Some(&profile));
        assert_eq!(effective.gamescope_settings.output_width, Some(1280));
        assert_eq!(effective.gamescope_settings.output_height, Some(1080));

        cfg.defaults.gamescope_settings.borderless = Some(true);
        cfg.defaults.gamescope_settings.grab_cursor = Some(true);
        assert_eq!(
            cfg.effective(Some(&profile)).gamescope_settings.borderless,
            Some(true)
        );
        profile.defaults.gamescope_settings.grab_cursor = Some(false);
        assert_eq!(
            cfg.effective(Some(&profile)).gamescope_settings.grab_cursor,
            Some(false)
        );

        cfg.defaults.gamescope_settings.scaler = Some(GamescopeScaler::Fit);
        cfg.defaults.gamescope_settings.adaptive_sync = Some(true);
        assert_eq!(
            cfg.effective(Some(&profile)).gamescope_settings.scaler,
            Some(GamescopeScaler::Fit)
        );
        profile.defaults.gamescope_settings.scaler = Some(GamescopeScaler::Stretch);
        profile.defaults.gamescope_settings.adaptive_sync = Some(false);
        assert_eq!(
            cfg.effective(Some(&profile)).gamescope_settings.scaler,
            Some(GamescopeScaler::Stretch)
        );
        assert_eq!(
            cfg.effective(Some(&profile))
                .gamescope_settings
                .adaptive_sync,
            Some(false)
        );
    }

    #[test]
    fn per_slug_serializes_as_per_slug_but_still_reads_the_old_per_exe_value() {
        #[derive(Serialize, Deserialize)]
        struct Wrapper {
            mode: PrefixMode,
        }
        let old: Wrapper = toml::from_str("mode = \"per-exe\"").unwrap();
        assert_eq!(old.mode, PrefixMode::PerSlug);
        let new: Wrapper = toml::from_str("mode = \"per-slug\"").unwrap();
        assert_eq!(new.mode, PrefixMode::PerSlug);
        assert_eq!(
            toml::to_string(&Wrapper {
                mode: PrefixMode::PerSlug
            })
            .unwrap()
            .trim(),
            "mode = \"per-slug\""
        );
    }

    #[test]
    fn auto_open_forced_off_when_record_is_off() {
        let mut cfg = Config::default();
        cfg.logging.record = RecordMode::Off;
        cfg.logging.auto_open = true;
        assert!(!cfg.effective(None).auto_open);
    }

    #[test]
    fn profile_auto_open_scope_override_wins_when_set() {
        let mut cfg = Config::default();
        cfg.logging.auto_open_scope = AutoOpenScope::TuiOnly;
        assert_eq!(cfg.effective(None).auto_open_scope, AutoOpenScope::TuiOnly);

        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        assert_eq!(
            cfg.effective(Some(&profile)).auto_open_scope,
            AutoOpenScope::TuiOnly
        );

        profile.logging.auto_open_scope = Some(AutoOpenScope::Always);
        assert_eq!(
            cfg.effective(Some(&profile)).auto_open_scope,
            AutoOpenScope::Always
        );
    }

    #[test]
    fn profile_env_overrides_global_on_collision() {
        let mut cfg = Config::default();
        cfg.env.insert("DXVK_HUD".into(), "0".into());
        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        profile.env.insert("DXVK_HUD".into(), "fps".into());
        assert_eq!(
            cfg.effective(Some(&profile))
                .env
                .get("DXVK_HUD")
                .map(String::as_str),
            Some("fps")
        );
    }

    #[test]
    fn mark_launched_now_formats_dd_mon_yyyy_hh_mm_ss() {
        let mut profile = Profile {
            name: "game#1".into(),
            target_path: "/tmp/game.exe".into(),
            title: None,
            gameid: None,
            last_launched: None,
            defaults: ProfileDefaults::default(),
            logging: ProfileLogging::default(),
            env: BTreeMap::new(),
            winedlloverride: BTreeMap::new(),
            args: Vec::new(),
        };
        profile.mark_launched_now();
        let stamp = profile.last_launched.expect("mark_launched_now sets it");

        let (date, time) = stamp.split_once(", ").expect("`DD-Mon-YYYY, HH:MM:SS`");
        let date_parts: Vec<&str> = date.split('-').collect();
        let time_parts: Vec<&str> = time.split(':').collect();
        assert_eq!(date_parts.len(), 3, "date should be DD-Mon-YYYY: {stamp}");
        assert_eq!(time_parts.len(), 3, "time should be HH:MM:SS: {stamp}");
        assert_eq!(date_parts[0].len(), 2, "day should be zero-padded: {stamp}");
        assert_eq!(
            date_parts[1].len(),
            3,
            "month should be a 3-letter abbreviation: {stamp}"
        );
        assert_eq!(date_parts[2].len(), 4, "year should be 4 digits: {stamp}");
        assert!(
            time_parts.iter().all(|p| p.len() == 2),
            "HH/MM/SS should be zero-padded: {stamp}"
        );
    }

    fn scratch_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("iprolaunch-config-{tag}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn mode_of(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn write_atomic_private_creates_and_tightens_to_0600() {
        let dir = scratch_dir("private");
        let fresh = dir.join("new.toml");
        write_atomic_private(&fresh, b"a").unwrap();
        assert_eq!(mode_of(&fresh), 0o600);

        let old = dir.join("old.toml");
        fs::write(&old, b"x").unwrap();
        fs::set_permissions(&old, fs::Permissions::from_mode(0o644)).unwrap();
        write_atomic_private(&old, b"b").unwrap();
        assert_eq!(mode_of(&old), 0o600);
        assert_eq!(fs::read(&old).unwrap(), b"b");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn write_atomic_keeps_an_existing_files_mode() {
        let dir = scratch_dir("plain");
        let old = dir.join("a.desktop");
        fs::write(&old, b"x").unwrap();
        fs::set_permissions(&old, fs::Permissions::from_mode(0o644)).unwrap();
        write_atomic(&old, b"y").unwrap();
        assert_eq!(mode_of(&old), 0o644);
        fs::remove_dir_all(&dir).ok();
    }
}
