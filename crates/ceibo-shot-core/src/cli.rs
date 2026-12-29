//! Command line of `ceibo-shot` (S13): a pure function from arguments to an [`Action`].

use crate::monitor::Area;
use crate::picture::PictureName;

/// What the process was asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// No arguments: start the tray app (or, if one is running, do nothing).
    Run,
    /// `--capture`: open the capture overlay, in the running instance if there is one.
    Capture,
    /// `--capture-at=X,Y,W,H[,NAME]`: `--capture` of the monitor at that GNOME Shell rectangle
    /// (sent by the GNOME extension; only Wayland uses it). `NAME` is the picture of that monitor
    /// the extension already took.
    CaptureAt(Area, Option<PictureName>),
    /// `--help` / `-h`: print [`USAGE`] to stdout.
    Help,
    /// `--version` / `-V`: print the version.
    Version,
    /// An argument that is not understood; carries the first offender.
    Unknown(String),
    /// More than one known flag: only one is accepted.
    TooMany,
}

/// One-line usage, shown by `--help` and after an unknown argument.
pub const USAGE: &str =
    "usage: ceibo-shot [--capture | --capture-at=X,Y,W,H[,NAME] | --help | --version]";

/// Parses the arguments after the program name. At most one known flag is valid; the first
/// unknown argument is reported before a count problem. A macOS process serial number
/// (`-psn_...`, added by Finder on older systems) is ignored.
pub fn parse<I, S>(args: I) -> Action
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut known = Vec::new();
    for arg in args {
        let arg = arg.as_ref();
        if arg.starts_with("-psn_") {
            continue;
        }
        known.push(match arg {
            "--capture" => Action::Capture,
            "--help" | "-h" => Action::Help,
            "--version" | "-V" => Action::Version,
            other => match other.strip_prefix("--capture-at=").and_then(capture_at) {
                Some(action) => action,
                None => return Action::Unknown(other.to_string()),
            },
        });
    }
    match known.len() {
        0 => Action::Run,
        1 => known.remove(0),
        _ => Action::TooMany,
    }
}

/// The GNOME extension's answer to the app: the monitor and the name of its picture, checked
/// like `--capture-at=X,Y,W,H,NAME`.
pub fn answered(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    name: &str,
) -> Option<(Area, PictureName)> {
    match capture_at(&format!("{x},{y},{width},{height},{name}")) {
        Some(Action::CaptureAt(area, Some(picture))) => Some((area, picture)),
        _ => None,
    }
}

/// `X,Y,W,H[,NAME]`: a signed origin, a non-zero size and maybe the name of a picture.
fn capture_at(value: &str) -> Option<Action> {
    let mut parts = value.split(',');
    let area = Area {
        x: parts.next()?.parse().ok()?,
        y: parts.next()?.parse().ok()?,
        width: parts.next()?.parse().ok().filter(|&w| w > 0)?,
        height: parts.next()?.parse().ok().filter(|&h| h > 0)?,
    };
    let picture = match parts.next() {
        Some(name) => Some(PictureName::parse(name)?),
        None => None,
    };
    parts
        .next()
        .is_none()
        .then_some(Action::CaptureAt(area, picture))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_arguments_runs_the_app() {
        assert_eq!(parse(Vec::<String>::new()), Action::Run);
    }

    #[test]
    fn capture_flag() {
        assert_eq!(parse(["--capture"]), Action::Capture);
    }

    #[test]
    fn capture_at_carries_the_monitor_rectangle() {
        let area = |x, y, width, height| {
            let area = Area {
                x,
                y,
                width,
                height,
            };
            Action::CaptureAt(area, None)
        };
        assert_eq!(
            parse(["--capture-at=1920,0,2560,1440"]),
            area(1920, 0, 2560, 1440)
        );
        assert_eq!(
            parse(["--capture-at=-1920,-1080,1920,1080"]),
            area(-1920, -1080, 1920, 1080)
        );
    }

    #[test]
    fn malformed_capture_at_is_unknown() {
        for bad in [
            "--capture-at",
            "--capture-at=",
            "--capture-at=0,0",
            "--capture-at=0,0,1920",
            "--capture-at=0,0,1920,1080,1",
            "--capture-at=0,0,1920,",
            "--capture-at=a,0,1920,1080",
            "--capture-at=1.5,0,1920,1080",
            "--capture-at=0, 0,1920,1080",
            "--capture-at=0,0,0,1080",
            "--capture-at=0,0,1920,0",
            "--capture-at=0,0,-1920,1080",
            "--capture-at=2147483648,0,1920,1080",
        ] {
            assert_eq!(parse([bad]), Action::Unknown(bad.into()), "{bad}");
        }
    }

    #[test]
    fn capture_at_may_name_the_picture_of_that_monitor() {
        let name = "0f8e1c2a-9b3d-4e5f-a6b7-c8d9e0f1a2b3.png";
        let area = Area {
            x: -1920,
            y: 0,
            width: 1920,
            height: 1080,
        };
        assert!(PictureName::parse(name).is_some());
        assert_eq!(
            parse([format!("--capture-at=-1920,0,1920,1080,{name}")]),
            Action::CaptureAt(area, PictureName::parse(name))
        );
        for bad in [
            format!("--capture-at=0,0,1920,1080,/tmp/{name}"),
            format!("--capture-at=0,0,1920,1080,../{name}"),
            format!("--capture-at=0,0,1920,1080,{name},{name}"),
            format!("--capture-at=0,0,1920,1080,{name},"),
            format!("--capture-at=0,0,1920,{name}"),
            "--capture-at=0,0,1920,1080,".to_string(),
        ] {
            assert_eq!(parse([bad.as_str()]), Action::Unknown(bad.clone()), "{bad}");
        }
    }

    #[test]
    fn the_extensions_answer_is_checked_like_capture_at() {
        let name = "0f8e1c2a-9b3d-4e5f-a6b7-c8d9e0f1a2b3.png";
        let area = Area {
            x: -1920,
            y: 0,
            width: 1920,
            height: 1080,
        };
        assert_eq!(
            answered(-1920, 0, 1920, 1080, name),
            PictureName::parse(name).map(|picture| (area, picture))
        );
        for (width, height) in [(0, 1080), (1920, 0), (-1920, 1080), (1920, -1)] {
            assert_eq!(answered(0, 0, width, height, name), None);
        }
        for bad in [
            String::new(),
            format!("/tmp/{name}"),
            format!("../{name}"),
            format!("{name},{name}"),
            format!("{name},"),
        ] {
            assert_eq!(answered(0, 0, 1920, 1080, &bad), None, "{bad:?}");
        }
    }

    #[test]
    fn capture_at_is_one_option_like_the_others() {
        let at = "--capture-at=0,0,1920,1080";
        assert_eq!(parse([at, "--capture"]), Action::TooMany);
        assert_eq!(parse([at, at]), Action::TooMany);
    }

    #[test]
    fn help_and_version_flags() {
        assert_eq!(parse(["--help"]), Action::Help);
        assert_eq!(parse(["-h"]), Action::Help);
        assert_eq!(parse(["--version"]), Action::Version);
        assert_eq!(parse(["-V"]), Action::Version);
    }

    #[test]
    fn unknown_argument_is_reported() {
        assert_eq!(parse(["--bogus"]), Action::Unknown("--bogus".into()));
        assert_eq!(parse(["capture"]), Action::Unknown("capture".into()));
    }

    #[test]
    fn several_known_flags_are_too_many() {
        assert_eq!(parse(["--capture", "--help"]), Action::TooMany);
        assert_eq!(parse(["--capture", "--capture"]), Action::TooMany);
    }

    #[test]
    fn the_first_unknown_argument_is_reported() {
        assert_eq!(
            parse(["--bogus", "--capture"]),
            Action::Unknown("--bogus".into())
        );
        assert_eq!(
            parse(["--capture", "--bogus"]),
            Action::Unknown("--bogus".into())
        );
        assert_eq!(parse([""]), Action::Unknown(String::new()));
    }

    #[test]
    fn macos_process_serial_numbers_are_ignored() {
        // Older macOS launches from Finder add `-psn_<n>_<n>`; it must not stop the app.
        assert_eq!(parse(["-psn_0_12345"]), Action::Run);
        assert_eq!(parse(["-psn_0_12345", "--capture"]), Action::Capture);
    }

    #[test]
    fn usage_names_every_flag() {
        let at = "--capture-at=X,Y,W,H[,NAME]";
        for flag in ["--capture", at, "--help", "--version"] {
            assert!(USAGE.contains(flag));
        }
    }
}
