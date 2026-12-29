//! The capture overlay: one borderless, always-on-top window, created hidden at startup so the
//! webview is warm, then moved over the monitor under the cursor and shown on each capture.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use ceibo_shot_core::monitor::{Area, Target};
use xcap::image::RgbaImage;

use crate::capture::Capture;
use crate::frame::{Frame, Frames};

pub const LABEL: &str = "overlay";

/// What the overlay needs to show a frame.
#[derive(Clone, Serialize)]
pub struct FrameReady {
    pub id: u64,
    pub width: u32,
    pub height: u32,
}

/// Time spent in each step of one capture, for the latency spike (T4).
#[derive(Debug, Clone, Copy)]
pub struct Timings {
    pub capture: Duration,
    pub encode: Duration,
    pub show: Duration,
}

pub fn create(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("overlay.html".into()))
        .title("Ceibo Shot")
        .visible(false)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .accept_first_mouse(true)
        .visible_on_all_workspaces(true)
        .build()?;
    #[cfg(target_os = "linux")]
    if crate::capture::wayland() {
        unpin_size(&window)?;
    }
    Ok(window)
}

/// GTK pins a non-resizable window's minimum and maximum size to the size it last had, and the
/// compositor then cannot make it cover a monitor of another size. A size request turns that
/// off; the maximum must then be given, or it equals the minimum. The window stays
/// non-resizable, so the edges of the overlay never start a resize drag.
/// Main thread only (GTK).
#[cfg(target_os = "linux")]
fn unpin_size(window: &WebviewWindow) -> tauri::Result<()> {
    use gtk::prelude::{GtkWindowExt, WidgetExt};

    /// Larger than any monitor.
    const UNBOUNDED: i32 = 32_767;

    let gtk_window = window.gtk_window()?;
    gtk_window.set_size_request(1, 1);
    gtk_window.set_geometry_hints(
        None::<&gtk::Window>,
        Some(&gtk::gdk::Geometry::new(
            -1,
            -1,
            UNBOUNDED,
            UNBOUNDED,
            0,
            0,
            0,
            0,
            0.0,
            0.0,
            gtk::gdk::Gravity::NorthWest,
        )),
        gtk::gdk::WindowHints::MAX_SIZE,
    );
    Ok(())
}

/// The window-system monitor under the cursor, or the primary one. Wayland does not tell
/// apps where the cursor is (tao reports 0,0): there it is the monitor the GNOME extension
/// named in `at`, else the primary or first one. The flag is true for the named one.
fn target_monitor(app: &AppHandle, at: Option<Area>) -> Result<(tauri::Monitor, bool), String> {
    let wayland = crate::capture::wayland();
    if let Some(area) = at.filter(|_| wayland) {
        let mut monitors = app.available_monitors().map_err(|e| e.to_string())?;
        let targets: Vec<Target> = monitors.iter().map(to_target).collect();
        if let Some(i) = ceibo_shot_core::desktop::monitor_at(area, &targets) {
            return Ok((monitors.swap_remove(i), true));
        }
    }
    let cursor = if wayland {
        None
    } else {
        app.cursor_position().ok()
    };
    if let Some(c) = cursor {
        if let Ok(Some(m)) = app.monitor_from_point(c.x, c.y) {
            return Ok((m, false));
        }
    }
    // GTK on Wayland has no "primary" monitor (it returns none), so fall back to the first one.
    if let Some(m) = app.primary_monitor().map_err(|e| e.to_string())? {
        return Ok((m, false));
    }
    app.available_monitors()
        .map_err(|e| e.to_string())?
        .into_iter()
        .next()
        .map(|m| (m, false))
        .ok_or_else(|| "no se encontró ningún monitor".to_string())
}

/// Captures the monitor under the cursor, stores the frame and shows the overlay over it.
/// Needs the screen-recording permission (macOS); without it, asks for it and fails.
/// An overlay that is already open is left alone: a second trigger must not tear it down.
pub fn open(app: &AppHandle, at: Option<Area>, picture: Option<RgbaImage>) -> Result<(), String> {
    // A double tap or key bounce: only one capture runs at a time, and an open overlay is kept.
    if OPENING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Ok(());
    }
    let result = if is_open(app) {
        Ok(())
    } else {
        crate::permission::ensure().and_then(|()| {
            let (at, picture) = from_extension(at, picture);
            open_unchecked(app, at, picture).map(|_| ())
        })
    };
    OPENING.store(false, Ordering::Release);
    result
}

/// A capture without a rectangle (tray, `--capture`): on GNOME Wayland the extension says which
/// monitor and takes its picture, as silently as for its own capture.
#[cfg(target_os = "linux")]
fn from_extension(
    at: Option<Area>,
    picture: Option<RgbaImage>,
) -> (Option<Area>, Option<RgbaImage>) {
    if at.is_none() {
        if let Some((area, name)) = crate::gnome_extension::take_picture() {
            return (Some(area), crate::picture::take(&name));
        }
    }
    (at, picture)
}

#[cfg(not(target_os = "linux"))]
fn from_extension(
    at: Option<Area>,
    picture: Option<RgbaImage>,
) -> (Option<Area>, Option<RgbaImage>) {
    (at, picture)
}

/// Set while a capture is being opened (the window turns visible only at the end).
static OPENING: AtomicBool = AtomicBool::new(false);

fn is_open(app: &AppHandle) -> bool {
    app.get_webview_window(LABEL)
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false)
}

/// [`open`] without the permission check (the latency spike measures timing, not content).
/// On any failure the overlay is closed again, so it never stays up on a half-built state.
pub fn open_unchecked(
    app: &AppHandle,
    at: Option<Area>,
    picture: Option<RgbaImage>,
) -> Result<(FrameReady, Timings), String> {
    let result = open_inner(app, at, picture);
    if result.is_err() {
        close(app);
    }
    result
}

/// How long a capture waits for the overlay page right after launch (it loads in ~50-120 ms).
const PAGE_READY_LIMIT: Duration = Duration::from_secs(3);

fn open_inner(
    app: &AppHandle,
    at: Option<Area>,
    picture: Option<RgbaImage>,
) -> Result<(FrameReady, Timings), String> {
    // A frame sent before the page listens would be lost and the overlay would stay blank.
    if !app.state::<crate::ready::Gate>().wait(PAGE_READY_LIMIT) {
        eprintln!("ceibo-shot: the overlay page is not ready yet; capturing anyway");
    }
    let window = app
        .get_webview_window(LABEL)
        .ok_or("falta la ventana de captura")?;
    // The window, the capture and the frame all follow this one monitor.
    let (monitor, named) = target_monitor(app, at)?;
    let pos = monitor.position();
    let size = monitor.size();
    let target = to_target(&monitor);
    let desktop: Vec<Target> = app
        .available_monitors()
        .map_err(|e| e.to_string())?
        .iter()
        .map(to_target)
        .collect();

    let t0 = Instant::now();
    // The extension's picture is the named monitor alone: no portal and no crop.
    let picture = picture.filter(|image| {
        let usable = named && ceibo_shot_core::picture::fits(image.dimensions(), target);
        if !usable {
            eprintln!("ceibo-shot: the picture from the extension is not of the target monitor");
        }
        usable
    });
    let image = match picture {
        Some(image) => image,
        None => app.state::<Capture>().0.capture(target, &desktop)?,
    };
    let capture = t0.elapsed();

    let t1 = Instant::now();
    let bmp = ceibo_shot_core::bmp::rgba_to_bmp(image.width(), image.height(), image.as_raw())
        .ok_or("la captura tiene un tamaño inválido")?;
    let frames = app.state::<Frames>();
    let id = frames.next_id();
    let frame = Frame { id, image, bmp };
    // The overlay sizes itself from the stored pixels, which the final crop also uses.
    let (width, height) = frame.image.dimensions();
    frames.set(frame);
    let encode = t1.elapsed();

    let t2 = Instant::now();
    // Cover exactly the target monitor (position and size in its physical pixels).
    window
        .set_position(PhysicalPosition::new(pos.x, pos.y))
        .map_err(|e| e.to_string())?;
    window
        .set_size(PhysicalSize::new(size.width, size.height))
        .map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    window
        .set_simple_fullscreen(true)
        .map_err(|e| e.to_string())?;
    // Wayland ignores window positions; fullscreen is the only way to cover a monitor, and on
    // X11 it also keeps panels and docks below the overlay.
    // On Windows a borderless topmost window can still sit under the taskbar; borderless
    // fullscreen on the monitor the window was just moved to covers it exactly.
    #[cfg(windows)]
    window.set_fullscreen(true).map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    fullscreen(&window, target)?;
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())?;
    let ready = FrameReady { id, width, height };
    app.emit_to(LABEL, "frame", ready.clone())
        .map_err(|e| e.to_string())?;
    let show = t2.elapsed();

    Ok((
        ready,
        Timings {
            capture,
            encode,
            show,
        },
    ))
}

/// Fullscreen over `target`. On Wayland a plain fullscreen lets the compositor pick the monitor,
/// so GTK is asked for that one; tauri's `set_fullscreen(false)` still undoes it.
#[cfg(target_os = "linux")]
fn fullscreen(window: &WebviewWindow, target: Target) -> Result<(), String> {
    if !crate::capture::wayland() {
        return window.set_fullscreen(true).map_err(|e| e.to_string());
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let gtk_side = window.clone();
    window
        .run_on_main_thread(move || {
            let _ = tx.send(fullscreen_on(&gtk_side, target));
        })
        .map_err(|e| e.to_string())?;
    // Waited for, so the window is shown only once GTK knows the monitor.
    rx.recv().map_err(|e| e.to_string())?
}

/// Main thread only (GTK).
#[cfg(target_os = "linux")]
fn fullscreen_on(window: &WebviewWindow, target: Target) -> Result<(), String> {
    use gtk::prelude::{GtkWindowExt, MonitorExt, WidgetExt};

    let gtk_window = window.gtk_window().map_err(|e| e.to_string())?;
    let display = WidgetExt::display(&gtk_window);
    let wanted = ceibo_shot_core::desktop::logical(target);
    let index = (0..display.n_monitors()).find(|&i| {
        display.monitor(i).is_some_and(|m| {
            let g = m.geometry();
            (g.x(), g.y()) == (wanted.x, wanted.y)
                && (i64::from(g.width()), i64::from(g.height()))
                    == (i64::from(wanted.width), i64::from(wanted.height))
        })
    });
    match index {
        Some(i) => gtk_window.fullscreen_on_monitor(&display.default_screen(), i),
        None => gtk_window.fullscreen(),
    }
    Ok(())
}

/// A window-system monitor in physical pixels, as the capture backends match it.
fn to_target(monitor: &tauri::Monitor) -> Target {
    let (pos, size) = (monitor.position(), monitor.size());
    Target {
        x: pos.x,
        y: pos.y,
        width: size.width,
        height: size.height,
        scale: monitor.scale_factor(),
    }
}

/// Hides the overlay and drops the frame.
pub fn close(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        #[cfg(target_os = "macos")]
        let _ = window.set_simple_fullscreen(false);
        #[cfg(any(target_os = "linux", windows))]
        let _ = window.set_fullscreen(false);
        let _ = window.hide();
        // The page drops the previous frame so it never flashes on the next capture.
        let _ = app.emit_to(LABEL, "overlay-closed", ());
    }
    app.state::<Frames>().clear();
}
