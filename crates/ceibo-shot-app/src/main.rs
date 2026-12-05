// Release builds on Windows have no console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capture;
mod frame;
mod output;
mod overlay;
mod permission;
mod settings;
mod shortcut;
mod spike;
mod tray;

use tauri::{AppHandle, Manager};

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
        .plugin(shortcut::plugin())
        .manage(shortcut::Status::default())
        .manage(frame::Frames::default())
        .manage(capture::Capture::default())
        .manage(spike::Painted::default())
        .manage(output::Save::default())
        .plugin(tauri_plugin_clipboard_manager::init())
        .register_uri_scheme_protocol(frame::SCHEME, |ctx, request| {
            frame::respond(&ctx.app_handle().state::<frame::Frames>(), &request)
        })
        .invoke_handler(tauri::generate_handler![
            overlay_painted,
            overlay_close,
            output::frame_crop,
            output::output_copy,
            output::output_save,
            settings::get_settings,
            settings::set_settings,
            settings::close_settings
        ])
        .setup(|app| {
            let loaded = settings::init(app.handle());
            if let Err(e) = shortcut::register(app.handle(), &loaded) {
                eprintln!("ceibo-shot: shortcut unavailable: {e}");
            }
            tray::build(app.handle())?;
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
