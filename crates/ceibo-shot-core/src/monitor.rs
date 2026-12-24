//! Matching the monitor under the cursor (from the window system) with a capture source.
//!
//! The window system reports monitor origins in physical pixels; capture backends report
//! them in physical pixels (Windows, X11) or in logical points (macOS). A candidate matches
//! when its origin equals the target origin in either unit. When no origin matches (or the
//! backend could not report one), the size decides, and only an unambiguous size is trusted:
//! a wrong screen is never captured silently.

/// A monitor as the window system reports it: physical origin, physical size and scale factor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

/// A monitor rectangle as GNOME Shell reports it, in its layout coordinates (logical, or
/// physical pixels in mutter's physical layout mode).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// A capture source as the backend reports it. Unknown values (a backend error) are `None`
/// and never match anything.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Source {
    /// Origin, in physical pixels or logical points depending on the backend.
    pub origin: Option<(i32, i32)>,
    /// Size, in the same unit as the origin.
    pub size: Option<(u32, u32)>,
}

fn safe_scale(scale: f64) -> f64 {
    if scale > 0.0 {
        scale
    } else {
        1.0
    }
}

/// Index of the capture source whose origin matches `target`, physical or logical.
pub fn pick(target: Target, sources: &[Source]) -> Option<usize> {
    let physical = (target.x, target.y);
    let scale = safe_scale(target.scale);
    let logical = (
        (f64::from(target.x) / scale).round() as i32,
        (f64::from(target.y) / scale).round() as i32,
    );
    let find = |wanted| sources.iter().position(|s| s.origin == Some(wanted));
    find(physical).or_else(|| find(logical))
}

/// Index of the source to capture for `target`: the origin match, else the only source whose
/// size equals the target size (physical or logical), else the only source there is. `None`
/// when the choice would be a guess.
pub fn choose(target: Target, sources: &[Source]) -> Option<usize> {
    if let Some(i) = pick(target, sources) {
        return Some(i);
    }
    let scale = safe_scale(target.scale);
    let physical = (target.width, target.height);
    let logical = (
        (f64::from(target.width) / scale).round() as u32,
        (f64::from(target.height) / scale).round() as u32,
    );
    let mut matches = sources
        .iter()
        .enumerate()
        .filter(|(_, s)| s.size == Some(physical) || s.size == Some(logical))
        .map(|(i, _)| i);
    match (matches.next(), matches.next()) {
        (Some(i), None) => Some(i),
        (None, _) if sources.len() == 1 => Some(0),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: i32, y: i32) -> Source {
        Source {
            origin: Some((x, y)),
            size: None,
        }
    }

    fn sized(w: u32, h: u32) -> Source {
        Source {
            origin: None,
            size: Some((w, h)),
        }
    }

    fn target(x: i32, y: i32, scale: f64) -> Target {
        Target {
            x,
            y,
            width: 2880,
            height: 1800,
            scale,
        }
    }

    #[test]
    fn matches_physical_origins() {
        assert_eq!(
            pick(target(1920, 0, 1.0), &[at(0, 0), at(1920, 0)]),
            Some(1)
        );
    }

    #[test]
    fn matches_logical_origins_on_hidpi() {
        assert_eq!(
            pick(target(3024, -2160, 2.0), &[at(0, 0), at(1512, -1080)]),
            Some(1)
        );
    }

    #[test]
    fn prefers_physical_over_logical() {
        assert_eq!(pick(target(0, 0, 2.0), &[at(0, 0)]), Some(0));
    }

    #[test]
    fn no_match_and_bad_scale() {
        assert_eq!(pick(target(5, 5, 1.0), &[at(0, 0)]), None);
        assert_eq!(pick(target(10, 0, 0.0), &[at(10, 0)]), Some(0));
    }

    #[test]
    fn unknown_origins_never_match_a_real_monitor() {
        // An origin error used to become i32::MIN, which could match a target there.
        let unknown = Source::default();
        assert_eq!(pick(target(i32::MIN, i32::MIN, 1.0), &[unknown]), None);
        assert_eq!(pick(target(0, 0, 1.0), &[unknown, at(0, 0)]), Some(1));
    }

    #[test]
    fn size_decides_when_no_origin_matches() {
        let t = target(100, 100, 2.0);
        // Logical 1440x900 equals the physical 2880x1800 target at scale 2.
        assert_eq!(choose(t, &[sized(1920, 1080), sized(1440, 900)]), Some(1));
        assert_eq!(choose(t, &[sized(2880, 1800), sized(1920, 1080)]), Some(0));
    }

    #[test]
    fn origin_wins_over_size() {
        let t = target(0, 0, 2.0);
        let a = Source {
            origin: Some((0, 0)),
            size: Some((1, 1)),
        };
        assert_eq!(choose(t, &[sized(1440, 900), a]), Some(1));
    }

    #[test]
    fn ambiguous_or_unknown_is_not_guessed() {
        let t = target(100, 100, 2.0);
        // Two identical sizes: either could be wrong.
        assert_eq!(choose(t, &[sized(1440, 900), sized(1440, 900)]), None);
        // Nothing matches and there are several screens: do not capture another one.
        assert_eq!(choose(t, &[sized(1920, 1080), sized(800, 600)]), None);
        assert_eq!(choose(t, &[]), None);
    }

    #[test]
    fn a_single_screen_is_the_fallback() {
        assert_eq!(choose(target(100, 100, 2.0), &[sized(1920, 1080)]), Some(0));
    }
}
