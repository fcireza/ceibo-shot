//! What is missing for Ceibo Shot to work, as the block at the top of Settings (S5): macOS
//! "Faltan permisos", Linux "Faltan requisitos", nothing on Windows. Probing the system
//! is the app's job; deciding which rows to show from the probe results is here.

use serde::Serialize;

use crate::shortcut::Platform;

/// The GNOME Shell extension's uuid (`gnome-extension/*/metadata.json`).
pub const GNOME_EXTENSION_UUID: &str = "ceibo-shot@fcireza.github.io";

/// Where the `.deb`, `.rpm` and AUR packages put the extension.
pub const PACKAGED_EXTENSION_METADATA: &str =
    "/usr/share/gnome-shell/extensions/ceibo-shot@fcireza.github.io/metadata.json";

/// The Linux session the app runs in. Meaningless on macOS and Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Session {
    pub wayland: bool,
    pub gnome: bool,
    pub kde: bool,
    /// The package manager family, from `/etc/os-release`; `None` when unknown.
    pub distro: Option<Distro>,
}

/// The Linux distribution families whose install command Ceibo Shot knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distro {
    /// Debian, Ubuntu and derivatives (`apt`).
    Debian,
    /// Fedora, RHEL and derivatives (`dnf`).
    Fedora,
    /// Arch and derivatives (`pacman`).
    Arch,
}

/// The desktop whose portal backend is installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Desktop {
    Gnome,
    Kde,
}

/// How long a probe may take before it counts as "could not tell".
pub const PROBE_TIMEOUT_MS: u64 = 2000;

/// How long a D-Bus call inside a probe thread may wait for its answer. Shorter than
/// [`PROBE_TIMEOUT_MS`] so the thread ends (and sends "unknown") before the outer wait gives up.
pub const PROBE_CALL_TIMEOUT_MS: u64 = 1800;

/// Runs `future` on the current thread until it finishes or `timeout` passes. At the deadline the
/// future is dropped (a call that never answers is cancelled and its resources released) and the
/// result is `None`. Plain std: the waker unparks this thread, so futures driven by their own
/// reactor threads (zbus with async-io) work as with any `block_on`.
pub fn block_on_until<F: std::future::Future>(
    future: F,
    timeout: std::time::Duration,
) -> Option<F::Output> {
    use std::sync::Arc;
    use std::task::{Context, Poll, Wake, Waker};
    use std::time::Instant;

    struct Unpark(std::thread::Thread);
    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
        fn wake_by_ref(self: &Arc<Self>) {
            self.0.unpark();
        }
    }

    let deadline = Instant::now() + timeout;
    let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        if let Poll::Ready(out) = future.as_mut().poll(&mut cx) {
            return Some(out);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return None;
        }
        std::thread::park_timeout(left);
    }
}

/// Runs `work` on a thread of its own and waits up to `limit` for its result. A result that
/// comes later is handed to `late`, on that thread; it is never dropped unseen.
pub fn within<T: Send + 'static>(
    limit: std::time::Duration,
    work: impl FnOnce() -> T + Send + 'static,
    late: impl FnOnce(T) + Send + 'static,
) -> Option<T> {
    // No buffer: a send succeeds only if the caller takes the value.
    let (tx, rx) = std::sync::mpsc::sync_channel(0);
    std::thread::spawn(move || {
        if let Err(std::sync::mpsc::SendError(result)) = tx.send(work()) {
            late(result);
        }
    });
    rx.recv_timeout(limit).ok()
}

/// A probe result that may have timed out (outer `None`) is unknown, never "missing".
pub fn bounded(result: Option<Option<bool>>) -> Option<bool> {
    result.flatten()
}

/// The distribution family from the text of `/etc/os-release`: `ID` first, then each word of
/// `ID_LIKE`.
pub fn distro_from_os_release(text: &str) -> Option<Distro> {
    let value = |key: &str| {
        text.lines().find_map(|line| {
            line.strip_prefix(key)
                .and_then(|rest| rest.strip_prefix('='))
                .map(|v| v.trim().trim_matches(|c| c == '"' || c == '\'').to_string())
        })
    };
    let id = value("ID").unwrap_or_default();
    let like = value("ID_LIKE").unwrap_or_default();
    std::iter::once(id.as_str())
        .chain(like.split_whitespace())
        .find_map(|word| match word.to_ascii_lowercase().as_str() {
            "debian" | "ubuntu" => Some(Distro::Debian),
            "fedora" | "rhel" => Some(Distro::Fedora),
            "arch" => Some(Distro::Arch),
            _ => None,
        })
}

/// True when `XDG_CURRENT_DESKTOP` names KDE.
pub fn is_kde(xdg_current_desktop: Option<&str>) -> bool {
    xdg_current_desktop.is_some_and(|d| {
        d.split(':')
            .any(|part| part.trim().eq_ignore_ascii_case("kde"))
    })
}

/// The command that installs the portal and its backend, or `None` when the distribution or the
/// desktop is unknown (the row then shows only the help text).
pub fn portal_install_command(distro: Option<Distro>, desktop: Option<Desktop>) -> Option<String> {
    let install = match distro? {
        Distro::Debian => "sudo apt install",
        Distro::Fedora => "sudo dnf install",
        Distro::Arch => "sudo pacman -S",
    };
    let backend = match desktop? {
        Desktop::Gnome => "xdg-desktop-portal-gnome",
        Desktop::Kde => "xdg-desktop-portal-kde",
    };
    Some(format!("{install} xdg-desktop-portal {backend}"))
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
    /// Linux: a package installed the extension system wide ([`PACKAGED_EXTENSION_METADATA`]).
    pub extension_packaged: bool,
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
                rows.push(portal(session));
            }
            if session.wayland && session.gnome && probes.gnome_extension == Some(false) {
                rows.push(gnome_extension(probes.extension_packaged));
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

fn portal(session: Session) -> Row {
    let desktop = if session.gnome {
        Some(Desktop::Gnome)
    } else if session.kde {
        Some(Desktop::Kde)
    } else {
        None
    };
    let command = portal_install_command(session.distro, desktop);
    Row {
        id: "xdg-desktop-portal",
        title: "xdg-desktop-portal",
        help: if command.is_some() {
            "Pide permiso para capturar la pantalla en Wayland. Instalalo con el backend de tu escritorio:"
        } else {
            "Pide permiso para capturar la pantalla en Wayland. Instalá xdg-desktop-portal y el backend de tu escritorio (xdg-desktop-portal-gnome en GNOME, xdg-desktop-portal-kde en KDE) con el gestor de paquetes de tu distribución."
        },
        commands: command.into_iter().collect(),
        action: None,
    }
}

fn gnome_extension(packaged: bool) -> Row {
    let enable = format!("gnome-extensions enable {GNOME_EXTENSION_UUID}");
    if packaged {
        return Row {
            id: "gnome-extension",
            title: "Extensión de GNOME para el atajo",
            help: "Vino con el paquete: cerrá sesión, volvé a entrar y abrí Ceibo Shot. Si la desactivaste, activala:",
            commands: vec![enable],
            action: None,
        };
    }
    Row {
        id: "gnome-extension",
        title: "Extensión de GNOME para el atajo",
        help: "Registra el atajo en GNOME Wayland. Instalala y activala (después cerrá sesión y volvé a entrar):",
        commands: vec![
            format!(
                "gnome-extensions install --force ceibo-shot-gnome-extension-{}.zip",
                env!("CARGO_PKG_VERSION")
            ),
            enable,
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
        kde: false,
        distro: None,
    };
    const WAYLAND: Session = Session {
        wayland: true,
        gnome: false,
        kde: false,
        distro: None,
    };
    const GNOME_WAYLAND: Session = Session {
        wayland: true,
        gnome: true,
        kde: false,
        distro: Some(Distro::Debian),
    };
    const GNOME_X11: Session = Session {
        wayland: false,
        gnome: true,
        kde: false,
        distro: Some(Distro::Debian),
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
            extension_packaged: false,
        }
    }

    fn all_present() -> Probes {
        Probes {
            screen_recording: Some(true),
            portal: Some(true),
            gnome_extension: Some(true),
            extension_packaged: false,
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
        let block = missing(Linux, GNOME_WAYLAND, all_missing()).unwrap();
        assert_eq!(block.kind, Kind::Requirements);
        assert_eq!(block.title, "Faltan requisitos");
        assert_eq!(block.rows[0].id, "xdg-desktop-portal");
        assert_eq!(block.rows[0].action, None);
        assert!(block.rows[0]
            .help
            .starts_with("Pide permiso para capturar la pantalla en Wayland."));
        assert_eq!(
            block.rows[0].commands,
            vec!["sudo apt install xdg-desktop-portal xdg-desktop-portal-gnome"]
        );
    }

    #[test]
    fn the_portal_command_follows_the_distribution_and_the_desktop() {
        use Desktop::{Gnome, Kde};
        let cases = [
            (
                Distro::Debian,
                Gnome,
                "sudo apt install xdg-desktop-portal xdg-desktop-portal-gnome",
            ),
            (
                Distro::Debian,
                Kde,
                "sudo apt install xdg-desktop-portal xdg-desktop-portal-kde",
            ),
            (
                Distro::Fedora,
                Gnome,
                "sudo dnf install xdg-desktop-portal xdg-desktop-portal-gnome",
            ),
            (
                Distro::Fedora,
                Kde,
                "sudo dnf install xdg-desktop-portal xdg-desktop-portal-kde",
            ),
            (
                Distro::Arch,
                Gnome,
                "sudo pacman -S xdg-desktop-portal xdg-desktop-portal-gnome",
            ),
            (
                Distro::Arch,
                Kde,
                "sudo pacman -S xdg-desktop-portal xdg-desktop-portal-kde",
            ),
        ];
        for (distro, desktop, want) in cases {
            assert_eq!(
                portal_install_command(Some(distro), Some(desktop)).as_deref(),
                Some(want)
            );
        }
        assert_eq!(portal_install_command(None, Some(Gnome)), None);
        assert_eq!(portal_install_command(Some(Distro::Arch), None), None);
        assert_eq!(portal_install_command(None, None), None);
    }

    #[test]
    fn a_kde_wayland_session_gets_the_kde_backend_for_its_distribution() {
        let kde = Session {
            wayland: true,
            gnome: false,
            kde: true,
            distro: Some(Distro::Fedora),
        };
        let block = missing(Linux, kde, all_missing()).unwrap();
        assert_eq!(
            block.rows[0].commands,
            vec!["sudo dnf install xdg-desktop-portal xdg-desktop-portal-kde"]
        );
    }

    #[test]
    fn an_unknown_distribution_or_desktop_has_no_command_only_the_help_text() {
        let unknown_distro = Session {
            distro: None,
            ..GNOME_WAYLAND
        };
        let unknown_desktop = Session {
            gnome: false,
            ..GNOME_WAYLAND
        };
        for session in [unknown_distro, unknown_desktop, WAYLAND] {
            let block = missing(Linux, session, all_missing()).unwrap();
            let row = &block.rows[0];
            assert_eq!(row.id, "xdg-desktop-portal");
            assert!(row.commands.is_empty());
            assert!(row.help.contains("xdg-desktop-portal-gnome"));
            assert!(row.help.contains("xdg-desktop-portal-kde"));
            assert!(!row.help.ends_with(':'));
        }
    }

    #[test]
    fn os_release_names_the_distribution_by_id_or_id_like() {
        let cases = [
            ("ID=debian\n", Some(Distro::Debian)),
            (
                "NAME=\"Ubuntu\"\nID=ubuntu\nID_LIKE=debian\n",
                Some(Distro::Debian),
            ),
            (
                "ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n",
                Some(Distro::Debian),
            ),
            ("ID=fedora\n", Some(Distro::Fedora)),
            (
                "ID=\"rocky\"\nID_LIKE=\"rhel centos fedora\"\n",
                Some(Distro::Fedora),
            ),
            ("ID=arch\n", Some(Distro::Arch)),
            ("ID=manjaro\nID_LIKE=arch\n", Some(Distro::Arch)),
            ("ID=opensuse-tumbleweed\nID_LIKE=\"opensuse suse\"\n", None),
            ("ID=alpine\n", None),
            ("", None),
        ];
        for (text, want) in cases {
            assert_eq!(distro_from_os_release(text), want, "{text}");
        }
    }

    #[test]
    fn kde_is_found_in_the_desktop_list() {
        assert!(is_kde(Some("KDE")));
        assert!(is_kde(Some("plasma:KDE")));
        assert!(is_kde(Some("kde")));
        assert!(!is_kde(Some("GNOME")));
        assert!(!is_kde(Some("")));
        assert!(!is_kde(None));
    }

    #[test]
    fn a_probe_that_timed_out_is_unknown() {
        assert_eq!(bounded(Some(Some(true))), Some(true));
        assert_eq!(bounded(Some(Some(false))), Some(false));
        assert_eq!(bounded(Some(None)), None);
        assert_eq!(bounded(None), None);
        assert_eq!(
            missing(
                Linux,
                GNOME_WAYLAND,
                Probes {
                    portal: bounded(None),
                    gnome_extension: bounded(None),
                    screen_recording: None,
                    extension_packaged: false,
                }
            ),
            None
        );
        const { assert!(PROBE_TIMEOUT_MS >= 1000 && PROBE_TIMEOUT_MS <= 3000) };
    }

    #[test]
    fn a_call_that_never_answers_is_dropped_at_the_deadline() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        struct Flag(Arc<AtomicBool>);
        impl Drop for Flag {
            fn drop(&mut self) {
                self.0.store(true, Ordering::SeqCst);
            }
        }
        let dropped = Arc::new(AtomicBool::new(false));
        let flag = Flag(dropped.clone());
        let started = std::time::Instant::now();
        let out = block_on_until(
            async move {
                let _flag = flag;
                std::future::pending::<Option<bool>>().await
            },
            std::time::Duration::from_millis(50),
        );
        assert_eq!(out, None);
        assert!(dropped.load(Ordering::SeqCst), "the future must be dropped");
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }

    #[test]
    fn an_answer_inside_the_deadline_is_returned() {
        let long = std::time::Duration::from_secs(5);
        assert_eq!(block_on_until(async { Some(true) }, long), Some(Some(true)));
        assert_eq!(block_on_until(async { None::<bool> }, long), Some(None));
    }

    #[test]
    fn a_future_woken_from_another_thread_is_polled_again() {
        use std::sync::{Arc, Mutex};
        use std::task::{Poll, Waker};
        let slot: Arc<Mutex<(bool, Option<Waker>)>> = Arc::new(Mutex::new((false, None)));
        let other = slot.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(30));
            let mut g = other.lock().unwrap();
            g.0 = true;
            if let Some(w) = g.1.take() {
                w.wake();
            }
        });
        let fut = std::future::poll_fn(move |cx| {
            let mut g = slot.lock().unwrap();
            if g.0 {
                Poll::Ready(7)
            } else {
                g.1 = Some(cx.waker().clone());
                Poll::Pending
            }
        });
        assert_eq!(
            block_on_until(fut, std::time::Duration::from_secs(5)),
            Some(7)
        );
    }

    #[test]
    fn the_call_timeout_ends_the_thread_before_the_outer_wait_gives_up() {
        const { assert!(PROBE_CALL_TIMEOUT_MS < PROBE_TIMEOUT_MS) };
        const { assert!(PROBE_CALL_TIMEOUT_MS >= 500) };
    }

    #[test]
    fn macos_with_the_linux_probes_absent_and_the_permission_granted_shows_nothing() {
        let probes = Probes {
            screen_recording: Some(true),
            portal: Some(false),
            gnome_extension: Some(false),
            extension_packaged: false,
        };
        assert_eq!(missing(MacOs, X11, probes), None);
        assert_eq!(missing(MacOs, GNOME_WAYLAND, probes), None);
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
    fn a_packaged_extension_asks_to_log_in_again_instead_of_installing_the_zip() {
        let packaged = Probes {
            portal: Some(true),
            extension_packaged: true,
            ..all_missing()
        };
        let block = missing(Linux, GNOME_WAYLAND, packaged).unwrap();
        assert_eq!(ids(&Some(block.clone())), vec!["gnome-extension"]);
        assert_eq!(block.rows[0].title, "Extensión de GNOME para el atajo");
        assert_eq!(
            block.rows[0].help,
            "Vino con el paquete: cerrá sesión, volvé a entrar y abrí Ceibo Shot. Si la desactivaste, activala:"
        );
        assert_eq!(
            block.rows[0].commands,
            vec!["gnome-extensions enable ceibo-shot@fcireza.github.io"]
        );
        assert!(PACKAGED_EXTENSION_METADATA.contains(GNOME_EXTENSION_UUID));
        let enabled = Probes {
            gnome_extension: Some(true),
            ..packaged
        };
        assert_eq!(missing(Linux, GNOME_WAYLAND, enabled), None);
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
        let linux = serde_json::to_value(missing(Linux, GNOME_WAYLAND, all_missing())).unwrap();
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

    #[test]
    fn an_answer_in_time_is_returned_and_is_not_late() {
        let (late, seen) = std::sync::mpsc::channel();
        let limit = std::time::Duration::from_secs(5);
        let answer = within(limit, || 7, move |n: i32| late.send(n).expect("receiver"));
        assert_eq!(answer, Some(7));
        // The sender is dropped without having sent anything.
        assert!(seen.recv().is_err());
    }

    #[test]
    fn an_answer_after_the_limit_goes_to_late_only() {
        let (release, wait) = std::sync::mpsc::channel::<()>();
        let (late, seen) = std::sync::mpsc::channel();
        let answer = within(
            std::time::Duration::from_millis(10),
            move || {
                wait.recv().expect("released");
                7
            },
            move |n: i32| late.send(n).expect("receiver"),
        );
        assert_eq!(answer, None);
        release.send(()).expect("worker");
        assert_eq!(seen.recv_timeout(std::time::Duration::from_secs(5)), Ok(7));
    }
}
