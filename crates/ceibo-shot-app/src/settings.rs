//! The Settings window (design 03) and the settings state: loaded at start from the app config
//! dir, changed through `get_settings` / `set_settings`, applied live (shortcut, tray, theme).

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ceibo_shot_core::settings::{self, Appearance, Settings, ValidationError};
use ceibo_shot_core::shortcut::{self, Platform};
use serde::Serialize;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const WINDOW_LABEL: &str = "settings";

/// The settings in use plus the one-time notice from loading them.
pub struct State {
    settings: Mutex<Settings>,
    notice: Mutex<Option<String>>,
}

/// What the Settings window needs to draw itself.
#[derive(Serialize)]
pub struct View {
    settings: Settings,
    /// "macos", "windows" or "linux".
    platform: &'static str,
    shortcut_display: String,
    default_shortcut: String,
    default_shortcut_display: String,
    /// Why the global shortcut is not active, if it is not.
    shortcut_error: Option<String>,
    /// The folder used while `save_folder` is empty.
    default_folder: Option<PathBuf>,
    version: &'static str,
    /// Shown once: the settings file was unreadable and the defaults were loaded.
    notice: Option<String>,
}

fn platform_name(p: Platform) -> &'static str {
    match p {
        Platform::MacOs => "macos",
        Platform::Windows => "windows",
        Platform::Linux => "linux",
    }
}

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|d| d.join(settings::FILE_NAME))
        .map_err(|e| format!("no config folder: {e}"))
}

/// Loads the settings and manages them as state. A bad file never stops the start: the
/// defaults load and the notice explains where the old file went.
pub fn init(app: &AppHandle) -> Settings {
    let platform = Platform::current();
    let (settings, notice) = match config_path(app) {
        Ok(path) => {
            let loaded = settings::load(&path, platform);
            let notice = loaded.recovered.map(|r| match r.backup {
                Some(b) => format!(
                    "The settings file could not be read ({}). Defaults were loaded; the old file is kept as {}.",
                    r.reason,
                    b.display()
                ),
                None => format!(
                    "The settings file could not be read ({}). Defaults were loaded.",
                    r.reason
                ),
            });
            (loaded.settings, notice)
        }
        Err(e) => (Settings::defaults_for(platform), Some(e)),
    };
    if let Some(n) = &notice {
        eprintln!("ceibo-shot: {n}");
    }
    app.manage(State {
        settings: Mutex::new(settings.clone()),
        notice: Mutex::new(notice),
    });
    apply_appearance(app, &settings);
    sync_output(app, &settings);
    settings
}

/// The settings in use.
pub fn current(app: &AppHandle) -> Settings {
    app.try_state::<State>()
        .and_then(|s| s.settings.lock().ok().map(|g| g.clone()))
        .unwrap_or_default()
}

/// Where captures are saved: the chosen folder, else Pictures/Ceibo Shot.
pub fn save_dir(app: &AppHandle, settings: &Settings) -> Option<PathBuf> {
    settings.save_folder.clone().or_else(|| default_folder(app))
}

fn default_folder(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .picture_dir()
        .ok()
        .map(|p| p.join(ceibo_shot_core::PRODUCT_NAME))
}

/// Hands the save folder and format to the output module (T8), which reads its own state.
fn sync_output(app: &AppHandle, settings: &Settings) {
    use ceibo_shot_core::output::{Format, SaveOptions};
    let Some(save) = app.try_state::<crate::output::Save>() else {
        return;
    };
    let options = save_dir(app, settings).map(|folder| SaveOptions {
        folder,
        format: match settings.format {
            settings::Format::Png => Format::Png,
            settings::Format::Jpg => Format::Jpg,
        },
    });
    if let Ok(mut guard) = save.0.lock() {
        *guard = options;
    };
}

fn apply_appearance(app: &AppHandle, settings: &Settings) {
    app.set_theme(match settings.appearance {
        Appearance::System => None,
        Appearance::Light => Some(tauri::Theme::Light),
        Appearance::Dark => Some(tauri::Theme::Dark),
    });
}

fn view(app: &AppHandle, settings: Settings, take_notice: bool) -> View {
    let platform = Platform::current();
    let default_shortcut = platform.default_shortcut().to_string();
    let notice = if take_notice {
        app.try_state::<State>()
            .and_then(|s| s.notice.lock().ok().and_then(|mut n| n.take()))
    } else {
        None
    };
    View {
        shortcut_display: shortcut::display(&settings.shortcut, platform),
        default_shortcut_display: shortcut::display(&default_shortcut, platform),
        default_shortcut,
        shortcut_error: crate::shortcut::error(app),
        default_folder: default_folder(app),
        version: env!("CARGO_PKG_VERSION"),
        platform: platform_name(platform),
        notice,
        settings,
    }
}

/// Shows the Settings window: the open one is focused, otherwise it is created.
pub fn show(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    let window =
        WebviewWindowBuilder::new(app, WINDOW_LABEL, WebviewUrl::App("settings.html".into()))
            .title("Ceibo Shot Settings")
            .inner_size(700.0, 760.0)
            .min_inner_size(560.0, 480.0)
            .center()
            .build()?;
    window.set_focus()
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> View {
    view(&app, current(&app), true)
}

/// The Close button: closes the Settings window.
#[tauri::command]
pub fn close_settings(app: AppHandle) {
    if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
        let _ = window.close();
    }
}

/// Validates and applies new settings. Nothing changes when a field is rejected: the error
/// names the field so the window can show it inline.
#[tauri::command]
pub fn set_settings(app: AppHandle, settings: Settings) -> Result<View, ValidationError> {
    let platform = Platform::current();
    let new = settings.validated(platform)?;
    if let Some(folder) = &new.save_folder {
        ensure_folder(folder)?;
    }
    let old = current(&app);

    // A shortcut that stays unavailable (taken by another app, refused by the compositor) must
    // not block saving the other fields: retry it quietly; the tray keeps showing why.
    if new.shortcut == old.shortcut && crate::shortcut::error(&app).is_some() {
        let _ = crate::shortcut::register(&app, &new);
    }
    // A changed shortcut is registered first: one that cannot be taken must not be saved.
    if new.shortcut != old.shortcut {
        if let Err(why) = crate::shortcut::register(&app, &new) {
            let _ = crate::shortcut::register(&app, &old);
            let _ = crate::tray::refresh(&app);
            return Err(ValidationError {
                field: "shortcut",
                message: format!("This shortcut cannot be used: {why}"),
            });
        }
    }
    let saved = config_path(&app)
        .map_err(std::io::Error::other)
        .and_then(|p| settings::save(&p, &new));
    if let Err(e) = saved {
        let _ = crate::shortcut::register(&app, &old);
        let _ = crate::tray::refresh(&app);
        return Err(ValidationError {
            field: "general",
            message: format!("The settings could not be saved: {e}"),
        });
    }
    if let Ok(mut guard) = app.state::<State>().settings.lock() {
        *guard = new.clone();
    }
    apply_appearance(&app, &new);
    sync_output(&app, &new);
    if let Err(e) = crate::tray::refresh(&app) {
        eprintln!("ceibo-shot: cannot refresh the tray menu: {e}");
    }
    Ok(view(&app, new, false))
}

fn ensure_folder(folder: &Path) -> Result<(), ValidationError> {
    let fail = |message: String| ValidationError {
        field: "save_folder",
        message,
    };
    std::fs::create_dir_all(folder)
        .map_err(|e| fail(format!("This folder cannot be used: {e}")))?;
    if !folder.is_dir() {
        return Err(fail("This path is not a folder.".into()));
    }
    Ok(())
}

/// Opens the save folder in the system file manager, creating it first.
pub fn open_save_folder(app: &AppHandle) -> Result<(), String> {
    let folder = save_dir(app, &current(app)).ok_or("no screenshots folder is known")?;
    std::fs::create_dir_all(&folder)
        .map_err(|e| format!("cannot create {}: {e}", folder.display()))?;
    #[cfg(target_os = "macos")]
    let opener = "open";
    #[cfg(windows)]
    let opener = "explorer";
    // Explorer reads a path with `/` separators as something else and opens Documents; rebuild
    // it with the native separator.
    #[cfg(windows)]
    let folder: PathBuf = folder.components().collect();
    #[cfg(all(not(target_os = "macos"), not(windows)))]
    let opener = "xdg-open";
    std::process::Command::new(opener)
        .arg(&folder)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("cannot open {}: {e}", folder.display()))
}
