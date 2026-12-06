//! Notification sounds: which system sounds exist on each OS, which one is used when the saved
//! name is missing or unknown, and the text shown when there are none. Reading the folders is
//! the only I/O; playing is the app's job.

use std::path::{Path, PathBuf};

use crate::shortcut::Platform;

/// A system sound: the name shown in Settings and stored, and its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sound {
    pub name: String,
    pub path: PathBuf,
}

/// The folders with the system sounds, in the order they are read.
pub fn folders(platform: Platform) -> Vec<PathBuf> {
    match platform {
        Platform::MacOs => vec![PathBuf::from("/System/Library/Sounds")],
        Platform::Windows => vec![PathBuf::from(r"C:\Windows\Media")],
        // The freedesktop sound theme; distributions install it under /usr/share.
        Platform::Linux => vec![
            PathBuf::from("/usr/share/sounds/freedesktop/stereo"),
            PathBuf::from("/usr/local/share/sounds/freedesktop/stereo"),
        ],
    }
}

/// The file extensions (lowercase, no dot) of the sounds of `platform`.
pub fn extensions(platform: Platform) -> &'static [&'static str] {
    match platform {
        Platform::MacOs => &["aiff"],
        Platform::Windows => &["wav"],
        Platform::Linux => &["oga", "ogg", "wav"],
    }
}

/// The sound used when none (or an unknown one) is chosen.
pub fn default_name(platform: Platform) -> &'static str {
    match platform {
        Platform::MacOs => "Glass",
        Platform::Windows => "Windows Notify System Generic",
        Platform::Linux => "message",
    }
}

fn stem(platform: Platform, file_name: &str) -> Option<String> {
    let (stem, ext) = file_name.rsplit_once('.')?;
    let ext = ext.to_lowercase();
    (!stem.is_empty() && !stem.starts_with('.') && extensions(platform).contains(&ext.as_str()))
        .then(|| stem.to_string())
}

/// The sound names among `file_names`: the stems of the files with the extension of `platform`,
/// sorted and without repeats.
pub fn names(platform: Platform, file_names: &[String]) -> Vec<String> {
    let mut names: Vec<String> = file_names
        .iter()
        .filter_map(|f| stem(platform, f))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The sounds found in `folders`, sorted by name. A folder that cannot be read is skipped; when
/// two folders have the same name the earlier one wins.
pub fn list(platform: Platform, folders: &[PathBuf]) -> Vec<Sound> {
    let mut sounds: Vec<Sound> = Vec::new();
    for folder in folders {
        let Ok(entries) = std::fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path: &Path = &entry.path();
            let Some(name) = path
                .file_name()
                .and_then(|f| f.to_str())
                .and_then(|f| stem(platform, f))
            else {
                continue;
            };
            if path.is_file() && !sounds.iter().any(|s| s.name == name) {
                sounds.push(Sound {
                    name,
                    path: path.to_path_buf(),
                });
            }
        }
    }
    sounds.sort_by(|a, b| a.name.cmp(&b.name));
    sounds
}

/// The sound to use: `wanted` when it is one of `available`, else the default of the OS, else
/// the first one; `None` when there are no sounds.
pub fn resolve(platform: Platform, wanted: Option<&str>, available: &[String]) -> Option<String> {
    let has = |name: &str| available.iter().any(|a| a == name);
    match wanted {
        Some(w) if has(w) => Some(w.to_string()),
        _ if has(default_name(platform)) => Some(default_name(platform).to_string()),
        _ => available.first().cloned(),
    }
}

/// The environment variable that carries the sound path to PowerShell on Windows.
pub const SOUND_PATH_ENV: &str = "CEIBO_SHOT_SOUND";

/// A program that plays a sound file: tried in order until one starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayCommand {
    pub program: &'static str,
    pub args: Vec<String>,
    pub env: Vec<(&'static str, String)>,
}

/// The players to try for `path`, in order. The notification plugin cannot play these files
/// everywhere (Windows toasts only take a few built-in names), so the app plays the file itself.
/// The path is an argument, never part of a shell command line.
pub fn play_commands(platform: Platform, path: &Path) -> Vec<PlayCommand> {
    let file = path.display().to_string();
    match platform {
        Platform::MacOs => vec![PlayCommand {
            program: "afplay",
            args: vec![file],
            env: vec![],
        }],
        Platform::Linux => vec![
            PlayCommand {
                program: "paplay",
                args: vec![file.clone()],
                env: vec![],
            },
            PlayCommand {
                program: "pw-play",
                args: vec![file.clone()],
                env: vec![],
            },
            PlayCommand {
                program: "canberra-gtk-play",
                args: vec!["-f".into(), file],
                env: vec![],
            },
        ],
        // The path travels in the environment: no quoting can break out of the script.
        Platform::Windows => vec![PlayCommand {
            program: "powershell.exe",
            args: [
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                "(New-Object System.Media.SoundPlayer $env:CEIBO_SHOT_SOUND).PlaySync()",
            ]
            .map(String::from)
            .to_vec(),
            env: vec![(SOUND_PATH_ENV, file)],
        }],
    }
}

/// What the select says when the system has no sounds to offer.
pub fn no_sounds_message(platform: Platform) -> String {
    match platform {
        Platform::Linux => "No se encontraron sonidos del sistema. Instalá un tema de sonidos (por ejemplo sound-theme-freedesktop) y volvé a abrir Ajustes.".into(),
        _ => {
            let folder = folders(platform).first().map(|f| f.display().to_string()).unwrap_or_default();
            format!("No se encontraron sonidos del sistema en {folder}.")
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use Platform::{Linux, MacOs, Windows};

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn each_os_reads_its_own_folders_and_extensions() {
        assert_eq!(
            folders(MacOs),
            vec![PathBuf::from("/System/Library/Sounds")]
        );
        assert_eq!(extensions(MacOs), ["aiff"]);
        assert_eq!(folders(Windows), vec![PathBuf::from(r"C:\Windows\Media")]);
        assert_eq!(extensions(Windows), ["wav"]);
        assert!(folders(Linux).contains(&PathBuf::from("/usr/share/sounds/freedesktop/stereo")));
        assert_eq!(extensions(Linux), ["oga", "ogg", "wav"]);
    }

    #[test]
    fn names_are_the_file_stems_sorted_of_the_right_extension() {
        let files = strings(&[
            "Sosumi.aiff",
            "Basso.aiff",
            "readme.txt",
            "Ping.AIFF",
            ".hidden.aiff",
            "Basso.aiff",
        ]);
        assert_eq!(names(MacOs, &files), strings(&["Basso", "Ping", "Sosumi"]));
        let files = strings(&["message.oga", "bell.oga", "bell.wav", "x.png"]);
        assert_eq!(names(Linux, &files), strings(&["bell", "message"]));
        assert!(names(Windows, &strings(&["a.aiff"])).is_empty());
    }

    #[test]
    fn list_reads_the_folders_in_order_and_the_first_one_wins_a_name() {
        let base = std::env::temp_dir().join(format!("ceibo-shot-sound-{}", std::process::id()));
        let (a, b) = (base.join("a"), base.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(a.join("bell.oga"), b"").unwrap();
        std::fs::write(b.join("bell.oga"), b"").unwrap();
        std::fs::write(b.join("complete.oga"), b"").unwrap();
        std::fs::write(b.join("notes.txt"), b"").unwrap();
        let missing = base.join("missing");
        let sounds = list(Linux, &[missing, a.clone(), b.clone()]);
        assert_eq!(
            sounds,
            vec![
                Sound {
                    name: "bell".into(),
                    path: a.join("bell.oga")
                },
                Sound {
                    name: "complete".into(),
                    path: b.join("complete.oga")
                },
            ]
        );
        assert!(list(Linux, &[base.join("nope")]).is_empty());
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn a_known_name_is_kept_an_unknown_one_falls_back_to_the_os_default() {
        let macs = strings(&["Basso", "Glass", "Ping"]);
        assert_eq!(resolve(MacOs, Some("Ping"), &macs).as_deref(), Some("Ping"));
        assert_eq!(
            resolve(MacOs, Some("Nope"), &macs).as_deref(),
            Some("Glass")
        );
        assert_eq!(resolve(MacOs, None, &macs).as_deref(), Some("Glass"));
        assert_eq!(resolve(MacOs, Some(""), &macs).as_deref(), Some("Glass"));
        // Names are exact: no path tricks.
        assert_eq!(
            resolve(MacOs, Some("../Ping"), &macs).as_deref(),
            Some("Glass")
        );
        let linux = strings(&["bell", "message"]);
        assert_eq!(
            resolve(Linux, Some("x"), &linux).as_deref(),
            Some("message")
        );
        let win = strings(&["Windows Notify System Generic", "chimes"]);
        assert_eq!(
            resolve(Windows, None, &win).as_deref(),
            Some("Windows Notify System Generic")
        );
    }

    #[test]
    fn without_the_os_default_the_first_sound_is_used_and_without_sounds_none() {
        assert_eq!(
            resolve(Linux, Some("x"), &strings(&["bell", "complete"])).as_deref(),
            Some("bell")
        );
        assert_eq!(resolve(Linux, Some("bell"), &[]), None);
        assert_eq!(resolve(MacOs, None, &[]), None);
    }

    #[test]
    fn the_empty_list_is_explained_per_os() {
        assert_eq!(
            no_sounds_message(MacOs),
            "No se encontraron sonidos del sistema en /System/Library/Sounds."
        );
        assert_eq!(
            no_sounds_message(Windows),
            r"No se encontraron sonidos del sistema en C:\Windows\Media."
        );
        assert_eq!(
            no_sounds_message(Linux),
            "No se encontraron sonidos del sistema. Instalá un tema de sonidos (por ejemplo sound-theme-freedesktop) y volvé a abrir Ajustes."
        );
    }

    #[test]
    fn each_os_plays_the_file_with_its_own_player() {
        let mac = play_commands(MacOs, Path::new("/System/Library/Sounds/Glass.aiff"));
        assert_eq!(mac.len(), 1);
        assert_eq!(mac[0].program, "afplay");
        assert_eq!(mac[0].args, strings(&["/System/Library/Sounds/Glass.aiff"]));
        assert!(mac[0].env.is_empty());

        let linux = play_commands(
            Linux,
            Path::new("/usr/share/sounds/freedesktop/stereo/message.oga"),
        );
        let programs: Vec<&str> = linux.iter().map(|c| c.program).collect();
        assert_eq!(programs, ["paplay", "pw-play", "canberra-gtk-play"]);
        assert_eq!(
            linux[0].args,
            strings(&["/usr/share/sounds/freedesktop/stereo/message.oga"])
        );
        assert_eq!(
            linux[2].args,
            strings(&["-f", "/usr/share/sounds/freedesktop/stereo/message.oga"])
        );
    }

    #[test]
    fn windows_hands_the_path_through_the_environment_never_the_command_text() {
        let path = r"C:\Windows\Media\Windows Notify System Generic.wav";
        let win = play_commands(Windows, Path::new(path));
        assert_eq!(win.len(), 1);
        assert_eq!(win[0].program, "powershell.exe");
        assert!(win[0].args.iter().all(|a| !a.contains(path)));
        assert!(win[0].args.contains(&"-NoProfile".to_string()));
        assert_eq!(win[0].env, vec![(SOUND_PATH_ENV, path.to_string())]);
        assert!(win[0]
            .args
            .last()
            .unwrap()
            .contains("$env:CEIBO_SHOT_SOUND"));
    }
}
