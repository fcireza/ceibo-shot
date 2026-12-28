//! T4 latency spike: `CEIBO_SHOT_SPIKE=<runs>` opens the overlay that many times and prints
//! the time from the trigger to the first painted frame, then exits. Not part of normal use.
//! It skips the screen-recording permission check: it measures latency, not content.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

/// Delivers painted-frame ids from the overlay to a waiting spike run.
#[derive(Default)]
pub struct Painted(Mutex<Option<Sender<u64>>>);

impl Painted {
    pub fn notify(&self, id: u64) {
        if let Ok(slot) = self.0.lock() {
            if let Some(tx) = slot.as_ref() {
                let _ = tx.send(id);
            }
        }
    }

    fn subscribe(&self) -> Option<Receiver<u64>> {
        let (tx, rx) = mpsc::channel();
        *self.0.lock().ok()? = Some(tx);
        Some(rx)
    }
}

/// Number of runs requested through the environment, if any.
pub fn requested_runs() -> Option<usize> {
    std::env::var("CEIBO_SHOT_SPIKE")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|n| *n > 0)
}

pub fn start(app: AppHandle, runs: usize) {
    std::thread::spawn(move || {
        let code = match measure(&app, runs) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("spike: {e}");
                1
            }
        };
        app.exit(code);
    });
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn measure(app: &AppHandle, runs: usize) -> Result<(), String> {
    let rx = app
        .state::<Painted>()
        .subscribe()
        .ok_or("cannot subscribe to painted frames")?;
    std::thread::sleep(Duration::from_secs(2)); // the overlay webview loads
    let mut totals = Vec::with_capacity(runs);
    for run in 1..=runs {
        let start = Instant::now();
        let (ready, t) = crate::overlay::open_unchecked(app, None, None)?;
        loop {
            let id = rx
                .recv_timeout(Duration::from_secs(5))
                .map_err(|_| "the overlay did not paint within 5 s".to_string())?;
            if id == ready.id {
                break;
            }
        }
        let total = start.elapsed();
        println!(
            "run {run}: {:.1} ms to first paint (capture {:.1}, encode {:.1}, show {:.1}, webview {:.1}) {}x{}",
            ms(total),
            ms(t.capture),
            ms(t.encode),
            ms(t.show),
            ms(total.saturating_sub(t.capture + t.encode + t.show)),
            ready.width,
            ready.height,
        );
        totals.push(ms(total));
        // CEIBO_SHOT_SPIKE_DUMP=<file.png> saves the captured frame, to check its content.
        if let Ok(path) = std::env::var("CEIBO_SHOT_SPIKE_DUMP") {
            if let Some(frame) = app.state::<crate::frame::Frames>().current() {
                frame
                    .image
                    .save(&path)
                    .map_err(|e| format!("cannot save {path}: {e}"))?;
            }
        }
        // CEIBO_SHOT_SPIKE_HOLD_MS keeps the overlay up so it can be inspected (a screenshot).
        if let Some(hold) = std::env::var("CEIBO_SHOT_SPIKE_HOLD_MS")
            .ok()
            .and_then(|v| v.parse().ok())
        {
            std::thread::sleep(Duration::from_millis(hold));
        }
        crate::overlay::close(app);
        std::thread::sleep(Duration::from_millis(600));
    }
    totals.sort_by(f64::total_cmp);
    let median = totals[totals.len() / 2];
    println!(
        "spike: {} runs, min {:.1} ms, median {:.1} ms, max {:.1} ms (budget 150 ms)",
        totals.len(),
        totals[0],
        median,
        totals[totals.len() - 1]
    );
    Ok(())
}
