//! The overlay page is ready to receive frames. A capture right after launch (the GNOME
//! extension starting the app with `--capture`, or the shortcut pressed at once) must not
//! send its frame before the page listens for it, or the overlay shows nothing.

use std::sync::{Condvar, Mutex};
use std::time::Duration;

/// Opens once and stays open.
#[derive(Default)]
pub struct Gate {
    open: Mutex<bool>,
    changed: Condvar,
}

impl Gate {
    pub fn open(&self) {
        if let Ok(mut open) = self.open.lock() {
            *open = true;
            self.changed.notify_all();
        }
    }

    /// Waits until the gate is open or `limit` passes; true when it is open.
    pub fn wait(&self, limit: Duration) -> bool {
        let Ok(open) = self.open.lock() else {
            return false;
        };
        match self.changed.wait_timeout_while(open, limit, |open| !*open) {
            Ok((open, _)) => *open,
            Err(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::time::Instant;

    #[test]
    fn a_closed_gate_times_out() {
        let gate = Gate::default();
        let start = Instant::now();
        assert!(!gate.wait(Duration::from_millis(30)));
        assert!(start.elapsed() >= Duration::from_millis(30));
    }

    #[test]
    fn an_open_gate_does_not_wait() {
        let gate = Gate::default();
        gate.open();
        assert!(gate.wait(Duration::ZERO));
        gate.open(); // opening twice is harmless
        assert!(gate.wait(Duration::ZERO));
    }

    #[test]
    fn every_waiter_wakes_when_the_gate_opens() {
        let gate = Arc::new(Gate::default());
        let waiters: Vec<_> = (0..4)
            .map(|_| {
                let gate = Arc::clone(&gate);
                std::thread::spawn(move || gate.wait(Duration::from_secs(5)))
            })
            .collect();
        std::thread::sleep(Duration::from_millis(20));
        gate.open();
        assert!(waiters.into_iter().all(|w| w.join().unwrap_or(false)));
    }

    #[test]
    fn a_waiter_wakes_when_the_gate_opens() {
        let gate = Arc::new(Gate::default());
        let opener = Arc::clone(&gate);
        let t = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(20));
            opener.open();
        });
        assert!(gate.wait(Duration::from_secs(5)));
        assert!(t.join().is_ok());
    }
}
