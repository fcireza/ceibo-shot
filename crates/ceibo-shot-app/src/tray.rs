//! The tray (menu-bar) icon and its menu, design 04: Capture area (with the shortcut),
//! Open screenshots folder, Settings…, the version line and Quit. The menu is rebuilt by
//! [`refresh`] when the settings or the shortcut status change.

use ceibo_shot_core::shortcut::{self, Platform};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::AppHandle;

const TRAY_ID: &str = "main";

/// The menu-bar mark (a gray template image macOS tints) or the colored tray mark elsewhere.
/// The bytes are embedded, so a bad file fails the start instead of leaving no icon.
pub fn icon() -> tauri::Result<tauri::image::Image<'static>> {
    #[cfg(target_os = "macos")]
    let bytes: &[u8] = include_bytes!("../icons/menubar-idle@2x.png");
    #[cfg(not(target_os = "macos"))]
    let bytes: &[u8] = include_bytes!("../icons/tray-idle@2x.png");
    tauri::image::Image::from_bytes(bytes)
}

/// Creates the tray icon with its menu. Needs the settings state ([`crate::settings::init`]).
pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let builder = TrayIconBuilder::with_id(TRAY_ID);
    // tauri 2.13 `icon_templated` replaces the deprecated `icon_as_template`.
    #[cfg(target_os = "macos")]
    let builder = builder.icon_templated(icon()?);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.icon(icon()?);
    builder
        .tooltip(tooltip(app))
        .menu(&menu(app)?)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "capture" => {
                // Like the shortcut: a capture (a portal round trip on Wayland) must not
                // block the event loop.
                let app = app.clone();
                std::thread::spawn(move || {
                    if let Err(e) = crate::overlay::open(&app) {
                        eprintln!("ceibo-shot: {e}");
                    }
                });
            }
            "open_folder" => {
                if let Err(e) = crate::settings::open_save_folder(app) {
                    eprintln!("ceibo-shot: {e}");
                }
            }
            "settings" => {
                if let Err(e) = crate::settings::show(app) {
                    eprintln!("ceibo-shot: cannot open Settings: {e}");
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

/// "Ceibo Shot (⌥⌘S)", or just the name while the shortcut is not active.
fn tooltip(app: &AppHandle) -> String {
    if crate::shortcut::error(app).is_some() {
        return ceibo_shot_core::PRODUCT_NAME.to_string();
    }
    let settings = crate::settings::current(app);
    let shown = shortcut::display(&settings.shortcut, Platform::current());
    format!("{} ({shown})", ceibo_shot_core::PRODUCT_NAME)
}

/// Rebuilds the menu from the current settings and shortcut status.
pub fn refresh(app: &AppHandle) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_menu(Some(menu(app)?))?;
        tray.set_tooltip(Some(tooltip(app)))?;
    }
    Ok(())
}

fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let settings = crate::settings::current(app);
    let failure = crate::shortcut::error(app);

    // The shortcut is shown next to the item only while it is registered. A menu accelerator
    // that the toolkit cannot parse is dropped rather than failing the whole menu.
    let accelerator = if failure.is_none() {
        Some(settings.shortcut.as_str())
    } else {
        None
    };
    let capture = MenuItem::with_id(app, "capture", "Capture area", true, accelerator)
        .or_else(|_| MenuItem::with_id(app, "capture", "Capture area", true, None::<&str>))?;
    let open_folder = MenuItem::with_id(
        app,
        "open_folder",
        "Open screenshots folder",
        true,
        None::<&str>,
    )?;
    let settings_item = MenuItem::with_id(
        app,
        "settings",
        "Settings…",
        true,
        Some(if cfg!(target_os = "macos") {
            "Cmd+,"
        } else {
            "Ctrl+,"
        }),
    )
    .or_else(|_| MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>))?;
    let about = MenuItem::with_id(
        app,
        "about",
        format!(
            "{} {}",
            ceibo_shot_core::PRODUCT_NAME,
            env!("CARGO_PKG_VERSION")
        ),
        false,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(
        app,
        "quit",
        format!("Quit {}", ceibo_shot_core::PRODUCT_NAME),
        true,
        Some(if cfg!(target_os = "macos") {
            "Cmd+Q"
        } else {
            "Ctrl+Q"
        }),
    )
    .or_else(|_| MenuItem::with_id(app, "quit", "Quit", true, None::<&str>))?;

    let separator = PredefinedMenuItem::separator(app)?;
    let separator2 = PredefinedMenuItem::separator(app)?;
    let mut items: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = vec![&capture];
    let unavailable;
    if let Some(why) = &failure {
        unavailable = MenuItem::with_id(
            app,
            "shortcut_unavailable",
            format!("Shortcut unavailable: {why}"),
            false,
            None::<&str>,
        )?;
        items.push(&unavailable);
    }
    items.extend([
        &separator as &dyn tauri::menu::IsMenuItem<tauri::Wry>,
        &open_folder,
        &settings_item,
        &separator2,
        &about,
        &quit,
    ]);
    Menu::with_items(app, &items)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_embedded_tray_icon_decodes() {
        let icon = super::icon().expect("tray icon decodes");
        assert!(icon.width() > 0 && icon.height() > 0);
    }
}
