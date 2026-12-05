//! Capture backends. The overlay asks a [`Capturer`] for "the frame of this monitor"; xcap is
//! the implementation for now (ScreenCaptureKit/CoreGraphics on macOS, X11 on Linux, Windows
//! Graphics Capture on Windows). Linux Wayland (portal) and any native backend plug in here.

use ceibo_shot_core::monitor::{self, Source, Target};
use xcap::image::RgbaImage;

/// Captures the pixels of one monitor.
pub trait Capturer: Send + Sync {
    /// The frame of the monitor described by `target`. Errors are messages for people; a
    /// monitor that cannot be identified is an error, never another screen.
    fn capture(&self, target: Target) -> Result<RgbaImage, String>;
}

/// The app's capture backend, held in Tauri state.
pub struct Capture(pub Box<dyn Capturer>);

impl Default for Capture {
    fn default() -> Self {
        Self(Box::new(XcapCapturer))
    }
}

pub struct XcapCapturer;

impl Capturer for XcapCapturer {
    fn capture(&self, target: Target) -> Result<RgbaImage, String> {
        let monitors = xcap::Monitor::all().map_err(|e| format!("cannot list monitors: {e}"))?;
        // A backend error leaves that value unknown; it never matches a monitor.
        let sources: Vec<Source> = monitors
            .iter()
            .map(|m| Source {
                origin: m.x().ok().zip(m.y().ok()),
                size: m.width().ok().zip(m.height().ok()),
            })
            .collect();
        let index = monitor::choose(target, &sources).ok_or(
            "cannot tell which screen to capture: no monitor matches the one under the cursor",
        )?;
        monitors[index]
            .capture_image()
            .map_err(|e| format!("cannot capture the screen: {e}"))
    }
}
