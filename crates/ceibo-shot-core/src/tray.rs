//! The tray (menu-bar) menu as data (design 04): one model that the Tauri tray (macOS and
//! Windows) and the StatusNotifierItem tray (Linux) both render, so the items, labels,
//! enabled state and accelerators cannot drift apart.

use crate::shortcut::Platform;

/// The ids of the actionable and informational entries.
pub const GRANT_SCREEN: &str = "grant_screen";
pub const CAPTURE: &str = "capture";
pub const SHORTCUT_UNAVAILABLE: &str = "shortcut_unavailable";
pub const OPEN_FOLDER: &str = "open_folder";
pub const SETTINGS: &str = "settings";
pub const UPDATE_AVAILABLE: &str = "update_available";
pub const ABOUT: &str = "about";
pub const QUIT: &str = "quit";

/// What the menu depends on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuInput<'a> {
    pub platform: Platform,
    /// The stored capture shortcut (`Alt+Super+S`).
    pub shortcut: &'a str,
    /// Why the global shortcut is not registered, if it is not (Wayland without the portal).
    pub shortcut_error: Option<&'a str>,
    /// Screen Recording is missing (only meaningful on macOS).
    pub grant_missing: bool,
    pub version: &'a str,
    /// The version of a newer release, when the app found one (`0.3.0`, no `v`).
    pub update: Option<&'a str>,
}

/// One row of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    Item(Item),
    Separator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: &'static str,
    pub label: String,
    pub enabled: bool,
    /// Accelerator in the `tauri` form (`Cmd+Q`, `Ctrl+Alt+S`), shown next to the label.
    pub accelerator: Option<String>,
}

fn item(id: &'static str, label: &str, enabled: bool, accelerator: Option<&str>) -> Entry {
    Entry::Item(Item {
        id,
        label: label.to_string(),
        enabled,
        accelerator: accelerator.map(str::to_string),
    })
}

/// The menu for the given state, top to bottom.
pub fn model(input: &MenuInput) -> Vec<Entry> {
    let mac = input.platform == Platform::MacOs;
    let mut entries = Vec::new();
    // macOS: while Screen Recording is missing, the grant item goes first, with a separator.
    if mac && input.grant_missing {
        entries.push(item(GRANT_SCREEN, "Dar permiso de pantalla…", true, None));
        entries.push(Entry::Separator);
    }
    // The shortcut is shown next to the item only while it is registered.
    let capture_accel = input.shortcut_error.is_none().then_some(input.shortcut);
    entries.push(item(CAPTURE, "Capturar área", true, capture_accel));
    if let Some(why) = input.shortcut_error {
        entries.push(item(
            SHORTCUT_UNAVAILABLE,
            &format!("Atajo no disponible: {why}"),
            false,
            None,
        ));
    }
    entries.push(Entry::Separator);
    entries.push(item(OPEN_FOLDER, "Abrir carpeta", true, None));
    entries.push(item(
        SETTINGS,
        "Ajustes…",
        true,
        Some(if mac { "Cmd+," } else { "Ctrl+," }),
    ));
    // Under "Ajustes…": it opens them on the Actualizaciones section.
    if let Some(version) = input.update {
        entries.push(item(
            UPDATE_AVAILABLE,
            &format!("Actualización disponible: v{version}"),
            true,
            None,
        ));
    }
    entries.push(Entry::Separator);
    entries.push(item(
        ABOUT,
        &format!("{} {}", crate::PRODUCT_NAME, input.version),
        false,
        None,
    ));
    entries.push(item(
        QUIT,
        "Salir",
        true,
        Some(if mac { "Cmd+Q" } else { "Ctrl+Q" }),
    ));
    entries
}

/// The key names of a `tauri` accelerator in the form the D-Bus menu protocol uses
/// (`Ctrl+Alt+S` becomes `["Control", "Alt", "S"]`).
pub fn dbusmenu_shortcut(accelerator: &str) -> Vec<String> {
    accelerator
        .split('+')
        .filter(|k| !k.is_empty())
        .map(|k| match k.to_ascii_lowercase().as_str() {
            "ctrl" | "control" | "cmdorctrl" | "commandorcontrol" => "Control".to_string(),
            "cmd" | "command" | "super" | "meta" => "Super".to_string(),
            "alt" | "option" => "Alt".to_string(),
            "shift" => "Shift".to_string(),
            _ => k.to_string(),
        })
        .collect()
}

/// How long the Linux tray waits before asking for a StatusNotifierItem host again: every
/// 5 s for the first three minutes, then every minute, for as long as the app runs (a host
/// can appear late, e.g. when the AppIndicator extension is turned on later).
pub fn host_retry_delay(attempt: u32) -> std::time::Duration {
    if attempt < 36 {
        std::time::Duration::from_secs(5)
    } else {
        std::time::Duration::from_secs(60)
    }
}

/// RGBA pixels as the ARGB32 (network byte order) a StatusNotifierItem pixmap wants.
pub fn rgba_to_argb(rgba: &[u8]) -> Vec<u8> {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[3], p[0], p[1], p[2]])
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use Platform::{Linux, MacOs, Windows};

    fn input(platform: Platform) -> MenuInput<'static> {
        MenuInput {
            platform,
            shortcut: platform.default_shortcut(),
            shortcut_error: None,
            grant_missing: false,
            version: "1.2.3",
            update: None,
        }
    }

    fn ids(entries: &[Entry]) -> Vec<&'static str> {
        entries
            .iter()
            .map(|e| match e {
                Entry::Item(i) => i.id,
                Entry::Separator => "-",
            })
            .collect()
    }

    fn find<'a>(entries: &'a [Entry], id: &str) -> Option<&'a Item> {
        entries.iter().find_map(|e| match e {
            Entry::Item(i) if i.id == id => Some(i),
            _ => None,
        })
    }

    #[test]
    fn the_menu_is_capture_folder_settings_version_quit() {
        for p in [MacOs, Windows, Linux] {
            assert_eq!(
                ids(&model(&input(p))),
                [
                    "capture",
                    "-",
                    "open_folder",
                    "settings",
                    "-",
                    "about",
                    "quit"
                ]
            );
        }
    }

    #[test]
    fn labels_and_enabled_state() {
        let m = model(&input(Linux));
        let label = |id| find(&m, id).map(|i| (i.label.clone(), i.enabled));
        assert_eq!(label("capture"), Some(("Capturar área".into(), true)));
        assert_eq!(label("open_folder"), Some(("Abrir carpeta".into(), true)));
        assert_eq!(label("settings"), Some(("Ajustes…".into(), true)));
        assert_eq!(label("about"), Some(("Ceibo Shot 1.2.3".into(), false)));
        assert_eq!(label("quit"), Some(("Salir".into(), true)));
    }

    #[test]
    fn accelerators_follow_the_platform() {
        let accel = |p, id| find(&model(&input(p)), id).and_then(|i| i.accelerator.clone());
        assert_eq!(accel(MacOs, "capture").as_deref(), Some("Alt+Super+S"));
        assert_eq!(accel(Linux, "capture").as_deref(), Some("Ctrl+Alt+S"));
        assert_eq!(accel(Windows, "capture").as_deref(), Some("Ctrl+Alt+S"));
        assert_eq!(accel(MacOs, "settings").as_deref(), Some("Cmd+,"));
        assert_eq!(accel(Linux, "settings").as_deref(), Some("Ctrl+,"));
        assert_eq!(accel(MacOs, "quit").as_deref(), Some("Cmd+Q"));
        assert_eq!(accel(Windows, "quit").as_deref(), Some("Ctrl+Q"));
        assert_eq!(accel(Linux, "open_folder"), None);
    }

    #[test]
    fn a_failed_shortcut_hides_the_accelerator_and_explains_why() {
        let mut i = input(Linux);
        i.shortcut_error = Some("el portal no lo permite");
        let m = model(&i);
        assert_eq!(find(&m, "capture").unwrap().accelerator, None);
        let why = find(&m, "shortcut_unavailable").unwrap();
        assert_eq!(why.label, "Atajo no disponible: el portal no lo permite");
        assert!(!why.enabled);
        assert_eq!(
            ids(&m),
            [
                "capture",
                "shortcut_unavailable",
                "-",
                "open_folder",
                "settings",
                "-",
                "about",
                "quit"
            ]
        );
    }

    #[test]
    fn the_grant_item_is_macos_only_and_goes_first() {
        let mut i = input(MacOs);
        i.grant_missing = true;
        let m = model(&i);
        assert_eq!(ids(&m)[..3], ["grant_screen", "-", "capture"]);
        let grant = find(&m, "grant_screen").unwrap();
        assert_eq!(grant.label, "Dar permiso de pantalla…");
        assert!(grant.enabled);
        for p in [Linux, Windows] {
            let mut i = input(p);
            i.grant_missing = true;
            assert!(find(&model(&i), "grant_screen").is_none());
        }
        assert!(find(&model(&input(MacOs)), "grant_screen").is_none());
    }

    #[test]
    fn an_available_update_adds_a_row_under_settings_that_opens_them() {
        for p in [MacOs, Windows, Linux] {
            let mut i = input(p);
            i.update = Some("0.3.0");
            let m = model(&i);
            assert_eq!(
                ids(&m),
                [
                    "capture",
                    "-",
                    "open_folder",
                    "settings",
                    "update_available",
                    "-",
                    "about",
                    "quit"
                ]
            );
            let row = find(&m, "update_available").unwrap();
            assert_eq!(row.label, "Actualización disponible: v0.3.0");
            // Clicking it opens Settings, so it is not greyed out.
            assert!(row.enabled);
            assert_eq!(row.accelerator, None);
        }
        // No update: the menu is the same as before.
        assert!(find(&model(&input(Linux)), "update_available").is_none());
    }

    #[test]
    fn rgba_becomes_argb() {
        assert_eq!(
            rgba_to_argb(&[1, 2, 3, 4, 5, 6, 7, 8]),
            [4, 1, 2, 3, 8, 5, 6, 7]
        );
        assert!(rgba_to_argb(&[]).is_empty());
    }

    #[test]
    fn dbusmenu_shortcut_names_the_keys() {
        assert_eq!(dbusmenu_shortcut("Ctrl+Alt+S"), ["Control", "Alt", "S"]);
        assert_eq!(dbusmenu_shortcut("Ctrl+,"), ["Control", ","]);
        assert_eq!(dbusmenu_shortcut("Alt+Super+S"), ["Alt", "Super", "S"]);
        // Case and the macOS names do not matter.
        assert_eq!(dbusmenu_shortcut("ctrl+option+s"), ["Control", "Alt", "s"]);
        assert_eq!(dbusmenu_shortcut("CMD+Shift+K"), ["Super", "Shift", "K"]);
    }

    #[test]
    fn the_tray_keeps_waiting_for_a_host() {
        use std::time::Duration;
        assert_eq!(host_retry_delay(0), Duration::from_secs(5));
        assert_eq!(host_retry_delay(35), Duration::from_secs(5));
        // After three minutes it slows down but never gives up.
        assert_eq!(host_retry_delay(36), Duration::from_secs(60));
        assert_eq!(host_retry_delay(10_000), Duration::from_secs(60));
    }
}
