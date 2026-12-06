//! What "Acerca de" says and the only two links the app opens in the browser.

/// The license of Ceibo Shot.
pub const LICENSE: &str = "MIT";
/// Who develops it.
pub const AUTHOR: &str = "Federico Cireza";

/// A link the Settings window can open. The window sends an id, never a URL, so the page can
/// open nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Repository,
    CeiboCap,
}

impl Link {
    pub fn from_id(id: &str) -> Option<Link> {
        match id {
            "repository" => Some(Link::Repository),
            "ceibo-cap" => Some(Link::CeiboCap),
            _ => None,
        }
    }

    pub fn url(self) -> &'static str {
        match self {
            Link::Repository => "https://github.com/fcireza/ceibo-shot",
            Link::CeiboCap => "https://github.com/fcireza/ceibo-cap",
        }
    }

    /// The text shown for the link: the URL without the scheme.
    pub fn label(self) -> &'static str {
        self.url().trim_start_matches("https://")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_about_facts_are_the_project_ones() {
        assert_eq!(LICENSE, "MIT");
        assert_eq!(AUTHOR, "Federico Cireza");
        assert_eq!(Link::Repository.label(), "github.com/fcireza/ceibo-shot");
        assert_eq!(Link::CeiboCap.label(), "github.com/fcireza/ceibo-cap");
    }

    #[test]
    fn a_link_id_opens_only_its_own_https_url() {
        assert_eq!(Link::from_id("repository"), Some(Link::Repository));
        assert_eq!(Link::from_id("ceibo-cap"), Some(Link::CeiboCap));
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
        ] {
            assert_eq!(Link::from_id(bad), None, "{bad:?}");
        }
    }
}
