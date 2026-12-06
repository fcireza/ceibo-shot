//! What is missing for Ceibo Shot to work, as the block at the top of Settings (S5): macOS
//! "Faltan permisos", Linux "Faltan requisitos", nothing on Windows. Probing the system
//! is the app's job; deciding which rows to show from the probe results is here.

use serde::Serialize;

use crate::shortcut::Platform;

/// The GNOME Shell extension's uuid (`gnome-extension/*/metadata.json`).
pub const GNOME_EXTENSION_UUID: &str = "ceibo-shot@fcireza.github.io";

/// The Linux session the app runs in. Meaningless on macOS and Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Session {
    pub wayland: bool,
    pub gnome: bool,
}

/// What the app found out. `None` is "could not tell": it never raises a row, so a failed probe
/// is not reported as a missing tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Probes {
    /// macOS: Screen Recording is granted.
    pub screen_recording: Option<bool>,
    /// Linux Wayland: the xdg-desktop-portal D-Bus name is owned or activatable.
    pub portal: Option<bool>,
    /// GNOME Wayland: the Ceibo Shot extension is installed and enabled.
    pub gnome_extension: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Permissions,
    Requirements,
}

/// The button a row offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    /// Open the System Settings pane of Screen Recording.
    OpenScreenRecording,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    pub id: &'static str,
    pub title: &'static str,
    /// Why it is needed and how to get it.
    pub help: &'static str,
    /// Commands that clear the row, one per line; the window offers to copy them.
    pub commands: Vec<String>,
    pub action: Option<Action>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Block {
    pub kind: Kind,
    pub title: &'static str,
    pub rows: Vec<Row>,
}

/// True when `XDG_CURRENT_DESKTOP` (a colon separated list, `ubuntu:GNOME`) names GNOME.
pub fn is_gnome(xdg_current_desktop: Option<&str>) -> bool {
    xdg_current_desktop.is_some_and(|d| {
        d.split(':')
            .any(|part| part.trim().eq_ignore_ascii_case("gnome"))
    })
}

/// Whether the GNOME Shell `state` of the extension (its `GetExtensionInfo` reply; absent when
/// the Shell does not know the uuid) means it is running.
pub fn extension_enabled(state: Option<f64>) -> bool {
    state == Some(1.0)
}

/// The block to show, or `None` when nothing is missing (the block disappears).
pub fn missing(platform: Platform, session: Session, probes: Probes) -> Option<Block> {
    let (kind, title, rows) = match platform {
        Platform::MacOs => {
            let mut rows = Vec::new();
            if probes.screen_recording == Some(false) {
                rows.push(screen_recording());
            }
            (Kind::Permissions, "Faltan permisos", rows)
        }
        Platform::Linux => {
            let mut rows = Vec::new();
            if session.wayland && probes.portal == Some(false) {
                rows.push(portal());
            }
            if session.wayland && session.gnome && probes.gnome_extension == Some(false) {
                rows.push(gnome_extension());
            }
            (Kind::Requirements, "Faltan requisitos", rows)
        }
        Platform::Windows => return None,
    };
    (!rows.is_empty()).then_some(Block { kind, title, rows })
}

fn screen_recording() -> Row {
    Row {
        id: "screen-recording",
        title: "Grabación de pantalla",
        help: "Necesario para capturar. Se activa en Ajustes del Sistema → Privacidad y seguridad.",
        commands: Vec::new(),
        action: Some(Action::OpenScreenRecording),
    }
}

fn portal() -> Row {
    Row {
        id: "xdg-desktop-portal",
        title: "xdg-desktop-portal",
        help: "Pide permiso para capturar la pantalla en Wayland. Instalalo con el backend de tu escritorio (en KDE, xdg-desktop-portal-kde):",
        commands: vec!["sudo apt install xdg-desktop-portal xdg-desktop-portal-gnome".to_string()],
        action: None,
    }
}

fn gnome_extension() -> Row {
    Row {
        id: "gnome-extension",
        title: "Extensión de GNOME para el atajo",
        help: "Registra el atajo en GNOME Wayland. Instalala y activala (después cerrá sesión y volvé a entrar):",
        commands: vec![
            format!(
                "gnome-extensions install --force ceibo-shot-gnome-extension-{}.zip",
                env!("CARGO_PKG_VERSION")
            ),
            format!("gnome-extensions enable {GNOME_EXTENSION_UUID}"),
        ],
        action: None,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use Platform::{Linux, MacOs, Windows};

    const X11: Session = Session {
        wayland: false,
        gnome: false,
    };
    const WAYLAND: Session = Session {
        wayland: true,
        gnome: false,
    };
    const GNOME_WAYLAND: Session = Session {
        wayland: true,
        gnome: true,
    };
    const GNOME_X11: Session = Session {
        wayland: false,
        gnome: true,
    };

    fn ids(block: &Option<Block>) -> Vec<&'static str> {
        block
            .as_ref()
            .map(|b| b.rows.iter().map(|r| r.id).collect())
            .unwrap_or_default()
    }

    fn all_missing() -> Probes {
        Probes {
            screen_recording: Some(false),
            portal: Some(false),
            gnome_extension: Some(false),
        }
    }

    fn all_present() -> Probes {
        Probes {
            screen_recording: Some(true),
            portal: Some(true),
            gnome_extension: Some(true),
        }
    }

    #[test]
    fn macos_lists_screen_recording_with_a_button_to_the_pane() {
        let block = missing(MacOs, X11, all_missing()).unwrap();
        assert_eq!(block.kind, Kind::Permissions);
        assert_eq!(block.title, "Faltan permisos");
        assert_eq!(block.rows.len(), 1);
        assert_eq!(block.rows[0].id, "screen-recording");
        assert_eq!(block.rows[0].title, "Grabación de pantalla");
        assert_eq!(
            block.rows[0].help,
            "Necesario para capturar. Se activa en Ajustes del Sistema → Privacidad y seguridad."
        );
        assert!(block.rows[0].commands.is_empty());
        assert_eq!(block.rows[0].action, Some(Action::OpenScreenRecording));
    }

    #[test]
    fn macos_with_the_permission_or_an_unknown_probe_shows_nothing() {
        assert_eq!(missing(MacOs, X11, all_present()), None);
        let unknown = Probes {
            screen_recording: None,
            ..all_missing()
        };
        assert_eq!(missing(MacOs, X11, unknown), None);
    }

    #[test]
    fn windows_has_no_block_whatever_the_probes_say() {
        assert_eq!(missing(Windows, X11, all_missing()), None);
        assert_eq!(missing(Windows, GNOME_WAYLAND, all_missing()), None);
    }

    #[test]
    fn linux_on_x11_needs_nothing() {
        assert_eq!(missing(Linux, X11, all_missing()), None);
        assert_eq!(missing(Linux, GNOME_X11, all_missing()), None);
    }

    #[test]
    fn a_wayland_session_without_the_portal_lists_it_with_how_to_install() {
        let block = missing(Linux, WAYLAND, all_missing()).unwrap();
        assert_eq!(block.kind, Kind::Requirements);
        assert_eq!(block.title, "Faltan requisitos");
        assert_eq!(ids(&Some(block.clone())), vec!["xdg-desktop-portal"]);
        assert_eq!(block.rows[0].action, None);
        assert!(block.rows[0]
            .help
            .starts_with("Pide permiso para capturar la pantalla en Wayland."));
        assert!(block.rows[0].help.contains("xdg-desktop-portal-kde"));
        assert_eq!(
            block.rows[0].commands,
            vec!["sudo apt install xdg-desktop-portal xdg-desktop-portal-gnome"]
        );
    }

    #[test]
    fn on_gnome_wayland_the_missing_extension_is_listed_after_the_portal() {
        let both = missing(Linux, GNOME_WAYLAND, all_missing());
        assert_eq!(ids(&both), vec!["xdg-desktop-portal", "gnome-extension"]);
        let only_extension = Probes {
            portal: Some(true),
            ..all_missing()
        };
        let block = missing(Linux, GNOME_WAYLAND, only_extension).unwrap();
        assert_eq!(ids(&Some(block.clone())), vec!["gnome-extension"]);
        assert_eq!(block.rows[0].action, None);
        assert_eq!(block.rows[0].title, "Extensión de GNOME para el atajo");
        assert_eq!(
            block.rows[0].commands,
            vec![
                format!(
                    "gnome-extensions install --force ceibo-shot-gnome-extension-{}.zip",
                    env!("CARGO_PKG_VERSION")
                ),
                "gnome-extensions enable ceibo-shot@fcireza.github.io".to_string(),
            ]
        );
    }

    #[test]
    fn wayland_without_gnome_does_not_ask_for_the_extension() {
        let only_extension = Probes {
            portal: Some(true),
            ..all_missing()
        };
        assert_eq!(missing(Linux, WAYLAND, only_extension), None);
    }

    #[test]
    fn linux_with_everything_or_unknown_probes_shows_nothing() {
        assert_eq!(missing(Linux, GNOME_WAYLAND, all_present()), None);
        assert_eq!(missing(Linux, GNOME_WAYLAND, Probes::default()), None);
    }

    #[test]
    fn the_block_serializes_for_the_webview() {
        let block = missing(MacOs, X11, all_missing()).unwrap();
        let v = serde_json::to_value(&block).unwrap();
        assert_eq!(v["kind"], "permissions");
        assert_eq!(v["rows"][0]["action"], "open-screen-recording");
        let linux = serde_json::to_value(missing(Linux, WAYLAND, all_missing())).unwrap();
        assert_eq!(linux["kind"], "requirements");
        assert!(linux["rows"][0]["action"].is_null());
        assert_eq!(
            linux["rows"][0]["commands"][0],
            "sudo apt install xdg-desktop-portal xdg-desktop-portal-gnome"
        );
    }

    #[test]
    fn only_the_enabled_state_counts_as_an_enabled_extension() {
        // GNOME Shell ExtensionState: 1 ENABLED, 2 DISABLED, 3 ERROR, 4 OUT_OF_DATE,
        // 5 DOWNLOADING, 6 INITIALIZED, 7 DISABLING, 99 UNINSTALLED.
        assert!(extension_enabled(Some(1.0)));
        for state in [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 99.0, 0.0] {
            assert!(!extension_enabled(Some(state)), "{state}");
        }
        // Shell does not know the extension (not installed, or installed after login).
        assert!(!extension_enabled(None));
    }

    #[test]
    fn gnome_is_found_in_the_desktop_list() {
        assert!(is_gnome(Some("GNOME")));
        assert!(is_gnome(Some("ubuntu:GNOME")));
        assert!(is_gnome(Some("gnome")));
        assert!(!is_gnome(Some("KDE")));
        assert!(!is_gnome(Some("X-Cinnamon")));
        assert!(!is_gnome(Some("GNOME-Flashback:Unity")));
        assert!(!is_gnome(Some("")));
        assert!(!is_gnome(None));
    }
}
