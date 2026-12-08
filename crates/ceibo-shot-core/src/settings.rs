//! User settings: the shortcut, the save folder, the output format, the appearance, open at
//! login, showing the folder after saving and the notices.
//! Stored as JSON in the app config dir. A file that cannot be read is kept as `.bak` and the
//! defaults are used, so a bad edit never loses data and never blocks the start.

use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::shortcut::{self, Platform};
use crate::sound;

/// File name inside the app config dir.
pub const FILE_NAME: &str = "settings.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    #[default]
    Png,
    Jpg,
}

impl Format {
    /// File extension without the dot.
    pub fn extension(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Jpg => "jpg",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Global capture shortcut in the stored form (`Alt+Super+S`).
    pub shortcut: String,
    /// Where captures are saved; `None` means the default (Pictures/Ceibo Shot).
    pub save_folder: Option<PathBuf>,
    pub format: Format,
    pub appearance: Appearance,
    /// Start Ceibo Shot when the person logs in (default off). The login item itself is kept by
    /// the system; the app reconciles it with this value.
    #[serde(default)]
    pub open_at_login: bool,
    /// After saving, show the file in the file manager (default on for a new install; a file
    /// written before this option existed reads as off, the old behavior).
    #[serde(default)]
    pub reveal_after_save: bool,
    /// Notify when a screenshot is saved (default on for a new install; off in an old file).
    #[serde(default)]
    pub notify_saved: bool,
    /// Notify when a screenshot is copied to the clipboard (default off).
    #[serde(default)]
    pub notify_copied: bool,
    /// Play a system sound with the notifications (default off, also in an old file).
    #[serde(default)]
    pub sound_enabled: bool,
    /// The chosen system sound; `None` until one is chosen (the OS default is used then).
    #[serde(default)]
    pub sound_name: Option<String>,
    /// Look for a new version once each time the app starts (default on, also in a file that
    /// does not have the key). The only network use of the app; off means it never connects
    /// unless the person presses "Buscar actualizaciones".
    #[serde(default = "default_true")]
    pub check_updates_on_start: bool,
}

fn default_true() -> bool {
    true
}

/// What Ceibo Shot can tell the person with a system notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    Saved,
    Copied,
    /// A capture, copy or save that failed: never optional.
    Failure,
}

impl Settings {
    /// Whether `notice` is shown: failures always, the rest by their toggle.
    pub fn notifies(&self, notice: Notice) -> bool {
        match notice {
            Notice::Saved => self.notify_saved,
            Notice::Copied => self.notify_copied,
            Notice::Failure => true,
        }
    }

    /// The defaults for `platform` (S9 shortcut).
    pub fn defaults_for(platform: Platform) -> Settings {
        Settings {
            shortcut: platform.default_shortcut().to_string(),
            save_folder: None,
            format: Format::Png,
            appearance: Appearance::System,
            open_at_login: false,
            reveal_after_save: true,
            notify_saved: true,
            notify_copied: false,
            sound_enabled: false,
            sound_name: None,
            check_updates_on_start: true,
        }
    }

    /// Checks the sound name against the sounds the system has: an unknown name (or none, with
    /// the sound on) becomes the OS default; with the sound off an unknown name is dropped.
    pub fn with_sound_checked(mut self, platform: Platform, available: &[String]) -> Settings {
        let known = self
            .sound_name
            .as_deref()
            .filter(|n| available.iter().any(|a| a == n));
        self.sound_name = match (known, self.sound_enabled) {
            (Some(n), _) => Some(n.to_string()),
            (None, true) => sound::resolve(platform, None, available),
            (None, false) => None,
        };
        self
    }
}

impl Default for Settings {
    fn default() -> Settings {
        Settings::defaults_for(Platform::current())
    }
}

/// A field that failed validation, with the text shown next to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ValidationError {
    pub field: &'static str,
    pub message: String,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}

impl std::error::Error for ValidationError {}

impl Settings {
    /// Checks every field for `platform` and returns the settings with the shortcut normalized.
    /// Whether the folder exists is the app's concern (it can create it); here it only has to be
    /// a usable absolute path.
    pub fn validated(mut self, platform: Platform) -> Result<Settings, ValidationError> {
        self.shortcut =
            shortcut::normalize(&self.shortcut, platform).map_err(|e| ValidationError {
                field: "shortcut",
                message: e.to_string(),
            })?;
        if let Some(folder) = &self.save_folder {
            if folder.as_os_str().is_empty() {
                self.save_folder = None;
            } else if !folder.is_absolute() {
                return Err(ValidationError {
                    field: "save_folder",
                    message: "Usá una ruta completa, por ejemplo /Users/vos/Pictures.".into(),
                });
            }
        }
        Ok(self)
    }
}

/// The result of [`load`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    pub settings: Settings,
    /// Set when the file was unreadable, with where the original was kept (`None` if even the
    /// copy failed). The settings are then the defaults.
    pub recovered: Option<Recovery>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recovery {
    pub reason: String,
    pub backup: Option<PathBuf>,
}

/// Loads `path`. A missing file is the defaults. A corrupt or invalid file is renamed to
/// `<name>.bak` (replacing an older `.bak`) and the defaults are returned.
pub fn load(path: &Path, platform: Platform) -> Loaded {
    let defaults = Settings::defaults_for(platform);
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Loaded {
                settings: defaults,
                recovered: None,
            }
        }
        Err(e) => return recover(path, defaults, format!("no se pudo leer: {e}")),
    };
    let parsed = parse(&text, &defaults)
        .map_err(|e| e.to_string())
        .and_then(|s| s.validated(platform).map_err(|e| e.to_string()));
    match parsed {
        Ok(settings) => Loaded {
            settings,
            recovered: None,
        },
        Err(reason) => recover(path, defaults, reason),
    }
}

/// The keys added after the first release: a file that has any of them was written by a version
/// that knows them all.
const NEWER_KEYS: [&str; 7] = [
    "open_at_login",
    "reveal_after_save",
    "notify_saved",
    "notify_copied",
    "sound_enabled",
    "sound_name",
    "check_updates_on_start",
];

/// Reads `text`. A file with at least one of [`NEWER_KEYS`] reads each missing one as its
/// new-install value from `defaults` (a hand edit that dropped a key); a file with none is from
/// an older version and keeps the old behavior (the serde defaults: off / none; updates on).
fn parse(text: &str, defaults: &Settings) -> Result<Settings, serde_json::Error> {
    let mut value: serde_json::Value = serde_json::from_str(text)?;
    if let serde_json::Value::Object(map) = &mut value {
        if NEWER_KEYS.iter().any(|k| map.contains_key(*k)) {
            if let serde_json::Value::Object(wanted) = serde_json::to_value(defaults)? {
                for key in NEWER_KEYS {
                    if let Some(v) = wanted.get(key) {
                        map.entry(key).or_insert_with(|| v.clone());
                    }
                }
            }
        }
    }
    serde_json::from_value(value)
}

fn recover(path: &Path, defaults: Settings, reason: String) -> Loaded {
    let mut name = path.as_os_str().to_owned();
    name.push(".bak");
    let backup = PathBuf::from(name);
    let backup = std::fs::rename(path, &backup).ok().map(|_| backup);
    Loaded {
        settings: defaults,
        recovered: Some(Recovery { reason, backup }),
    }
}

/// Writes `settings` to `path` (creating the folder) through a temp file and a rename, so an
/// interrupted save never leaves half a file.
pub fn save(path: &Path, settings: &Settings) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(std::io::Error::other)?;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use Platform::{Linux, MacOs};

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ceibo-shot-settings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn defaults_follow_s9_and_s8() {
        let mac = Settings::defaults_for(MacOs);
        assert_eq!(mac.shortcut, "Alt+Super+S");
        assert_eq!(Settings::defaults_for(Linux).shortcut, "Ctrl+Alt+S");
        assert_eq!(mac.save_folder, None);
        assert_eq!(mac.format, Format::Png);
        assert_eq!(mac.appearance, Appearance::System);
        // S6: the new options.
        assert!(!mac.open_at_login);
        assert!(mac.reveal_after_save);
        assert!(mac.notify_saved);
        assert!(!mac.notify_copied);
        // Updates: look for one at startup.
        assert!(mac.check_updates_on_start);
        // Sound: off, no name chosen.
        assert!(!mac.sound_enabled);
        assert_eq!(mac.sound_name, None);
    }

    #[test]
    fn an_old_file_loads_with_the_sound_off_and_no_name() {
        let s: Settings = serde_json::from_str(r#"{"format":"jpg"}"#).unwrap();
        assert!(!s.sound_enabled);
        assert_eq!(s.sound_name, None);
        let s: Settings = serde_json::from_str(r#"{"sound_enabled":true}"#).unwrap();
        assert!(s.sound_enabled);
        assert_eq!(s.sound_name, None);
    }

    #[test]
    fn the_sound_name_is_checked_against_the_listed_sounds() {
        let list = vec!["Basso".to_string(), "Glass".to_string()];
        let mut s = Settings::defaults_for(MacOs);
        s.sound_enabled = true;
        s.sound_name = Some("Basso".into());
        assert_eq!(
            s.clone()
                .with_sound_checked(MacOs, &list)
                .sound_name
                .as_deref(),
            Some("Basso")
        );
        s.sound_name = Some("Gone".into());
        assert_eq!(
            s.clone()
                .with_sound_checked(MacOs, &list)
                .sound_name
                .as_deref(),
            Some("Glass")
        );
        // Switched on with no name: the OS default.
        s.sound_name = None;
        assert_eq!(
            s.clone()
                .with_sound_checked(MacOs, &list)
                .sound_name
                .as_deref(),
            Some("Glass")
        );
        // Switched off: nothing to choose, an unknown name is dropped, a known one is kept.
        s.sound_enabled = false;
        assert_eq!(s.clone().with_sound_checked(MacOs, &list).sound_name, None);
        s.sound_name = Some("Basso".into());
        assert_eq!(
            s.clone()
                .with_sound_checked(MacOs, &list)
                .sound_name
                .as_deref(),
            Some("Basso")
        );
        // No sounds on the system: no name.
        s.sound_enabled = true;
        assert_eq!(s.with_sound_checked(MacOs, &[]).sound_name, None);
    }

    #[test]
    fn a_file_from_before_the_new_options_still_loads() {
        let dir = scratch("old-file");
        let path = dir.join(FILE_NAME);
        std::fs::write(
            &path,
            r#"{"shortcut":"Ctrl+Shift+F9","save_folder":null,"format":"jpg","appearance":"dark"}"#,
        )
        .unwrap();
        let loaded = load(&path, Linux);
        assert_eq!(loaded.recovered, None);
        assert!(!dir.join("settings.json.bak").exists());
        let s = loaded.settings;
        assert_eq!(s.shortcut, "Ctrl+Shift+F9");
        assert_eq!(s.format, Format::Jpg);
        assert_eq!(s.appearance, Appearance::Dark);
        assert!(!s.open_at_login);
        // An existing install keeps its old behavior: no reveal, no "saved" notice.
        assert!(!s.reveal_after_save);
        assert!(!s.notify_saved);
        assert!(!s.notify_copied);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_brand_new_install_gets_the_chosen_defaults() {
        let dir = scratch("new-install");
        let loaded = load(&dir.join(FILE_NAME), Linux);
        assert_eq!(loaded.recovered, None);
        assert!(loaded.settings.reveal_after_save);
        assert!(loaded.settings.notify_saved);
        assert!(!loaded.settings.notify_copied);
        assert!(!loaded.settings.open_at_login);
        let d = Settings::default();
        assert!(d.reveal_after_save && d.notify_saved && !d.notify_copied && !d.open_at_login);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_non_boolean_option_is_recovered_like_any_bad_value() {
        let dir = scratch("bad-bool");
        let path = dir.join(FILE_NAME);
        std::fs::write(&path, r#"{"open_at_login":"yes"}"#).unwrap();
        let loaded = load(&path, Linux);
        assert_eq!(loaded.settings, Settings::defaults_for(Linux));
        assert!(loaded.recovered.is_some());
        assert!(dir.join("settings.json.bak").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn failures_are_always_noticed_the_rest_follows_the_toggles() {
        let mut s = Settings::defaults_for(Linux);
        assert!(s.notifies(Notice::Saved));
        assert!(!s.notifies(Notice::Copied));
        assert!(s.notifies(Notice::Failure));
        s.notify_saved = false;
        s.notify_copied = true;
        assert!(!s.notifies(Notice::Saved));
        assert!(s.notifies(Notice::Copied));
        assert!(s.notifies(Notice::Failure));
    }

    #[test]
    fn json_shape_is_stable() {
        let s = Settings {
            shortcut: "Ctrl+Alt+S".into(),
            save_folder: Some("/tmp/shots".into()),
            format: Format::Jpg,
            appearance: Appearance::Dark,
            open_at_login: true,
            reveal_after_save: false,
            notify_saved: false,
            notify_copied: true,
            sound_enabled: true,
            sound_name: Some("Glass".into()),
            check_updates_on_start: false,
        };
        let v: serde_json::Value = serde_json::to_value(&s).unwrap();
        assert_eq!(
            v,
            serde_json::json!({"shortcut":"Ctrl+Alt+S","save_folder":"/tmp/shots","format":"jpg","appearance":"dark","open_at_login":true,"reveal_after_save":false,"notify_saved":false,"notify_copied":true,"sound_enabled":true,"sound_name":"Glass","check_updates_on_start":false})
        );
        assert_eq!(serde_json::from_value::<Settings>(v).unwrap(), s);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let s: Settings = serde_json::from_str(r#"{"format":"jpg"}"#).unwrap();
        assert_eq!(s.format, Format::Jpg);
        assert_eq!(s.shortcut, Settings::default().shortcut);
    }

    #[test]
    fn validation_normalizes_and_rejects() {
        let mut s = Settings::defaults_for(Linux);
        s.shortcut = "alt+ctrl+s".into();
        assert_eq!(s.clone().validated(Linux).unwrap().shortcut, "Ctrl+Alt+S");

        s.shortcut = "Ctrl+Alt".into();
        let err = s.clone().validated(Linux).unwrap_err();
        assert_eq!(err.field, "shortcut");
        assert_eq!(
            err.message,
            "Agregá una tecla a los modificadores (por ejemplo S)."
        );

        let mut m = Settings::defaults_for(MacOs);
        m.shortcut = "Cmd+Shift+4".into();
        assert_eq!(
            m.validated(MacOs).unwrap_err().message,
            "macOS reserva ⇧⌘4 para las capturas de pantalla."
        );

        let mut f = Settings::defaults_for(Linux);
        f.save_folder = Some("relative/dir".into());
        let err = f.clone().validated(Linux).unwrap_err();
        assert_eq!(err.field, "save_folder");
        assert_eq!(
            err.message,
            "Usá una ruta completa, por ejemplo /Users/vos/Pictures."
        );
        f.save_folder = Some(PathBuf::new());
        assert_eq!(f.validated(Linux).unwrap().save_folder, None);
    }

    #[test]
    fn load_of_a_missing_file_is_the_defaults() {
        let dir = scratch("missing");
        let loaded = load(&dir.join(FILE_NAME), Linux);
        assert_eq!(loaded.settings, Settings::defaults_for(Linux));
        assert_eq!(loaded.recovered, None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn save_then_load_round_trips() {
        let dir = scratch("roundtrip");
        let path = dir.join("nested").join(FILE_NAME);
        let s = Settings {
            shortcut: "Ctrl+Shift+F9".into(),
            save_folder: Some(dir.clone()),
            format: Format::Jpg,
            appearance: Appearance::Light,
            open_at_login: true,
            reveal_after_save: false,
            notify_saved: false,
            notify_copied: true,
            sound_enabled: true,
            sound_name: Some("Glass".into()),
            check_updates_on_start: false,
        };
        save(&path, &s).unwrap();
        assert!(!dir.join("nested").join("settings.json.tmp").exists());
        let loaded = load(&path, Linux);
        assert_eq!(loaded.settings, s);
        assert_eq!(loaded.recovered, None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_corrupt_file_is_kept_as_bak_and_defaults_load() {
        let dir = scratch("corrupt");
        let path = dir.join(FILE_NAME);
        std::fs::write(&path, "{ not json").unwrap();
        let loaded = load(&path, Linux);
        assert_eq!(loaded.settings, Settings::defaults_for(Linux));
        let recovery = loaded.recovered.unwrap();
        assert_eq!(recovery.backup, Some(dir.join("settings.json.bak")));
        assert!(!path.exists());
        assert_eq!(
            std::fs::read_to_string(dir.join("settings.json.bak")).unwrap(),
            "{ not json"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_invalid_value_is_also_recovered() {
        let dir = scratch("invalid");
        let path = dir.join(FILE_NAME);
        std::fs::write(&path, r#"{"shortcut":"Ctrl","format":"png"}"#).unwrap();
        let loaded = load(&path, Linux);
        assert_eq!(loaded.settings, Settings::defaults_for(Linux));
        assert!(loaded.recovered.is_some());
        assert!(dir.join("settings.json.bak").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    fn load_text(name: &str, text: &str) -> Loaded {
        let dir = scratch(name);
        let path = dir.join(FILE_NAME);
        std::fs::write(&path, text).unwrap();
        let loaded = load(&path, Linux);
        let _ = std::fs::remove_dir_all(dir);
        loaded
    }

    #[test]
    fn a_file_with_some_newer_keys_reads_the_missing_ones_as_new_install_defaults() {
        // Only `notify_copied`: the rest of the newer keys take the new-install defaults.
        let loaded = load_text("only-copied", r#"{"format":"jpg","notify_copied":true}"#);
        assert_eq!(loaded.recovered, None);
        let s = loaded.settings;
        assert_eq!(s.format, Format::Jpg);
        assert!(s.notify_copied);
        assert!(s.reveal_after_save);
        assert!(s.notify_saved);
        assert!(!s.open_at_login);
        assert!(!s.sound_enabled);
        assert_eq!(s.sound_name, None);
        // An explicit off is kept.
        let s = load_text("explicit-off", r#"{"reveal_after_save":false}"#).settings;
        assert!(!s.reveal_after_save);
        assert!(s.notify_saved);
        // Each of the keys counts, `sound_name` and `open_at_login` included.
        for key in ["open_at_login", "sound_enabled"] {
            let s = load_text("each-key", &format!(r#"{{"{key}":false}}"#)).settings;
            assert!(s.reveal_after_save && s.notify_saved, "{key}");
        }
        let s = load_text("sound-name", r#"{"sound_name":null}"#).settings;
        assert!(s.reveal_after_save && s.notify_saved);
    }

    #[test]
    fn a_file_without_check_updates_on_start_reads_it_as_on() {
        // An old file, a file from the version before the option and a hand-edited one.
        for (name, text) in [
            ("upd-old", r#"{"format":"jpg"}"#),
            ("upd-empty", "{}"),
            (
                "upd-prev",
                r#"{"open_at_login":false,"reveal_after_save":false,"notify_saved":false,"notify_copied":false,"sound_enabled":false,"sound_name":null}"#,
            ),
        ] {
            let loaded = load_text(name, text);
            assert_eq!(loaded.recovered, None, "{text}");
            assert!(loaded.settings.check_updates_on_start, "{text}");
        }
        // An explicit off is kept, alone in the file or next to the other keys; this key alone
        // also marks a file written by a version that knows the newer keys.
        let s = load_text("upd-off", r#"{"check_updates_on_start":false}"#).settings;
        assert!(!s.check_updates_on_start);
        assert!(s.reveal_after_save && s.notify_saved);
        let s = load_text(
            "upd-on",
            r#"{"check_updates_on_start":true,"notify_saved":false}"#,
        )
        .settings;
        assert!(s.check_updates_on_start && !s.notify_saved);
    }

    #[test]
    fn a_non_boolean_check_updates_on_start_is_recovered() {
        let loaded = load_text("upd-bad", r#"{"check_updates_on_start":"yes"}"#);
        assert_eq!(loaded.settings, Settings::defaults_for(Linux));
        assert!(loaded.recovered.is_some());
    }

    #[test]
    fn a_file_with_none_of_the_newer_keys_keeps_the_old_behavior() {
        let s = load_text("none", r#"{"format":"jpg"}"#).settings;
        assert!(!s.reveal_after_save && !s.notify_saved && !s.notify_copied);
        assert!(!s.open_at_login && !s.sound_enabled);
        assert_eq!(s.sound_name, None);
        assert_eq!(s.format, Format::Jpg);
    }

    #[test]
    fn a_file_with_all_the_newer_keys_is_read_as_written() {
        let text = r#"{"open_at_login":true,"reveal_after_save":false,"notify_saved":false,"notify_copied":true,"sound_enabled":true,"sound_name":"Glass"}"#;
        let s = load_text("all", text).settings;
        assert!(s.open_at_login && s.notify_copied && s.sound_enabled);
        assert!(!s.reveal_after_save && !s.notify_saved);
        assert_eq!(s.sound_name.as_deref(), Some("Glass"));
    }

    #[test]
    fn bad_values_next_to_newer_keys_are_still_recovered() {
        for text in [
            r#"{"notify_copied":"yes"}"#,
            r#"{"notify_copied":true,"shortcut":"Ctrl"}"#,
            r#"{"notify_copied":true"#,
            r#"[true]"#,
        ] {
            let loaded = load_text("bad-partial", text);
            assert_eq!(loaded.settings, Settings::defaults_for(Linux), "{text}");
            assert!(loaded.recovered.is_some(), "{text}");
        }
    }

    #[test]
    fn what_is_saved_loads_back_whatever_the_values() {
        // load(save(x)) == x for the defaults and for every switch flipped.
        let dir = scratch("roundtrip-all");
        let path = dir.join(FILE_NAME);
        let base = Settings::defaults_for(Linux);
        let mut cases = vec![base.clone()];
        for i in 0..5 {
            let mut s = base.clone();
            match i {
                0 => s.open_at_login = !s.open_at_login,
                1 => s.reveal_after_save = !s.reveal_after_save,
                2 => s.notify_saved = !s.notify_saved,
                3 => s.notify_copied = !s.notify_copied,
                _ => s.sound_enabled = !s.sound_enabled,
            }
            cases.push(s);
        }
        for s in cases {
            save(&path, &s).unwrap();
            assert_eq!(load(&path, Linux).settings, s);
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
