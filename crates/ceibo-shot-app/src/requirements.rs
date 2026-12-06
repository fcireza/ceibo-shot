//! The "Missing permissions / requirements" block of Settings (S5). This module probes the
//! system; `ceibo_shot_core::requirements` decides which rows to show from the results.
//!
//! The probes are cheap and need no `unsafe`:
//! - macOS: `CGPreflightScreenCaptureAccess` (no prompt), see [`crate::permission`].
//! - Linux Wayland: the D-Bus name `org.freedesktop.portal.Desktop` is owned or activatable.
//! - GNOME Wayland: `org.gnome.Shell.Extensions.GetExtensionInfo` for the extension's uuid
//!   reports state 1 (enabled).
//!
//! A probe that fails to run is "unknown" and raises no row.

use ceibo_shot_core::requirements::{self, Block, Probes, Session};
use ceibo_shot_core::shortcut::Platform;

#[cfg(target_os = "linux")]
fn session() -> Session {
    Session {
        wayland: crate::capture::wayland(),
        gnome: requirements::is_gnome(std::env::var("XDG_CURRENT_DESKTOP").ok().as_deref()),
    }
}

#[cfg(not(target_os = "linux"))]
fn session() -> Session {
    Session::default()
}

#[cfg(target_os = "linux")]
async fn probe(session: Session) -> Probes {
    Probes {
        screen_recording: None,
        portal: if session.wayland {
            linux::portal_present().await
        } else {
            None
        },
        gnome_extension: if session.wayland && session.gnome {
            linux::extension_enabled().await
        } else {
            None
        },
    }
}

#[cfg(target_os = "macos")]
async fn probe(_session: Session) -> Probes {
    Probes {
        screen_recording: crate::permission::screen_recording_granted(),
        ..Probes::default()
    }
}

/// Windows has nothing to grant or install.
#[cfg(windows)]
async fn probe(_session: Session) -> Probes {
    Probes::default()
}

#[cfg(target_os = "linux")]
mod linux {
    use std::collections::HashMap;

    use ashpd::zbus::fdo::DBusProxy;
    use ashpd::zbus::names::BusName;
    use ashpd::zbus::Connection;
    use ashpd::zbus::OwnedVariant;

    const PORTAL_NAME: &str = "org.freedesktop.portal.Desktop";

    /// Whether the portal's bus name has an owner or can be started on demand.
    pub async fn portal_present() -> Option<bool> {
        let connection = Connection::session().await.ok()?;
        let bus = DBusProxy::new(&connection).await.ok()?;
        let name = BusName::try_from(PORTAL_NAME).ok()?;
        if bus.name_has_owner(name).await.ok()? {
            return Some(true);
        }
        let activatable = bus.list_activatable_names().await.ok()?;
        Some(activatable.iter().any(|n| n.as_str() == PORTAL_NAME))
    }

    /// Whether GNOME Shell reports the Ceibo Shot extension as enabled. A Shell that does not
    /// know the uuid answers an empty dictionary: not installed (or installed after login).
    pub async fn extension_enabled() -> Option<bool> {
        let connection = Connection::session().await.ok()?;
        let reply = connection
            .call_method(
                Some("org.gnome.Shell"),
                "/org/gnome/Shell",
                Some("org.gnome.Shell.Extensions"),
                "GetExtensionInfo",
                &(ceibo_shot_core::requirements::GNOME_EXTENSION_UUID,),
            )
            .await
            .ok()?;
        let info: HashMap<String, OwnedVariant> = reply.body().deserialize().ok()?;
        let state = info.get("state").and_then(|v| f64::try_from(v).ok());
        Some(ceibo_shot_core::requirements::extension_enabled(state))
    }
}

/// The block to show now, or `None` when nothing is missing. Settings asks when it opens and
/// whenever its window regains focus.
#[tauri::command]
pub async fn get_requirements() -> Option<Block> {
    let session = session();
    let probes = probe(session).await;
    requirements::missing(Platform::current(), session, probes)
}

/// The row button of a missing macOS permission: opens the Screen Recording pane.
#[tauri::command]
pub fn open_screen_recording_settings() -> Result<(), String> {
    crate::permission::open_screen_recording_pane()
}
