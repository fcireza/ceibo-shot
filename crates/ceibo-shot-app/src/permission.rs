//! Screen-recording permission. macOS refuses to capture other apps' windows without it (the
//! capture still "works" but returns only the wallpaper), so it is checked before each capture.
//! Linux and Windows have no such grant: Wayland asks per capture through the portal (T11).

/// The System Settings pane of Screen Recording.
#[cfg(target_os = "macos")]
const PANE: &str = "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";

/// Whether Screen Recording is granted, without prompting (`CGPreflightScreenCaptureAccess`).
#[cfg(target_os = "macos")]
pub fn screen_recording_granted() -> Option<bool> {
    Some(objc2_core_graphics::CGPreflightScreenCaptureAccess())
}

/// Opens System Settings on the Screen Recording pane.
#[cfg(target_os = "macos")]
pub fn open_screen_recording_pane() -> Result<(), String> {
    std::process::Command::new("open")
        .arg(PANE)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("no se pudo abrir Ajustes del Sistema: {e}"))
}

/// The tray item "Dar permiso de pantalla…": asks for the permission (the system prompt) and
/// opens the Screen Recording pane unless it was granted right away.
#[cfg(target_os = "macos")]
pub fn request_and_open_pane() {
    if !objc2_core_graphics::CGRequestScreenCaptureAccess() {
        if let Err(e) = open_screen_recording_pane() {
            eprintln!("ceibo-shot: {e}");
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn open_screen_recording_pane() -> Result<(), String> {
    Err("este sistema no tiene un permiso de Grabación de pantalla".to_string())
}

/// Ok when capture may proceed; otherwise the message to show. The first time the permission
/// is missing, the system prompt is requested and System Settings opens on the right pane.
#[cfg(target_os = "macos")]
pub fn ensure() -> Result<(), String> {
    use std::sync::atomic::{AtomicBool, Ordering};

    // Safe wrappers (objc2-core-graphics 0.3, `pub extern "C-unwind" fn`, no `unsafe` here).
    use objc2_core_graphics::{CGPreflightScreenCaptureAccess, CGRequestScreenCaptureAccess};

    static ASKED: AtomicBool = AtomicBool::new(false);

    if CGPreflightScreenCaptureAccess() {
        return Ok(());
    }
    if !ASKED.swap(true, Ordering::Relaxed) {
        if CGRequestScreenCaptureAccess() {
            return Ok(());
        }
        if let Err(e) = open_screen_recording_pane() {
            eprintln!("ceibo-shot: {e}");
        }
    }
    Err(
        "Ceibo Shot necesita el permiso de Grabación de pantalla. Activalo en Ajustes del \
         Sistema > Privacidad y seguridad > Grabación de pantalla y probá de nuevo."
            .to_string(),
    )
}

#[cfg(not(target_os = "macos"))]
pub fn ensure() -> Result<(), String> {
    Ok(())
}
