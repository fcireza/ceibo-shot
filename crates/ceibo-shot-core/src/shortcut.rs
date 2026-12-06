//! Global shortcut accelerators: parse, validate, normalize and show them (S9).
//!
//! The stored form is the `tauri-plugin-global-shortcut` string, e.g. `Alt+Super+S`
//! (⌥⌘S on macOS). Modifiers are always written in the order Ctrl, Alt, Shift, Super.

use std::fmt;

/// The operating systems with their own shortcut rules and key names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    MacOs,
    Windows,
    Linux,
}

impl Platform {
    /// The platform this build runs on.
    pub fn current() -> Platform {
        if cfg!(target_os = "macos") {
            Platform::MacOs
        } else if cfg!(windows) {
            Platform::Windows
        } else {
            Platform::Linux
        }
    }

    /// The default capture shortcut (S9): ⌥⌘S on macOS, Ctrl+Alt+S elsewhere.
    pub fn default_shortcut(self) -> &'static str {
        match self {
            Platform::MacOs => "Alt+Super+S",
            Platform::Windows | Platform::Linux => "Ctrl+Alt+S",
        }
    }
}

/// Why a shortcut was rejected. `Display` is the text shown to people.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutError {
    Empty,
    ModifierOnly,
    NeedsModifier,
    UnknownKey(String),
    MoreThanOneKey,
    /// A macOS system screenshot shortcut (⌘⇧3, ⌘⇧4, ⌘⇧5).
    Reserved(String),
}

impl fmt::Display for ShortcutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShortcutError::Empty => write!(f, "Presioná una combinación de teclas."),
            ShortcutError::ModifierOnly => {
                write!(f, "Agregá una tecla a los modificadores (por ejemplo S).")
            }
            ShortcutError::NeedsModifier => {
                write!(
                    f,
                    "Agregá una tecla modificadora (Ctrl, Alt, Shift o la tecla del sistema)."
                )
            }
            ShortcutError::UnknownKey(k) => write!(f, "\"{k}\" no es una tecla admitida."),
            ShortcutError::MoreThanOneKey => {
                write!(f, "Usá una sola tecla que no sea modificadora.")
            }
            ShortcutError::Reserved(s) => {
                write!(f, "macOS reserva {s} para las capturas de pantalla.")
            }
        }
    }
}

impl std::error::Error for ShortcutError {}

/// A valid, normalized shortcut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accelerator {
    ctrl: bool,
    alt: bool,
    shift: bool,
    sup: bool,
    key: String,
}

const NAMED_KEYS: &[&str] = &[
    "Space",
    "Enter",
    "Tab",
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "Home",
    "End",
    "PageUp",
    "PageDown",
    "Insert",
    "Delete",
    "PrintScreen",
];

/// Canonical key name for `token`, or None when it is not supported.
fn canonical_key(token: &str) -> Option<String> {
    let mut chars = token.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c.is_ascii_alphanumeric() {
            return Some(c.to_ascii_uppercase().to_string());
        }
        return None;
    }
    let lower = token.to_ascii_lowercase();
    if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()) {
        if (1..=24).contains(&n) && !lower[1..].starts_with('0') {
            return Some(format!("F{n}"));
        }
    }
    let alias = match lower.as_str() {
        "up" => "ArrowUp",
        "down" => "ArrowDown",
        "left" => "ArrowLeft",
        "right" => "ArrowRight",
        "return" => "Enter",
        "del" => "Delete",
        "ins" => "Insert",
        "prtsc" | "printscr" => "PrintScreen",
        _ => "",
    };
    if !alias.is_empty() {
        return Some(alias.to_string());
    }
    NAMED_KEYS
        .iter()
        .find(|k| k.eq_ignore_ascii_case(token))
        .map(|k| k.to_string())
}

/// Parses and validates `input` for `platform`.
pub fn parse(input: &str, platform: Platform) -> Result<Accelerator, ShortcutError> {
    if input.trim().is_empty() {
        return Err(ShortcutError::Empty);
    }
    let (mut ctrl, mut alt, mut shift, mut sup) = (false, false, false, false);
    let mut key: Option<String> = None;
    for raw in input.split('+') {
        let token = raw.trim();
        match token.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => ctrl = true,
            "alt" | "option" | "opt" => alt = true,
            "shift" => shift = true,
            "super" | "cmd" | "command" | "meta" | "win" | "windows" => sup = true,
            _ => {
                let k = canonical_key(token)
                    .ok_or_else(|| ShortcutError::UnknownKey(token.to_string()))?;
                if key.replace(k).is_some() {
                    return Err(ShortcutError::MoreThanOneKey);
                }
            }
        }
    }
    let key = key.ok_or(ShortcutError::ModifierOnly)?;
    let standalone = (key.starts_with('F') && key.len() > 1) || key == "PrintScreen";
    let any_modifier = ctrl || alt || shift || sup;
    if !any_modifier && !standalone {
        return Err(ShortcutError::NeedsModifier);
    }
    let accel = Accelerator {
        ctrl,
        alt,
        shift,
        sup,
        key,
    };
    if platform == Platform::MacOs
        && accel.sup
        && accel.shift
        && !accel.ctrl
        && !accel.alt
        && matches!(accel.key.as_str(), "3" | "4" | "5")
    {
        return Err(ShortcutError::Reserved(accel.display(platform)));
    }
    Ok(accel)
}

impl Accelerator {
    /// The stored form (`Ctrl+Alt+Shift+Super+Key`), accepted by the global shortcut plugin.
    pub fn normalized(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.sup {
            parts.push("Super");
        }
        parts.push(&self.key);
        parts.join("+")
    }

    /// The form shown to people: ⌃⌥⇧⌘S on macOS, `Ctrl+Alt+S` (`Win`/`Super` for the system key) elsewhere.
    pub fn display(&self, platform: Platform) -> String {
        match platform {
            Platform::MacOs => {
                let mut s = String::new();
                if self.ctrl {
                    s.push('⌃');
                }
                if self.alt {
                    s.push('⌥');
                }
                if self.shift {
                    s.push('⇧');
                }
                if self.sup {
                    s.push('⌘');
                }
                s.push_str(&mac_key(&self.key));
                s
            }
            Platform::Windows | Platform::Linux => {
                let sys = if platform == Platform::Windows {
                    "Win"
                } else {
                    "Super"
                };
                let mut parts: Vec<&str> = Vec::new();
                if self.ctrl {
                    parts.push("Ctrl");
                }
                if self.alt {
                    parts.push("Alt");
                }
                if self.shift {
                    parts.push("Shift");
                }
                if self.sup {
                    parts.push(sys);
                }
                parts.push(&self.key);
                parts.join("+")
            }
        }
    }
}

fn mac_key(key: &str) -> String {
    match key {
        "ArrowUp" => "↑".into(),
        "ArrowDown" => "↓".into(),
        "ArrowLeft" => "←".into(),
        "ArrowRight" => "→".into(),
        "Enter" => "↩".into(),
        "Tab" => "⇥".into(),
        "Delete" => "⌦".into(),
        other => other.to_string(),
    }
}

/// Validates `input` and returns its normalized stored form.
pub fn normalize(input: &str, platform: Platform) -> Result<String, ShortcutError> {
    parse(input, platform).map(|a| a.normalized())
}

/// The display form of a stored shortcut, or the stored text itself when it does not parse.
pub fn display(input: &str, platform: Platform) -> String {
    parse(input, platform)
        .map(|a| a.display(platform))
        .unwrap_or_else(|_| input.to_string())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use Platform::{Linux, MacOs, Windows};

    #[test]
    fn defaults_follow_s9() {
        assert_eq!(MacOs.default_shortcut(), "Alt+Super+S");
        assert_eq!(Linux.default_shortcut(), "Ctrl+Alt+S");
        assert_eq!(Windows.default_shortcut(), "Ctrl+Alt+S");
        for p in [MacOs, Linux, Windows] {
            assert_eq!(
                normalize(p.default_shortcut(), p).unwrap(),
                p.default_shortcut()
            );
        }
    }

    #[test]
    fn normalizes_order_case_and_aliases() {
        assert_eq!(normalize("cmd+option+s", MacOs).unwrap(), "Alt+Super+S");
        assert_eq!(
            normalize("S + Shift + Control", Linux).unwrap(),
            "Ctrl+Shift+S"
        );
        assert_eq!(normalize("ctrl+alt+f12", Linux).unwrap(), "Ctrl+Alt+F12");
        assert_eq!(normalize("ctrl+up", Linux).unwrap(), "Ctrl+ArrowUp");
        assert_eq!(normalize("Ctrl+Ctrl+S", Linux).unwrap(), "Ctrl+S");
    }

    #[test]
    fn rejects_empty_and_modifier_only() {
        assert_eq!(parse("", Linux), Err(ShortcutError::Empty));
        assert_eq!(parse("   ", Linux), Err(ShortcutError::Empty));
        assert_eq!(parse("Ctrl+Alt", Linux), Err(ShortcutError::ModifierOnly));
        assert_eq!(parse("Super", MacOs), Err(ShortcutError::ModifierOnly));
    }

    #[test]
    fn rejects_a_plain_key_but_allows_function_and_print_screen() {
        assert_eq!(parse("S", Linux), Err(ShortcutError::NeedsModifier));
        assert_eq!(parse("Space", Linux), Err(ShortcutError::NeedsModifier));
        assert_eq!(parse("Home", Linux), Err(ShortcutError::NeedsModifier));
        assert_eq!(normalize("F5", Linux).unwrap(), "F5");
        assert_eq!(normalize("PrintScreen", Windows).unwrap(), "PrintScreen");
    }

    #[test]
    fn rejects_unknown_and_multiple_keys() {
        assert_eq!(
            parse("Ctrl+Banana", Linux),
            Err(ShortcutError::UnknownKey("Banana".into()))
        );
        assert_eq!(
            parse("Ctrl+F25", Linux),
            Err(ShortcutError::UnknownKey("F25".into()))
        );
        assert_eq!(
            parse("Ctrl+F0", Linux),
            Err(ShortcutError::UnknownKey("F0".into()))
        );
        assert_eq!(parse("Ctrl+A+B", Linux), Err(ShortcutError::MoreThanOneKey));
        assert_eq!(
            parse("Ctrl+", Linux),
            Err(ShortcutError::UnknownKey(String::new()))
        );
    }

    #[test]
    fn every_shortcut_problem_is_explained_in_spanish() {
        let said = |e: ShortcutError| e.to_string();
        assert_eq!(
            said(ShortcutError::Empty),
            "Presioná una combinación de teclas."
        );
        assert_eq!(
            said(ShortcutError::ModifierOnly),
            "Agregá una tecla a los modificadores (por ejemplo S)."
        );
        assert_eq!(
            said(ShortcutError::NeedsModifier),
            "Agregá una tecla modificadora (Ctrl, Alt, Shift o la tecla del sistema)."
        );
        assert_eq!(
            said(ShortcutError::UnknownKey("Banana".into())),
            "\"Banana\" no es una tecla admitida."
        );
        assert_eq!(
            said(ShortcutError::MoreThanOneKey),
            "Usá una sola tecla que no sea modificadora."
        );
    }

    #[test]
    fn macos_screenshot_shortcuts_are_reserved() {
        for n in ["3", "4", "5"] {
            let err = parse(&format!("Cmd+Shift+{n}"), MacOs).unwrap_err();
            assert_eq!(err, ShortcutError::Reserved(format!("⇧⌘{n}")));
            assert_eq!(
                err.to_string(),
                format!("macOS reserva ⇧⌘{n} para las capturas de pantalla.")
            );
        }
        // Extra modifiers make a different shortcut; other systems do not reserve them.
        assert!(parse("Ctrl+Cmd+Shift+4", MacOs).is_ok());
        assert!(parse("Super+Shift+4", Linux).is_ok());
        assert!(parse("Super+Shift+4", Windows).is_ok());
    }

    #[test]
    fn display_form_per_platform() {
        let a = parse("Alt+Super+S", MacOs).unwrap();
        assert_eq!(a.display(MacOs), "⌥⌘S");
        assert_eq!(
            parse("Ctrl+Alt+Shift+Super+S", MacOs)
                .unwrap()
                .display(MacOs),
            "⌃⌥⇧⌘S"
        );
        assert_eq!(
            parse("Ctrl+Alt+S", Linux).unwrap().display(Linux),
            "Ctrl+Alt+S"
        );
        assert_eq!(parse("Super+S", Windows).unwrap().display(Windows), "Win+S");
        assert_eq!(parse("Super+S", Linux).unwrap().display(Linux), "Super+S");
        assert_eq!(display("Alt+Super+S", MacOs), "⌥⌘S");
        assert_eq!(display("nonsense+", MacOs), "nonsense+");
    }
}
