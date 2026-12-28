//! GNOME Wayland: enables the packaged GNOME Shell extension once, in the background at startup.
//! The decisions are in [`ceibo_shot_core::gnome_extension`].

use std::time::Duration;

use ashpd::zbus::{Connection, Error, Proxy};
use ceibo_shot_core::gnome_extension::{self, Step};
use ceibo_shot_core::requirements;
use tauri::{AppHandle, Manager};

const SHELL: &str = "org.gnome.Shell";
const SHELL_PATH: &str = "/org/gnome/Shell";
const EXTENSIONS: &str = "org.gnome.Shell.Extensions";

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
