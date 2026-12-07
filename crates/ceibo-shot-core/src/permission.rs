//! Decisions about the macOS Screen Recording permission that do not touch the OS.

/// Whether the tray menu shows "Dar permiso de pantalla…". `granted` is the OS answer:
/// `Some(false)` is a missing permission, `Some(true)` a granted one and `None` a system
/// without that permission (Linux, Windows), where the item never appears.
pub fn show_grant_item(granted: Option<bool>) -> bool {
    granted == Some(false)
}

#[cfg(test)]
mod tests {
    use super::show_grant_item;

    #[test]
    fn shown_only_while_the_permission_is_missing() {
        assert!(show_grant_item(Some(false)));
        assert!(!show_grant_item(Some(true)));
        assert!(!show_grant_item(None));
    }
}
