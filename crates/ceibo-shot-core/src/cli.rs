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
}

/// One-line usage, shown by `--help` and after an unknown argument.
pub const USAGE: &str = "usage: ceibo-shot [--capture | --help | --version]";

/// Parses the arguments after the program name. Exactly zero or one known flag is valid.
pub fn parse<I, S>(args: I) -> Action
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut args = args.into_iter();
    let Some(first) = args.next() else {
        return Action::Run;
    };
    if let Some(extra) = args.next() {
        return Action::Unknown(extra.as_ref().to_string());
    }
    match first.as_ref() {
        "--capture" => Action::Capture,
        "--help" | "-h" => Action::Help,
        "--version" | "-V" => Action::Version,
        other => Action::Unknown(other.to_string()),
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
    fn extra_arguments_are_rejected() {
        assert_eq!(
            parse(["--capture", "--help"]),
            Action::Unknown("--help".into())
        );
    }

    #[test]
    fn usage_names_every_flag() {
        for flag in ["--capture", "--help", "--version"] {
            assert!(USAGE.contains(flag));
        }
    }
}
