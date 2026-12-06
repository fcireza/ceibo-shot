//! Command line of `ceibo-shot` (S13): a pure function from arguments to an [`Action`].

/// What the process was asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// No arguments: start the tray app (or, if one is running, do nothing).
    Run,
    /// `--capture`: open the capture overlay, in the running instance if there is one.
    Capture,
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
pub const USAGE: &str = "usage: ceibo-shot [--capture | --help | --version]";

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
            other => return Action::Unknown(other.to_string()),
        });
    }
    match known.len() {
        0 => Action::Run,
        1 => known.remove(0),
        _ => Action::TooMany,
    }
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
        for flag in ["--capture", "--help", "--version"] {
            assert!(USAGE.contains(flag));
        }
    }
}
