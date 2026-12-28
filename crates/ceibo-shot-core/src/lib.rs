//! Platform-independent logic of Ceibo Shot: geometry, annotations and output naming.
//! No OS calls live here; the app crate owns capture, windows and the clipboard.

pub mod about;
pub mod bmp;
pub mod cli;
pub mod desktop;
pub mod gnome_extension;
pub mod monitor;
pub mod notice;
pub mod output;
pub mod permission;
pub mod picture;
pub mod portal_permission;
pub mod requirements;
pub mod reveal;
pub mod settings;
pub mod shortcut;
pub mod sound;
pub mod tray;
pub mod update;

/// Product name shown to people.
pub const PRODUCT_NAME: &str = "Ceibo Shot";

#[cfg(test)]
mod tests {
    #[test]
    fn product_name_is_ceibo_shot() {
        assert_eq!(super::PRODUCT_NAME, "Ceibo Shot");
    }
}
