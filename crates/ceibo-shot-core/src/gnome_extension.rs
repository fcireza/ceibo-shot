//! GNOME Wayland: the app enables the packaged extension once, at the first start where GNOME
//! Shell knows it, and remembers that it did, so a person who disables it later is respected.
//! The D-Bus calls are the app's; deciding what to do with the answers is here.

use crate::requirements::extension_enabled;

/// Marker file in the app config dir: the extension was enabled once. It is not part of the
/// settings, so saving or restoring them cannot lose it.
pub const MARKER_FILE: &str = "gnome-extension-enabled";

/// What to do at this start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Change and remember nothing: a later start decides again.
    Wait,
    /// Already enabled: remember it.
    Remember,
    /// Call `EnableExtension`, and remember it when GNOME Shell accepts.
    Enable,
}

/// `user_extensions` is GNOME's global switch (`None`: could not tell) and `state` the
/// extension's `GetExtensionInfo` state (`None`: GNOME Shell does not know it yet).
pub fn step(user_extensions: Option<bool>, state: Option<f64>) -> Step {
    match (user_extensions, state) {
        (Some(true), Some(_)) if extension_enabled(state) => Step::Remember,
        (Some(true), Some(_)) => Step::Enable,
        _ => Step::Wait,
    }
}

/// Whether this start has anything to ask GNOME Shell: a GNOME Wayland session that has not
/// enabled the extension before. On X11 the app registers the shortcut itself.
pub fn pending(wayland: bool, gnome: bool, done: bool) -> bool {
    wayland && gnome && !done
}

/// What the extension exports on GNOME Shell's own bus name in a Wayland session: the picture
/// of the monitor under the pointer for the app, `(iiiis)` for x, y, width, height and the file
/// name (`gnome-extension/.../capture.js` has the same names).
pub const OBJECT_PATH: &str = "/dev/fcireza/CeiboShot/Extension";
pub const INTERFACE: &str = "dev.fcireza.CeiboShot.Extension";
pub const TAKE_PICTURE: &str = "TakePicture";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_known_disabled_extension_is_enabled() {
        // DISABLED, ERROR, OUT_OF_DATE, INITIALIZED, DISABLING.
        for state in [2.0, 3.0, 4.0, 6.0, 7.0] {
            assert_eq!(step(Some(true), Some(state)), Step::Enable, "{state}");
        }
    }

    #[test]
    fn an_enabled_extension_is_only_remembered() {
        assert_eq!(step(Some(true), Some(1.0)), Step::Remember);
    }

    #[test]
    fn a_shell_that_does_not_know_it_yet_is_asked_again_later() {
        assert_eq!(step(Some(true), None), Step::Wait);
    }

    #[test]
    fn the_global_switch_off_or_unknown_changes_and_remembers_nothing() {
        for switch in [Some(false), None] {
            for state in [None, Some(1.0), Some(2.0), Some(6.0)] {
                assert_eq!(step(switch, state), Step::Wait, "{switch:?} {state:?}");
            }
        }
    }

    #[test]
    fn only_a_gnome_wayland_session_that_has_not_done_it_asks_the_shell() {
        assert!(pending(true, true, false));
        assert!(!pending(true, true, true), "done once: never again");
        assert!(!pending(false, true, false), "GNOME X11");
        assert!(!pending(true, false, false), "another desktop");
        assert!(!pending(false, false, false));
    }

    #[test]
    fn the_app_and_the_extension_agree_on_the_dbus_names() {
        let js = include_str!("../../../gnome-extension/ceibo-shot@fcireza.github.io/capture.js");
        for name in [OBJECT_PATH, INTERFACE, TAKE_PICTURE] {
            assert!(js.contains(name), "{name}");
        }
        // The extension answers only the process holding the name the single-instance plugin
        // claims: `<identifier>.SingleInstance`.
        let conf = include_str!("../../ceibo-shot-app/tauri.conf.json");
        let identifier = conf
            .split_once("\"identifier\": \"")
            .and_then(|(_, rest)| rest.split_once('"'))
            .map(|(identifier, _)| identifier)
            .expect("identifier");
        assert!(js.contains(&format!("'{identifier}.SingleInstance'")));
    }
}
