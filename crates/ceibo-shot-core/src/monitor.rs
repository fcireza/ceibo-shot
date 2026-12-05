//! Matching the monitor under the cursor (from the window system) with a capture source.
//!
//! The window system reports monitor origins in physical pixels; capture backends report
//! them in physical pixels (Windows, X11) or in logical points (macOS). A candidate matches
//! when its origin equals the target origin in either unit.

/// A monitor as the window system reports it: physical origin and scale factor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub x: i32,
    pub y: i32,
    pub scale: f64,
}

/// Index of the capture source whose origin matches `target`, physical or logical.
pub fn pick(target: Target, origins: &[(i32, i32)]) -> Option<usize> {
    let physical = (target.x, target.y);
    let scale = if target.scale > 0.0 {
        target.scale
    } else {
        1.0
    };
    let logical = (
        (f64::from(target.x) / scale).round() as i32,
        (f64::from(target.y) / scale).round() as i32,
    );
    origins
        .iter()
        .position(|o| *o == physical)
        .or_else(|| origins.iter().position(|o| *o == logical))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_physical_origins() {
        let t = Target {
            x: 1920,
            y: 0,
            scale: 1.0,
        };
        assert_eq!(pick(t, &[(0, 0), (1920, 0)]), Some(1));
    }

    #[test]
    fn matches_logical_origins_on_hidpi() {
        let t = Target {
            x: 3024,
            y: -2160,
            scale: 2.0,
        };
        assert_eq!(pick(t, &[(0, 0), (1512, -1080)]), Some(1));
    }

    #[test]
    fn prefers_physical_over_logical() {
        let t = Target {
            x: 0,
            y: 0,
            scale: 2.0,
        };
        assert_eq!(pick(t, &[(0, 0)]), Some(0));
    }

    #[test]
    fn no_match_and_bad_scale() {
        assert_eq!(
            pick(
                Target {
                    x: 5,
                    y: 5,
                    scale: 1.0
                },
                &[(0, 0)]
            ),
            None
        );
        assert_eq!(
            pick(
                Target {
                    x: 10,
                    y: 0,
                    scale: 0.0
                },
                &[(10, 0)]
            ),
            Some(0)
        );
    }
}
