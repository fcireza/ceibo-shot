//! User settings: the shortcut, the save folder, the output format and the appearance.
//! Stored as JSON in the app config dir. A file that cannot be read is kept as `.bak` and the
//! defaults are used, so a bad edit never loses data and never blocks the start.

use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::shortcut::{self, Platform};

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
}

impl Settings {
    /// The defaults for `platform` (S9 shortcut).
    pub fn defaults_for(platform: Platform) -> Settings {
        Settings {
            shortcut: platform.default_shortcut().to_string(),
            save_folder: None,
            format: Format::Png,
            appearance: Appearance::System,
        }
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
                    message: "Use a full path, for example /Users/you/Pictures.".into(),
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
        Err(e) => return recover(path, defaults, format!("cannot read: {e}")),
    };
    let parsed = serde_json::from_str::<Settings>(&text)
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
    }

    #[test]
    fn json_shape_is_stable() {
        let s = Settings {
            shortcut: "Ctrl+Alt+S".into(),
            save_folder: Some("/tmp/shots".into()),
            format: Format::Jpg,
            appearance: Appearance::Dark,
        };
        let v: serde_json::Value = serde_json::to_value(&s).unwrap();
        assert_eq!(
            v,
            serde_json::json!({"shortcut":"Ctrl+Alt+S","save_folder":"/tmp/shots","format":"jpg","appearance":"dark"})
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
        assert_eq!(err.message, "Add a key to the modifiers (for example S).");

        let mut m = Settings::defaults_for(MacOs);
        m.shortcut = "Cmd+Shift+4".into();
        assert_eq!(
            m.validated(MacOs).unwrap_err().message,
            "⇧⌘4 is reserved by macOS for screenshots."
        );

        let mut f = Settings::defaults_for(Linux);
        f.save_folder = Some("relative/dir".into());
        let err = f.clone().validated(Linux).unwrap_err();
        assert_eq!(err.field, "save_folder");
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
}
