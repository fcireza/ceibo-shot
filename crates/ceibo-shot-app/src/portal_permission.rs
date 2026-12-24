//! GNOME Wayland: the app grants itself the screenshot permission for its own app id, because
//! GNOME Shell shows the portal's dialog only for the focused app and a tray app never is.
//! The decisions are in [`ceibo_shot_core::portal_permission`].

use std::collections::HashMap;
use std::time::Duration;

use ashpd::zbus::{Connection, Error, OwnedVariant, Proxy};
use ceibo_shot_core::{portal_permission, requirements};

const STORE: &str = "org.freedesktop.impl.portal.PermissionStore";
const STORE_PATH: &str = "/org/freedesktop/impl/portal/PermissionStore";
/// Both the table and the entry xdg-desktop-portal reads for screenshots.
const SCREENSHOT: &str = "screenshot";

/// Stores `yes` for this process's app id before a silent screenshot, on GNOME only and only
/// when nothing is stored for it. A failure is logged; the capture goes on either way.
pub fn grant() {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok();
    if !(crate::capture::wayland() && requirements::is_gnome(desktop.as_deref())) {
        return;
    }
    let cgroup = match std::fs::read_to_string("/proc/self/cgroup") {
        Ok(cgroup) => cgroup,
        Err(e) => return eprintln!("ceibo-shot: cannot read the process's cgroup: {e}"),
    };
    let Some(app_id) = portal_permission::app_id(&cgroup) else {
        return;
    };
    let timeout = Duration::from_millis(requirements::PROBE_CALL_TIMEOUT_MS);
    match requirements::block_on_until(store(&app_id), timeout) {
        Some(Ok(())) => {}
        Some(Err(e)) => eprintln!("ceibo-shot: cannot store the screenshot permission: {e}"),
        None => eprintln!("ceibo-shot: the permission store did not answer"),
    }
}

async fn store(app_id: &str) -> Result<(), Error> {
    let connection = Connection::session().await?;
    let proxy = Proxy::new(&connection, STORE, STORE_PATH, STORE).await?;
    let lookup: Result<(HashMap<String, Vec<String>>, OwnedVariant), Error> =
        proxy.call("Lookup", &(SCREENSHOT, SCREENSHOT)).await;
    let allowed = match &lookup {
        Ok((entries, _)) => {
            let ids: Vec<&str> = entries.keys().map(String::as_str).collect();
            portal_permission::may_store(app_id, Ok(&ids))
        }
        Err(Error::MethodError(name, ..)) => {
            portal_permission::may_store(app_id, Err(name.as_str()))
        }
        Err(_) => false,
    };
    if !allowed {
        // An existing entry is left alone; any other lookup error is reported.
        return match lookup {
            Err(Error::MethodError(name, ..))
                if name.as_str() == portal_permission::STORE_NOT_FOUND =>
            {
                Ok(())
            }
            other => other.map(drop),
        };
    }
    proxy
        .call(
            "SetPermission",
            &(SCREENSHOT, true, SCREENSHOT, app_id, ["yes"].as_slice()),
        )
        .await
}
