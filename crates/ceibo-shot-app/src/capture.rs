//! Capture backends. The overlay asks a [`Capturer`] for "the frame of this monitor". xcap
//! covers macOS (CoreGraphics), Linux X11 (xcb) and Windows; Linux Wayland goes through the
//! xdg-desktop-portal Screenshot (T11), which captures the whole desktop at once.

use ceibo_shot_core::monitor::{Source, Target};
use xcap::image::RgbaImage;

/// Captures the pixels of one monitor.
pub trait Capturer: Send + Sync {
    /// The frame of the monitor described by `target`; `desktop` is every monitor of the
    /// window system (a whole-desktop capture is cropped with it). Errors are messages for
    /// people; a monitor that cannot be identified is an error, never another screen.
    fn capture(&self, target: Target, desktop: &[Target]) -> Result<RgbaImage, String>;
}

/// The app's capture backend, held in Tauri state.
pub struct Capture(pub Box<dyn Capturer>);

impl Default for Capture {
    fn default() -> Self {
        #[cfg(target_os = "linux")]
        if wayland() {
            return Self(Box::new(PortalCapturer));
        }
        Self(Box::new(XcapCapturer))
    }
}

/// True in a Linux Wayland session: no cursor position, no window placement and no global
/// shortcuts for apps; capture goes through the portal.
pub fn wayland() -> bool {
    cfg!(target_os = "linux")
        && ceibo_shot_core::desktop::is_wayland(
            std::env::var("XDG_SESSION_TYPE").ok().as_deref(),
            std::env::var("WAYLAND_DISPLAY").ok().as_deref(),
        )
}

pub struct XcapCapturer;

impl Capturer for XcapCapturer {
    fn capture(&self, target: Target, _desktop: &[Target]) -> Result<RgbaImage, String> {
        let monitors = xcap::Monitor::all()
            .map_err(|e| format!("no se pudieron listar los monitores: {e}"))?;
        // A backend error leaves that value unknown; it never matches a monitor.
        let sources: Vec<Source> = monitors.iter().map(source).collect();
        let index = pick(target, &sources, &monitors).ok_or(
            "no se pudo saber qué pantalla capturar: ningún monitor coincide con el que está bajo el cursor",
        )?;
        monitors[index]
            .capture_image()
            .map_err(|e| format!("no se pudo capturar la pantalla: {e}"))
    }
}

/// xcap on Linux divides the X11 geometry by one global scale (`Xft.dpi / 96`); undo it so
/// the source is in the physical pixels the window system reports.
#[cfg(target_os = "linux")]
fn source(m: &xcap::Monitor) -> Source {
    match (m.x(), m.y(), m.width(), m.height()) {
        (Ok(x), Ok(y), Ok(w), Ok(h)) => ceibo_shot_core::desktop::unscale(
            (x, y),
            (w, h),
            m.scale_factor().map(f64::from).unwrap_or(1.0),
        ),
        _ => Source::default(),
    }
}

/// X11 sources can be off by up to the scale after [`source`] undoes xcap's truncation.
#[cfg(target_os = "linux")]
fn pick(target: Target, sources: &[Source], monitors: &[xcap::Monitor]) -> Option<usize> {
    let scale = monitors
        .first()
        .and_then(|m| m.scale_factor().ok())
        .map_or(1.0, f64::from);
    ceibo_shot_core::desktop::choose_near(target, sources, scale)
}

#[cfg(not(target_os = "linux"))]
fn pick(target: Target, sources: &[Source], _monitors: &[xcap::Monitor]) -> Option<usize> {
    ceibo_shot_core::monitor::choose(target, sources)
}

#[cfg(not(target_os = "linux"))]
fn source(m: &xcap::Monitor) -> Source {
    Source {
        origin: m.x().ok().zip(m.y().ok()),
        size: m.width().ok().zip(m.height().ok()),
    }
}

/// Wayland: a silent portal screenshot of the whole desktop, cropped to `target`; if the portal
/// refuses it, one more taken with the desktop's own capture window.
/// Without a portal, xcap's own Wayland paths (GNOME Shell, wlroots) are tried instead.
#[cfg(target_os = "linux")]
pub struct PortalCapturer;

#[cfg(target_os = "linux")]
impl Capturer for PortalCapturer {
    fn capture(&self, target: Target, desktop: &[Target]) -> Result<RgbaImage, String> {
        use ceibo_shot_core::desktop::{
            interactive_crop, portal_crop, portal_layout, with_interactive_retry, PortalFailure,
        };

        // Outside the request's own time limit, before the silent request that needs it.
        crate::portal_permission::grant();
        let shot = with_interactive_retry(|interactive| {
            portal_screenshot(interactive).map(|image| (image, interactive))
        });
        let (image, interactive) = match shot {
            Ok(shot) => shot,
            Err(PortalFailure::Missing) => {
                return XcapCapturer.capture(target, desktop).map_err(|e| {
                    format!(
                        "{} La captura alternativa también falló: {e}",
                        PortalFailure::Missing.message()
                    )
                });
            }
            Err(failure) => return Err(failure.message()),
        };
        let crop = if interactive {
            interactive_crop
        } else {
            portal_crop
        };
        // The screenshot follows the compositor's layout, not tao's scaled rectangles.
        let layout = portal_layout(desktop);
        let target = desktop
            .iter()
            .position(|m| *m == target)
            .map_or(target, |i| layout[i]);
        let rect = crop(target, &layout, image.dimensions())?;
        Ok(image::imageops::crop_imm(&image, rect.x, rect.y, rect.width, rect.height).to_image())
    }
}

/// How long each portal request may take, a first-time permission dialog included.
#[cfg(target_os = "linux")]
const PORTAL_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// [`portal_request`] on a helper thread, bounded by [`PORTAL_TIMEOUT`]: a portal that never
/// answers must not hold the one-capture-at-a-time guard forever. A late answer is still read
/// and its file deleted by the helper; only the result is dropped.
#[cfg(target_os = "linux")]
fn portal_screenshot(
    interactive: bool,
) -> Result<RgbaImage, ceibo_shot_core::desktop::PortalFailure> {
    use ceibo_shot_core::desktop::PortalFailure;

    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(portal_request(interactive));
    });
    rx.recv_timeout(PORTAL_TIMEOUT)
        .unwrap_or(Err(PortalFailure::NoAnswer))
}

/// Asks the portal for a screenshot, reads it and deletes the file the portal wrote.
#[cfg(target_os = "linux")]
fn portal_request(interactive: bool) -> Result<RgbaImage, ceibo_shot_core::desktop::PortalFailure> {
    use ashpd::desktop::{screenshot::Screenshot, ResponseError};
    use ceibo_shot_core::desktop::{file_uri_path, portal_missing, PortalFailure};

    // Callers run on their own thread, never inside the async runtime.
    let reply = tauri::async_runtime::block_on(async {
        Screenshot::request()
            .interactive(interactive)
            .modal(false)
            .send()
            .await?
            .response()
    });
    let uri = match reply {
        Ok(shot) => shot.uri().as_str().to_string(),
        Err(ashpd::Error::Response(ResponseError::Cancelled)) => return Err(PortalFailure::Denied),
        Err(ashpd::Error::Response(ResponseError::Other)) => return Err(PortalFailure::Refused),
        Err(ashpd::Error::PortalNotFound(_)) => return Err(PortalFailure::Missing),
        // Not running, no backend, or a backend without Screenshot: a D-Bus error, not
        // PortalNotFound.
        Err(e) if portal_missing(&e.to_string()) => return Err(PortalFailure::Missing),
        Err(e) => return Err(PortalFailure::Other(e.to_string())),
    };
    let path = file_uri_path(&uri)
        .ok_or_else(|| PortalFailure::Other(format!("ubicación inesperada de la captura {uri}")))?;
    let decoded = image::open(&path);
    // The portal saved the file for us (often in Pictures): it is ours to remove.
    if let Err(e) = std::fs::remove_file(&path) {
        eprintln!("ceibo-shot: cannot remove the portal screenshot {path}: {e}");
    }
    decoded
        .map(|image| image.to_rgba8())
        .map_err(|e| PortalFailure::Other(format!("no se pudo leer la captura: {e}")))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use ashpd::zbus::{fdo, Error as ZbusError};
    use ceibo_shot_core::desktop::portal_missing;

    fn shown(e: fdo::Error) -> String {
        ashpd::Error::Zbus(ZbusError::FDO(Box::new(e))).to_string()
    }

    #[test]
    fn real_dbus_errors_of_a_missing_portal_count_as_missing() {
        for e in [
            fdo::Error::ServiceUnknown("no org.freedesktop.portal.Desktop".into()),
            fdo::Error::NameHasNoOwner("no owner".into()),
            fdo::Error::UnknownMethod("Screenshot".into()),
            fdo::Error::UnknownInterface("org.freedesktop.portal.Screenshot".into()),
            fdo::Error::NotSupported("no backend".into()),
        ] {
            let text = shown(e);
            assert!(portal_missing(&text), "{text}");
        }
        let denied = shown(fdo::Error::AccessDenied("no".into()));
        assert!(!portal_missing(&denied), "{denied}");
    }
}
