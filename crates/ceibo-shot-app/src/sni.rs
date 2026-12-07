//! The Linux tray: our own StatusNotifierItem (X11 and Wayland), because
//! libayatana-appindicator never delivers left clicks. Left click (`activate`) captures; the
//! context menu (right click) is the shared model of `ceibo_shot_core::tray`.
//!
//! It needs a StatusNotifierItem host. Plasma, XFCE, Cinnamon, MATE and others have one; plain
//! GNOME does not (the Ceibo Shot GNOME Shell extension covers GNOME), and then the tray simply
//! does not show: it is logged and retried for a while in case the panel starts later.

use std::sync::Mutex;
use std::time::Duration;

use ceibo_shot_core::tray::{self as model, Entry};
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{MenuItem, StandardItem};
use tauri::AppHandle;

/// The color mark in two sizes; the host picks the closest one.
const ICONS: [&[u8]; 2] = [
    include_bytes!("../icons/tray-color.png"),
    include_bytes!("../icons/tray-color@2x.png"),
];

/// How long a missing host is waited for, and how often it is looked for again.
const RETRY_EVERY: Duration = Duration::from_secs(5);
const RETRIES: u32 = 36;

static HANDLE: Mutex<Option<Handle<Sni>>> = Mutex::new(None);

struct Sni {
    app: AppHandle,
    entries: Vec<Entry>,
    tooltip: String,
}

impl Sni {
    fn new(app: &AppHandle) -> Sni {
        Sni {
            app: app.clone(),
            entries: crate::tray::entries(app),
            tooltip: crate::tray::tooltip(app),
        }
    }
}

/// The color mark as SNI pixmaps (ARGB32); an icon that fails to decode is skipped.
fn pixmaps() -> Vec<ksni::Icon> {
    ICONS
        .iter()
        .filter_map(|bytes| tauri::image::Image::from_bytes(bytes).ok())
        .map(|img| ksni::Icon {
            width: img.width() as i32,
            height: img.height() as i32,
            data: model::rgba_to_argb(img.rgba()),
        })
        .collect()
}

impl ksni::Tray for Sni {
    fn id(&self) -> String {
        "ceibo-shot".into()
    }

    fn title(&self) -> String {
        ceibo_shot_core::PRODUCT_NAME.into()
    }

    fn category(&self) -> ksni::Category {
        ksni::Category::ApplicationStatus
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        pixmaps()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: self.tooltip.clone(),
            ..Default::default()
        }
    }

    /// Left click: the same capture as the shortcut and the "Capturar área" item.
    fn activate(&mut self, _x: i32, _y: i32) {
        crate::open_capture(self.app.clone());
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        self.entries
            .iter()
            .map(|entry| match entry {
                Entry::Separator => MenuItem::Separator,
                Entry::Item(item) => {
                    let id = item.id;
                    StandardItem {
                        label: item.label.clone(),
                        enabled: item.enabled,
                        shortcut: item
                            .accelerator
                            .as_deref()
                            .map(|a| vec![model::dbusmenu_shortcut(a)])
                            .unwrap_or_default(),
                        // Off the tray's own thread: `refresh` waits for that thread.
                        activate: Box::new(move |tray: &mut Sni| {
                            let app = tray.app.clone();
                            std::thread::spawn(move || crate::tray::activate(&app, id));
                        }),
                        ..Default::default()
                    }
                    .into()
                }
            })
            .collect()
    }
}

/// Starts the tray on its own thread (the D-Bus handshake and the host wait must not delay
/// the start of the app).
pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        for attempt in 0..=RETRIES {
            match Sni::new(&app).spawn() {
                Ok(handle) => {
                    if let Ok(mut slot) = HANDLE.lock() {
                        *slot = Some(handle);
                    }
                    // A settings change during the handshake found no handle yet.
                    refresh(&app);
                    return;
                }
                Err(e) => {
                    if attempt == 0 {
                        eprintln!(
                            "ceibo-shot: no tray icon: {e}. It needs a StatusNotifierItem host \
                             (on GNOME, the AppIndicator extension or the Ceibo Shot extension)"
                        );
                    }
                    std::thread::sleep(RETRY_EVERY);
                }
            }
        }
    });
}

/// Rebuilds the menu and the tooltip from the current settings and shortcut status.
pub fn refresh(app: &AppHandle) {
    let entries = crate::tray::entries(app);
    let tooltip = crate::tray::tooltip(app);
    if let Ok(slot) = HANDLE.lock() {
        if let Some(handle) = slot.as_ref() {
            handle.update(|tray| {
                tray.entries = entries;
                tray.tooltip = tooltip;
            });
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_tray_pixmaps_are_the_color_mark() {
        let icons = super::pixmaps();
        assert_eq!(icons.len(), 2, "both sizes decode");
        for icon in &icons {
            assert_eq!(icon.data.len(), (icon.width * icon.height * 4) as usize);
            // ARGB: opaque and saturated somewhere, which the gray template never is.
            let saturated = icon.data.as_chunks::<4>().0.iter().any(|p| {
                let (max, min) = (p[1].max(p[2]).max(p[3]), p[1].min(p[2]).min(p[3]));
                p[0] > 200 && max - min > 80
            });
            assert!(saturated);
        }
    }
}
