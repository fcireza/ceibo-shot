//! Screen-recording permission. macOS refuses to capture other apps' windows without it (the
//! capture still "works" but returns only the wallpaper), so it is checked before each capture.
//! Linux and Windows have no such grant: Wayland asks per capture through the portal (T11).

/// Ok when capture may proceed; otherwise the message to show. The first time the permission
/// is missing, the system prompt is requested and System Settings opens on the right pane.
#[cfg(target_os = "macos")]
pub fn ensure() -> Result<(), String> {
    use std::sync::atomic::{AtomicBool, Ordering};

    // Safe wrappers (objc2-core-graphics 0.3, `pub extern "C-unwind" fn`, no `unsafe` here).
    use objc2_core_graphics::{CGPreflightScreenCaptureAccess, CGRequestScreenCaptureAccess};

    const PANE: &str =
        "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";
    static ASKED: AtomicBool = AtomicBool::new(false);

    if CGPreflightScreenCaptureAccess() {
        return Ok(());
    }
    if !ASKED.swap(true, Ordering::Relaxed) {
        if CGRequestScreenCaptureAccess() {
            return Ok(());
        }
        if let Err(e) = std::process::Command::new("open").arg(PANE).spawn() {
            eprintln!("ceibo-shot: cannot open System Settings: {e}");
        }
    }
    Err(
        "Ceibo Shot needs Screen Recording permission. Turn it on in System Settings > \
         Privacy & Security > Screen Recording, then try again."
            .to_string(),
    )
}

#[cfg(not(target_os = "macos"))]
pub fn ensure() -> Result<(), String> {
    Ok(())
}
