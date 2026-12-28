//! The picture the GNOME extension takes inside GNOME Shell and hands to the app: its file name
//! (never a path), where it lives, and whether it can be of the target monitor.

use std::path::{Path, PathBuf};

use crate::monitor::Target;

/// The directory of the pictures, directly below `$XDG_RUNTIME_DIR`.
pub const DIR: &str = "ceibo-shot";

/// The file name of a picture: a random UUID in lowercase and `.png`, so it can only name a
/// file directly in [`DIR`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PictureName(String);

impl PictureName {
    pub fn parse(name: &str) -> Option<Self> {
        let uuid = name.strip_suffix(".png")?;
        let valid = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f' | b'-');
        (uuid.len() == 36 && uuid.bytes().all(valid)).then(|| Self(name.to_string()))
    }

    /// Where the file is, below the runtime directory; `None` unless that one is absolute.
    pub fn path(&self, runtime_dir: &Path) -> Option<PathBuf> {
        runtime_dir
            .is_absolute()
            .then(|| runtime_dir.join(DIR).join(&self.0))
    }
}

/// Whether an image of this size can be the whole `monitor`: it has its aspect ratio.
pub fn fits(image: (u32, u32), monitor: Target) -> bool {
    let (width, height) = (f64::from(monitor.width), f64::from(monitor.height));
    let x = f64::from(image.0) / width;
    let y = f64::from(image.1) / height;
    // Both axes scale alike, as in a portal screenshot of the desktop.
    x > 0.0 && y > 0.0 && (x - y).abs() <= 0.02 * x.max(y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAME: &str = "0f8e1c2a-9b3d-4e5f-a6b7-c8d9e0f1a2b3.png";

    // Only Linux has the runtime directory; its path is not absolute on Windows.
    #[cfg(unix)]
    #[test]
    fn a_uuid_png_is_a_picture_in_the_runtime_directory() {
        let name = PictureName::parse(NAME).expect("valid name");
        assert_eq!(
            name.path(Path::new("/run/user/1000")),
            Some(PathBuf::from(format!("/run/user/1000/ceibo-shot/{NAME}")))
        );
    }

    #[test]
    fn a_relative_or_empty_runtime_directory_gives_no_path() {
        let name = PictureName::parse(NAME).expect("valid name");
        assert_eq!(name.path(Path::new("")), None);
        assert_eq!(name.path(Path::new("run/user/1000")), None);
    }

    #[test]
    fn anything_but_a_lowercase_uuid_png_is_no_picture_name() {
        let stem = NAME.strip_suffix(".png").expect("suffix");
        for bad in [
            String::new(),
            ".png".into(),
            stem.to_string(),
            format!("{stem}.jpg"),
            format!("{stem}.PNG"),
            NAME.to_uppercase(),
            format!("../{NAME}"),
            format!("/tmp/{NAME}"),
            format!("{NAME}/"),
            format!("x{NAME}"),
            format!("{}.png", &stem[1..]),
            format!("..{}.png", &stem[2..]),
            format!("{}/{}.png", &stem[..8], &stem[9..]),
            format!("{}é.png", &stem[2..]),
        ] {
            assert_eq!(PictureName::parse(&bad), None, "{bad:?}");
        }
    }

    fn monitor(width: u32, height: u32) -> Target {
        Target {
            x: 0,
            y: 0,
            width,
            height,
            scale: 2.0,
        }
    }

    #[test]
    fn a_picture_of_the_monitor_has_its_aspect_ratio_at_any_scale() {
        for image in [(1920, 1080), (3840, 2160), (2400, 1350), (1280, 720)] {
            assert!(fits(image, monitor(3840, 2160)), "{image:?}");
        }
        // Rounding at a fractional scale.
        assert!(fits((1366, 768), monitor(2186, 1230)));
        for image in [(1080, 1920), (1920, 1200), (3840, 1080), (0, 0), (1920, 0)] {
            assert!(!fits(image, monitor(3840, 2160)), "{image:?}");
        }
        assert!(!fits((1920, 1080), monitor(0, 0)));
    }
}
