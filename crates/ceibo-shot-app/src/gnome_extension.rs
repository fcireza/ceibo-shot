//! GNOME Wayland: enables the packaged GNOME Shell extension once, in the background at startup,
//! and asks it for the picture of a capture started from the app.
//! The decisions are in [`ceibo_shot_core::gnome_extension`].

use std::time::Duration;

use ashpd::zbus::{Connection, Error, Proxy};
use ceibo_shot_core::gnome_extension::{self, Step};
use ceibo_shot_core::monitor::Area;
use ceibo_shot_core::picture::PictureName;
use ceibo_shot_core::{cli, requirements};
use tauri::{AppHandle, Manager};

const SHELL: &str = "org.gnome.Shell";
const SHELL_PATH: &str = "/org/gnome/Shell";
const EXTENSIONS: &str = "org.gnome.Shell.Extensions";

/// How long a capture waits for the extension's picture.
const ANSWER_LIMIT: Duration = Duration::from_secs(5);
/// How long a later answer is still awaited, only to delete its picture.
const LATE_LIMIT: Duration = Duration::from_secs(30);

type Answer = (Area, PictureName);

/// The monitor under the pointer and the picture the extension took of it, without a sound.
/// `None` outside GNOME Wayland, or (logged) without a usable answer: the portal is used then.
pub fn take_picture() -> Option<Answer> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok();
    if !(crate::capture::wayland() && requirements::is_gnome(desktop.as_deref())) {
        return None;
    }
    let answer = requirements::within(ANSWER_LIMIT, ask, |answer| {
        // Read and deleted: nobody is waiting for this picture any more.
        if let Some((_, name)) = answer {
            drop(crate::picture::take(&name));
        }
    });
    if answer.is_none() {
        eprintln!("ceibo-shot: no picture from the GNOME extension in time");
    }
    answer.flatten()
}

fn ask() -> Option<Answer> {
    let call = async {
        let connection = Connection::session().await?;
        let proxy = Proxy::new(
            &connection,
            SHELL,
            gnome_extension::OBJECT_PATH,
            gnome_extension::INTERFACE,
        )
        .await?;
        proxy
            .call::<_, _, (i32, i32, i32, i32, String)>(gnome_extension::TAKE_PICTURE, &())
            .await
    };
    match requirements::block_on_until(call, LATE_LIMIT) {
        Some(Ok((x, y, width, height, name))) => {
            let answer = cli::answered(x, y, width, height, &name);
            if answer.is_none() {
                eprintln!("ceibo-shot: unusable answer from the GNOME extension");
            }
            answer
        }
        Some(Err(e)) => {
            eprintln!("ceibo-shot: no picture from the GNOME extension: {e}");
            None
        }
        None => None,
    }
}

/// Does nothing outside GNOME Wayland or once it is remembered as done. A failure is logged and
/// the next start tries again.
pub fn enable_once(app: &AppHandle) {
    let marker = match app.path().app_config_dir() {
        Ok(dir) => dir.join(gnome_extension::MARKER_FILE),
        Err(e) => return eprintln!("ceibo-shot: no config folder: {e}"),
    };
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok();
    if !gnome_extension::pending(
        crate::capture::wayland(),
        requirements::is_gnome(desktop.as_deref()),
        marker.exists(),
    ) {
        return;
    }
    std::thread::spawn(move || {
        let timeout = Duration::from_millis(requirements::PROBE_CALL_TIMEOUT_MS);
        match requirements::block_on_until(enable(), timeout) {
            Some(Ok(true)) => {
                let written = marker
                    .parent()
                    .map_or(Ok(()), std::fs::create_dir_all)
                    .and_then(|()| std::fs::write(&marker, ""));
                if let Err(e) = written {
                    eprintln!("ceibo-shot: cannot remember that the extension was enabled: {e}");
                }
            }
            Some(Ok(false)) => {}
            Some(Err(e)) => eprintln!("ceibo-shot: cannot enable the GNOME extension: {e}"),
            None => eprintln!("ceibo-shot: GNOME Shell did not answer"),
        }
    });
}

/// `true` when the extension is now enabled, so it is not to be enabled again.
async fn enable() -> Result<bool, Error> {
    let connection = Connection::session().await?;
    let shell = Proxy::new(&connection, SHELL, SHELL_PATH, EXTENSIONS).await?;
    let user_extensions = shell.get_property::<bool>("UserExtensionsEnabled").await?;
    let Some(state) = crate::requirements::extension_state(&connection).await else {
        return Ok(false);
    };
    match gnome_extension::step(Some(user_extensions), state) {
        Step::Wait => Ok(false),
        Step::Remember => Ok(true),
        Step::Enable => {
            shell
                .call("EnableExtension", &(requirements::GNOME_EXTENSION_UUID,))
                .await
        }
    }
}
