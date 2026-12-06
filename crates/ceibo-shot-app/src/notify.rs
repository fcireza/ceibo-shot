//! System notifications (S6). What Ceibo Shot tells the person: a saved screenshot, a copied
//! one (both optional) and failures (always). `Settings::notifies` decides; this only shows.

use ceibo_shot_core::settings::Notice;
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

/// Shows `body` when the settings ask for `notice`. A notification that cannot be shown is
/// logged, never an error for the capture.
pub fn show(app: &AppHandle, notice: Notice, body: &str) {
    let settings = crate::settings::current(app);
    if !settings.notifies(notice) {
        return;
    }
    if let Err(e) = app
        .notification()
        .builder()
        .title(ceibo_shot_core::PRODUCT_NAME)
        .body(body)
        .show()
    {
        eprintln!("ceibo-shot: cannot show a notification: {e}");
        return;
    }
    crate::sound::after_notification(&settings);
}

/// A failure: logged and always shown, whatever the toggles say.
pub fn failure(app: &AppHandle, message: &str) {
    eprintln!("ceibo-shot: {message}");
    show(app, Notice::Failure, message);
}
