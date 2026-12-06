//! "Show the folder after saving" (S6): the command that shows a saved file in the system file
//! manager. Spawning it is the app's job; which command and arguments is decided here.

use std::ffi::OsString;
use std::path::Path;

use crate::shortcut::Platform;

/// A program to run with its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub program: &'static str,
    pub args: Vec<OsString>,
    /// Windows only: `args` are passed to Explorer exactly as written, with no re-quoting.
    pub raw_args: bool,
}

/// Shows `file`: Finder with it selected (macOS), Explorer with it selected (Windows) or the
/// file manager on its folder (Linux, which has no standard way to select a file).
pub fn command(platform: Platform, file: &Path) -> Command {
    match platform {
        Platform::MacOs => Command {
            program: "open",
            args: vec!["-R".into(), file.as_os_str().to_owned()],
            raw_args: false,
        },
        Platform::Windows => {
            // Explorer reads `/` as something else and needs the path quoted after the comma,
            // so the argument is built by hand and passed raw.
            let native = file.to_string_lossy().replace('/', "\\");
            Command {
                program: "explorer",
                args: vec![format!("/select,\"{native}\"").into()],
                raw_args: true,
            }
        }
        Platform::Linux => {
            let folder = file
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(file);
            Command {
                program: "xdg-open",
                args: vec![folder.as_os_str().to_owned()],
                raw_args: false,
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use Platform::{Linux, MacOs, Windows};

    #[test]
    fn macos_reveals_the_file_in_finder() {
        let c = command(MacOs, Path::new("/Users/ana/Pictures/Ceibo Shot/a b.png"));
        assert_eq!(c.program, "open");
        assert_eq!(
            c.args,
            vec![
                OsString::from("-R"),
                OsString::from("/Users/ana/Pictures/Ceibo Shot/a b.png")
            ]
        );
        assert!(!c.raw_args);
    }

    #[test]
    fn windows_selects_the_file_in_explorer_with_native_separators() {
        let want = vec![OsString::from(
            "/select,\"C:\\Users\\ana\\Pictures\\Ceibo Shot\\a b.png\"",
        )];
        for path in [
            "C:/Users/ana/Pictures/Ceibo Shot/a b.png",
            "C:\\Users\\ana\\Pictures\\Ceibo Shot\\a b.png",
        ] {
            let c = command(Windows, Path::new(path));
            assert_eq!(c.program, "explorer");
            assert_eq!(c.args, want);
            assert!(c.raw_args);
        }
    }

    #[test]
    fn a_windows_path_with_shell_characters_stays_inside_the_quoted_argument() {
        let c = command(
            Windows,
            Path::new("C:/Users/ana/Ceibo & Co (1)/a&b (2).png"),
        );
        assert_eq!(
            c.args,
            vec![OsString::from(
                "/select,\"C:\\Users\\ana\\Ceibo & Co (1)\\a&b (2).png\""
            )]
        );
        assert!(c.raw_args);
    }

    #[test]
    fn linux_opens_the_folder_of_the_file() {
        let c = command(Linux, Path::new("/home/ana/Pictures/Ceibo Shot/a b.png"));
        assert_eq!(c.program, "xdg-open");
        assert_eq!(
            c.args,
            vec![OsString::from("/home/ana/Pictures/Ceibo Shot")]
        );
        assert!(!c.raw_args);
        // A bare file name has no folder to open: open the path itself.
        assert_eq!(
            command(Linux, Path::new("a.png")).args,
            vec![OsString::from("a.png")]
        );
    }
}
