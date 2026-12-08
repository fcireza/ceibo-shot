//! What "Acerca de" says and the only links the app opens in the browser.

/// The license of Ceibo Shot.
pub const LICENSE: &str = "MIT";

/// A link the Settings window can open. The window sends an id, never a URL, so the page can
/// open nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Repository,
    CeiboCap,
    /// The Releases page, for installs that update by hand.
    Releases,
}

impl Link {
    pub fn from_id(id: &str) -> Option<Link> {
        match id {
            "repository" => Some(Link::Repository),
            "ceibo-cap" => Some(Link::CeiboCap),
            "releases" => Some(Link::Releases),
            _ => None,
        }
    }

    pub fn url(self) -> &'static str {
        match self {
            Link::Repository => "https://github.com/fcireza/ceibo-shot",
            Link::CeiboCap => "https://github.com/fcireza/ceibo-cap",
            Link::Releases => "https://github.com/fcireza/ceibo-shot/releases",
        }
    }

    /// The text shown for the link: the URL without the scheme.
    pub fn label(self) -> &'static str {
        self.url().trim_start_matches("https://")
    }
}

/// The error for an opener (`open`, `xdg-open`, `explorer`) that ended with `code`, or `None`
/// when it worked. `explorer.exe` exits with 1 even when it opened the page, so its code says
/// nothing.
pub fn opener_failure(program: &str, code: Option<i32>, url: &str) -> Option<String> {
    match code {
        Some(0) => None,
        _ if program == "explorer" => None,
        Some(c) => Some(format!(
            "no se pudo abrir {url} ({program} terminó con código {c})"
        )),
        None => Some(format!(
            "no se pudo abrir {url} ({program} terminó sin código)"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_opener_that_exits_non_zero_is_an_error_except_explorer() {
        assert_eq!(opener_failure("open", Some(0), "u"), None);
        assert_eq!(
            opener_failure("xdg-open", Some(3), "https://x"),
            Some("no se pudo abrir https://x (xdg-open terminó con código 3)".to_string())
        );
        assert_eq!(
            opener_failure("open", None, "https://x"),
            Some("no se pudo abrir https://x (open terminó sin código)".to_string())
        );
        // explorer.exe reports 1 even when it opened the page.
        assert_eq!(opener_failure("explorer", Some(1), "u"), None);
    }

    #[test]
    fn the_about_facts_are_the_project_ones() {
        assert_eq!(LICENSE, "MIT");
        assert_eq!(Link::Repository.label(), "github.com/fcireza/ceibo-shot");
        assert_eq!(Link::CeiboCap.label(), "github.com/fcireza/ceibo-cap");
    }

    #[test]
    fn a_link_id_opens_only_its_own_https_url() {
        assert_eq!(Link::from_id("repository"), Some(Link::Repository));
        assert_eq!(Link::from_id("ceibo-cap"), Some(Link::CeiboCap));
        assert_eq!(Link::from_id("releases"), Some(Link::Releases));
        assert_eq!(
            Link::Releases.url(),
            "https://github.com/fcireza/ceibo-shot/releases"
        );
        assert_eq!(
            Link::Repository.url(),
            "https://github.com/fcireza/ceibo-shot"
        );
        assert_eq!(Link::CeiboCap.url(), "https://github.com/fcireza/ceibo-cap");
        for bad in [
            "",
            "https://example.com",
            "file:///etc/passwd",
            "Repository",
            "repository ",
            "author",
            "Author",
        ] {
            assert_eq!(Link::from_id(bad), None, "{bad:?}");
        }
    }
}
