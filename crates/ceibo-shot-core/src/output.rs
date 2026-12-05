//! Output naming and format choice for saved screenshots. Pure logic: no file system access
//! (the app crate tries each candidate path with an exclusive create, so it is collision-safe).

use std::path::{Path, PathBuf};

/// Most name attempts for one screenshot before giving up (`name`, `name (2)`, ... `name (1000)`).
pub const MAX_ATTEMPTS: u32 = 1000;

/// Image format of a saved file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Format {
    #[default]
    Png,
    Jpg,
}

impl Format {
    /// File extension without the dot.
    pub fn extension(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Jpg => "jpg",
        }
    }

    /// Reads a setting value (`png`, `jpg`, `jpeg`; case-insensitive, surrounding spaces and a
    /// leading dot ignored). Anything else is `None`.
    pub fn parse(value: &str) -> Option<Format> {
        match value
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase()
            .as_str()
        {
            "png" => Some(Format::Png),
            "jpg" | "jpeg" => Some(Format::Jpg),
            _ => None,
        }
    }
}

/// Where and how a screenshot is saved. The app fills it from settings (T9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveOptions {
    pub folder: PathBuf,
    pub format: Format,
}

/// Local date and time of the capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

/// `Ceibo Shot 2026-12-04 at 21.03.15.png`; attempt 0 has no suffix, attempt `n` adds ` (n+1)`.
/// Only digits, dots and spaces besides the name, so it is valid on every file system.
pub fn file_name(stamp: Stamp, format: Format, attempt: u32) -> String {
    let suffix = if attempt == 0 {
        String::new()
    } else {
        format!(" ({})", attempt + 1)
    };
    format!(
        "{} {:04}-{:02}-{:02} at {:02}.{:02}.{:02}{}.{}",
        crate::PRODUCT_NAME,
        stamp.year,
        stamp.month,
        stamp.day,
        stamp.hour,
        stamp.minute,
        stamp.second,
        suffix,
        format.extension()
    )
}

/// The paths to try, in order, for one screenshot: the plain name first, then numbered ones.
pub fn candidates(options: &SaveOptions, stamp: Stamp) -> impl Iterator<Item = PathBuf> + '_ {
    (0..MAX_ATTEMPTS).map(move |attempt| {
        Path::new(&options.folder).join(file_name(stamp, options.format, attempt))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAMP: Stamp = Stamp {
        year: 2026,
        month: 12,
        day: 4,
        hour: 21,
        minute: 3,
        second: 15,
    };

    #[test]
    fn names_follow_the_ceibo_shot_pattern() {
        assert_eq!(
            file_name(STAMP, Format::Png, 0),
            "Ceibo Shot 2026-12-04 at 21.03.15.png"
        );
        assert_eq!(
            file_name(STAMP, Format::Jpg, 0),
            "Ceibo Shot 2026-12-04 at 21.03.15.jpg"
        );
    }

    #[test]
    fn single_digits_are_zero_padded() {
        let stamp = Stamp {
            year: 2027,
            month: 1,
            day: 2,
            hour: 3,
            minute: 4,
            second: 5,
        };
        assert_eq!(
            file_name(stamp, Format::Png, 0),
            "Ceibo Shot 2027-01-02 at 03.04.05.png"
        );
    }

    #[test]
    fn collisions_get_a_numbered_suffix_before_the_extension() {
        assert_eq!(
            file_name(STAMP, Format::Png, 1),
            "Ceibo Shot 2026-12-04 at 21.03.15 (2).png"
        );
        assert_eq!(
            file_name(STAMP, Format::Png, 9),
            "Ceibo Shot 2026-12-04 at 21.03.15 (10).png"
        );
    }

    #[test]
    fn candidates_are_in_the_folder_in_order_and_bounded() {
        let options = SaveOptions {
            folder: PathBuf::from("/pics"),
            format: Format::Jpg,
        };
        let all: Vec<PathBuf> = candidates(&options, STAMP).collect();
        assert_eq!(all.len(), MAX_ATTEMPTS as usize);
        assert_eq!(
            all[0],
            PathBuf::from("/pics/Ceibo Shot 2026-12-04 at 21.03.15.jpg")
        );
        assert_eq!(
            all[1],
            PathBuf::from("/pics/Ceibo Shot 2026-12-04 at 21.03.15 (2).jpg")
        );
        let unique: std::collections::HashSet<_> = all.iter().collect();
        assert_eq!(unique.len(), all.len());
    }

    #[test]
    fn format_parses_settings_values() {
        assert_eq!(Format::parse("png"), Some(Format::Png));
        assert_eq!(Format::parse(" PNG "), Some(Format::Png));
        assert_eq!(Format::parse("jpg"), Some(Format::Jpg));
        assert_eq!(Format::parse(".JPEG"), Some(Format::Jpg));
        assert_eq!(Format::parse("gif"), None);
        assert_eq!(Format::parse(""), None);
        assert_eq!(Format::default(), Format::Png);
    }
}
