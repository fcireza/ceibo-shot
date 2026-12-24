//! The tray (menu-bar) icon and its menu, design 04. Left click captures, right click opens
//! the menu: Capture area (with the shortcut), Open screenshots folder, Settings…, the version
//! line (with "Actualización disponible: vX.Y.Z" above it while a newer release is known) and Quit. The menu comes from the pure model in `ceibo_shot_core::tray`; macOS and
//! Windows render it with Tauri's tray, Linux with our own StatusNotifierItem ([`crate::sni`],
//! libayatana-appindicator never delivers left clicks). [`refresh`] rebuilds it when the
//! settings or the shortcut status change. The icon is the color mark on every system.

use ceibo_shot_core::shortcut::{self, Platform};
use ceibo_shot_core::tray::{self as model, MenuInput};
#[cfg(any(target_os = "macos", windows))]
use tauri::menu::{IsMenuItem, Menu, MenuItem, PredefinedMenuItem};
#[cfg(any(target_os = "macos", windows))]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::AppHandle;

#[cfg(any(target_os = "macos", windows))]
const TRAY_ID: &str = "main";

/// The color mark (@2x: macOS draws it at 18 pt, Windows scales it to the tray size).
/// The bytes are embedded, so a bad file fails the start instead of leaving no icon.
#[cfg(any(target_os = "macos", windows))]
pub fn icon() -> tauri::Result<tauri::image::Image<'static>> {
    tauri::image::Image::from_bytes(include_bytes!("../icons/tray-color@2x.png"))
}

/// Whether the current menu shows "Dar permiso de pantalla…" (macOS only; elsewhere it never does).
#[cfg(target_os = "macos")]
static GRANT_SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The item must show now: Screen Recording is missing (macOS only).
#[cfg(target_os = "macos")]
fn grant_item_wanted() -> bool {
    ceibo_shot_core::permission::show_grant_item(crate::permission::screen_recording_granted())
}

/// The menu rows for the current settings, shortcut status and permission.
pub(crate) fn entries(app: &AppHandle) -> Vec<model::Entry> {
    let settings = crate::settings::current(app);
    let failure = crate::shortcut::error(app);
    #[cfg(target_os = "macos")]
    let grant_missing = {
        let wanted = grant_item_wanted();
        GRANT_SHOWN.store(wanted, std::sync::atomic::Ordering::Relaxed);
        wanted
    };
    #[cfg(not(target_os = "macos"))]
    let grant_missing = false;
    let update = crate::updates::available_version(app);
    model::model(&MenuInput {
        platform: Platform::current(),
        shortcut: &settings.shortcut,
        shortcut_error: failure.as_deref(),
        grant_missing,
        version: env!("CARGO_PKG_VERSION"),
        update: update.as_deref(),
    })
}

/// "Ceibo Shot (⌥⌘S)", or just the name while the shortcut is not active.
pub(crate) fn tooltip(app: &AppHandle) -> String {
    if crate::shortcut::error(app).is_some() {
        return ceibo_shot_core::PRODUCT_NAME.to_string();
    }
    let settings = crate::settings::current(app);
    let shown = shortcut::display(&settings.shortcut, Platform::current());
    format!("{} ({shown})", ceibo_shot_core::PRODUCT_NAME)
}

/// What a menu row does. Shared by both tray implementations.
pub(crate) fn activate(app: &AppHandle, id: &str) {
    match id {
        #[cfg(target_os = "macos")]
        model::GRANT_SCREEN => {
            let app = app.clone();
            std::thread::spawn(move || {
                crate::permission::request_and_open_pane();
                let _ = refresh(&app);
            });
        }
        model::CAPTURE => {
            // Like the shortcut: a capture (a portal round trip on Wayland) must not
            // block the event loop.
            let app = app.clone();
            std::thread::spawn(move || {
                if let Err(e) = crate::overlay::open(&app, None, None) {
                    crate::notify::failure(&app, &e);
                }
                // The attempt may have changed the permission (macOS item).
                #[cfg(target_os = "macos")]
                let _ = refresh(&app);
            });
        }
        model::OPEN_FOLDER => {
            if let Err(e) = crate::settings::open_save_folder(app) {
                eprintln!("ceibo-shot: {e}");
            }
        }
        model::SETTINGS => {
            if let Err(e) = crate::settings::show(app) {
                eprintln!("ceibo-shot: no se pudo abrir Ajustes: {e}");
            }
        }
        model::UPDATE_AVAILABLE => {
            if let Err(e) = crate::settings::show_pane(app, Some("upd")) {
                eprintln!("ceibo-shot: no se pudo abrir Ajustes: {e}");
            }
        }
        model::QUIT => app.exit(0),
        _ => {}
    }
}

/// Creates the tray icon with its menu. Needs the settings state ([`crate::settings::init`]).
#[cfg(any(target_os = "macos", windows))]
pub fn build(app: &AppHandle) -> tauri::Result<()> {
    TrayIconBuilder::with_id(TRAY_ID)
        // The color icon, never a template image (design 04: "color always").
        .icon(icon()?)
        .tooltip(tooltip(app))
        .menu(&menu(app)?)
        // Left click captures; only the right click opens the menu.
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::open_capture(tray.app_handle().clone());
            }
            // Tauri has no "menu about to open" event; the pointer entering the icon is the
            // closest one, so the permission item is up to date before the click (macOS only).
            #[cfg(target_os = "macos")]
            if matches!(event, TrayIconEvent::Enter { .. })
                && grant_item_wanted() != GRANT_SHOWN.load(std::sync::atomic::Ordering::Relaxed)
            {
                let _ = refresh(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| activate(app, event.id().as_ref()))
        .build(app)?;
    Ok(())
}

/// Starts the StatusNotifierItem tray in the background (Linux).
#[cfg(target_os = "linux")]
pub fn build(app: &AppHandle) -> tauri::Result<()> {
    crate::sni::start(app);
    Ok(())
}

/// Rebuilds the menu from the current settings and shortcut status.
#[cfg(any(target_os = "macos", windows))]
pub fn refresh(app: &AppHandle) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_menu(Some(menu(app)?))?;
        tray.set_tooltip(Some(tooltip(app)))?;
    }
    Ok(())
}

/// Rebuilds the menu from the current settings and shortcut status.
#[cfg(target_os = "linux")]
pub fn refresh(app: &AppHandle) -> tauri::Result<()> {
    crate::sni::refresh(app);
    Ok(())
}

/// The Tauri menu for the shared model.
#[cfg(any(target_os = "macos", windows))]
fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let mut items: Vec<Box<dyn IsMenuItem<tauri::Wry>>> = Vec::new();
    for entry in entries(app) {
        match entry {
            model::Entry::Separator => items.push(Box::new(PredefinedMenuItem::separator(app)?)),
            model::Entry::Item(i) => {
                // An accelerator the toolkit cannot parse is dropped rather than failing the menu.
                let with = |accel: Option<&str>| {
                    MenuItem::with_id(app, i.id, i.label.as_str(), i.enabled, accel)
                };
                let built = with(i.accelerator.as_deref()).or_else(|_| with(None))?;
                items.push(Box::new(built));
            }
        }
    }
    let refs: Vec<&dyn IsMenuItem<tauri::Wry>> = items.iter().map(|b| b.as_ref()).collect();
    Menu::with_items(app, &refs)
}

#[cfg(test)]
mod tests {
    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn the_embedded_tray_icon_decodes_in_color() {
        let icon = super::icon().expect("tray icon decodes");
        assert!(icon.width() > 0 && icon.height() > 0);
        // The color mark has saturated pixels; the gray template would have none.
        let saturated = icon.rgba().as_chunks::<4>().0.iter().any(|p| {
            let (max, min) = (p[0].max(p[1]).max(p[2]), p[0].min(p[1]).min(p[2]));
            p[3] > 200 && max - min > 80
        });
        assert!(saturated, "the tray icon must be the color mark");
    }
}
