//! Linux desktop logic that needs no OS calls: which session the app runs in, the monitor
//! geometry xcap reports on X11, the crop of a whole-desktop portal screenshot (Wayland),
//! the `file://` URI the portal answers with, and the messages for a failed portal request.

use crate::monitor::{Source, Target};

/// True when the app runs in a Wayland session (`XDG_SESSION_TYPE=wayland`, or a
/// `WAYLAND_DISPLAY` is set). Anything else is treated as X11.
pub fn is_wayland(session_type: Option<&str>, wayland_display: Option<&str>) -> bool {
    session_type.is_some_and(|t| t.eq_ignore_ascii_case("wayland"))
        || wayland_display.is_some_and(|d| !d.is_empty())
}

/// A capture source from xcap's X11 monitor geometry, which xcap divides by one global scale
/// (`Xft.dpi / 96`) and truncates. Multiplying back gives the physical pixels the window
/// system reports. A non-positive or non-finite scale counts as 1.
pub fn unscale(origin: (i32, i32), size: (u32, u32), scale: f64) -> Source {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let i = |v: i32| (f64::from(v) * scale).round() as i32;
    let u = |v: u32| (f64::from(v) * scale).round() as u32;
    Source {
        origin: Some((i(origin.0), i(origin.1))),
        size: Some((u(size.0), u(size.1))),
    }
}

/// [`crate::monitor::choose`] for xcap's X11 sources, whose unscaled geometry can be off by
/// up to the scale (xcap truncates after dividing). An exact choice wins; otherwise the one
/// source whose origin and size are within `scale` pixels (rounded up) of the target.
pub fn choose_near(target: Target, sources: &[Source], scale: f64) -> Option<usize> {
    if let Some(i) = crate::monitor::choose(target, sources) {
        return Some(i);
    }
    let slack = if scale.is_finite() && scale > 0.0 {
        i64::from(scale.ceil() as i32)
    } else {
        1
    };
    let close = |a: i64, b: i64| (a - b).abs() <= slack;
    let mut near = sources.iter().enumerate().filter(|(_, s)| {
        matches!((s.origin, s.size), (Some((x, y)), Some((w, h)))
            if close(x.into(), target.x.into())
                && close(y.into(), target.y.into())
                && close(w.into(), target.width.into())
                && close(h.into(), target.height.into()))
    });
    match (near.next(), near.next()) {
        (Some((i, _)), None) => Some(i),
        _ => None,
    }
}

/// A rectangle in image pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Where `target` sits in a screenshot of the whole desktop made of `monitors` (the portal
/// captures every screen at once). The desktop bounds map onto the image, so a scaled image
/// still lines up. A target outside the desktop or a rectangle outside the image is an error,
/// never a silently clamped crop of the wrong area.
pub fn portal_crop(target: Target, monitors: &[Target], image: (u32, u32)) -> Result<Rect, String> {
    const UNPLACEABLE: &str = "no se encontró la pantalla en la captura del escritorio";
    let (image_w, image_h) = image;
    if monitors.is_empty()
        || image_w == 0
        || image_h == 0
        || target.width == 0
        || target.height == 0
    {
        return Err(UNPLACEABLE.to_string());
    }
    let left = monitors.iter().map(|m| i64::from(m.x)).min().unwrap_or(0);
    let top = monitors.iter().map(|m| i64::from(m.y)).min().unwrap_or(0);
    let right = monitors
        .iter()
        .map(|m| i64::from(m.x) + i64::from(m.width))
        .max()
        .unwrap_or(0);
    let bottom = monitors
        .iter()
        .map(|m| i64::from(m.y) + i64::from(m.height))
        .max()
        .unwrap_or(0);
    // Only a whole monitor of this desktop is cropped, never an arbitrary rectangle.
    let same = |m: &&Target| {
        (m.x, m.y, m.width, m.height) == (target.x, target.y, target.width, target.height)
    };
    if !monitors.iter().any(|m| same(&m)) {
        return Err(UNPLACEABLE.to_string());
    }
    let (tx, ty) = (i64::from(target.x), i64::from(target.y));
    let (tr, tb) = (tx + i64::from(target.width), ty + i64::from(target.height));
    if right <= left || bottom <= top || tx < left || ty < top || tr > right || tb > bottom {
        return Err(UNPLACEABLE.to_string());
    }
    let fx = f64::from(image_w) / (right - left) as f64;
    let fy = f64::from(image_h) / (bottom - top) as f64;
    // Both axes scale alike; anything else is not a picture of this desktop.
    if (fx - fy).abs() > 0.02 * fx.max(fy) {
        return Err(UNPLACEABLE.to_string());
    }
    let x0 = ((tx - left) as f64 * fx).round() as u32;
    let y0 = ((ty - top) as f64 * fy).round() as u32;
    let x1 = ((tr - left) as f64 * fx).round() as u32;
    let y1 = ((tb - top) as f64 * fy).round() as u32;
    if x1 > image_w || y1 > image_h || x1 <= x0 || y1 <= y0 {
        return Err(UNPLACEABLE.to_string());
    }
    Ok(Rect {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    })
}

/// Where `target` sits in a screenshot taken with the desktop's own capture window, where the
/// person may pick the whole desktop (see [`portal_crop`]) or one screen, which is used whole.
/// An area or a window has another shape and would be stretched over the screen: an error.
pub fn interactive_crop(
    target: Target,
    monitors: &[Target],
    image: (u32, u32),
) -> Result<Rect, String> {
    portal_crop(target, monitors, image)
        .or_else(|_| portal_crop(target, &[target], image))
        .map_err(|_| {
            "Elegí la pantalla completa, no un área ni una ventana, y probá de nuevo: el área \
             se marca después en Ceibo Shot."
                .to_string()
        })
}

/// The local path of a `file://` URI (empty or `localhost` host), percent-decoded. `None` for
/// any other scheme, a remote host or an invalid encoding.
pub fn file_uri_path(uri: &str) -> Option<String> {
    let rest = uri.strip_prefix("file://")?;
    let path = if rest.starts_with('/') {
        rest
    } else {
        rest.strip_prefix("localhost")
            .filter(|p| p.starts_with('/'))?
    };
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// True when a D-Bus error says the portal (or its Screenshot interface) is not there: not
/// running, no backend, or a backend without Screenshot.
pub fn portal_missing(error: &str) -> bool {
    const MISSING: [&str; 5] = [
        "org.freedesktop.DBus.Error.ServiceUnknown",
        "org.freedesktop.DBus.Error.NameHasNoOwner",
        "org.freedesktop.DBus.Error.UnknownMethod",
        "org.freedesktop.DBus.Error.UnknownInterface",
        "org.freedesktop.DBus.Error.NotSupported",
    ];
    MISSING.iter().any(|name| error.contains(name))
}

/// Why a portal screenshot request failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortalFailure {
    /// The person (or the desktop's permission store) refused the screenshot.
    Denied,
    /// The portal answered with its generic failure (response 2): a stored "no" for apps
    /// without an id, a dismissed permission dialog, or a backend that failed.
    Refused,
    /// The person closed the desktop's own capture window.
    Cancelled,
    /// No xdg-desktop-portal, or no backend that implements Screenshot.
    Missing,
    /// No reply in time (a permission dialog nobody answered, a hung backend).
    NoAnswer,
    /// Anything else, with the portal's own description.
    Other(String),
}

impl PortalFailure {
    /// The message shown to people.
    pub fn message(&self) -> String {
        match self {
            Self::Denied => "El escritorio no permitió la captura. Permití que Ceibo Shot \
                             capture la pantalla en los ajustes de privacidad de tu \
                             escritorio y probá de nuevo."
                .to_string(),
            Self::Refused => "El escritorio rechazó la captura, también con su propia ventana \
                              de captura. Revisá el permiso de capturas de pantalla y que esté \
                              instalado el backend de xdg-desktop-portal de tu escritorio."
                .to_string(),
            Self::Cancelled => "Se canceló la captura.".to_string(),
            Self::Missing => "Las capturas en Wayland necesitan xdg-desktop-portal y el \
                              backend de tu escritorio (por ejemplo xdg-desktop-portal-gnome \
                              o xdg-desktop-portal-kde)."
                .to_string(),
            Self::NoAnswer => "El escritorio no respondió a la captura. Si pidió permiso, \
                               aceptalo y probá de nuevo."
                .to_string(),
            Self::Other(reason) => format!("no se pudo capturar la pantalla: {reason}"),
        }
    }
}

/// Runs `request(false)`, a silent screenshot; when the portal refuses it, runs `request(true)`,
/// which shows the desktop's own capture window and needs no stored permission. No other
/// failure is retried.
pub fn with_interactive_retry<T>(
    mut request: impl FnMut(bool) -> Result<T, PortalFailure>,
) -> Result<T, PortalFailure> {
    match request(false) {
        Err(PortalFailure::Refused) => request(true).map_err(|failure| match failure {
            PortalFailure::Denied => PortalFailure::Cancelled,
            other => other,
        }),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mon(x: i32, y: i32, width: u32, height: u32) -> Target {
        Target {
            x,
            y,
            width,
            height,
            scale: 1.0,
        }
    }

    #[test]
    fn detects_wayland_from_the_session_type_or_the_display() {
        assert!(is_wayland(Some("wayland"), None));
        assert!(is_wayland(Some("Wayland"), None));
        assert!(is_wayland(None, Some("wayland-0")));
        assert!(is_wayland(Some("tty"), Some("wayland-1")));
        assert!(!is_wayland(Some("x11"), None));
        assert!(!is_wayland(None, None));
        assert!(!is_wayland(Some("x11"), Some("")));
    }

    #[test]
    fn unscale_restores_physical_pixels() {
        let s = unscale((1280, 0), (1280, 720), 1.5);
        assert_eq!(s.origin, Some((1920, 0)));
        assert_eq!(s.size, Some((1920, 1080)));
        // Negative origins (a monitor left of or above the primary one).
        assert_eq!(
            unscale((-960, -540), (960, 540), 2.0).origin,
            Some((-1920, -1080))
        );
        // A bad scale is ignored.
        for bad in [0.0, -2.0, f64::NAN, f64::INFINITY] {
            assert_eq!(unscale((10, 20), (30, 40), bad).origin, Some((10, 20)));
            assert_eq!(unscale((10, 20), (30, 40), bad).size, Some((30, 40)));
        }
    }

    #[test]
    fn unscaled_fractional_dpi_monitors_are_chosen() {
        // Xft.dpi 144 (scale 1.5) and GDK scale 1: the window system reports physical pixels.
        let sources = [
            unscale((0, 0), (1280, 720), 1.5),
            unscale((1280, 0), (1280, 720), 1.5),
        ];
        let target = mon(1920, 0, 1920, 1080);
        assert_eq!(crate::monitor::choose(target, &sources), Some(1));
    }

    #[test]
    fn crops_one_monitor_of_the_desktop() {
        let left = mon(0, 0, 1920, 1080);
        let right = mon(1920, 0, 2560, 1440);
        let all = [left, right];
        assert_eq!(
            portal_crop(right, &all, (4480, 1440)),
            Ok(Rect {
                x: 1920,
                y: 0,
                width: 2560,
                height: 1440
            })
        );
        assert_eq!(
            portal_crop(left, &all, (4480, 1440)),
            Ok(Rect {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080
            })
        );
    }

    #[test]
    fn crop_handles_negative_origins_and_scaled_images() {
        let above = mon(0, -1080, 1920, 1080);
        let main = mon(0, 0, 1920, 1080);
        let all = [above, main];
        assert_eq!(
            portal_crop(main, &all, (1920, 2160)),
            Ok(Rect {
                x: 0,
                y: 1080,
                width: 1920,
                height: 1080
            })
        );
        // The portal returned the desktop at twice the size.
        assert_eq!(
            portal_crop(main, &all, (3840, 4320)),
            Ok(Rect {
                x: 0,
                y: 2160,
                width: 3840,
                height: 2160
            })
        );
        // A single monitor is the whole image.
        assert_eq!(
            portal_crop(main, &[main], (2880, 1620)),
            Ok(Rect {
                x: 0,
                y: 0,
                width: 2880,
                height: 1620
            })
        );
    }

    #[test]
    fn crop_refuses_what_it_cannot_place() {
        let main = mon(0, 0, 1920, 1080);
        let elsewhere = mon(5000, 0, 1920, 1080);
        // The target is not part of the desktop.
        assert!(portal_crop(elsewhere, &[main], (1920, 1080)).is_err());
        // No monitors, an empty image or an empty target.
        assert!(portal_crop(main, &[], (1920, 1080)).is_err());
        assert!(portal_crop(main, &[main], (0, 1080)).is_err());
        assert!(portal_crop(mon(0, 0, 0, 1080), &[mon(0, 0, 0, 1080)], (10, 10)).is_err());
        // The image does not have the desktop's shape (wrong axis ratio).
        assert!(portal_crop(main, &[main], (1080, 1920)).is_err());
    }

    #[test]
    fn fractional_dpi_with_truncated_xcap_values_still_picks_the_monitor() {
        // xcap: 1366 / 1.25 = 1092.8 -> 1092, which unscales to 1365.
        let sources = [
            unscale((0, 0), (1092, 614), 1.25),
            unscale((1092, 0), (1536, 864), 1.25),
        ];
        let right = mon(1366, 0, 1920, 1080);
        assert_eq!(choose_near(right, &sources, 1.25), Some(1));
        let left = mon(0, 0, 1366, 768);
        assert_eq!(choose_near(left, &sources, 1.25), Some(0));
        // Exact matches still win, and the slack never reaches a different monitor.
        assert_eq!(
            choose_near(
                mon(1920, 0, 1920, 1080),
                &[unscale((1280, 0), (1280, 720), 1.5)],
                1.5
            ),
            Some(0)
        );
        let far = [
            unscale((0, 0), (1092, 614), 1.25),
            unscale((1100, 0), (1500, 864), 1.25),
        ];
        assert_eq!(choose_near(mon(1366, 0, 1920, 1080), &far, 1.25), None);
        // Two sources within the slack: a guess, so no choice.
        let twins = [
            unscale((1091, 0), (1536, 864), 1.25),
            unscale((1094, 0), (1536, 864), 1.25),
        ];
        assert_eq!(choose_near(right, &twins, 1.25), None);
    }

    #[test]
    fn crop_for_a_left_monitor_with_negative_x() {
        let left = mon(-1920, 0, 1920, 1080);
        let main = mon(0, 0, 1920, 1080);
        assert_eq!(
            portal_crop(left, &[left, main], (3840, 1080)),
            Ok(Rect {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080
            })
        );
        assert!(portal_crop(mon(-1920, 0, 1921, 1080), &[left, main], (3840, 1080)).is_err());
    }

    #[test]
    fn a_portal_that_is_not_running_counts_as_missing() {
        assert!(portal_missing(
            "org.freedesktop.DBus.Error.ServiceUnknown: The name org.freedesktop.portal.Desktop was not provided by any .service files"
        ));
        assert!(portal_missing(
            "org.freedesktop.DBus.Error.NameHasNoOwner: no owner"
        ));
        assert!(portal_missing(
            "org.freedesktop.DBus.Error.UnknownMethod: Screenshot"
        ));
        assert!(portal_missing(
            "org.freedesktop.DBus.Error.UnknownInterface: x"
        ));
        assert!(portal_missing("org.freedesktop.DBus.Error.NotSupported: x"));
        assert!(!portal_missing(
            "org.freedesktop.DBus.Error.AccessDenied: no"
        ));
        assert!(!portal_missing("I/O error: broken pipe"));
    }

    #[test]
    fn decodes_file_uris() {
        assert_eq!(
            file_uri_path("file:///tmp/Screenshot.png").as_deref(),
            Some("/tmp/Screenshot.png")
        );
        assert_eq!(
            file_uri_path("file://localhost/home/ana/Im%C3%A1genes/a%20b.png").as_deref(),
            Some("/home/ana/Imágenes/a b.png")
        );
        assert_eq!(file_uri_path("https://example.com/a.png"), None);
        assert_eq!(file_uri_path("file://host/a.png"), None);
        assert_eq!(file_uri_path("file:///bad%zz.png"), None);
        assert_eq!(file_uri_path("file:///bad%2"), None);
        assert_eq!(file_uri_path("file:///bad%FF.png"), None);
        assert_eq!(file_uri_path("file://"), None);
    }

    #[test]
    fn portal_failures_have_messages_for_people() {
        assert_eq!(
            PortalFailure::Denied.message(),
            "El escritorio no permitió la captura. Permití que Ceibo Shot capture la pantalla \
             en los ajustes de privacidad de tu escritorio y probá de nuevo."
        );
        assert_eq!(
            PortalFailure::Missing.message(),
            "Las capturas en Wayland necesitan xdg-desktop-portal y el backend de tu escritorio \
             (por ejemplo xdg-desktop-portal-gnome o xdg-desktop-portal-kde)."
        );
        assert_eq!(
            PortalFailure::NoAnswer.message(),
            "El escritorio no respondió a la captura. Si pidió permiso, aceptalo y probá de \
             nuevo."
        );
        assert_eq!(
            PortalFailure::Other("timeout".into()).message(),
            "no se pudo capturar la pantalla: timeout"
        );
    }

    /// Runs the retry with scripted answers; returns the result and the requests it made.
    fn retried(answers: &[Result<u8, PortalFailure>]) -> (Result<u8, PortalFailure>, Vec<bool>) {
        let mut asked = Vec::new();
        let result = with_interactive_retry(|interactive| {
            asked.push(interactive);
            answers[asked.len() - 1].clone()
        });
        (result, asked)
    }

    #[test]
    fn only_a_refused_silent_request_is_retried_interactively() {
        use PortalFailure::*;
        assert_eq!(retried(&[Ok(1)]), (Ok(1), vec![false]));
        assert_eq!(retried(&[Err(Refused), Ok(2)]), (Ok(2), vec![false, true]));
        for failure in [Denied, Missing, NoAnswer, Other("x".into())] {
            assert_eq!(
                retried(&[Err(failure.clone())]),
                (Err(failure), vec![false])
            );
        }
        assert_eq!(
            retried(&[Err(Refused), Err(Refused)]),
            (Err(Refused), vec![false, true])
        );
        // Closing the desktop's own capture window is a cancel, not a missing permission.
        assert_eq!(
            retried(&[Err(Refused), Err(Denied)]),
            (Err(Cancelled), vec![false, true])
        );
    }

    #[test]
    fn an_interactive_capture_may_be_the_desktop_or_one_screen() {
        let left = mon(0, 0, 1920, 1080);
        let right = mon(1920, 0, 1920, 1080);
        let all = [left, right];
        // The whole desktop is cropped as usual.
        assert_eq!(
            interactive_crop(right, &all, (3840, 1080)),
            portal_crop(right, &all, (3840, 1080))
        );
        // One screen, at any scale, is used whole.
        assert_eq!(
            interactive_crop(right, &all, (2880, 1620)),
            Ok(Rect {
                x: 0,
                y: 0,
                width: 2880,
                height: 1620
            })
        );
        // An area or a window would be stretched over the screen.
        for image in [(500, 500), (0, 1080), (1920, 0)] {
            assert_eq!(
                interactive_crop(right, &all, image),
                Err(
                    "Elegí la pantalla completa, no un área ni una ventana, y probá de nuevo: \
                     el área se marca después en Ceibo Shot."
                        .to_string()
                )
            );
        }
    }

    #[test]
    fn refused_and_cancelled_captures_have_their_own_messages() {
        assert_eq!(
            PortalFailure::Refused.message(),
            "El escritorio rechazó la captura, también con su propia ventana de captura. Revisá \
             el permiso de capturas de pantalla y que esté instalado el backend de \
             xdg-desktop-portal de tu escritorio."
        );
        assert_eq!(PortalFailure::Cancelled.message(), "Se canceló la captura.");
    }
}
