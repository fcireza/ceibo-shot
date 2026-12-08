//! The Settings window (sidebar design 06) and the settings state: loaded at start from the app config
//! dir, changed through `get_settings` / `set_settings`, applied live (shortcut, tray, theme).

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ceibo_shot_core::settings::{self, Appearance, Settings, ValidationError};
use ceibo_shot_core::shortcut::{self, Platform};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;

pub const WINDOW_LABEL: &str = "settings";

/// The settings in use plus the one-time notice from loading them.
pub struct State {
    settings: Mutex<Settings>,
    notice: Mutex<Option<String>>,
    /// The section the window should open on, asked for before it could listen (see
    /// [`show_pane`]).
    pane: Mutex<Option<String>>,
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
    /// The system sounds (names, sorted); empty when the system has none.
    sounds: Vec<String>,
    /// The sound used when none is chosen: the OS default, else the first one.
    sound_default: Option<String>,
    /// Why the sound list is empty, shown in its place.
    no_sounds_message: String,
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
        .map_err(|e| format!("no hay carpeta de configuración: {e}"))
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
                    "No se pudo leer el archivo de ajustes ({}). Se cargaron los valores por defecto; el archivo anterior quedó como {}.",
                    r.reason,
                    b.display()
                ),
                None => format!(
                    "No se pudo leer el archivo de ajustes ({}). Se cargaron los valores por defecto.",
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
        pane: Mutex::new(None),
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

/// Whether the system has the login item for Ceibo Shot; `None` when it cannot tell.
fn autostart_enabled(app: &AppHandle) -> Option<bool> {
    app.autolaunch().is_enabled().ok()
}

/// Makes the login item match `want` (the system keeps it, so a change made outside the app is
/// also corrected). Nothing is touched when it already matches.
fn apply_autostart(app: &AppHandle, want: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    if manager.is_enabled().ok() == Some(want) {
        return Ok(());
    }
    if want {
        manager.enable()
    } else {
        manager.disable()
    }
    .map_err(|e| e.to_string())
}

fn view(app: &AppHandle, mut settings: Settings, take_notice: bool) -> View {
    // The login item lives in the system and can be removed there: show what is really set.
    if let Some(enabled) = autostart_enabled(app) {
        settings.open_at_login = enabled;
    }
    let platform = Platform::current();
    let default_shortcut = platform.default_shortcut().to_string();
    let notice = if take_notice {
        app.try_state::<State>()
            .and_then(|s| s.notice.lock().ok().and_then(|mut n| n.take()))
    } else {
        None
    };
    let sounds: Vec<String> = crate::sound::available()
        .into_iter()
        .map(|s| s.name)
        .collect();
    View {
        sound_default: ceibo_shot_core::sound::resolve(platform, None, &sounds),
        no_sounds_message: ceibo_shot_core::sound::no_sounds_message(platform),
        sounds,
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
    show_pane(app, None)
}

/// Like [`show`], on the section `pane` (an id of `settings-logic.js`, e.g. `upd`). The page
/// picks it up with `take_pending_pane`, at load and when told with the `select-pane` event.
pub fn show_pane(app: &AppHandle, pane: Option<&str>) -> tauri::Result<()> {
    if let (Some(pane), Some(state)) = (pane, app.try_state::<State>()) {
        if let Ok(mut slot) = state.pane.lock() {
            *slot = Some(pane.to_string());
        }
    }
    // The sound folders are read again each time Settings opens.
    crate::sound::refresh();
    if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
        window.unminimize()?;
        window.show()?;
        if pane.is_some() {
            let _ = app.emit_to(WINDOW_LABEL, "select-pane", ());
        }
        return window.set_focus();
    }
    let window =
        WebviewWindowBuilder::new(app, WINDOW_LABEL, WebviewUrl::App("settings.html".into()))
            .title("Ajustes de Ceibo Shot")
            .inner_size(820.0, 620.0)
            .min_inner_size(600.0, 460.0)
            .center()
            .build()?;
    window.set_focus()
}

/// The section a tray row asked the window to open on, once.
#[tauri::command]
pub fn take_pending_pane(app: AppHandle) -> Option<String> {
    app.try_state::<State>()
        .and_then(|s| s.pane.lock().ok().and_then(|mut p| p.take()))
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> View {
    view(&app, current(&app), true)
}

/// The "Cambiar…" button of "Guardar en": the system folder picker, over the Settings window,
/// starting at `start` (or the default folder). `None` when the person cancels.
#[tauri::command]
pub async fn choose_folder(
    app: AppHandle,
    start: Option<String>,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;

    let start = start
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .or_else(|| default_folder(&app).filter(|p| p.is_dir()));
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = app
            .dialog()
            .file()
            .set_title("Elegí la carpeta de las capturas");
        if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
            dialog = dialog.set_parent(&window);
        }
        if let Some(dir) = start {
            dialog = dialog.set_directory(dir);
        }
        dialog.blocking_pick_folder()
    })
    .await
    .map_err(|e| e.to_string())?;
    match picked {
        None => Ok(None),
        Some(path) => path
            .into_path()
            .map(|p| Some(p.display().to_string()))
            .map_err(|e| e.to_string()),
    }
}

/// A link of "Acerca de": opened in the default browser. The window sends an id from a closed
/// set (`ceibo_shot_core::about::Link`), never a URL.
/// An async command: it waits for the opener, so it must not run on the main thread.
#[tauri::command(async)]
pub fn open_link(id: String) -> Result<(), String> {
    let link = ceibo_shot_core::about::Link::from_id(&id).ok_or("enlace desconocido")?;
    #[cfg(target_os = "macos")]
    let opener = "open";
    #[cfg(windows)]
    let opener = "explorer";
    #[cfg(all(not(target_os = "macos"), not(windows)))]
    let opener = "xdg-open";
    let url = link.url();
    let mut child = std::process::Command::new(opener)
        .arg(url)
        .spawn()
        .map_err(|e| format!("no se pudo abrir {url}: {e}"))?;
    // The child is reaped on its own thread (no zombie); a short wait reports a failing exit.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait().map(|s| s.code()));
    });
    match rx.recv_timeout(std::time::Duration::from_secs(3)) {
        Ok(Ok(code)) => match ceibo_shot_core::about::opener_failure(opener, code, url) {
            Some(error) => Err(error),
            None => Ok(()),
        },
        Ok(Err(e)) => Err(format!("no se pudo abrir {url}: {e}")),
        // Still running: the opener is handing the page to the browser; not a failure.
        Err(_) => Ok(()),
    }
}

/// The "Copiar" button of a missing requirement: puts its commands on the clipboard.
#[tauri::command]
pub fn copy_text(app: AppHandle, text: String) -> Result<(), String> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    app.clipboard()
        .write_text(text)
        .map_err(|e| format!("no se pudo copiar al portapapeles: {e}"))
}

/// Validates and applies new settings. Nothing changes when a field is rejected: the error
/// names the field so the window can show it inline.
#[tauri::command]
pub fn set_settings(app: AppHandle, settings: Settings) -> Result<View, ValidationError> {
    let platform = Platform::current();
    let sound_names: Vec<String> = crate::sound::available()
        .into_iter()
        .map(|s| s.name)
        .collect();
    let new = settings
        .validated(platform)?
        .with_sound_checked(platform, &sound_names);
    if let Some(folder) = &new.save_folder {
        ensure_folder(folder)?;
    }
    let old = current(&app);
    let was_at_login = autostart_enabled(&app);

    // Puts back what was in use when a later step fails.
    let roll_back = |shortcut_changed: bool| {
        if shortcut_changed {
            let _ = crate::shortcut::register(&app, &old);
            let _ = crate::tray::refresh(&app);
        }
        if let Some(enabled) = was_at_login {
            let _ = apply_autostart(&app, enabled);
        }
    };

    // A shortcut that stays unavailable (taken by another app, refused by the compositor) must
    // not block saving the other fields: retry it quietly; the tray keeps showing why.
    if new.shortcut == old.shortcut && crate::shortcut::error(&app).is_some() {
        let _ = crate::shortcut::register(&app, &new);
    }
    // A changed shortcut is registered first: one that cannot be taken must not be saved.
    if new.shortcut != old.shortcut {
        if let Err(why) = crate::shortcut::register(&app, &new) {
            roll_back(true);
            return Err(ValidationError {
                field: "shortcut",
                message: format!("No se puede usar este atajo: {why}"),
            });
        }
    }
    if let Err(why) = apply_autostart(&app, new.open_at_login) {
        roll_back(new.shortcut != old.shortcut);
        return Err(ValidationError {
            field: "general",
            message: format!("No se pudo cambiar «Abrir al iniciar sesión»: {why}"),
        });
    }
    let saved = config_path(&app)
        .map_err(std::io::Error::other)
        .and_then(|p| settings::save(&p, &new));
    if let Err(e) = saved {
        roll_back(new.shortcut != old.shortcut);
        return Err(ValidationError {
            field: "general",
            message: format!("No se pudieron guardar los ajustes: {e}"),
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
        .map_err(|e| fail(format!("No se puede usar esta carpeta: {e}")))?;
    if !folder.is_dir() {
        return Err(fail("Esta ruta no es una carpeta.".into()));
    }
    Ok(())
}

/// Opens the save folder in the system file manager, creating it first.
pub fn open_save_folder(app: &AppHandle) -> Result<(), String> {
    let folder = save_dir(app, &current(app)).ok_or("no se conoce la carpeta de capturas")?;
    std::fs::create_dir_all(&folder)
        .map_err(|e| format!("no se pudo crear {}: {e}", folder.display()))?;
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
        .map_err(|e| format!("no se pudo abrir {}: {e}", folder.display()))
}
