//! Notification sounds. The sounds come from the system folders (see `ceibo_shot_core::sound`)
//! and the app plays the chosen file itself with the OS player (`afplay`, `paplay`/`pw-play`/
//! `canberra-gtk-play`, PowerShell's `SoundPlayer`). The notification plugin is not used for the
//! sound: on Windows a toast only takes a few built-in names, never a file, so one path for all
//! systems keeps the sound the same and avoids it playing twice.

use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::sync::Mutex;
use std::time::Duration;

use ceibo_shot_core::settings::Settings;
use ceibo_shot_core::shortcut::Platform;
use ceibo_shot_core::sound::{self, Outcome, PlayCommand, Sound};

/// How long "Probar" waits for the player before saying it did not answer.
const PLAY_WAIT: Duration = Duration::from_secs(3);

/// The sounds found on the last scan. The folders only change when the person installs a sound
/// theme, so they are read once per process and again each time Settings opens ([`refresh`]).
static CACHE: Mutex<Option<Vec<Sound>>> = Mutex::new(None);

fn scan() -> Vec<Sound> {
    let platform = Platform::current();
    sound::list(platform, &sound::folders(platform))
}

/// Reads the sound folders again (Settings opening).
pub fn refresh() {
    if let Ok(mut cache) = CACHE.lock() {
        *cache = Some(scan());
    }
}

/// The sounds the system has, sorted by name (empty when the folders are missing).
pub fn available() -> Vec<Sound> {
    match CACHE.lock() {
        Ok(mut cache) => cache.get_or_insert_with(scan).clone(),
        Err(_) => scan(),
    }
}

/// Starts one player and waits for it to end (always on a background thread).
fn attempt(player: &PlayCommand) -> Outcome {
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
        Ok(mut child) => match child.wait() {
            Ok(status) => Outcome::Exited(status.code()),
            Err(e) => Outcome::SpawnFailed(e.to_string()),
        },
        Err(e) => Outcome::SpawnFailed(e.to_string()),
    }
}

/// Plays `sound` on a background thread: each player in turn until one exits with code 0. The
/// receiver gets the final result; the thread keeps going (and reaps its children) even when
/// nobody listens any more.
fn start(sound: &Sound) -> mpsc::Receiver<Result<(), String>> {
    let (tx, rx) = mpsc::channel();
    let players = sound::play_commands(Platform::current(), &sound.path);
    std::thread::spawn(move || {
        let _ = tx.send(sound::run_players(&players, attempt));
    });
    rx
}

/// Plays the sound called `name` (one of [`available`]) and waits up to [`PLAY_WAIT`] for the
/// result: a player that fails, or none that answers in time, is an error.
pub fn play(name: &str) -> Result<(), String> {
    let find = |sounds: Vec<Sound>| sounds.into_iter().find(|s| s.name == name);
    // A name missing from the cache may come from a theme installed since: scan once more.
    let found = find(available())
        .or_else(|| {
            refresh();
            find(available())
        })
        .ok_or_else(|| format!("No se encontró el sonido «{name}» en el sistema."))?;
    match start(&found).recv_timeout(PLAY_WAIT) {
        Ok(result) => result,
        Err(_) => Err(format!(
            "No se pudo reproducir el sonido ({}).",
            sound::NO_RESPONSE_MESSAGE
        )),
    }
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
        // Nobody waits: the player ends (or fails) on its own thread and a failure is logged.
        let rx = start(found);
        std::thread::spawn(move || {
            if let Ok(Err(e)) = rx.recv() {
                eprintln!("ceibo-shot: {e}");
            }
        });
    }
}

/// The "Probar" button: plays the sound chosen in the window, saved or not.
/// An async command: it waits for the player, so it must not run on the main thread.
#[tauri::command(async)]
pub fn play_sound(name: String) -> Result<(), String> {
    play(&name)
}
