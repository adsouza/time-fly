//! The player's settings, kept across launches: one small JSON object, natively `settings.json`
//! in the system's folder for app settings, on the web `localStorage` under [`SETTINGS_KEY`].
//!
//! - **Where (native):** macOS `~/Library/Application Support/Time Fly/settings.json`, Windows
//!   `%APPDATA%\Time Fly\settings.json`, Linux `$XDG_CONFIG_HOME/time-fly/settings.json` (or
//!   `~/.config/time-fly/settings.json`) ([`resolve_config_dir`]). `TIMEFLY_LOG_DIR` moves it
//!   with the logs, so tests and CI never touch the player's file.
//! - **What:** `"controls": "unity" | "minecraft"` (`crate::flight_input::ControlScheme`,
//!   changed in play with `C`; a launch flag wins over the file, `--controls=`) and `"sound": {"volume": 0–10, "muted":
//!   bool, "ambient": bool}` (`crate::audio`, changed in play with `M`, `-`, `=` and `N`;
//!   `--ambient=on|off` overrides `"ambient"` for one launch), `"hints": false` once the player
//!   put the control hints away (`crate::ui`), and `"hud_scale"` (0.75–2.5, changed in play with
//!   `Cmd`/`Ctrl` + `+`/`-`/`0`), and `"count": "off" | "anonymous" | "named"` once the player of a
//!   desktop package said what it may count (`crate::usage::native`). Keys this build does not
//!   know are kept as they are, so an older build saving the file never drops a newer one's
//!   settings.
//! - **First launch:** a play launch with no file writes one with the defaults, so the player
//!   finds it to edit. A file that cannot be read or parsed is left alone (the player's typo is
//!   theirs to fix) and the defaults apply, with a warning in the log.
//! - **Saving** ([`SettingsStore::save`]) writes the whole object atomically: cheap enough for a
//!   key press.
//! - **Web:** `?controls=` is remembered in `localStorage` (a browser has no file to edit). `C`
//!   takes it out of the address, so a reload keeps the newer choice.

use std::path::{Path, PathBuf};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::flight_input::ControlScheme;
use crate::storage::{Scope, StorageError};

/// The settings file inside the config folder (native).
pub const SETTINGS_FILE: &str = "settings.json";
/// The settings' `localStorage` key (web).
pub const SETTINGS_KEY: &str = "timefly.settings";

/// Default HUD scale (100%).
pub const DEFAULT_HUD_SCALE: f32 = 1.0;
/// Minimum HUD scale (75%).
pub const MIN_HUD_SCALE: f32 = 0.75;
/// Maximum HUD scale (250%).
pub const MAX_HUD_SCALE: f32 = 2.50;

/// Floating-point tolerance when matching a scale against [`DEFAULT_HUD_SCALE`].
const HUD_SCALE_EPS: f32 = 1e-4;

/// Clamps a stored HUD scale to `[MIN_HUD_SCALE, MAX_HUD_SCALE]`, falling back to
/// [`DEFAULT_HUD_SCALE`] for non-finite or non-positive values.
pub fn sanitize_hud_scale(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale.clamp(MIN_HUD_SCALE, MAX_HUD_SCALE)
    } else {
        DEFAULT_HUD_SCALE
    }
}

/// Whether `scale` is effectively the default 100%.
pub fn is_default_hud_scale_value(scale: f32) -> bool {
    (scale - DEFAULT_HUD_SCALE).abs() < HUD_SCALE_EPS
}

/// The player's settings. Every field has a default, so a file naming only some (or none) is
/// complete; keys this build does not know ride along in [`Settings::other`].
#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// Which keys and mouse fly: `"unity"` (the default) or `"minecraft"`. Kept as
    /// written, so a value this build does not know survives a save.
    pub controls: String,
    /// Whether the control hints show, unless the player put them away (`crate::ui`'s tab).
    #[serde(skip_serializing_if = "is_true")]
    pub hints: bool,
    /// Scale factor for the HUD (`bevy::ui::UiScale`), changed in play with `Cmd`/`Ctrl` +
    /// `+`/`-`/`0`; `1.0` by default.
    #[serde(skip_serializing_if = "is_default_hud_scale")]
    pub hud_scale: f32,
    /// The sound's volume and mute.
    pub sound: SoundLevel,
    /// What the desktop packages may count of the play (`crate::usage::native::Choice`), kept as
    /// written. Without it the game asks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<String>,
    /// Keys this build does not know, kept as they are.
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference"
)]
fn is_true(on: &bool) -> bool {
    *on
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference"
)]
fn is_default_hud_scale(scale: &f32) -> bool {
    is_default_hud_scale_value(*scale)
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            controls: ControlScheme::default().name().to_string(),
            hints: true,
            hud_scale: DEFAULT_HUD_SCALE,
            sound: SoundLevel::default(),
            count: None,
            other: serde_json::Map::new(),
        }
    }
}

/// The player's volume and mute, as the settings keep them (`crate::audio::SoundSettings` plays
/// them): on at 7 of 10 until changed (sound plan D6), with the ambient beds (wind, water, the
/// land's life, towns) on. A missing key takes its default.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct SoundLevel {
    /// The sound effects' level, 0 (silent) to 10 (full).
    pub volume: u8,
    /// The level of the ambient beds and the music; as loud as the effects without one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ambient_volume: Option<u8>,
    pub muted: bool,
    /// Whether the ambient beds and the music play (`N` in play); the other sounds play either way.
    pub ambient: bool,
    /// Sound settings this build does not know, kept as they are.
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

impl Default for SoundLevel {
    fn default() -> Self {
        SoundLevel {
            volume: 7,
            ambient_volume: None,
            muted: false,
            ambient: true,
            other: serde_json::Map::new(),
        }
    }
}

impl Settings {
    /// Parses the settings JSON.
    pub fn parse(text: &str) -> Result<Settings, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// The settings as the file holds them: pretty JSON, one key a line, so it reads and edits
    /// easily by hand.
    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_string());
        text.push('\n');
        text
    }

    /// The control scheme the settings name, or `None` for a value this build does not know
    /// (case and spaces round it are forgiven).
    pub fn control_scheme(&self) -> Option<ControlScheme> {
        ControlScheme::parse(&self.controls.trim().to_ascii_lowercase())
    }

    /// Names `scheme` as the control scheme.
    pub fn set_control_scheme(&mut self, scheme: ControlScheme) {
        scheme.name().clone_into(&mut self.controls);
    }

    /// The HUD scale, sanitized to the supported range.
    pub fn chosen_hud_scale(&self) -> f32 {
        sanitize_hud_scale(self.hud_scale)
    }
}

/// Single-owner writer for the player's [`Settings`] and its backing [`SettingsStore`].
#[derive(SystemParam)]
pub struct SettingsWriter<'w> {
    settings: Option<ResMut<'w, Settings>>,
    store: Option<Res<'w, SettingsStore>>,
}

impl SettingsWriter<'_> {
    pub fn update(&mut self, failure_message: &str, edit: impl FnOnce(&mut Settings)) {
        let Some(settings) = &mut self.settings else {
            return;
        };
        edit(settings);
        if let Some(store) = &self.store
            && let Err(e) = store.save(settings)
        {
            warn!(settings = %store.describe(), error = %e, "{failure_message}");
        }
    }
}

/// The control scheme a launch flies with: the launch flag's, else the settings', else the
/// default Unity one.
pub fn chosen_controls(flag: Option<ControlScheme>, settings: &Settings) -> ControlScheme {
    flag.or_else(|| settings.control_scheme())
        .unwrap_or_default()
}

/// The game's config folder: `TIMEFLY_LOG_DIR` when set (tests and CI), else under the system's
/// folder for app settings (`base_config`: macOS `~/Library/Application Support`, Windows
/// `%APPDATA%`, Linux `$XDG_CONFIG_HOME` or `~/.config`), named `Time Fly` on macOS and Windows
/// and `time-fly` elsewhere, as the state folder is.
pub fn resolve_config_dir(
    os: &str,
    override_dir: Option<&Path>,
    base_config: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(dir) = override_dir {
        return Some(dir.to_path_buf());
    }
    let name = match os {
        "macos" | "windows" => "Time Fly",
        _ => "time-fly",
    };
    base_config
        .filter(|p| p.is_absolute())
        .map(|base| base.join(name))
}

/// Where the settings are kept.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub enum SettingsStore {
    /// A file (native).
    File(PathBuf),
    /// The browser's `localStorage`, under [`SETTINGS_KEY`] (web).
    Browser,
}

/// Why the settings could not be read.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error("unreadable settings: {0}")]
    Parse(#[from] serde_json::Error),
}

impl SettingsStore {
    /// This machine's store: [`SETTINGS_FILE`] in the config folder natively (`None` without
    /// one), `localStorage` on the web.
    pub fn for_this_machine() -> Option<SettingsStore> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let override_dir = std::env::var_os("TIMEFLY_LOG_DIR")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from);
            let base = directories::BaseDirs::new().map(|d| d.config_dir().to_path_buf());
            resolve_config_dir(
                std::env::consts::OS,
                override_dir.as_deref(),
                base.as_deref(),
            )
            .map(|dir| SettingsStore::File(dir.join(SETTINGS_FILE)))
        }
        #[cfg(target_arch = "wasm32")]
        {
            Some(SettingsStore::Browser)
        }
    }

    /// Where the settings are, for the log: the file's path, or the `localStorage` key.
    pub fn describe(&self) -> String {
        match self {
            Self::File(path) => path.display().to_string(),
            Self::Browser => format!("localStorage {SETTINGS_KEY}"),
        }
    }

    #[tracing::instrument(level = "debug", err(level = "warn"))]
    fn read(&self) -> Result<Option<String>, StorageError> {
        match self {
            Self::File(path) => match std::fs::read_to_string(path) {
                Ok(text) => Ok(Some(text)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(StorageError::Read(e)),
            },
            Self::Browser => Scope::Local.read(SETTINGS_KEY),
        }
    }

    /// The saved settings: `Ok(None)` when none are saved, `Err` when they cannot be read or
    /// parsed.
    pub fn load(&self) -> Result<Option<Settings>, SettingsError> {
        match self.read()? {
            Some(text) => Ok(Some(Settings::parse(&text)?)),
            None => Ok(None),
        }
    }

    /// Saves the settings over the old ones (atomically, natively), creating the folder if
    /// needed.
    pub fn save(&self, settings: &Settings) -> Result<(), StorageError> {
        let text = settings.to_json();
        match self {
            Self::File(path) => {
                crate::storage::replace(path, text.as_bytes()).map_err(StorageError::Write)
            }
            Self::Browser => Scope::Local.write(SETTINGS_KEY, &text),
        }
    }
}

/// What a launch found and did with the settings ([`startup_settings`]).
#[derive(Debug, PartialEq)]
pub struct Startup {
    /// The settings to play with.
    pub settings: Settings,
    /// Whether to save them: a play launch that found none, or (on the web) whose flag changed
    /// the remembered control scheme.
    pub save: bool,
    /// Why the saved settings were not used, for the log.
    pub problem: Option<String>,
}

impl Startup {
    /// The store this launch may write its changes to: none when the saved settings could not
    /// be read, so the sound keys change the level for the session and leave the player's file,
    /// with its mistake, as it is.
    pub fn writable(&self, store: SettingsStore) -> Option<SettingsStore> {
        self.problem.is_none().then_some(store)
    }
}

/// The settings a launch starts with, from what `load` found: the saved ones, or the defaults
/// when none are saved or they cannot be read. A play launch (`play`) with none saves the
/// defaults, so the file is there to edit; one that cannot read them leaves them alone. With
/// `remember_flag` (the web) a `--controls` flag is saved into them.
pub fn startup_settings(
    loaded: Result<Option<Settings>, SettingsError>,
    flag: Option<ControlScheme>,
    play: bool,
    remember_flag: bool,
) -> Startup {
    let (mut settings, missing, problem) = match loaded {
        Ok(Some(settings)) => (settings, false, None),
        Ok(None) => (Settings::default(), true, None),
        Err(e) => (Settings::default(), false, Some(e.to_string())),
    };
    let mut save = play && missing;
    if let Some(scheme) = flag.filter(|_| remember_flag && play && problem.is_none())
        && settings.control_scheme() != Some(scheme)
    {
        settings.set_control_scheme(scheme);
        save = true;
    }
    Startup {
        settings,
        save,
        problem,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_name_the_unity_controls() {
        let s = Settings::default();
        assert_eq!(s.control_scheme(), Some(ControlScheme::Unity));
        assert_eq!(
            s.to_json(),
            "{\n  \"controls\": \"unity\",\n  \"sound\": {\n    \"volume\": 7,\n    \"muted\": false,\n    \"ambient\": true\n  }\n}\n"
        );
        assert_eq!(Settings::parse(&s.to_json()).unwrap(), s);
    }

    #[test]
    fn a_file_names_the_controls_forgivingly() {
        for text in [
            r#"{"controls": "minecraft"}"#,
            r#"{"controls": " Minecraft "}"#,
            r#"{"controls":"MINECRAFT"}"#,
        ] {
            let s = Settings::parse(text).unwrap();
            assert_eq!(s.control_scheme(), Some(ControlScheme::Minecraft), "{text}");
        }
        let unknown = Settings::parse(r#"{"controls": "creative"}"#).unwrap();
        assert_eq!(unknown.control_scheme(), None);
        assert_eq!(unknown.controls, "creative", "kept as written");
        assert!(unknown.to_json().contains("\"controls\": \"creative\""));
        // Empty or partial: the defaults fill in.
        assert_eq!(Settings::parse("{}").unwrap(), Settings::default());
        assert!(Settings::parse("not json").is_err());
        assert!(Settings::parse(r#"{"controls": 3}"#).is_err());
    }

    #[test]
    fn unknown_keys_survive_a_save() {
        let text = r#"{"controls": "minecraft", "sound": {"volume": 3, "radio": "on"}, "zoom": {"fov": 70}}"#;
        let mut s = Settings::parse(text).unwrap();
        assert_eq!(
            s.sound,
            SoundLevel {
                volume: 3,
                other: [("radio".to_string(), "on".into())].into_iter().collect(),
                ..default()
            },
            "a missing sound key takes its default"
        );
        s.set_control_scheme(ControlScheme::Unity);
        s.sound.muted = true;
        s.sound.ambient = false;
        let saved: serde_json::Value = serde_json::from_str(&s.to_json()).unwrap();
        assert_eq!(
            saved,
            serde_json::json!({
                "controls": "unity",
                "sound": {"volume": 3, "muted": true, "ambient": false, "radio": "on"},
                "zoom": {"fov": 70}
            })
        );
    }

    #[test]
    fn the_flag_wins_over_the_file() {
        let minecraft = Settings::parse(r#"{"controls": "minecraft"}"#).unwrap();
        assert_eq!(chosen_controls(None, &minecraft), ControlScheme::Minecraft);
        assert_eq!(
            chosen_controls(Some(ControlScheme::Unity), &minecraft),
            ControlScheme::Unity
        );
        assert_eq!(
            chosen_controls(Some(ControlScheme::Minecraft), &Settings::default()),
            ControlScheme::Minecraft
        );
        let unknown = Settings::parse(r#"{"controls": "creative"}"#).unwrap();
        assert_eq!(chosen_controls(None, &unknown), ControlScheme::Unity);
    }

    #[test]
    fn the_config_folder_per_system() {
        let home = Path::new("/home/p");
        assert_eq!(
            resolve_config_dir("linux", None, Some(&home.join(".config"))),
            Some(PathBuf::from("/home/p/.config/time-fly"))
        );
        assert_eq!(
            resolve_config_dir(
                "macos",
                None,
                Some(Path::new("/Users/p/Library/Application Support"))
            ),
            Some(PathBuf::from(
                "/Users/p/Library/Application Support/Time Fly"
            ))
        );
        assert_eq!(
            resolve_config_dir(
                "windows",
                None,
                Some(Path::new("/c/Users/p/AppData/Roaming"))
            ),
            Some(PathBuf::from("/c/Users/p/AppData/Roaming/Time Fly"))
        );
        // Tests and CI: the override, whatever the system.
        assert_eq!(
            resolve_config_dir("macos", Some(Path::new("/tmp/t")), Some(home)),
            Some(PathBuf::from("/tmp/t"))
        );
        assert_eq!(resolve_config_dir("linux", None, None), None);
        assert_eq!(
            resolve_config_dir("linux", None, Some(Path::new("relative"))),
            None
        );
    }

    #[test]
    fn a_file_round_trips_and_a_missing_one_is_none() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::File(dir.path().join("nested").join(SETTINGS_FILE));
        assert!(store.load().unwrap().is_none());
        let mut s = Settings::default();
        s.set_control_scheme(ControlScheme::Minecraft);
        store.save(&s).unwrap();
        assert_eq!(store.load().unwrap(), Some(s));
        let SettingsStore::File(path) = &store else {
            unreachable!()
        };
        std::fs::write(path, "{oops").unwrap();
        assert!(matches!(store.load(), Err(SettingsError::Parse(_))));
    }

    #[test]
    fn a_play_launch_writes_the_defaults_once() {
        let first = startup_settings(Ok(None), None, true, false);
        assert_eq!(first.settings, Settings::default());
        assert!(first.save && first.problem.is_none());
        let again = startup_settings(Ok(Some(Settings::default())), None, true, false);
        assert!(!again.save);
        // Not from a bench or a tool.
        assert!(!startup_settings(Ok(None), None, false, false).save);
    }

    #[test]
    fn an_unreadable_file_is_left_alone() {
        let bad = Settings::parse("{oops").map_err(SettingsError::from);
        let start = startup_settings(bad.map(Some), Some(ControlScheme::Minecraft), true, true);
        assert_eq!(start.settings, Settings::default());
        assert!(!start.save, "the player's file is theirs to fix");
        assert!(start.problem.is_some());
        // Nor may a key press later in the session write over it.
        assert_eq!(start.writable(SettingsStore::File("s.json".into())), None);
        let good = startup_settings(Ok(None), None, true, false);
        let store = SettingsStore::File("s.json".into());
        assert_eq!(good.writable(store.clone()), Some(store));
    }

    #[test]
    fn the_web_remembers_the_flag_and_native_does_not() {
        let saved = Settings::default();
        let native = startup_settings(
            Ok(Some(saved.clone())),
            Some(ControlScheme::Minecraft),
            true,
            false,
        );
        assert!(!native.save);
        assert_eq!(native.settings.control_scheme(), Some(ControlScheme::Unity));
        let web = startup_settings(Ok(Some(saved)), Some(ControlScheme::Minecraft), true, true);
        assert!(web.save);
        assert_eq!(
            web.settings.control_scheme(),
            Some(ControlScheme::Minecraft)
        );
        // Already remembered: nothing to save.
        let again = startup_settings(
            Ok(Some(web.settings)),
            Some(ControlScheme::Minecraft),
            true,
            true,
        );
        assert!(!again.save);
    }

    #[test]
    fn hud_scale_round_trips_and_sanitizes() {
        assert!(!Settings::default().to_json().contains("hud_scale"));
        let parsed = Settings::parse(r#"{"hud_scale": 1.5}"#).unwrap();
        assert_eq!(parsed.chosen_hud_scale(), 1.5);
        assert!(parsed.to_json().contains("\"hud_scale\": 1.5"));
        let clamped = Settings::parse(r#"{"hud_scale": 9.0}"#).unwrap();
        assert_eq!(clamped.chosen_hud_scale(), MAX_HUD_SCALE);
        let invalid = Settings::parse(r#"{"hud_scale": -1.0}"#).unwrap();
        assert_eq!(invalid.chosen_hud_scale(), DEFAULT_HUD_SCALE);
    }
}
