use std::collections::HashSet;
use std::path::Path;

use crate::config::{
    AudioChannels, AutoOpenScope, Config, CursorMode, GamescopeFilter, GamescopeScaler,
    GamescopeSetting, LogMode, PrefixMode, Profile, RecordMode, ResolutionMode, WindowsVersion,
    WineArch,
};
use crate::gamedb;
use crate::proton::ProtonBuild;
use crate::running::{self, RunningEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Running,
    Library,
    Config,
    Sunshine,
    Help,
}

impl Tab {
    pub const ALL: [Tab; 5] = [
        Tab::Running,
        Tab::Library,
        Tab::Config,
        Tab::Sunshine,
        Tab::Help,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Tab::Running => "Running",
            Tab::Library => "Library",
            Tab::Config => "Config",
            Tab::Sunshine => "Sunshine",
            Tab::Help => "Help",
        }
    }

    fn index(self) -> usize {
        Self::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }

    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let n = Self::ALL.len();
        Self::ALL[(self.index() + n - 1) % n]
    }
}

/// Which global config field a config-tab row edits. Order here is the
/// order rows render in. Desktop integration is deliberately *not* one of
/// these — it's a separate table (`IntegrateField`) rendered in its own
/// block below this list, per the user's request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigField {
    Proton,
    PrefixMode,
    PrefixPath,
    PrefixesRoot,
    WindowsVersion,
    WineArch,
    Gamescope,
    GamescopeOutputWidth,
    GamescopeOutputHeight,
    GamescopeRefresh,
    GamescopeNestedWidth,
    GamescopeNestedHeight,
    GamescopeFilter,
    GamescopeScaler,
    GamescopeBorderless,
    GamescopeGrabCursor,
    GamescopeAdaptiveSync,
    LaunchWrapper,
    LogMode,
    LogPath,
    LogKeep,
    LogRecord,
    LogAutoOpen,
    LogAutoOpenScope,
    GamedbInterval,
    EnvTable,
    WineDllOverrideTable,
    SunshineGamescope,
    SunshineResolutionMode,
    SunshineWidth,
    SunshineHeight,
    SunshineRefresh,
    SunshineRefreshCap,
    SunshineScale,
    SunshineAudioSink,
    SunshineAudioChannels,
    SunshineInputIsolation,
    SunshineInputMatch,
    SunshineCursor,
    SunshineKeepHostAudio,
    SunshineSocketName,
    SteamGridDbApiKey,
}

impl ConfigField {
    /// Rows of the Sunshine tab, in render order.
    pub const SUNSHINE: [ConfigField; 15] = [
        ConfigField::SunshineResolutionMode,
        ConfigField::SunshineWidth,
        ConfigField::SunshineHeight,
        ConfigField::SunshineRefresh,
        ConfigField::SunshineRefreshCap,
        ConfigField::SunshineScale,
        ConfigField::SunshineAudioSink,
        ConfigField::SunshineAudioChannels,
        ConfigField::SunshineKeepHostAudio,
        ConfigField::SunshineInputIsolation,
        ConfigField::SunshineInputMatch,
        ConfigField::SunshineCursor,
        ConfigField::SunshineSocketName,
        ConfigField::SunshineGamescope,
        ConfigField::SteamGridDbApiKey,
    ];

    /// Rows of the Config tab, in render order.
    pub const ALL: [ConfigField; 27] = [
        ConfigField::Proton,
        ConfigField::PrefixMode,
        ConfigField::PrefixPath,
        ConfigField::PrefixesRoot,
        ConfigField::WindowsVersion,
        ConfigField::WineArch,
        ConfigField::Gamescope,
        ConfigField::GamescopeOutputWidth,
        ConfigField::GamescopeOutputHeight,
        ConfigField::GamescopeRefresh,
        ConfigField::GamescopeNestedWidth,
        ConfigField::GamescopeNestedHeight,
        ConfigField::GamescopeFilter,
        ConfigField::GamescopeScaler,
        ConfigField::GamescopeBorderless,
        ConfigField::GamescopeGrabCursor,
        ConfigField::GamescopeAdaptiveSync,
        ConfigField::LaunchWrapper,
        ConfigField::LogMode,
        ConfigField::LogPath,
        ConfigField::LogKeep,
        ConfigField::LogRecord,
        ConfigField::LogAutoOpen,
        ConfigField::LogAutoOpenScope,
        ConfigField::GamedbInterval,
        ConfigField::EnvTable,
        ConfigField::WineDllOverrideTable,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ConfigField::Proton => "defaults.proton",
            ConfigField::PrefixMode => "defaults.prefix_mode",
            ConfigField::PrefixPath => "defaults.prefix_path",
            ConfigField::PrefixesRoot => "defaults.prefixes_root",
            ConfigField::WindowsVersion => "defaults.windows-version",
            ConfigField::WineArch => "defaults.winearch",
            ConfigField::Gamescope => "defaults.gamescope",
            ConfigField::GamescopeOutputWidth => "gamescope_settings.output_width",
            ConfigField::GamescopeOutputHeight => "gamescope_settings.output_height",
            ConfigField::GamescopeRefresh => "gamescope_settings.refresh",
            ConfigField::GamescopeNestedWidth => "gamescope_settings.nested_width",
            ConfigField::GamescopeNestedHeight => "gamescope_settings.nested_height",
            ConfigField::GamescopeFilter => "gamescope_settings.filter",
            ConfigField::GamescopeScaler => "gamescope_settings.scaler",
            ConfigField::GamescopeBorderless => "gamescope_settings.borderless",
            ConfigField::GamescopeGrabCursor => "gamescope_settings.grab_cursor",
            ConfigField::GamescopeAdaptiveSync => "gamescope_settings.adaptive_sync",
            ConfigField::LaunchWrapper => "defaults.launch_wrapper (blank = none)",
            ConfigField::LogMode => "logging.mode",
            ConfigField::LogPath => "logging.path (blank = default)",
            ConfigField::LogKeep => "logging.keep",
            ConfigField::LogRecord => "logging.record",
            ConfigField::LogAutoOpen => "logging.auto_open",
            ConfigField::LogAutoOpenScope => "logging.auto_open_scope",
            ConfigField::GamedbInterval => "gamedb.update_interval_days",
            ConfigField::SunshineGamescope => "gamescope (fullscreen + stretch game)",
            ConfigField::SunshineResolutionMode => "resolution_mode",
            ConfigField::SunshineWidth => "width",
            ConfigField::SunshineHeight => "height",
            ConfigField::SunshineRefresh => "refresh",
            ConfigField::SunshineRefreshCap => "refresh_cap (blank = none)",
            ConfigField::SunshineScale => "scale",
            ConfigField::SunshineAudioSink => "audio_sink (re-run setup, restart)",
            ConfigField::SunshineAudioChannels => "audio_channels",
            ConfigField::SunshineInputIsolation => "input_isolation (restart)",
            ConfigField::SunshineInputMatch => "input_match (blank = auto, restart)",
            ConfigField::SunshineCursor => "cursor",
            ConfigField::SunshineKeepHostAudio => "keep_host_audio (restart)",
            ConfigField::SteamGridDbApiKey => "steamgriddb api key (covers)",
            ConfigField::SunshineSocketName => "socket_name (restart)",
            ConfigField::EnvTable => "env (global)",
            ConfigField::WineDllOverrideTable => "winedlloverride (global)",
        }
    }

    /// How this field reacts to Enter: cycle/toggle in place, open a text
    /// popup, open the proton build picker, or open the multi-line map
    /// editor. Per-profile overrides for any of these are edited from the
    /// Library tab's profile editor instead — see Help tab.
    pub fn kind(self) -> FieldKind {
        match self {
            ConfigField::Proton => FieldKind::ProtonPicker,
            ConfigField::PrefixMode
            | ConfigField::LogMode
            | ConfigField::LogRecord
            | ConfigField::LogAutoOpenScope
            | ConfigField::Gamescope
            | ConfigField::WindowsVersion
            | ConfigField::WineArch
            | ConfigField::GamescopeFilter
            | ConfigField::GamescopeScaler
            | ConfigField::GamescopeBorderless
            | ConfigField::GamescopeGrabCursor
            | ConfigField::GamescopeAdaptiveSync
            | ConfigField::SunshineResolutionMode
            | ConfigField::SunshineAudioChannels
            | ConfigField::SunshineCursor => FieldKind::Cycle,
            ConfigField::LogAutoOpen
            | ConfigField::SunshineGamescope
            | ConfigField::SunshineInputIsolation
            | ConfigField::SunshineKeepHostAudio => FieldKind::Toggle,
            ConfigField::LogKeep | ConfigField::GamedbInterval => FieldKind::Number,
            ConfigField::SunshineWidth
            | ConfigField::SunshineHeight
            | ConfigField::SunshineRefresh
            | ConfigField::SunshineRefreshCap
            | ConfigField::SunshineScale
            | ConfigField::SunshineAudioSink
            | ConfigField::SunshineInputMatch
            | ConfigField::SunshineSocketName
            | ConfigField::SteamGridDbApiKey
            | ConfigField::PrefixPath
            | ConfigField::PrefixesRoot
            | ConfigField::LogPath
            | ConfigField::GamescopeOutputWidth
            | ConfigField::GamescopeOutputHeight
            | ConfigField::GamescopeRefresh
            | ConfigField::GamescopeNestedWidth
            | ConfigField::GamescopeNestedHeight
            | ConfigField::LaunchWrapper => FieldKind::Text,
            ConfigField::EnvTable | ConfigField::WineDllOverrideTable => FieldKind::MapEditor,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Cycle,
    Toggle,
    Number,
    Text,
    ProtonPicker,
    GameIdPicker,
    MapEditor,
}

/// Rows of the Config tab's separate "Desktop integration" table, rendered
/// below the main `ConfigField` list but sharing one continuous selection
/// index with it (`App::config_selected` — see `App::is_integrate_selected`)
/// so Up/Down flows naturally from one into the other without a separate
/// focus-switch key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegrateField {
    /// Info row: installed or not. Not editable — Enter is a no-op.
    Status,
    /// Info row: the full path of the binary the installed `.desktop` entry
    /// points at (from the `.desktop` file itself, not this process's own
    /// `current_exe()` — they can differ if the binary moved since
    /// install). Not editable — Enter is a no-op.
    BinaryPath,
    Setup,
    Reapply,
    Uninstall,
    /// Checks GitHub for a newer published release (see `updater`) — up to
    /// date just updates the status message; a real update opens
    /// `Mode::ConfirmUpdate` first, same as every other destructive-ish
    /// action in this app confirms before doing anything.
    CheckUpdate,
}

impl IntegrateField {
    pub const ALL: [IntegrateField; 6] = [
        IntegrateField::Status,
        IntegrateField::BinaryPath,
        IntegrateField::Setup,
        IntegrateField::Reapply,
        IntegrateField::Uninstall,
        IntegrateField::CheckUpdate,
    ];

    pub fn label(self) -> &'static str {
        match self {
            IntegrateField::Status => "status",
            IntegrateField::BinaryPath => "binary location",
            IntegrateField::Setup => "setup desktop integration",
            IntegrateField::Reapply => "reapply (refresh binary location)",
            IntegrateField::Uninstall => "uninstall desktop integration",
            IntegrateField::CheckUpdate => "check for update",
        }
    }
}

/// Rows of the Sunshine tab's "Sunshine service" table, below its settings
/// and sharing `App::sunshine_selected` with them (same layout as the Config
/// tab's desktop-integration table).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SunshineServiceField {
    Status,
    Setup,
    UpdateGames,
    RefetchCovers,
    Restart,
    Restore,
}

impl SunshineServiceField {
    pub const ALL: [SunshineServiceField; 6] = [
        SunshineServiceField::Status,
        SunshineServiceField::Setup,
        SunshineServiceField::UpdateGames,
        SunshineServiceField::RefetchCovers,
        SunshineServiceField::Restart,
        SunshineServiceField::Restore,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SunshineServiceField::Status => "status",
            SunshineServiceField::Setup => "setup sunshine service",
            SunshineServiceField::UpdateGames => "update games in sunshine",
            SunshineServiceField::RefetchCovers => "refetch covers",
            SunshineServiceField::Restart => "restart sunshine",
            SunshineServiceField::Restore => "restore original service",
        }
    }
}

/// Which of the three desktop-integration actions a `IntegrateField::Setup`/
/// `Reapply`/`Uninstall` row runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegrateAction {
    Setup,
    Reapply,
    Uninstall,
}

/// Which per-game override a Library "edit profile" row edits. Every field
/// except `TargetPath`/`Slug`/`Name` is an override — blank/`Enter` on the
/// "inherit" choice clears it back to the global default rather than
/// deleting the profile. `TargetPath` is the one mandatory field (a profile
/// with no exe to launch is meaningless); `Slug` and `Name` are identifiers
/// with app-managed uniqueness (a folder rename and an auto-grown `#N`
/// respectively) — all three are validated/computed instead of
/// "inherit"-able — see `profile_editor::apply_text_field`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileField {
    TargetPath,
    Slug,
    Name,
    Title,
    GameId,
    Args,
    PrefixMode,
    Proton,
    PrefixPath,
    WindowsVersion,
    WineArch,
    Gamescope,
    GamescopeOutputWidth,
    GamescopeOutputHeight,
    GamescopeRefresh,
    GamescopeNestedWidth,
    GamescopeNestedHeight,
    GamescopeFilter,
    GamescopeScaler,
    GamescopeBorderless,
    GamescopeGrabCursor,
    GamescopeAdaptiveSync,
    LaunchWrapper,
    LogKeep,
    LogRecord,
    LogAutoOpen,
    LogAutoOpenScope,
    SunshineGamescope,
    SunshineResolutionMode,
    SunshineWidth,
    SunshineHeight,
    SunshineRefresh,
    SteamAppId,
    EnvTable,
    WineDllOverrideTable,
}

impl ProfileField {
    pub const ALL: [ProfileField; 35] = [
        ProfileField::TargetPath,
        ProfileField::Slug,
        ProfileField::Name,
        ProfileField::Title,
        ProfileField::GameId,
        ProfileField::Args,
        ProfileField::PrefixMode,
        ProfileField::Proton,
        ProfileField::PrefixPath,
        ProfileField::WindowsVersion,
        ProfileField::WineArch,
        ProfileField::Gamescope,
        ProfileField::GamescopeOutputWidth,
        ProfileField::GamescopeOutputHeight,
        ProfileField::GamescopeRefresh,
        ProfileField::GamescopeNestedWidth,
        ProfileField::GamescopeNestedHeight,
        ProfileField::GamescopeFilter,
        ProfileField::GamescopeScaler,
        ProfileField::GamescopeBorderless,
        ProfileField::GamescopeGrabCursor,
        ProfileField::GamescopeAdaptiveSync,
        ProfileField::LaunchWrapper,
        ProfileField::LogKeep,
        ProfileField::LogRecord,
        ProfileField::LogAutoOpen,
        ProfileField::LogAutoOpenScope,
        ProfileField::SunshineGamescope,
        ProfileField::SunshineResolutionMode,
        ProfileField::SunshineWidth,
        ProfileField::SunshineHeight,
        ProfileField::SunshineRefresh,
        ProfileField::SteamAppId,
        ProfileField::EnvTable,
        ProfileField::WineDllOverrideTable,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ProfileField::TargetPath => "target-path (exe location)",
            ProfileField::Slug => "slug (folder name)",
            ProfileField::Name => "name (#N auto-managed)",
            ProfileField::Title => "title (for GAMEID matching)",
            ProfileField::GameId => "GAMEID",
            ProfileField::Args => "args (space-separated)",
            ProfileField::PrefixMode => "defaults.prefix_mode override",
            ProfileField::Proton => "defaults.proton override (per-slug mode only)",
            ProfileField::PrefixPath => "defaults.prefix_path override",
            ProfileField::WindowsVersion => "defaults.windows-version override",
            ProfileField::WineArch => "defaults.winearch override (per-slug mode only)",
            ProfileField::Gamescope => "defaults.gamescope override",
            ProfileField::GamescopeOutputWidth => "gamescope_settings.output_width override",
            ProfileField::GamescopeOutputHeight => "gamescope_settings.output_height override",
            ProfileField::GamescopeRefresh => "gamescope_settings.refresh override",
            ProfileField::GamescopeNestedWidth => "gamescope_settings.nested_width override",
            ProfileField::GamescopeNestedHeight => "gamescope_settings.nested_height override",
            ProfileField::GamescopeFilter => "gamescope_settings.filter override",
            ProfileField::GamescopeScaler => "gamescope_settings.scaler override",
            ProfileField::GamescopeBorderless => "gamescope_settings.borderless override",
            ProfileField::GamescopeGrabCursor => "gamescope_settings.grab_cursor override",
            ProfileField::GamescopeAdaptiveSync => "gamescope_settings.adaptive_sync override",
            ProfileField::LaunchWrapper => "defaults.launch_wrapper override",
            ProfileField::LogKeep => "logging.keep override",
            ProfileField::LogRecord => "logging.record override",
            ProfileField::LogAutoOpen => "logging.auto_open override",
            ProfileField::LogAutoOpenScope => "logging.auto_open_scope override",
            ProfileField::SunshineGamescope => "sunshine.gamescope override",
            ProfileField::SunshineResolutionMode => "sunshine.resolution_mode override",
            ProfileField::SunshineWidth => "sunshine.width override",
            ProfileField::SunshineHeight => "sunshine.height override",
            ProfileField::SunshineRefresh => "sunshine.refresh override",
            ProfileField::SteamAppId => "steam app id (covers, blank = auto)",
            ProfileField::EnvTable => "env override",
            ProfileField::WineDllOverrideTable => "winedlloverride override",
        }
    }

    /// Same shape as `ConfigField::kind`, except every non-table field here
    /// (other than `TargetPath`/`Slug`/`Name`) is an `Option` in the
    /// underlying `Profile` — blank text / a dedicated "inherit" choice
    /// means "no override", not "empty string"/"zero". `LogKeep` is a
    /// `Text` field (not `Number`) specifically so blank can mean
    /// "inherit" — a plain number field has no clean way to represent
    /// that.
    pub fn kind(self) -> FieldKind {
        match self {
            ProfileField::Proton => FieldKind::ProtonPicker,
            ProfileField::GameId => FieldKind::GameIdPicker,
            ProfileField::LogRecord
            | ProfileField::LogAutoOpen
            | ProfileField::LogAutoOpenScope
            | ProfileField::PrefixMode
            | ProfileField::Gamescope
            | ProfileField::WindowsVersion
            | ProfileField::WineArch
            | ProfileField::GamescopeFilter
            | ProfileField::GamescopeScaler
            | ProfileField::GamescopeBorderless
            | ProfileField::GamescopeGrabCursor
            | ProfileField::GamescopeAdaptiveSync
            | ProfileField::SunshineGamescope
            | ProfileField::SunshineResolutionMode => FieldKind::Cycle,
            ProfileField::TargetPath
            | ProfileField::Slug
            | ProfileField::Name
            | ProfileField::Title
            | ProfileField::Args
            | ProfileField::PrefixPath
            | ProfileField::LogKeep
            | ProfileField::GamescopeOutputWidth
            | ProfileField::GamescopeOutputHeight
            | ProfileField::GamescopeRefresh
            | ProfileField::GamescopeNestedWidth
            | ProfileField::GamescopeNestedHeight
            | ProfileField::SunshineWidth
            | ProfileField::SunshineHeight
            | ProfileField::SunshineRefresh
            | ProfileField::SteamAppId
            | ProfileField::LaunchWrapper => FieldKind::Text,
            ProfileField::EnvTable | ProfileField::WineDllOverrideTable => FieldKind::MapEditor,
        }
    }
}

pub enum Mode {
    Normal,
    /// Free-text edit of a config field or a new library path.
    TextInput {
        purpose: TextInputPurpose,
        buffer: String,
        /// Char index (not byte offset — see `mod::handle_text_input`,
        /// which always operates on `buffer.chars()`), so Left/Right can
        /// move within the text instead of only ever appending at the end
        /// — handy for fixing one segment of a path without retyping the
        /// whole thing. Starts at `buffer.chars().count()` (the end) for a
        /// prefilled field, matching how every text editor starts you off.
        cursor: usize,
    },
    /// Picking a Proton build for `defaults.proton` (global or a profile
    /// override, per `target`).
    ProtonPicker {
        builds: Vec<ProtonBuild>,
        selected: usize,
        target: ProtonPickerTarget,
    },
    /// Searchable picker for a profile's `gameid` override. Rows: 0 = auto
    /// (clear the override), 1 = `umu-default`, 2.. = `results`.
    GameIdPicker {
        slug: String,
        query: String,
        /// Char index into `query`, same convention as `TextInput::cursor`.
        cursor: usize,
        results: Vec<gamedb::GameDbEntry>,
        selected: usize,
    },
    /// Browsing one map's entries (`env` or `winedlloverride`): `a` add,
    /// `e` edit the selected entry, `d` delete it, Esc back to Config.
    MapEditor {
        field: MapField,
        selected: usize,
    },
    /// Add/edit flow for one entry of a map — key then value, each a plain
    /// single-line input. We join them into `KEY=VALUE` ourselves, so the
    /// user only ever types one bare value at a time, never that syntax.
    MapEntryInput {
        field: MapField,
        /// `Some(key)` when editing an existing entry (so we know which key
        /// to remove if the name itself gets changed); `None` when adding.
        original_key: Option<String>,
        step: MapEntryStep,
        key: String,
        value: String,
    },
    /// Confirming a destructive Library `d` (delete profile) before it
    /// happens — separate from every edit-in-place mode above since this is
    /// the only one that can't be undone by just pressing Esc partway
    /// through.
    ConfirmDeleteProfile {
        slug: String,
        name: String,
    },
    /// Confirming a profile-editor slug rename that will *also* rename a
    /// real, already-existing prefix directory (only reached in
    /// `PrefixMode::PerSlug`, and only when that directory actually exists
    /// yet — see `profile_editor::rename_slug`). Kept separate from
    /// `ConfirmDeleteProfile` since the two paths on confirm are entirely
    /// different (rename two directories vs. delete one).
    ConfirmRenameSlug {
        slug: String,
        candidate: String,
        old_prefix_dir: std::path::PathBuf,
        new_prefix_dir: std::path::PathBuf,
    },
    /// The `?` popup — the Help tab's own content shown as an overlay from
    /// any tab, without losing your place there. Scroll position
    /// (`App::help_scroll`) is shared with the Help tab itself, so it's
    /// just "the same help, viewed a second way", not separate state.
    Help,
    /// Confirming Library `p` (launch winetricks against the selected
    /// game's actual prefix) before it happens — not destructive, but
    /// launches an external GUI tool, so a stray keypress shouldn't
    /// trigger it silently.
    ConfirmWinetricks {
        slug: String,
        name: String,
    },
    /// Library `s` — a small navigable list (Up/Down/Enter, exactly like
    /// `ProtonPicker`'s), not a plain y/N prompt, since there are several
    /// real outcomes to choose between, not 2. Always opens regardless of
    /// whether this profile's already in Steam (see
    /// `library::prompt_share_to`) — Sunshine is a separate, independent
    /// destination, so already being in Steam shouldn't block offering it;
    /// selecting an already-added Steam option instead just reports that,
    /// same as the old dedicated popup used to do before Sunshine was added
    /// alongside it.
    ShareTo {
        slug: String,
        name: String,
        selected: usize,
    },
    /// A newer published release was found (`updater::check_for_update`) —
    /// confirming downloads and swaps it in over this exact running
    /// binary; anything else cancels without touching anything. Not
    /// reached at all when already up to date (that's just a status
    /// message, see `tui::config::activate_integrate_field`).
    ConfirmUpdate {
        current: String,
        latest: String,
        asset_name: String,
        asset_url: String,
        digest: Option<String>,
        signature_url: Option<String>,
    },
}

/// The selectable rows of `Mode::ShareTo`, in order — index into this with
/// `selected` for both the label to render and, on `Enter`, which action to
/// take. `len()` is used for `Up`/`Down` wraparound.
pub const SHARE_TO_OPTIONS: [&str; 5] = [
    "Add to Steam (no gamescope flag)",
    "Add to Steam (with gamescope flag)",
    "Add desktop shortcut (app launcher)",
    "Add to Sunshine",
    "Cancel",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapEntryStep {
    Key,
    Value,
}

/// Which config a `Mode::ProtonPicker` session is setting: the global
/// default, or one profile's override (which also gets an "inherit" choice
/// the global picker doesn't need).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtonPickerTarget {
    Global,
    Profile(String),
}

#[derive(Debug)]
pub enum TextInputPurpose {
    ConfigField(ConfigField),
    AddLibraryPath,
    /// Follow-up prompt shown right after a fresh add-by-path succeeds, so a
    /// newly-added profile isn't stuck with only the weak exe-stem fallback
    /// for GAMEID matching. Holds the new profile's slug; an empty buffer
    /// just skips (leaves `title` unset, same as before this existed).
    ProfileTitle(String),
    /// A profile-editor text field (slug + which field) — unlike
    /// `ProfileTitle` above, an empty buffer here means "clear the
    /// override" (revert to inherit), consistent with every other override
    /// field in the profile editor.
    ProfileField(String, ProfileField),
    /// First step of `Mode::ShareTo`'s "Add to Sunshine" option when no
    /// `cfg.sunshine.auth_token` is cached yet — prefilled with
    /// `cfg.sunshine.username` when one's remembered from a previous login,
    /// so re-entering just the password (e.g. after it changed) doesn't
    /// also mean retyping the username. An empty buffer cancels back to
    /// Normal rather than trying to log in with a blank username.
    SunshineUsername {
        slug: String,
        name: String,
    },
    /// Second step, straight after the username above — rendered masked
    /// (see `ui::draw_text_input_popup`), never persisted itself: only
    /// `sunshine::login`'s own resolved auth-header result is ever cached
    /// (`config::Sunshine::auth_token`), never this raw password.
    SunshinePassword {
        slug: String,
        name: String,
        username: String,
    },
}

/// Which map a `Mode::MapEditor`/`MapEntryInput` session is editing: the
/// global `env`/`winedlloverride`, or one profile's override table (slug).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapField {
    Env,
    WineDllOverride,
    ProfileEnv(String),
    ProfileWineDllOverride(String),
}

impl MapField {
    pub fn label(&self) -> String {
        match self {
            MapField::Env => "env".to_string(),
            MapField::WineDllOverride => "winedlloverride".to_string(),
            MapField::ProfileEnv(slug) => format!("{slug}'s env override"),
            MapField::ProfileWineDllOverride(slug) => format!("{slug}'s winedlloverride override"),
        }
    }

    /// The corresponding *global* map, shown read-only alongside a
    /// profile-level override for context (see `ui::draw_map_editor_popup`)
    /// — `None` for the global fields themselves, since there's nothing
    /// "more global" than those to reference.
    pub fn global_counterpart(&self) -> Option<MapField> {
        match self {
            MapField::ProfileEnv(_) => Some(MapField::Env),
            MapField::ProfileWineDllOverride(_) => Some(MapField::WineDllOverride),
            MapField::Env | MapField::WineDllOverride => None,
        }
    }
}

/// Which input source produced the most recent keypress the TUI handled —
/// tracked purely so the shortcut legends can show the right captions
/// (`Enter` vs. the gamepad button that was actually pressed). Everything
/// else about handling a gamepad button is identical to a keyboard key: see
/// `gamepad::translate`, which turns a `gilrs` button press into the same
/// `crossterm::event::KeyCode` a keyboard would produce, so `on_key`'s
/// dispatch never needs to know which source it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputKind {
    #[default]
    Keyboard,
    Gamepad,
}

pub struct App {
    pub cfg: Config,
    pub tab: Tab,
    pub mode: Mode,
    pub should_quit: bool,
    pub status: Option<String>,
    /// Updated on every handled keypress, keyboard or gamepad — see
    /// `InputKind`.
    pub input_kind: InputKind,

    pub running: Vec<RunningEntry>,
    pub running_selected: usize,
    /// `Some(text)` while the Running tab's quick-search (`f`) is active —
    /// same `Option<String>`-at-the-`App`-level pattern as `profile_editor`
    /// below, not a `Mode` variant: Up/Down/Enter still need to operate on
    /// the (filtered) list while typing, which an exclusive `Mode` like
    /// `TextInput` doesn't allow for. `running_selected` indexes into
    /// whichever set is currently *displayed* — the filtered subset when
    /// this is `Some`, the full list when `None` — see
    /// `filtered_running_indices`.
    pub running_filter: Option<String>,
    /// `true` while actively typing the filter (capturing every key as
    /// filter text/edits); `false` once Enter "locks" it — the filter
    /// text/view stays exactly as it was, but every other key (kill,
    /// refresh, even switching tabs) works normally again on the filtered
    /// subset. Meaningless when `running_filter` is `None`.
    pub running_filter_editing: bool,

    pub profiles: Vec<(String, Profile)>,
    pub library_selected: usize,
    /// Same as `running_filter`, for the Library tab — see
    /// `filtered_profile_indices`.
    pub library_filter: Option<String>,
    /// Same as `running_filter_editing`, for the Library tab.
    pub library_filter_editing: bool,
    /// Every slug `steam_shortcut::slugs_in_steam()` detected at startup (or
    /// the last `r`efresh/successful `s` add) — drives the Library list's
    /// per-row "S" marker and whether pressing `s` opens the add-confirm
    /// popup or just reports "already added" (see `library::prompt_add_to_steam`).
    pub steam_slugs: HashSet<String>,
    pub sunshine_slugs: HashSet<String>,
    /// Slugs with a launcher shortcut (`desktop_shortcut::installed_slugs`) —
    /// the Library's "D" marker; reloaded with the profiles.
    pub desktop_slugs: HashSet<String>,
    /// Every slug whose `target_path` didn't exist on disk as of the last
    /// `refresh_profiles()` (startup or `r`) — drives the Library list's
    /// per-row "!" marker. Recomputed only on refresh, not every render/tick,
    /// since it's one `Path::exists()` (a stat syscall) per profile — see
    /// `refresh_profiles`'s doc comment for why that's fine even with a
    /// large library.
    pub missing_exes: HashSet<String>,

    pub config_selected: usize,
    pub sunshine_selected: usize,
    pub sunshine_service_status: String,

    /// `Some(slug)` while the Library tab is showing that profile's editor
    /// instead of the plain list — set by `e`, cleared by Esc. Kept at the
    /// `App` level (like `config_selected`) rather than inside `Mode`, so
    /// `Mode::Normal` still means "no popup is open" even while the editor
    /// is showing; every popup mode (`TextInput`, `MapEditor`, ...) opened
    /// from the editor still returns here correctly since they only ever
    /// reset `mode`, never this field.
    pub profile_editor: Option<String>,
    pub profile_field_selected: usize,

    /// Scroll offset (in lines) into the Help tab's static text — shared
    /// between the Help tab itself and the `?` popup (`Mode::Help`), since
    /// they render the exact same content. Render-time code additionally
    /// clamps this against the actual visible height, so it's fine for this
    /// to just be an unclamped running counter here.
    pub help_scroll: u16,

    /// When the current marquee target (whatever `ui::draw` last computed
    /// a selection/mode signature for) started being displayed — reset by
    /// `sync_marquee` whenever that signature changes, so scrolling always
    /// restarts from the beginning after a 2-second pause. See
    /// `marquee_tick`.
    marquee_reset_at: std::time::Instant,
    /// The signature `sync_marquee` last saw — compared against each
    /// frame's freshly-computed one to detect "the user moved to something
    /// else" (a different row selected, a different popup/field open).
    marquee_last_signature: String,

    /// When `status` was last set — drives `sync_status_ttl` clearing it
    /// automatically after `STATUS_TTL`, so a one-off message (e.g. "profile
    /// saved") doesn't permanently sit over the global key-hint legend
    /// `draw_status_bar` falls back to once `status` is `None` — a real
    /// reported annoyance (the hints becoming unreadable/unreachable).
    status_set_at: std::time::Instant,
    /// What `sync_status_ttl` last saw `status` as — compared each frame the
    /// same way `marquee_last_signature` detects a changed marquee target,
    /// since `status` is written directly at each of its many call sites
    /// rather than through a setter that could stamp a timestamp itself.
    status_last_seen: Option<String>,
}

impl App {
    pub fn new(cfg: Config) -> Self {
        let mut app = Self {
            cfg,
            tab: Tab::Running,
            mode: Mode::Normal,
            should_quit: false,
            status: None,
            input_kind: InputKind::default(),
            running: Vec::new(),
            running_selected: 0,
            running_filter: None,
            running_filter_editing: false,
            profiles: Vec::new(),
            library_selected: 0,
            library_filter: None,
            library_filter_editing: false,
            steam_slugs: HashSet::new(),
            sunshine_slugs: HashSet::new(),
            desktop_slugs: HashSet::new(),
            missing_exes: HashSet::new(),
            config_selected: 0,
            sunshine_selected: 0,
            sunshine_service_status: String::new(),
            profile_editor: None,
            profile_field_selected: 0,
            help_scroll: 0,
            marquee_reset_at: std::time::Instant::now(),
            marquee_last_signature: String::new(),
            status_set_at: std::time::Instant::now(),
            status_last_seen: None,
        };
        app.refresh_running();
        app.refresh_profiles();
        app.refresh_steam_status();
        app
    }

    /// Re-scans Steam's `shortcuts.vdf` for slugs already added — best-effort,
    /// see `steam_shortcut::slugs_in_steam`'s own doc comment. Called at
    /// startup and after a successful `s` add, so the "S" marker/`s` key's
    /// behavior stay accurate without needing a full TUI restart.
    pub fn refresh_steam_status(&mut self) {
        self.steam_slugs = crate::steam_shortcut::slugs_in_steam();
        self.refresh_sunshine_status();
    }

    /// Best-effort: no cached login or Sunshine not running just means no
    /// "SU" markers.
    pub fn refresh_sunshine_status(&mut self) {
        self.sunshine_slugs = match &self.cfg.sunshine.auth_token {
            Some(token) => crate::sunshine::slugs_in_sunshine(&self.cfg.sunshine, token),
            None => HashSet::new(),
        };
    }

    pub fn refresh_running(&mut self) {
        match running::list_live() {
            Ok(entries) => self.running = entries,
            Err(err) => self.status = Some(format!("couldn't list running games: {err:#}")),
        }
        self.clamp_running_selection();
    }

    /// `running_selected` indexes the *filtered* list, so clamp against that
    /// — clamping against the full list left the highlight on a row that
    /// every action then silently treated as "nothing selected".
    pub fn clamp_running_selection(&mut self) {
        let len = self.filtered_running_indices().len();
        self.running_selected = self.running_selected.min(len.saturating_sub(1));
    }

    /// Same as `clamp_running_selection`, for the Library.
    pub fn clamp_library_selection(&mut self) {
        let len = self.filtered_profile_indices().len();
        self.library_selected = self.library_selected.min(len.saturating_sub(1));
    }

    /// Reloads the library from disk and, alongside it, which profiles'
    /// `target_path` no longer exists (see `missing_exes`). The extra check
    /// is one `Path::exists()` per profile — a single stat syscall, orders
    /// of magnitude cheaper than the TOML parse `Profile::load_all()`
    /// already does for each one — so it stays negligible even with a large
    /// library; only runs here (startup/`r`), never on every render tick.
    pub fn refresh_profiles(&mut self) {
        match Profile::load_all_reporting() {
            Ok((mut profiles, failures)) => {
                profiles.sort_by_key(|p| p.1.name.to_lowercase());
                self.profiles = profiles;
                // The TUI owns the terminal, so failures go to the status line, not stderr.
                if let Some((path, err)) = failures.first() {
                    let n = failures.len();
                    let noun = if n == 1 { "profile" } else { "profiles" };
                    self.status = Some(format!(
                        "{n} {noun} couldn't be loaded: {}: {err:#}",
                        path.display()
                    ));
                }
            }
            Err(err) => self.status = Some(format!("couldn't list library: {err:#}")),
        }
        self.clamp_library_selection();
        self.missing_exes = missing_exe_slugs(&self.profiles);
        self.desktop_slugs = crate::desktop_shortcut::installed_slugs();
    }

    /// Indices into `self.profiles` currently displayed — every index, in
    /// order, when `library_filter` is `None`; otherwise only the ones
    /// whose `name` or `target_path` contains the filter text
    /// (case-insensitive substring each) — matching by path lets e.g. `1`
    /// tell apart two profiles that only differ by a leading path segment.
    /// `library_selected` is an index *into this*, not into `self.profiles`
    /// directly — callers that need the real profile look it up via
    /// `indices[library_selected]`.
    pub fn filtered_profile_indices(&self) -> Vec<usize> {
        match &self.library_filter {
            None => (0..self.profiles.len()).collect(),
            Some(filter) => {
                let needle = filter.to_lowercase();
                self.profiles
                    .iter()
                    .enumerate()
                    .filter(|(_, (_, p))| p.matches_query(&needle))
                    .map(|(i, _)| i)
                    .collect()
            }
        }
    }

    /// Same as `filtered_profile_indices`, for `self.running` /
    /// `running_filter` / `running_selected`.
    pub fn filtered_running_indices(&self) -> Vec<usize> {
        match &self.running_filter {
            None => (0..self.running.len()).collect(),
            Some(filter) => {
                let needle = filter.to_lowercase();
                self.running
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.name.to_lowercase().contains(&needle))
                    .map(|(i, _)| i)
                    .collect()
            }
        }
    }

    pub fn next_tab(&mut self) {
        self.clear_filters();
        self.tab = self.tab.next();
    }

    pub fn prev_tab(&mut self) {
        self.clear_filters();
        self.tab = self.tab.prev();
    }

    /// Clears a locked-or-still-typing Library quick-search back to no
    /// filter — used both by `Esc` (once the filter's locked, `Esc` isn't
    /// routed to `edit_filter` anymore, so this covers that case
    /// directly) and by switching tabs.
    pub fn clear_library_filter(&mut self) {
        self.library_filter = None;
        self.library_filter_editing = false;
        self.library_selected = 0;
    }

    /// Same as `clear_library_filter`, for Running.
    pub fn clear_running_filter(&mut self) {
        self.running_filter = None;
        self.running_filter_editing = false;
        self.running_selected = 0;
    }

    /// Both at once — switching tabs resets whichever of Running/Library's
    /// filter might be active, regardless of which tab you're leaving.
    pub fn clear_filters(&mut self) {
        self.clear_library_filter();
        self.clear_running_filter();
    }

    /// The map a `MapField` refers to, as a sorted `(key, value)` list —
    /// sorted because it's a `BTreeMap`, so this is stable across calls
    /// (important since `Mode::MapEditor.selected` indexes into it). Empty
    /// for a profile variant whose slug no longer exists (e.g. deleted from
    /// under the editor) rather than panicking.
    pub fn map_entries(&self, field: &MapField) -> Vec<(String, String)> {
        self.map(field)
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default()
    }

    pub fn map(&self, field: &MapField) -> Option<&std::collections::BTreeMap<String, String>> {
        match field {
            MapField::Env => Some(&self.cfg.env),
            MapField::WineDllOverride => Some(&self.cfg.winedlloverride),
            MapField::ProfileEnv(slug) => self.profile(slug).map(|p| &p.env),
            MapField::ProfileWineDllOverride(slug) => {
                self.profile(slug).map(|p| &p.winedlloverride)
            }
        }
    }

    pub fn map_mut(
        &mut self,
        field: &MapField,
    ) -> Option<&mut std::collections::BTreeMap<String, String>> {
        match field {
            MapField::Env => Some(&mut self.cfg.env),
            MapField::WineDllOverride => Some(&mut self.cfg.winedlloverride),
            MapField::ProfileEnv(slug) => self.profile_mut(slug).map(|p| &mut p.env),
            MapField::ProfileWineDllOverride(slug) => {
                self.profile_mut(slug).map(|p| &mut p.winedlloverride)
            }
        }
    }

    pub fn profile(&self, slug: &str) -> Option<&Profile> {
        self.profiles
            .iter()
            .find(|(s, _)| s == slug)
            .map(|(_, p)| p)
    }

    pub fn profile_mut(&mut self, slug: &str) -> Option<&mut Profile> {
        self.profiles
            .iter_mut()
            .find(|(s, _)| s == slug)
            .map(|(_, p)| p)
    }

    /// `0` for the first 2 seconds after the current marquee target was
    /// last reset (`sync_marquee`) — so newly-selected text sits still
    /// long enough to actually read before it starts moving — then
    /// advances roughly once every 200ms. Driven entirely by the TUI's
    /// existing idle redraw cadence (`tui::mod::event_loop` calls
    /// `terminal.draw` every loop iteration, including the idle ticks where
    /// `event::poll`'s timeout expires with no key pressed), so animating a
    /// marquee needs no extra thread or timer of its own.
    pub fn marquee_tick(&self) -> usize {
        const DELAY: std::time::Duration = std::time::Duration::from_secs(2);
        let elapsed = self.marquee_reset_at.elapsed();
        let Some(scrolling) = elapsed.checked_sub(DELAY) else {
            return 0;
        };
        (scrolling.as_millis() / 200) as usize
    }

    /// Resets the marquee delay/position whenever `signature` — a cheap
    /// identifier for "what's currently selected/open", computed fresh
    /// every frame by `ui::draw` — differs from what it was last frame.
    /// Called once per frame, before anything reads `marquee_tick`, so a
    /// changed selection (a different row, a newly-opened popup, a
    /// different field within one) always restarts at position 0 with a
    /// fresh 2-second pause, instead of picking up mid-scroll from
    /// whatever the *previous* selection's timer happened to be at.
    pub fn sync_marquee(&mut self, signature: String) {
        if self.marquee_last_signature != signature {
            self.marquee_last_signature = signature;
            self.marquee_reset_at = std::time::Instant::now();
        }
    }

    /// Clears `status` on its own `STATUS_TTL` after it was last set — a
    /// one-off result message (e.g. "profile saved", "refreshed") is useful
    /// for a few seconds, then just sits there hiding the global key-hint
    /// legend `draw_status_bar` shows in its place once `status` is `None`
    /// (a real reported annoyance: the hints becoming unreadable). Called
    /// once per frame, same as `sync_marquee` — detects "freshly set" by
    /// comparing against what was seen last frame, since `status` is
    /// written directly at each of its many call sites, not through a
    /// setter that could stamp its own timestamp.
    pub fn sync_status_ttl(&mut self) {
        const STATUS_TTL: std::time::Duration = std::time::Duration::from_secs(5);

        if self.status != self.status_last_seen {
            self.status_last_seen = self.status.clone();
            self.status_set_at = std::time::Instant::now();
        } else if self.status.is_some() && self.status_set_at.elapsed() >= STATUS_TTL {
            self.status = None;
            self.status_last_seen = None;
        }
    }
}

/// Slugs of every profile whose `target_path` doesn't currently exist —
/// pulled out of `App::refresh_profiles` as its own function so it's
/// testable against a hand-built profile list, without needing to go
/// through `Profile::load_all()`'s real disk read.
fn missing_exe_slugs(profiles: &[(String, Profile)]) -> HashSet<String> {
    profiles
        .iter()
        .filter(|(_, p)| !Path::new(&p.target_path).exists())
        .map(|(slug, _)| slug.clone())
        .collect()
}

/// Moves a list selection up (`delta < 0`) or down (`delta > 0`), clamped to
/// a valid index for a list of `len` items (`0` if `len == 0`). Shared by
/// every tab's Up/Down handling instead of each re-deriving the same
/// saturating-add/sub clamp.
pub fn move_selection(selected: usize, len: usize, delta: isize) -> usize {
    if len == 0 {
        return 0;
    }
    let selected = selected.min(len - 1);
    if delta < 0 {
        selected.saturating_sub(delta.unsigned_abs())
    } else {
        (selected + delta as usize).min(len - 1)
    }
}

/// Row count of the GAMEID picker: the two fixed rows plus `results`.
pub fn gameid_picker_len(results: &[gamedb::GameDbEntry]) -> usize {
    2 + results.len()
}

/// The `gameid` a picker row stands for: row 0 clears the override, row 1
/// pins `umu-default`, the rest are `results` in order.
pub fn gameid_for_row(row: usize, results: &[gamedb::GameDbEntry]) -> Option<String> {
    match row {
        0 => None,
        1 => Some("umu-default".to_string()),
        n => results.get(n - 2).map(|e| e.umu_id.clone()),
    }
}

/// Row to highlight when the picker opens, given the profile's current
/// `gameid` (a custom id absent from `results` falls back to row 0).
pub fn gameid_preselect(current: Option<&str>, results: &[gamedb::GameDbEntry]) -> usize {
    match current {
        Some("umu-default") => 1,
        Some(id) => results
            .iter()
            .position(|e| e.umu_id == id)
            .map_or(0, |i| i + 2),
        None => 0,
    }
}

/// Row to highlight after the query changes: the first result if any.
pub fn gameid_row_after_search(results: &[gamedb::GameDbEntry]) -> usize {
    if results.is_empty() { 0 } else { 2 }
}

/// Cycles an enum value forward, for `FieldKind::Cycle` fields.
pub fn next_prefix_mode(m: PrefixMode) -> PrefixMode {
    match m {
        PrefixMode::Single => PrefixMode::PerSlug,
        PrefixMode::PerSlug => PrefixMode::Single,
    }
}

pub fn next_log_mode(m: LogMode) -> LogMode {
    match m {
        LogMode::Single => LogMode::Each,
        LogMode::Each => LogMode::Single,
    }
}

pub fn next_record_mode(m: RecordMode) -> RecordMode {
    match m {
        RecordMode::All => RecordMode::Errors,
        RecordMode::Errors => RecordMode::Off,
        RecordMode::Off => RecordMode::All,
    }
}

/// Same as `next_record_mode`, but for a profile override, which also has
/// an "inherit the global setting" state (`None`) in the cycle.
pub fn next_profile_record_mode(m: Option<RecordMode>) -> Option<RecordMode> {
    match m {
        None => Some(RecordMode::All),
        Some(RecordMode::All) => Some(RecordMode::Errors),
        Some(RecordMode::Errors) => Some(RecordMode::Off),
        Some(RecordMode::Off) => None,
    }
}

/// Cycles any `Option<bool>` profile override the same way: inherit → on →
/// off → inherit. Shared by `logging.auto_open`, `gamescope_settings.
/// borderless`, and `gamescope_settings.grab_cursor` — all three are a
/// plain on/off toggle with the same "inherit the global default" state.
pub fn next_optional_bool(v: Option<bool>) -> Option<bool> {
    match v {
        None => Some(true),
        Some(true) => Some(false),
        Some(false) => None,
    }
}

pub fn next_auto_open_scope(s: AutoOpenScope) -> AutoOpenScope {
    match s {
        AutoOpenScope::TuiOnly => AutoOpenScope::Always,
        AutoOpenScope::Always => AutoOpenScope::TuiOnly,
    }
}

/// Same as `next_profile_record_mode`, for a profile's own
/// `logging.auto_open_scope` override — inherit → tui-only → always →
/// inherit.
pub fn next_profile_auto_open_scope(s: Option<AutoOpenScope>) -> Option<AutoOpenScope> {
    match s {
        None => Some(AutoOpenScope::TuiOnly),
        Some(AutoOpenScope::TuiOnly) => Some(AutoOpenScope::Always),
        Some(AutoOpenScope::Always) => None,
    }
}

pub fn next_gamescope_setting(m: GamescopeSetting) -> GamescopeSetting {
    match m {
        GamescopeSetting::None => GamescopeSetting::Fullscreen,
        GamescopeSetting::Fullscreen => GamescopeSetting::Maximize,
        GamescopeSetting::Maximize => GamescopeSetting::None,
    }
}

/// Same as `next_profile_record_mode`, for a profile's `prefix_mode`
/// override — inherit → single → per-slug → inherit. See
/// `ProfileDefaults::prefix_mode`'s doc comment for what setting this to
/// `PerSlug` also unlocks (the profile's own `proton`/`windows_version`
/// overrides, previously inert unless the *global* default was per-slug).
pub fn next_profile_prefix_mode(m: Option<PrefixMode>) -> Option<PrefixMode> {
    match m {
        None => Some(PrefixMode::Single),
        Some(PrefixMode::Single) => Some(PrefixMode::PerSlug),
        Some(PrefixMode::PerSlug) => None,
    }
}

/// Same as `next_profile_record_mode`, for a profile's `gamescope`
/// override — inherit → none (explicitly off, distinct from inheriting) →
/// fullscreen → maximize → inherit.
pub fn next_profile_gamescope_setting(m: Option<GamescopeSetting>) -> Option<GamescopeSetting> {
    match m {
        None => Some(GamescopeSetting::None),
        Some(GamescopeSetting::None) => Some(GamescopeSetting::Fullscreen),
        Some(GamescopeSetting::Fullscreen) => Some(GamescopeSetting::Maximize),
        Some(GamescopeSetting::Maximize) => None,
    }
}

/// Same shape as `next_gamescope_setting`, for `sunshine.gamescope` — a
/// deliberately separate cycle (not shared with the one above) since the two
/// settings are resolved independently (see
/// `Config::effective_sunshine_gamescope`).
pub fn next_cursor_mode(c: CursorMode) -> CursorMode {
    match c {
        CursorMode::Auto => CursorMode::Hidden,
        CursorMode::Hidden => CursorMode::Visible,
        CursorMode::Visible => CursorMode::Auto,
    }
}

pub fn next_resolution_mode(m: ResolutionMode) -> ResolutionMode {
    match m {
        ResolutionMode::MatchClient => ResolutionMode::Fixed,
        ResolutionMode::Fixed => ResolutionMode::MatchClient,
    }
}

pub fn next_audio_channels(c: AudioChannels) -> AudioChannels {
    match c {
        AudioChannels::MatchClient => AudioChannels::Stereo,
        AudioChannels::Stereo => AudioChannels::Surround51,
        AudioChannels::Surround51 => AudioChannels::Surround71,
        AudioChannels::Surround71 => AudioChannels::MatchClient,
    }
}

/// Profile override of `sunshine.resolution_mode`: inherit → match-client → fixed → inherit.
pub fn next_profile_resolution_mode(m: Option<ResolutionMode>) -> Option<ResolutionMode> {
    match m {
        None => Some(ResolutionMode::MatchClient),
        Some(ResolutionMode::MatchClient) => Some(ResolutionMode::Fixed),
        Some(ResolutionMode::Fixed) => None,
    }
}

/// Cycles `gamescope_settings.filter` — used identically for the global
/// default and a profile override, since both are already `Option`-wrapped
/// (unlike `GamescopeSetting`, there's no separate "inherit" state to
/// distinguish from "explicitly unset": `None` means "don't pass `-F`" at
/// either level, which is a perfectly sensible thing for the global default
/// to be too).
pub fn next_gamescope_filter(m: Option<GamescopeFilter>) -> Option<GamescopeFilter> {
    match m {
        None => Some(GamescopeFilter::Linear),
        Some(GamescopeFilter::Linear) => Some(GamescopeFilter::Nearest),
        Some(GamescopeFilter::Nearest) => Some(GamescopeFilter::Fsr),
        Some(GamescopeFilter::Fsr) => Some(GamescopeFilter::Nis),
        Some(GamescopeFilter::Nis) => Some(GamescopeFilter::Pixel),
        Some(GamescopeFilter::Pixel) => None,
    }
}

/// Cycles `gamescope_settings.scaler` — same treatment as
/// `next_gamescope_filter` (pairs with it, both `Option`-wrapped at every
/// level).
pub fn next_gamescope_scaler(m: Option<GamescopeScaler>) -> Option<GamescopeScaler> {
    match m {
        None => Some(GamescopeScaler::Auto),
        Some(GamescopeScaler::Auto) => Some(GamescopeScaler::Integer),
        Some(GamescopeScaler::Integer) => Some(GamescopeScaler::Fit),
        Some(GamescopeScaler::Fit) => Some(GamescopeScaler::Fill),
        Some(GamescopeScaler::Fill) => Some(GamescopeScaler::Stretch),
        Some(GamescopeScaler::Stretch) => None,
    }
}

/// Cycles the global `defaults.windows-version` — oldest to newest, wrapping.
pub fn next_windows_version(v: WindowsVersion) -> WindowsVersion {
    match v {
        WindowsVersion::WinXp => WindowsVersion::Win7,
        WindowsVersion::Win7 => WindowsVersion::Win8,
        WindowsVersion::Win8 => WindowsVersion::Win81,
        WindowsVersion::Win81 => WindowsVersion::Win10,
        WindowsVersion::Win10 => WindowsVersion::Win11,
        WindowsVersion::Win11 => WindowsVersion::WinXp,
    }
}

/// Same as `next_profile_gamescope_setting`, for a profile's own
/// `windows-version` override — inherit → winxp → win7 → win8 → win81 →
/// win10 → win11 → inherit. Only takes effect once *this profile's* own
/// resolved prefix mode (not necessarily the global default) is `PerSlug` —
/// see `Config::effective`.
pub fn next_profile_windows_version(m: Option<WindowsVersion>) -> Option<WindowsVersion> {
    match m {
        None => Some(WindowsVersion::WinXp),
        Some(WindowsVersion::WinXp) => Some(WindowsVersion::Win7),
        Some(WindowsVersion::Win7) => Some(WindowsVersion::Win8),
        Some(WindowsVersion::Win8) => Some(WindowsVersion::Win81),
        Some(WindowsVersion::Win81) => Some(WindowsVersion::Win10),
        Some(WindowsVersion::Win10) => Some(WindowsVersion::Win11),
        Some(WindowsVersion::Win11) => None,
    }
}

/// Toggles the global `defaults.winearch` — only two values, so this is a
/// straight swap, same as `next_prefix_mode`/`next_log_mode`.
pub fn next_winearch(a: WineArch) -> WineArch {
    match a {
        WineArch::Win32 => WineArch::Win64,
        WineArch::Win64 => WineArch::Win32,
    }
}

/// Same idea as `next_profile_windows_version`, for a profile's own
/// `winearch` override — inherit → win32 → win64 → inherit. Only takes
/// effect once *this profile's* own resolved prefix mode is `PerSlug` —
/// see `Config::effective`.
pub fn next_profile_winearch(a: Option<WineArch>) -> Option<WineArch> {
    match a {
        None => Some(WineArch::Win32),
        Some(WineArch::Win32) => Some(WineArch::Win64),
        Some(WineArch::Win64) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_selection_clamps_to_the_filtered_list() {
        let profile = |name: &str| -> (String, Profile) {
            let raw = format!("name = \"{name}\"\ntarget-path = \"/tmp/{name}.exe\"\n");
            (name.to_lowercase(), toml::from_str(&raw).unwrap())
        };
        let mut app = App::new(Config::default());
        app.profiles = vec![profile("Elden"), profile("Elden2"), profile("Other")];
        app.library_filter = Some("elden".to_string());
        app.library_selected = 1;
        app.profiles.remove(1);
        app.clamp_library_selection();
        assert_eq!(app.library_selected, 0);
        app.library_filter = Some("nothing matches".to_string());
        app.clamp_library_selection();
        assert_eq!(app.library_selected, 0);
    }

    // The 2s-delay-then-advances part of `marquee_tick` depends on real
    // elapsed wall-clock time, so it isn't covered here (a test asserting
    // that would either sleep 2+ real seconds or need an injectable clock,
    // neither of which is worth it for this) — verified manually/via tmux
    // instead (see project NOTES.md). What *is* covered: a fresh reset
    // always starts at tick 0, and re-syncing with the *same* signature
    // must not reset it (a real regression this could otherwise have —
    // e.g. resetting on every redraw regardless of signature — since that
    // would make the delay this exists for pointless).

    #[test]
    fn marquee_tick_is_zero_immediately_after_a_reset() {
        let mut app = App::new(Config::default());
        app.sync_marquee("first".to_string());
        assert_eq!(app.marquee_tick(), 0);
    }

    #[test]
    fn resyncing_with_the_same_signature_does_not_reset_the_timer() {
        let mut app = App::new(Config::default());
        app.sync_marquee("same".to_string());
        let reset_at_first = app.marquee_reset_at;
        app.sync_marquee("same".to_string());
        assert_eq!(
            app.marquee_reset_at, reset_at_first,
            "same signature again shouldn't restart the delay"
        );
    }

    #[test]
    fn resyncing_with_a_different_signature_does_reset_the_timer() {
        let mut app = App::new(Config::default());
        app.sync_marquee("one".to_string());
        let reset_at_first = app.marquee_reset_at;
        std::thread::sleep(std::time::Duration::from_millis(5));
        app.sync_marquee("two".to_string());
        assert!(app.marquee_reset_at > reset_at_first);
    }

    #[test]
    fn setting_status_starts_its_ttl_timer() {
        let mut app = App::new(Config::default());
        app.status = Some("saved".to_string());
        app.sync_status_ttl();
        assert_eq!(app.status.as_deref(), Some("saved"));
    }

    #[test]
    fn resyncing_with_the_same_status_does_not_reset_its_timer() {
        let mut app = App::new(Config::default());
        app.status = Some("saved".to_string());
        app.sync_status_ttl();
        let set_at_first = app.status_set_at;
        app.sync_status_ttl();
        assert_eq!(
            app.status_set_at, set_at_first,
            "same status again shouldn't restart its TTL"
        );
    }

    #[test]
    fn a_new_status_resets_the_previous_ones_timer() {
        let mut app = App::new(Config::default());
        app.status = Some("first".to_string());
        app.sync_status_ttl();
        let set_at_first = app.status_set_at;
        std::thread::sleep(std::time::Duration::from_millis(5));
        app.status = Some("second".to_string());
        app.sync_status_ttl();
        assert!(app.status_set_at > set_at_first);
    }

    #[test]
    fn status_survives_a_sync_before_its_ttl_elapses() {
        let mut app = App::new(Config::default());
        app.status = Some("saved".to_string());
        app.sync_status_ttl();
        app.status_set_at = std::time::Instant::now() - std::time::Duration::from_secs(4);
        app.status_last_seen = app.status.clone();
        app.sync_status_ttl();
        assert_eq!(app.status.as_deref(), Some("saved"));
    }

    #[test]
    fn status_clears_itself_once_its_ttl_elapses() {
        let mut app = App::new(Config::default());
        app.status = Some("saved".to_string());
        app.sync_status_ttl();
        app.status_set_at = std::time::Instant::now() - std::time::Duration::from_secs(6);
        app.status_last_seen = app.status.clone();
        app.sync_status_ttl();
        assert_eq!(app.status, None);
    }

    #[test]
    fn missing_exe_slugs_flags_only_paths_that_dont_exist() {
        fn profile(target_path: &str) -> Profile {
            Profile {
                name: "whatever".to_string(),
                target_path: target_path.to_string(),
                title: None,
                gameid: None,
                last_launched: None,
                args: Vec::new(),
                defaults: Default::default(),
                logging: Default::default(),
                env: Default::default(),
                winedlloverride: Default::default(),
            }
        }
        let present = std::env::temp_dir().join("iprolaunch-test-missing-exe-marker.exe");
        std::fs::write(&present, b"").unwrap();
        let profiles = vec![
            ("present".to_string(), profile(&present.to_string_lossy())),
            (
                "gone".to_string(),
                profile("/definitely/does/not/exist/x.exe"),
            ),
        ];
        let result = missing_exe_slugs(&profiles);
        std::fs::remove_file(&present).unwrap();
        assert!(!result.contains("present"));
        assert!(result.contains("gone"));
    }

    #[test]
    fn tab_cycling_wraps_both_ways() {
        assert_eq!(Tab::Running.next(), Tab::Library);
        assert_eq!(Tab::Help.next(), Tab::Running);
        assert_eq!(Tab::Running.prev(), Tab::Help);
    }

    #[test]
    fn enum_cycles_cover_every_variant_and_return_to_start() {
        let mut m = PrefixMode::Single;
        m = next_prefix_mode(m);
        assert_eq!(m, PrefixMode::PerSlug);
        m = next_prefix_mode(m);
        assert_eq!(m, PrefixMode::Single);

        let mut r = RecordMode::All;
        r = next_record_mode(r);
        assert_eq!(r, RecordMode::Errors);
        r = next_record_mode(r);
        assert_eq!(r, RecordMode::Off);
        r = next_record_mode(r);
        assert_eq!(r, RecordMode::All);

        let mut g = GamescopeSetting::None;
        g = next_gamescope_setting(g);
        assert_eq!(g, GamescopeSetting::Fullscreen);
        g = next_gamescope_setting(g);
        assert_eq!(g, GamescopeSetting::Maximize);
        g = next_gamescope_setting(g);
        assert_eq!(g, GamescopeSetting::None);
    }

    #[test]
    fn profile_gamescope_setting_cycle_includes_inherit_and_returns_to_it() {
        let mut g = None;
        g = next_profile_gamescope_setting(g);
        assert_eq!(g, Some(GamescopeSetting::None));
        g = next_profile_gamescope_setting(g);
        assert_eq!(g, Some(GamescopeSetting::Fullscreen));
        g = next_profile_gamescope_setting(g);
        assert_eq!(g, Some(GamescopeSetting::Maximize));
        g = next_profile_gamescope_setting(g);
        assert_eq!(g, None);
    }

    #[test]
    fn gamescope_filter_cycle_covers_every_variant_and_returns_to_none() {
        let mut f = None;
        f = next_gamescope_filter(f);
        assert_eq!(f, Some(GamescopeFilter::Linear));
        f = next_gamescope_filter(f);
        assert_eq!(f, Some(GamescopeFilter::Nearest));
        f = next_gamescope_filter(f);
        assert_eq!(f, Some(GamescopeFilter::Fsr));
        f = next_gamescope_filter(f);
        assert_eq!(f, Some(GamescopeFilter::Nis));
        f = next_gamescope_filter(f);
        assert_eq!(f, Some(GamescopeFilter::Pixel));
        f = next_gamescope_filter(f);
        assert_eq!(f, None);
    }

    #[test]
    fn gamescope_scaler_cycle_covers_every_variant_and_returns_to_none() {
        let mut s = None;
        s = next_gamescope_scaler(s);
        assert_eq!(s, Some(GamescopeScaler::Auto));
        s = next_gamescope_scaler(s);
        assert_eq!(s, Some(GamescopeScaler::Integer));
        s = next_gamescope_scaler(s);
        assert_eq!(s, Some(GamescopeScaler::Fit));
        s = next_gamescope_scaler(s);
        assert_eq!(s, Some(GamescopeScaler::Fill));
        s = next_gamescope_scaler(s);
        assert_eq!(s, Some(GamescopeScaler::Stretch));
        s = next_gamescope_scaler(s);
        assert_eq!(s, None);
    }

    #[test]
    fn windows_version_cycle_covers_every_variant_and_wraps() {
        let mut v = WindowsVersion::WinXp;
        v = next_windows_version(v);
        assert_eq!(v, WindowsVersion::Win7);
        v = next_windows_version(v);
        assert_eq!(v, WindowsVersion::Win8);
        v = next_windows_version(v);
        assert_eq!(v, WindowsVersion::Win81);
        v = next_windows_version(v);
        assert_eq!(v, WindowsVersion::Win10);
        v = next_windows_version(v);
        assert_eq!(v, WindowsVersion::Win11);
        v = next_windows_version(v);
        assert_eq!(v, WindowsVersion::WinXp);
    }

    #[test]
    fn profile_windows_version_cycle_includes_inherit_and_returns_to_it() {
        let mut v = None;
        v = next_profile_windows_version(v);
        assert_eq!(v, Some(WindowsVersion::WinXp));
        v = next_profile_windows_version(v);
        assert_eq!(v, Some(WindowsVersion::Win7));
        v = next_profile_windows_version(v);
        assert_eq!(v, Some(WindowsVersion::Win8));
        v = next_profile_windows_version(v);
        assert_eq!(v, Some(WindowsVersion::Win81));
        v = next_profile_windows_version(v);
        assert_eq!(v, Some(WindowsVersion::Win10));
        v = next_profile_windows_version(v);
        assert_eq!(v, Some(WindowsVersion::Win11));
        v = next_profile_windows_version(v);
        assert_eq!(v, None);
    }

    #[test]
    fn winearch_cycle_covers_both_variants_and_wraps() {
        let mut a = WineArch::Win32;
        a = next_winearch(a);
        assert_eq!(a, WineArch::Win64);
        a = next_winearch(a);
        assert_eq!(a, WineArch::Win32);
    }

    #[test]
    fn profile_winearch_cycle_includes_inherit_and_returns_to_it() {
        let mut a = None;
        a = next_profile_winearch(a);
        assert_eq!(a, Some(WineArch::Win32));
        a = next_profile_winearch(a);
        assert_eq!(a, Some(WineArch::Win64));
        a = next_profile_winearch(a);
        assert_eq!(a, None);
    }

    #[test]
    fn profile_record_mode_cycle_includes_inherit_and_returns_to_it() {
        let mut r = None;
        r = next_profile_record_mode(r);
        assert_eq!(r, Some(RecordMode::All));
        r = next_profile_record_mode(r);
        assert_eq!(r, Some(RecordMode::Errors));
        r = next_profile_record_mode(r);
        assert_eq!(r, Some(RecordMode::Off));
        r = next_profile_record_mode(r);
        assert_eq!(r, None);
    }

    #[test]
    fn auto_open_scope_cycle_covers_both_variants_and_wraps() {
        let mut s = AutoOpenScope::TuiOnly;
        s = next_auto_open_scope(s);
        assert_eq!(s, AutoOpenScope::Always);
        s = next_auto_open_scope(s);
        assert_eq!(s, AutoOpenScope::TuiOnly);
    }

    #[test]
    fn profile_auto_open_scope_cycle_includes_inherit_and_returns_to_it() {
        let mut s = None;
        s = next_profile_auto_open_scope(s);
        assert_eq!(s, Some(AutoOpenScope::TuiOnly));
        s = next_profile_auto_open_scope(s);
        assert_eq!(s, Some(AutoOpenScope::Always));
        s = next_profile_auto_open_scope(s);
        assert_eq!(s, None);
    }

    #[test]
    fn optional_bool_cycle_includes_inherit_and_returns_to_it() {
        // Shared by logging.auto_open, gamescope_settings.borderless, and
        // gamescope_settings.grab_cursor overrides — see `next_optional_bool`.
        let mut v = None;
        v = next_optional_bool(v);
        assert_eq!(v, Some(true));
        v = next_optional_bool(v);
        assert_eq!(v, Some(false));
        v = next_optional_bool(v);
        assert_eq!(v, None);
    }

    fn game(title: &str, umu_id: &str) -> gamedb::GameDbEntry {
        gamedb::GameDbEntry {
            title: title.to_string(),
            umu_id: umu_id.to_string(),
            stores: vec!["steam".to_string()],
        }
    }

    #[test]
    fn gameid_rows_map_to_auto_default_then_results() {
        let results = [game("A", "umu-1"), game("B", "umu-2")];
        assert_eq!(gameid_picker_len(&results), 4);
        assert_eq!(gameid_for_row(0, &results), None);
        assert_eq!(gameid_for_row(1, &results).as_deref(), Some("umu-default"));
        assert_eq!(gameid_for_row(2, &results).as_deref(), Some("umu-1"));
        assert_eq!(gameid_for_row(3, &results).as_deref(), Some("umu-2"));
        assert_eq!(gameid_for_row(4, &results), None); // out of range
    }

    #[test]
    fn gameid_preselect_finds_the_current_choice() {
        let results = [game("A", "umu-1"), game("B", "umu-2")];
        assert_eq!(gameid_preselect(None, &results), 0);
        assert_eq!(gameid_preselect(Some("umu-default"), &results), 1);
        assert_eq!(gameid_preselect(Some("umu-2"), &results), 3);
        assert_eq!(gameid_preselect(Some("umu-custom"), &results), 0);
        assert_eq!(gameid_preselect(Some("umu-default"), &[]), 1);
    }

    #[test]
    fn gameid_row_after_search_skips_the_fixed_rows_only_with_results() {
        assert_eq!(gameid_row_after_search(&[]), 0);
        assert_eq!(gameid_row_after_search(&[game("A", "umu-1")]), 2);
    }

    #[test]
    fn move_selection_clamps_at_both_ends() {
        assert_eq!(move_selection(0, 3, -1), 0); // can't go below 0
        assert_eq!(move_selection(2, 3, 1), 2); // can't go past the last index
        assert_eq!(move_selection(1, 3, 1), 2);
        assert_eq!(move_selection(1, 3, -1), 0);
    }

    #[test]
    fn move_selection_on_empty_list_is_always_zero() {
        assert_eq!(move_selection(5, 0, 1), 0);
        assert_eq!(move_selection(5, 0, -1), 0);
    }

    #[test]
    fn move_selection_clamps_an_out_of_range_start_first() {
        // Defensive: if `len` shrank since `selected` was set (e.g. a
        // profile got deleted from disk), don't panic or go further out of
        // range — snap into range before applying delta.
        assert_eq!(move_selection(10, 3, 1), 2);
        assert_eq!(move_selection(10, 3, -1), 1);
    }
}
