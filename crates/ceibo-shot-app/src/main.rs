// Release builds on Windows have no console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capture;
mod frame;
mod overlay;
mod permission;
mod spike;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager};

/// The menu-bar mark (a gray template image macOS tints) or the colored tray mark elsewhere.
/// The bytes are embedded, so a bad file fails the start instead of leaving no icon.
fn tray_icon() -> tauri::Result<tauri::image::Image<'static>> {
    #[cfg(target_os = "macos")]
    let bytes: &[u8] = include_bytes!("../icons/menubar-idle@2x.png");
    #[cfg(not(target_os = "macos"))]
    let bytes: &[u8] = include_bytes!("../icons/tray-idle@2x.png");
    tauri::image::Image::from_bytes(bytes)
}

/// The overlay painted frame `id` (it reports it after the image is on screen).
#[tauri::command]
fn overlay_painted(app: AppHandle, id: u64) {
    app.state::<spike::Painted>().notify(id);
}

/// Esc or a finished capture: hide the overlay.
#[tauri::command]
fn overlay_close(app: AppHandle) {
    overlay::close(&app);
}

fn main() {
    let result = tauri::Builder::default()
        .manage(frame::Frames::default())
        .manage(capture::Capture::default())
        .manage(spike::Painted::default())
        .register_uri_scheme_protocol(frame::SCHEME, |ctx, request| {
            frame::respond(&ctx.app_handle().state::<frame::Frames>(), &request)
        })
        .invoke_handler(tauri::generate_handler![overlay_painted, overlay_close])
        .setup(|app| {
            let quit = MenuItem::with_id(app, "quit", "Quit Ceibo Shot", true, None::<&str>)?;
            // Until the global shortcut lands (T9), the tray starts a capture.
            let capture = MenuItem::with_id(app, "capture", "Capture screen", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&capture, &quit])?;
            let builder = TrayIconBuilder::with_id("main");
            // tauri 2.13 `icon_templated` (tray/mod.rs:272) replaces the deprecated `icon_as_template`.
            #[cfg(target_os = "macos")]
            let builder = builder.icon_templated(tray_icon()?);
            #[cfg(not(target_os = "macos"))]
            let builder = builder.icon(tray_icon()?);
            builder
                .tooltip(ceibo_shot_core::PRODUCT_NAME)
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "quit" => app.exit(0),
                    "capture" => {
                        if let Err(e) = overlay::open(app) {
                            eprintln!("ceibo-shot: {e}");
                        }
                    }
                    _ => {}
                })
                .build(app)?;
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            overlay::create(app.handle())?;
            if let Some(runs) = spike::requested_runs() {
                spike::start(app.handle().clone(), runs);
            }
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
