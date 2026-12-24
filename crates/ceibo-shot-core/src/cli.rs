//! Command line of `ceibo-shot` (S13): a pure function from arguments to an [`Action`].

use crate::monitor::Area;

/// What the process was asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// No arguments: start the tray app (or, if one is running, do nothing).
    Run,
    /// `--capture`: open the capture overlay, in the running instance if there is one.
    Capture,
    /// `--capture-at=X,Y,W,H`: `--capture` of the monitor at that GNOME Shell rectangle (sent by
    /// the GNOME extension; only Wayland uses it).
    CaptureAt(Area),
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
pub const USAGE: &str = "usage: ceibo-shot [--capture | --capture-at=X,Y,W,H | --help | --version]";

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
            other => match other.strip_prefix("--capture-at=").and_then(area) {
                Some(area) => Action::CaptureAt(area),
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

/// `X,Y,W,H`: a signed origin and a non-zero size.
fn area(value: &str) -> Option<Area> {
    let mut parts = value.split(',');
    let area = Area {
        x: parts.next()?.parse().ok()?,
        y: parts.next()?.parse().ok()?,
        width: parts.next()?.parse().ok().filter(|&w| w > 0)?,
        height: parts.next()?.parse().ok().filter(|&h| h > 0)?,
    };
    parts.next().is_none().then_some(area)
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
            Action::CaptureAt(Area {
                x,
                y,
                width,
                height,
            })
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
        for flag in ["--capture", "--capture-at=X,Y,W,H", "--help", "--version"] {
            assert!(USAGE.contains(flag));
        }
    }
}
