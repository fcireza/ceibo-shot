//! "Que el clic muestre el archivo" (S8): which saved file a clicked notification reveals.
//! The app shows the notification and reports the click; what a click means lives here.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

/// The action id the notification plugin reports for a click on the notification itself.
pub const TAP: &str = "tap";

/// Whether `action_id` is a click on the notification body (not one of its buttons).
pub fn is_tap(action_id: &str) -> bool {
    action_id == TAP
}

/// The saved files of the latest notifications, by notification id. Bounded: the oldest entry
/// is forgotten first, so a long session does not grow it.
#[derive(Debug)]
pub struct Revealable {
    capacity: usize,
    entries: VecDeque<(i32, PathBuf)>,
}

impl Revealable {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            entries: VecDeque::new(),
        }
    }

    /// Remembers that notification `id` is about `path` (a repeated id replaces its path).
    pub fn remember(&mut self, id: i32, path: &Path) {
        self.entries.retain(|(known, _)| *known != id);
        self.entries.push_back((id, path.to_owned()));
        while self.entries.len() > self.capacity {
            self.entries.pop_front();
        }
    }

    /// The file notification `id` is about, if it is still remembered.
    pub fn path(&self, id: i32) -> Option<PathBuf> {
        self.entries
            .iter()
            .find(|(known, _)| *known == id)
            .map(|(_, path)| path.clone())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn only_a_click_on_the_body_reveals() {
        assert!(is_tap("tap"));
        assert!(!is_tap("default"));
        assert!(!is_tap("dismiss"));
        assert!(!is_tap(""));
    }

    #[test]
    fn a_remembered_file_is_found_by_its_notification() {
        let mut r = Revealable::new(4);
        r.remember(1, Path::new("/p/a.png"));
        r.remember(2, Path::new("/p/b.png"));
        assert_eq!(r.path(1), Some(PathBuf::from("/p/a.png")));
        assert_eq!(r.path(2), Some(PathBuf::from("/p/b.png")));
        assert_eq!(r.path(3), None);
        // Asking does not forget: a toast in the Action Center can be clicked again.
        assert_eq!(r.path(1), Some(PathBuf::from("/p/a.png")));
    }

    #[test]
    fn the_oldest_file_is_forgotten_past_the_capacity() {
        let mut r = Revealable::new(2);
        r.remember(1, Path::new("/p/a.png"));
        r.remember(2, Path::new("/p/b.png"));
        r.remember(3, Path::new("/p/c.png"));
        assert_eq!(r.path(1), None);
        assert_eq!(r.path(2), Some(PathBuf::from("/p/b.png")));
        assert_eq!(r.path(3), Some(PathBuf::from("/p/c.png")));
    }

    #[test]
    fn a_repeated_id_replaces_its_path_without_growing() {
        let mut r = Revealable::new(2);
        r.remember(1, Path::new("/p/a.png"));
        r.remember(1, Path::new("/p/z.png"));
        r.remember(2, Path::new("/p/b.png"));
        assert_eq!(r.path(1), Some(PathBuf::from("/p/z.png")));
        assert_eq!(r.path(2), Some(PathBuf::from("/p/b.png")));
    }
}
