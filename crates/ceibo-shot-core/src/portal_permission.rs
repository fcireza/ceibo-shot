//! The app's own screenshot permission on GNOME Wayland. GNOME Shell shows the portal's access
//! dialog only for the focused app, so a tray app is refused with nothing stored; the app
//! stores the permission itself. This module decides for which id, and whether it may.

/// The store's `screenshot` entry: the permissions of each app id.
pub type Entries = std::collections::HashMap<String, Vec<String>>;

/// The permission store's error for a table or id that does not exist yet.
pub const STORE_NOT_FOUND: &str = "org.freedesktop.portal.Error.NotFound";

/// The ids of Ceibo Shot: its launcher entry in the packages (and at login), and in the tarball,
/// the AUR package and Homebrew. Started from a program that gives its children no unit of
/// their own, the process has that program's id, which must not get the permission.
const OWN_IDS: [&str; 2] = ["Ceibo Shot", "ceibo-shot"];

/// The app id xdg-desktop-portal gives a host process with this `/proc/<pid>/cgroup` text, or
/// `None` when it gives the empty id or when in doubt. It takes the systemd user unit as
/// `sd_pid_get_user_unit` does, then parses it as `xdp-app-info-host.c` does (1.18 to 1.20).
pub fn app_id(cgroup: &str) -> Option<String> {
    app_id_of_unit(user_unit(cgroup)?)
}

/// Whether `app_id` is one of Ceibo Shot's.
pub fn is_own(app_id: &str) -> bool {
    OWN_IDS.contains(&app_id)
}

/// Whether to store the permission for `app_id`. `lookup` is the store's answer for the
/// `screenshot` entry, or the D-Bus name of the error. A `no` under either of our ids counts.
pub fn may_store(app_id: &str, lookup: Result<&Entries, &str>) -> bool {
    is_own(app_id)
        && match lookup {
            Ok(entries) => {
                let refused = |id: &&str| {
                    entries
                        .get(*id)
                        .is_some_and(|stored| stored.iter().any(|p| p == "no"))
                };
                !entries.contains_key(app_id) && !OWN_IDS.iter().any(refused)
            }
            Err(name) => name == STORE_NOT_FOUND,
        }
}

/// The unit below the user manager (or session scope), past its slices.
fn user_unit(cgroup: &str) -> Option<&str> {
    let line = |wanted: fn(&str, &str) -> bool| {
        cgroup.lines().find_map(|line| {
            let (hierarchy, rest) = line.split_once(':')?;
            let (controller, path) = rest.split_once(':')?;
            wanted(hierarchy, controller).then_some(path)
        })
    };
    let path = line(|_, controller| controller == "name=systemd")
        .or_else(|| line(|hierarchy, controller| hierarchy == "0" && controller.is_empty()))?;
    let mut parts = path
        .split('/')
        .filter(|part| !part.is_empty())
        .skip_while(|part| part.ends_with(".slice"));
    let manager = parts.next()?;
    let user_manager = manager.starts_with("user@") && manager.ends_with(".service");
    let session = manager.starts_with("session-") && manager.ends_with(".scope");
    if !user_manager && !session {
        return None;
    }
    let unit = parts.find(|part| !part.ends_with(".slice"))?;
    Some(unit.strip_prefix('_').unwrap_or(unit))
}

fn app_id_of_unit(unit: &str) -> Option<String> {
    let valid = |b: u8| b.is_ascii_alphanumeric() || b":-_.\\@".contains(&b);
    if unit.len() >= 256 || !unit.bytes().all(valid) {
        return None;
    }
    let rest = unit.strip_prefix("app-")?;
    let escaped = if let Some(name) = rest.strip_suffix(".service") {
        if name.ends_with('@') {
            return None; // a template, not a unit
        }
        let name = without_launcher(name);
        name.strip_suffix("-autostart")
            .or_else(|| {
                let (body, instance) = name.rsplit_once('@')?;
                instance
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric())
                    .then_some(body)
            })
            .filter(|body| !body.is_empty())
            .unwrap_or(name)
    } else {
        let (body, random) = rest.strip_suffix(".scope")?.rsplit_once('-')?;
        if !random.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return None;
        }
        without_launcher(body)
    };
    unescape(escaped).filter(|id| !id.is_empty())
}

/// Drops the optional `<launcher>-` (one alphanumeric word) when something is left after it.
fn without_launcher(name: &str) -> &str {
    match name.split_once('-') {
        Some((launcher, rest))
            if !launcher.is_empty()
                && launcher.bytes().all(|b| b.is_ascii_alphanumeric())
                && !rest.is_empty() =>
        {
            rest
        }
        _ => name,
    }
}

/// systemd's `\xHH` escapes; any other backslash, a NUL or invalid UTF-8 is doubt.
fn unescape(escaped: &str) -> Option<String> {
    let mut parts = escaped.split('\\');
    let mut out = parts.next()?.as_bytes().to_vec();
    for part in parts {
        let hex = part.strip_prefix('x')?.get(..2)?;
        if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        out.push(u8::from_str_radix(hex, 16).ok().filter(|&byte| byte != 0)?);
        out.extend_from_slice(part.get(3..)?.as_bytes());
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unified(unit_path: &str) -> String {
        format!("0::/user.slice/user-1000.slice/user@1000.service/{unit_path}\n")
    }

    fn id(unit_path: &str) -> Option<String> {
        app_id(&unified(unit_path))
    }

    #[test]
    fn scopes_and_services_give_the_id_the_portal_computes() {
        let cases = [
            (
                r"app.slice/app-gnome-Ceibo\x20Shot-1234.scope",
                "Ceibo Shot",
            ),
            (r"app.slice/app-Ceibo\x20Shot-1234.scope", "Ceibo Shot"),
            (
                r"app.slice/app-Ceibo\x20Shot@autostart.service",
                "Ceibo Shot",
            ),
            (
                r"app.slice/app-gnome-Ceibo\x20Shot@1a2b.service",
                "Ceibo Shot",
            ),
            (r"app.slice/app-gnome-Ceibo\x20Shot.service", "Ceibo Shot"),
            (
                r"app.slice/app-flatpak-org.a.B-autostart.service",
                "org.a.B",
            ),
            (
                r"app.slice/app-gnome-org.gnome.Evolution\x2dalarm\x2dnotify-2437.scope",
                "org.gnome.Evolution-alarm-notify",
            ),
            // The launcher is one alphanumeric word; the random part is after the last '-'.
            ("app.slice/app-ceibo-shot-12.scope", "shot"),
            ("app.slice/app-gnome-a-b-12.scope", "a-b"),
            ("app.slice/app-gnome-12.scope", "gnome"),
            // A sub-cgroup of the unit does not change the unit.
            ("app.slice/app-x.slice/app-gnome-y-1.scope/child", "y"),
        ];
        for (path, want) in cases {
            assert_eq!(id(path).as_deref(), Some(want), "{path}");
        }
    }

    #[test]
    fn units_the_portal_gives_no_id_have_none() {
        for path in [
            "app.slice/vte-spawn-1234.scope",
            r"session.slice/org.gnome.Shell@wayland.service",
            "app.slice/ceibo-shot.service",
            "app.slice/app-gnome.scope",
            // The portal's user unit is never a slice.
            "app.slice/app-gnome-y-1.slice",
            "",
        ] {
            assert_eq!(id(path), None, "{path}");
        }
    }

    #[test]
    fn in_doubt_there_is_no_id() {
        for path in [
            r"app.slice/app-gnome-a\qb-1.scope",
            r"app.slice/app-gnome-a\x2-1.scope",
            r"app.slice/app-gnome-a\x00-1.scope",
            r"app.slice/app-gnome-a\xff-1.scope",
            "app.slice/app-gnome-a b-1.scope",
            "app.slice/app-gnome-á-1.scope",
        ] {
            assert_eq!(id(path), None, "{path}");
        }
        let long = format!("app.slice/app-gnome-{}-1.scope", "a".repeat(260));
        assert_eq!(id(&long), None);
    }

    #[test]
    fn only_a_unit_of_the_user_manager_or_a_session_counts() {
        for text in [
            "0::/system.slice/app-gnome-y-1.scope\n",
            "0::/app-gnome-y-1.scope\n",
            "0::/user.slice/user-1000.slice/session-2.scope\n",
            "1:cpu:/user.slice/user-1000.slice/user@1000.service/app-gnome-y-1.scope\n",
            "",
        ] {
            assert_eq!(app_id(text), None, "{text}");
        }
    }

    #[test]
    fn the_legacy_systemd_hierarchy_wins_over_the_unified_line() {
        let text = "2:cpu:/x\n\
                    1:name=systemd:/user.slice/user-1000.slice/user@1000.service/app-gnome-y-1.scope\n\
                    0::/other\n";
        assert_eq!(app_id(text).as_deref(), Some("y"));
    }

    fn entries(stored: &[(&str, &str)]) -> Entries {
        stored
            .iter()
            .map(|(id, value)| (id.to_string(), vec![value.to_string()]))
            .collect()
    }

    #[test]
    fn it_stores_only_when_there_is_no_entry_for_the_app() {
        assert!(may_store("Ceibo Shot", Err(STORE_NOT_FOUND)));
        assert!(may_store("Ceibo Shot", Ok(&entries(&[]))));
        let others = entries(&[("", "no"), ("org.a.B", "no")]);
        assert!(may_store("Ceibo Shot", Ok(&others)));
        // Any stored value is an entry.
        for value in ["yes", "no", "ask"] {
            let own = entries(&[("Ceibo Shot", value)]);
            assert!(!may_store("Ceibo Shot", Ok(&own)), "{value}");
        }
        for error in [
            "org.freedesktop.DBus.Error.ServiceUnknown",
            "org.freedesktop.DBus.Error.AccessDenied",
            "",
        ] {
            assert!(!may_store("Ceibo Shot", Err(error)), "{error}");
        }
    }

    #[test]
    fn a_no_under_either_own_id_refuses_both() {
        let yes = entries(&[("Ceibo Shot", "yes")]);
        assert!(may_store("ceibo-shot", Ok(&yes)));
        let no = entries(&[("Ceibo Shot", "no")]);
        assert!(!may_store("ceibo-shot", Ok(&no)));
        let no = entries(&[("ceibo-shot", "no")]);
        assert!(!may_store("Ceibo Shot", Ok(&no)));
    }

    #[test]
    fn only_the_ids_of_ceibo_shot_are_stored() {
        // Started from another program without a unit of its own, the id is that program's.
        assert!(!may_store("org.gnome.Terminal", Err(STORE_NOT_FOUND)));
        assert!(!may_store("code", Ok(&entries(&[]))));
        // The empty id is shared by every unsandboxed app.
        assert!(!may_store("", Err(STORE_NOT_FOUND)));
        assert!(!may_store("", Ok(&entries(&[]))));
    }
}
