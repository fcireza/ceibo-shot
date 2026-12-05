//! The frozen screen frame and the `frame://` protocol that serves it to the overlay webview.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use tauri::http::{Request, Response, StatusCode};

/// URI scheme the overlay loads the frame from (`frame://localhost/<id>.bmp`, or
/// `http://frame.localhost/<id>.bmp` on Windows).
pub const SCHEME: &str = "frame";

/// One captured monitor: the original pixels (for the final crop) and the BMP the overlay shows.
pub struct Frame {
    pub id: u64,
    pub image: xcap::image::RgbaImage,
    pub bmp: Vec<u8>,
}

/// The current frame; a new capture replaces it.
#[derive(Default)]
pub struct Frames {
    next_id: AtomicU64,
    current: Mutex<Option<Arc<Frame>>>,
}

impl Frames {
    pub fn next_id(&self) -> u64 {
        self.next_id.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn set(&self, frame: Frame) {
        if let Ok(mut slot) = self.current.lock() {
            *slot = Some(Arc::new(frame));
        }
    }

    pub fn current(&self) -> Option<Arc<Frame>> {
        self.current.lock().ok().and_then(|slot| slot.clone())
    }

    pub fn clear(&self) {
        if let Ok(mut slot) = self.current.lock() {
            *slot = None;
        }
    }
}

/// Serves `/<id>.bmp` when `id` is the current frame; anything else is 404.
pub fn respond(frames: &Frames, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let wanted = request
        .uri()
        .path()
        .trim_start_matches('/')
        .strip_suffix(".bmp")
        .and_then(|id| id.parse::<u64>().ok());
    let response = match (wanted, frames.current()) {
        (Some(id), Some(frame)) if frame.id == id => Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", "image/bmp")
            .header("Cache-Control", "no-store")
            // Tauri 2.13 takes the body as `Into<Cow<'static, [u8]>>`: an `Arc` cannot be shared
            // into it, so one copy per request is the cheapest option (one request per capture).
            .body(frame.bmp.clone()),
        _ => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Vec::new()),
    };
    response.unwrap_or_else(|_| Response::new(Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames_with(id: u64) -> Frames {
        let frames = Frames::default();
        frames.set(Frame {
            id,
            image: xcap::image::RgbaImage::new(1, 1),
            bmp: vec![1, 2, 3],
        });
        frames
    }

    fn get(frames: &Frames, path: &str) -> Response<Vec<u8>> {
        let request = Request::builder()
            .uri(format!("frame://localhost{path}"))
            .body(Vec::new())
            .expect("request");
        respond(frames, &request)
    }

    #[test]
    fn serves_the_current_frame() {
        let response = get(&frames_with(7), "/7.bmp");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.body(), &vec![1, 2, 3]);
        assert_eq!(response.headers()["Content-Type"], "image/bmp");
    }

    #[test]
    fn stale_unknown_or_missing_frames_are_404() {
        let frames = frames_with(7);
        assert_eq!(get(&frames, "/6.bmp").status(), StatusCode::NOT_FOUND);
        assert_eq!(get(&frames, "/x.bmp").status(), StatusCode::NOT_FOUND);
        assert_eq!(get(&frames, "/7").status(), StatusCode::NOT_FOUND);
        frames.clear();
        assert_eq!(get(&frames, "/7.bmp").status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn ids_increase() {
        let frames = Frames::default();
        assert_eq!(frames.next_id(), 1);
        assert_eq!(frames.next_id(), 2);
    }
}
