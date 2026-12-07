//! System notifications (S6). What Ceibo Shot tells the person: a saved screenshot, a copied
//! one (both optional) and failures (always). `Settings::notifies` decides; this only shows.

use std::path::Path;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Mutex, Once, OnceLock, PoisonError};

use ceibo_shot_core::notice::Revealable;
use ceibo_shot_core::settings::Notice;
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

/// Saved-file notifications remembered for a click (S8, T10).
const REMEMBERED: usize = 16;

static NEXT_ID: OnceLock<AtomicI32> = OnceLock::new();

/// The next notification id: high and different per launch (see `notice::first_id`).
fn next_id() -> i32 {
    NEXT_ID
        .get_or_init(|| {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos() as u64);
            let seed = nanos ^ u64::from(std::process::id()).rotate_left(32);
            AtomicI32::new(ceibo_shot_core::notice::first_id(seed))
        })
        .fetch_add(1, Ordering::Relaxed)
}
static CLICKABLE: OnceLock<Mutex<Revealable>> = OnceLock::new();
static LISTEN: Once = Once::new();

fn clickable() -> &'static Mutex<Revealable> {
    CLICKABLE.get_or_init(|| Mutex::new(Revealable::new(REMEMBERED)))
}

/// Starts listening for clicks, once, before the first notification (the plugin only reports
/// the clicks of notifications shown after a handler exists). A click on the body of a
/// "saved" notification reveals its file; the handler runs on a background thread.
/// Reported by the plugin on macOS, Windows (only while the toast is on screen) and Linux
/// (as far as the notification server reports it).
fn listen(app: &AppHandle) {
    LISTEN.call_once(|| {
        let result = app.notification().on_action(|performed| {
            if !ceibo_shot_core::notice::is_tap(performed.action_id()) {
                return;
            }
            let Some(id) = performed.notification().map(|n| n.id()) else {
                return;
            };
            let path = clickable()
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .path(id);
            if let Some(path) = path {
                crate::output::reveal(&path);
            }
        });
        if let Err(e) = result {
            eprintln!("ceibo-shot: cannot listen to notification clicks: {e}");
        }
    });
}

/// Shows `body` when the settings ask for `notice`. A notification that cannot be shown is
/// logged, never an error for the capture.
pub fn show(app: &AppHandle, notice: Notice, body: &str) {
    send(app, notice, body, None);
}

/// The "saved" notification: a click on it shows `path` in the file manager.
pub fn saved(app: &AppHandle, body: &str, path: &Path) {
    send(app, Notice::Saved, body, Some(path));
}

fn send(app: &AppHandle, notice: Notice, body: &str, path: Option<&Path>) {
    let settings = crate::settings::current(app);
    if !settings.notifies(notice) {
        return;
    }
    listen(app);
    let id = next_id();
    if let Some(path) = path {
        clickable()
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remember(id, path);
    }
    if let Err(e) = app
        .notification()
        .builder()
        .id(id)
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
