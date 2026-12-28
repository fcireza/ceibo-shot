// Release builds on Windows have no console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capture;
mod frame;
#[cfg(target_os = "linux")]
mod gnome_extension;
#[cfg(target_os = "linux")]
mod linux_install;
mod notify;
mod output;
mod overlay;
mod permission;
#[cfg(target_os = "linux")]
mod picture;
#[cfg(target_os = "linux")]
mod portal_permission;
mod ready;
mod requirements;
mod settings;
mod shortcut;
#[cfg(target_os = "linux")]
mod sni;
mod sound;
mod spike;
mod tray;
mod updates;

use ceibo_shot_core::cli::{self, Action};
use ceibo_shot_core::monitor::Area;
use ceibo_shot_core::picture::PictureName;
use tauri::{AppHandle, Manager};
use xcap::image::RgbaImage;

/// The overlay painted frame `id` (it reports it after the image is on screen).
#[tauri::command]
fn overlay_painted(app: AppHandle, id: u64) {
    app.state::<spike::Painted>().notify(id);
}

/// The overlay page listens for frames (see [`ready`]).
#[tauri::command]
fn overlay_ready(app: AppHandle) {
    app.state::<ready::Gate>().open();
}

/// Esc or a finished capture: hide the overlay.
#[tauri::command]
fn overlay_close(app: AppHandle) {
    overlay::close(&app);
}

/// Opens the capture overlay on the monitor under the cursor.
fn open_capture(app: AppHandle) {
    open_capture_at(app, None, None);
}

/// Opens the capture overlay on its own thread (the capture takes tens of milliseconds).
/// `at` is the monitor the GNOME extension asked for, `picture` the one it took of it.
fn open_capture_at(app: AppHandle, at: Option<Area>, picture: Option<PictureName>) {
    std::thread::spawn(move || {
        // Read and deleted first: the capture may still be dropped (an open overlay).
        let picture = picture.and_then(|name| extension_picture(&name));
        if let Err(e) = overlay::open(&app, at, picture) {
            notify::failure(&app, &e);
        }
    });
}

/// The picture is only used in a Wayland session; it is deleted in any.
#[cfg(target_os = "linux")]
fn extension_picture(name: &PictureName) -> Option<RgbaImage> {
    picture::take(name).filter(|_| capture::wayland())
}

/// Only GNOME Shell takes pictures for the app.
#[cfg(not(target_os = "linux"))]
fn extension_picture(_name: &PictureName) -> Option<RgbaImage> {
    None
}

/// What a command line asks to capture: the monitor it names and its picture, if any.
type Request = (Option<Area>, Option<PictureName>);

/// `Some` when `action` asks for a capture.
fn requested_capture(action: &Action) -> Option<Request> {
    match action {
        Action::Capture => Some((None, None)),
        Action::CaptureAt(area, picture) => Some((Some(*area), picture.clone())),
        _ => None,
    }
}

fn main() {
    let action = cli::parse(std::env::args().skip(1));
    match &action {
        Action::Help => {
            println!("{}", cli::USAGE);
            return;
        }
        Action::Version => {
            println!("ceibo-shot {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Action::Unknown(arg) => {
            eprintln!("ceibo-shot: unknown argument `{arg}`\n{}", cli::USAGE);
            std::process::exit(2);
        }
        Action::TooMany => {
            eprintln!("ceibo-shot: give at most one option\n{}", cli::USAGE);
            std::process::exit(2);
        }
        Action::Run | Action::Capture | Action::CaptureAt(..) => {}
    }
    let capture_on_start = requested_capture(&action);
    let context = tauri::generate_context!();
    // The updater plugin needs a real public key in tauri.conf.json: without one it is not
    // registered (its setup fails on a bad section) and the app still starts, updates disabled.
    let updater_on = updates::configured(updates::config_section(context.config()));
    let builder = tauri::Builder::default()
        // Must be the first plugin: a second launch hands its arguments to the running
        // instance and exits 0 before anything else starts.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if let Some((at, picture)) = requested_capture(&cli::parse(argv.iter().skip(1))) {
                open_capture_at(app.clone(), at, picture);
            }
        }))
        .plugin(shortcut::plugin())
        .manage(shortcut::Status::default())
        .manage(frame::Frames::default())
        .manage(ready::Gate::default())
        .manage(capture::Capture::default())
        .manage(spike::Painted::default())
        .manage(output::Save::default())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        // Only the `open_at_login` setting enables it; no extra arguments on login.
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .register_uri_scheme_protocol(frame::SCHEME, |ctx, request| {
            frame::respond(&ctx.app_handle().state::<frame::Frames>(), &request)
        })
        .invoke_handler(tauri::generate_handler![
            overlay_painted,
            overlay_ready,
            overlay_close,
            output::frame_crop,
            output::output_copy,
            output::output_save,
            settings::get_settings,
            settings::set_settings,
            settings::choose_folder,
            settings::copy_text,
            settings::open_link,
            sound::play_sound,
            requirements::get_requirements,
            requirements::open_screen_recording_settings,
            settings::take_pending_pane,
            updates::get_update_info,
            updates::check_for_update,
            updates::install_update,
            updates::restart_app
        ])
        .setup(move |app| {
            let loaded = settings::init(app.handle());
            if let Err(e) = shortcut::register(app.handle(), &loaded) {
                eprintln!("ceibo-shot: shortcut unavailable: {e}");
            }
            updates::init(app.handle(), updater_on);
            #[cfg(target_os = "linux")]
            gnome_extension::enable_once(app.handle());
            tray::build(app.handle())?;
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            overlay::create(app.handle())?;
            if let Some(runs) = spike::requested_runs() {
                spike::start(app.handle().clone(), runs);
            }
            if let Some((at, picture)) = capture_on_start.clone() {
                open_capture_at(app.handle().clone(), at, picture);
            }
            // One background check per launch, when the setting is on.
            updates::startup_check(app.handle(), loaded.check_updates_on_start);
            Ok(())
        });
    let builder = if updater_on {
        builder.plugin(tauri_plugin_updater::Builder::new().build())
    } else {
        builder
    };
    let result = builder.build(context);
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
