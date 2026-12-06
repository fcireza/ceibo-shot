//! Notification sounds. The sounds come from the system folders (see `ceibo_shot_core::sound`)
//! and the app plays the chosen file itself with the OS player (`afplay`, `paplay`/`pw-play`/
//! `canberra-gtk-play`, PowerShell's `SoundPlayer`). The notification plugin is not used for the
//! sound: on Windows a toast only takes a few built-in names, never a file, so one path for all
//! systems keeps the sound the same and avoids it playing twice.

use std::process::{Command, Stdio};

use ceibo_shot_core::settings::Settings;
use ceibo_shot_core::shortcut::Platform;
use ceibo_shot_core::sound::{self, Sound};
use tauri::AppHandle;

/// The sounds the system has, sorted by name (empty when the folders are missing).
pub fn available() -> Vec<Sound> {
    let platform = Platform::current();
    sound::list(platform, &sound::folders(platform))
}

/// Starts the player for `sound`; the process is reaped on its own thread. Errors name what is
/// missing so the Settings window can show them.
fn start(sound: &Sound) -> Result<(), String> {
    let platform = Platform::current();
    let mut last = String::new();
    for player in sound::play_commands(platform, &sound.path) {
        let mut command = Command::new(player.program);
        command
            .args(&player.args)
            .envs(player.env.iter().map(|(k, v)| (*k, v.as_str())))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // No console flash for PowerShell.
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        match command.spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                return Ok(());
            }
            Err(e) => last = format!("{}: {e}", player.program),
        }
    }
    Err(format!("No se pudo reproducir el sonido ({last})."))
}

/// Plays the sound called `name` (one of [`available`]).
pub fn play(name: &str) -> Result<(), String> {
    let sounds = available();
    let found = sounds
        .iter()
        .find(|s| s.name == name)
        .ok_or_else(|| format!("No se encontró el sonido «{name}» en el sistema."))?;
    start(found)
}

/// Plays the chosen sound after a notification, when the sound is on. A sound that cannot play
/// is logged, never an error for the capture.
pub fn after_notification(settings: &Settings) {
    if !settings.sound_enabled {
        return;
    }
    let platform = Platform::current();
    let sounds = available();
    let names: Vec<String> = sounds.iter().map(|s| s.name.clone()).collect();
    let Some(name) = sound::resolve(platform, settings.sound_name.as_deref(), &names) else {
        return;
    };
    if let Some(found) = sounds.iter().find(|s| s.name == name) {
        if let Err(e) = start(found) {
            eprintln!("ceibo-shot: {e}");
        }
    }
}

/// The "Probar" button: plays the sound chosen in the window, saved or not.
#[tauri::command]
pub fn play_sound(_app: AppHandle, name: String) -> Result<(), String> {
    play(&name)
}
