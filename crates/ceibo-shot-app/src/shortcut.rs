//! The global capture shortcut (S9), registered with `tauri-plugin-global-shortcut`.
//! A shortcut that cannot be registered (taken by another app, a Wayland compositor that
//! refuses it) is recorded in [`Status`] and shown by the tray; it never panics.

use std::sync::Mutex;

use ceibo_shot_core::settings::Settings;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Shown instead of the shortcut on Wayland (the GlobalShortcuts portal is not used yet).
const WAYLAND_NOTE: &str = "Wayland no deja que las apps registren atajos globales: usá Capturar área en el menú de la bandeja o la extensión de GNOME de Ceibo Shot";

/// Why the shortcut is not active, or `None` when it is registered.
#[derive(Default)]
pub struct Status(Mutex<Option<String>>);

impl Status {
    fn set(&self, error: Option<String>) {
        if let Ok(mut guard) = self.0.lock() {
            *guard = error;
        }
    }
}

/// The plugin to pass to `tauri::Builder::plugin`. It has no handler of its own: each
/// registration brings its own.
pub fn plugin<R: Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri_plugin_global_shortcut::Builder::new().build()
}

/// The registration error, if the shortcut is not active.
pub fn error(app: &AppHandle) -> Option<String> {
    app.try_state::<Status>()
        .and_then(|s| s.0.lock().ok().and_then(|g| g.clone()))
}

/// Replaces the registered shortcut with `settings.shortcut`. On failure the previous
/// registration is gone and the reason is recorded for the tray; the caller decides how to
/// report it. Safe to call again whenever the settings change.
pub fn register(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let result = register_inner(app, &settings.shortcut);
    if let Some(status) = app.try_state::<Status>() {
        // On Wayland the registration "succeeds" but only fires while an X11 window has
        // focus: say so instead of advertising a shortcut that does not work.
        let note = result
            .clone()
            .err()
            .or_else(|| crate::capture::wayland().then(|| WAYLAND_NOTE.to_string()));
        status.set(note);
    }
    result
}

fn register_inner(app: &AppHandle, accelerator: &str) -> Result<(), String> {
    let shortcuts = app.global_shortcut();
    shortcuts
        .unregister_all()
        .map_err(|e| format!("no se pudo liberar el atajo anterior: {e}"))?;
    shortcuts
        .on_shortcut(accelerator, |app, _shortcut, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            // The capture takes tens of milliseconds: keep the shortcut thread free.
            crate::open_capture(app.clone());
        })
        .map_err(|e| e.to_string())
}
