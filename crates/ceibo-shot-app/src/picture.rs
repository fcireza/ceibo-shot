//! Reading the picture the GNOME extension took (see [`ceibo_shot_core::picture`]).

use std::path::Path;

use ceibo_shot_core::picture::PictureName;
use xcap::image::RgbaImage;

/// The picture called `name`, deleted as soon as it is read, also when it cannot be used.
/// `None` (logged) then: the capture goes through the portal.
pub fn take(name: &PictureName) -> Option<RgbaImage> {
    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_default();
    let taken = name
        .path(Path::new(&runtime_dir))
        .ok_or_else(|| "XDG_RUNTIME_DIR is not set".to_string())
        .and_then(|path| take_file(&path));
    taken
        .map_err(|e| eprintln!("ceibo-shot: cannot use the picture from the extension: {e}"))
        .ok()
}

fn take_file(path: &Path) -> Result<RgbaImage, String> {
    let bytes = read_regular(path);
    // At once, whatever came out of the read. A symlink is removed, never its target.
    if let Err(e) = std::fs::remove_file(path) {
        if e.kind() != std::io::ErrorKind::NotFound {
            eprintln!("ceibo-shot: cannot remove {}: {e}", path.display());
        }
    }
    xcap::image::load_from_memory_with_format(&bytes?, xcap::image::ImageFormat::Png)
        .map(|image| image.to_rgba8())
        .map_err(|e| e.to_string())
}

/// The content of `path` if it is a regular file itself, not a link to one.
fn read_regular(path: &Path) -> Result<Vec<u8>, String> {
    let meta = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err(format!("{} is not a regular file", path.display()));
    }
    std::fs::read(path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// A directory of its own, removed when the test ends.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(test: &str) -> Self {
            let name = format!("ceibo-shot-picture-{}-{test}", std::process::id());
            let dir = std::env::temp_dir().join(name);
            std::fs::create_dir(&dir).expect("scratch directory");
            Self(dir)
        }

        fn png(&self, name: &str) -> PathBuf {
            let path = self.0.join(name);
            RgbaImage::from_pixel(3, 2, xcap::image::Rgba([1, 2, 3, 255]))
                .save_with_format(&path, xcap::image::ImageFormat::Png)
                .expect("write the PNG");
            path
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_picture_is_read_and_deleted() {
        let scratch = Scratch::new("read");
        let path = scratch.png("a.png");
        let image = take_file(&path).expect("picture");
        assert_eq!(image.dimensions(), (3, 2));
        assert_eq!(image.get_pixel(2, 1).0, [1, 2, 3, 255]);
        assert!(!path.exists());
    }

    #[test]
    fn a_file_that_is_no_picture_is_deleted_too() {
        let scratch = Scratch::new("corrupt");
        let path = scratch.0.join("a.png");
        std::fs::write(&path, b"not a PNG").expect("write");
        assert!(take_file(&path).is_err());
        assert!(!path.exists());
    }

    #[test]
    fn a_symlink_is_never_followed() {
        let scratch = Scratch::new("symlink");
        let elsewhere = scratch.png("elsewhere.png");
        let link = scratch.0.join("a.png");
        std::os::unix::fs::symlink(&elsewhere, &link).expect("symlink");
        assert!(take_file(&link).is_err());
        assert!(std::fs::symlink_metadata(&link).is_err(), "the link stays");
        assert!(elsewhere.exists());
    }

    #[test]
    fn a_directory_or_nothing_is_an_error_and_stays() {
        let scratch = Scratch::new("other");
        assert!(take_file(&scratch.0.join("missing.png")).is_err());
        let dir = scratch.0.join("a.png");
        std::fs::create_dir(&dir).expect("directory");
        assert!(take_file(&dir).is_err());
        assert!(dir.is_dir());
    }
}
