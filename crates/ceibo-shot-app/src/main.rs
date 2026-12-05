// Release builds on Windows have no console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;

/// The menu-bar mark (a gray template image macOS tints) or the colored tray mark elsewhere.
/// The bytes are embedded, so a bad file fails the start instead of leaving no icon.
fn tray_icon() -> tauri::Result<tauri::image::Image<'static>> {
    #[cfg(target_os = "macos")]
    let bytes: &[u8] = include_bytes!("../icons/menubar-idle@2x.png");
    #[cfg(not(target_os = "macos"))]
    let bytes: &[u8] = include_bytes!("../icons/tray-idle@2x.png");
    tauri::image::Image::from_bytes(bytes)
}

fn main() {
    let result = tauri::Builder::default()
        .setup(|app| {
            let quit = MenuItem::with_id(app, "quit", "Quit Ceibo Shot", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&quit])?;
            let builder = TrayIconBuilder::with_id("main");
            // tauri 2.13 `icon_templated` (tray/mod.rs:272) replaces the deprecated `icon_as_template`.
            #[cfg(target_os = "macos")]
            let builder = builder.icon_templated(tray_icon()?);
            #[cfg(not(target_os = "macos"))]
            let builder = builder.icon(tray_icon()?);
            builder
                .tooltip(ceibo_shot_core::PRODUCT_NAME)
                .menu(&menu)
                .on_menu_event(|app, event| {
                    if event.id() == "quit" {
                        app.exit(0);
                    }
                })
                .build(app)?;
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            Ok(())
        })
        .build(tauri::generate_context!());
    match result {
        Ok(app) => app.run(|_, event| {
            // A tray app keeps running with no windows open.
            if let tauri::RunEvent::ExitRequested {
                api, code: None, ..
            } = event
            {
                api.prevent_exit();
            }
        }),
        Err(e) => {
            eprintln!("ceibo-shot: could not start: {e}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_embedded_tray_icon_decodes() {
        let icon = super::tray_icon().expect("tray icon decodes");
        assert!(icon.width() > 0 && icon.height() > 0);
    }
}
