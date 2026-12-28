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

use std::sync::atomic::{AtomicBool, Ordering};

use ceibo_shot_core::requirements::{self, Block, Probes, Session};
use ceibo_shot_core::shortcut::Platform;

/// The error of a refresh skipped because another one is still running.
pub const BUSY: &str = "busy";

/// True while a refresh runs: probes never stack.
static RUNNING: AtomicBool = AtomicBool::new(false);

/// Clears [`RUNNING`] when the refresh ends, however it ends.
struct Running;

impl Running {
    fn start() -> Option<Running> {
        (!RUNNING.swap(true, Ordering::SeqCst)).then_some(Running)
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.store(false, Ordering::SeqCst);
    }
}

#[cfg(target_os = "linux")]
fn session() -> Session {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok();
    Session {
        wayland: crate::capture::wayland(),
        gnome: requirements::is_gnome(desktop.as_deref()),
        kde: requirements::is_kde(desktop.as_deref()),
        distro: std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|text| requirements::distro_from_os_release(&text)),
    }
}

#[cfg(not(target_os = "linux"))]
fn session() -> Session {
    Session::default()
}

/// Runs both D-Bus probes at once, each bounded by `PROBE_TIMEOUT_MS` from outside and by
/// `PROBE_CALL_TIMEOUT_MS` inside its own thread; a probe that is too slow is unknown and raises
/// no row.
#[cfg(target_os = "linux")]
fn probe(session: Session) -> Probes {
    use std::time::{Duration, Instant};

    fn start<F>(wanted: bool, probe: F) -> Option<std::sync::mpsc::Receiver<Option<bool>>>
    where
        F: std::future::Future<Output = Option<bool>> + Send + 'static,
    {
        if !wanted {
            return None;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            // The call has its own deadline: one that never answers is dropped here and the
            // thread ends, instead of outliving the outer wait below.
            let timeout = Duration::from_millis(requirements::PROBE_CALL_TIMEOUT_MS);
            let _ = tx.send(requirements::block_on_until(probe, timeout).flatten());
        });
        Some(rx)
    }

    let deadline = Instant::now() + Duration::from_millis(requirements::PROBE_TIMEOUT_MS);
    let wait = |rx: Option<std::sync::mpsc::Receiver<Option<bool>>>| {
        rx.and_then(|rx| {
            let left = deadline.saturating_duration_since(Instant::now());
            requirements::bounded(rx.recv_timeout(left).ok())
        })
    };
    let portal = start(session.wayland, linux::portal_present());
    let extension = start(session.wayland && session.gnome, linux::extension_enabled());
    Probes {
        screen_recording: None,
        portal: wait(portal),
        gnome_extension: wait(extension),
        extension_packaged: std::path::Path::new(requirements::PACKAGED_EXTENSION_METADATA)
            .is_file(),
    }
}

#[cfg(target_os = "macos")]
fn probe(_session: Session) -> Probes {
    Probes {
        screen_recording: crate::permission::screen_recording_granted(),
        ..Probes::default()
    }
}

/// Windows has nothing to grant or install.
#[cfg(windows)]
fn probe(_session: Session) -> Probes {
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

    /// Whether GNOME Shell reports the Ceibo Shot extension as enabled.
    pub async fn extension_enabled() -> Option<bool> {
        let connection = Connection::session().await.ok()?;
        let state = extension_state(&connection).await?;
        Some(ceibo_shot_core::requirements::extension_enabled(state))
    }

    /// The extension's `GetExtensionInfo` state. A Shell that does not know the uuid answers an
    /// empty dictionary (inner `None`): not installed, or installed after login.
    pub async fn extension_state(connection: &Connection) -> Option<Option<f64>> {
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
        Some(info.get("state").and_then(|v| f64::try_from(v).ok()))
    }
}

#[cfg(target_os = "linux")]
pub use linux::extension_state;

/// The block to show now, or `None` when nothing is missing. Settings asks when it opens and
/// whenever its window regains focus. Probes are bounded in time; a refresh that finds another
/// one running is skipped with [`BUSY`] (Settings keeps what it shows).
#[tauri::command]
pub async fn get_requirements() -> Result<Option<Block>, String> {
    let running = Running::start().ok_or_else(|| BUSY.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        let _running = running;
        let session = session();
        let probes = probe(session);
        requirements::missing(Platform::current(), session, probes)
    })
    .await
    .map_err(|e| e.to_string())
}

/// The row button of a missing macOS permission: opens the Screen Recording pane.
#[tauri::command]
pub fn open_screen_recording_settings() -> Result<(), String> {
    crate::permission::open_screen_recording_pane()
}
