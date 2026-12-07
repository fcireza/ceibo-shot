//! Final output of a capture: copy to the clipboard, save to a folder, and the pixel crop the
//! overlay composes its annotations over. The webview sends PNG bytes (binary invoke body);
//! errors are messages the overlay shows inline.

use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ceibo_shot_core::output::{self, Format, SaveOptions, Stamp};
use ceibo_shot_core::settings::Notice;
use ceibo_shot_core::shortcut::Platform;
use chrono::{Datelike, Timelike};
use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, ImageFormat, RgbaImage};
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::{AppHandle, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::frame::Frames;

/// JPEG quality of saved files.
const JPEG_QUALITY: u8 = 92;

/// The save settings in Tauri state. `None` when the system has no Pictures folder; T9 will
/// replace the value from the Settings window.
pub struct Save(pub Mutex<Option<SaveOptions>>);

impl Default for Save {
    fn default() -> Self {
        let folder = dirs::picture_dir().or_else(|| dirs::home_dir().map(|h| h.join("Pictures")));
        Self(Mutex::new(folder.map(|folder| SaveOptions {
            folder,
            format: Format::Png,
        })))
    }
}

fn now() -> Stamp {
    let t = chrono::Local::now();
    Stamp {
        year: t.year(),
        month: t.month(),
        day: t.day(),
        hour: t.hour(),
        minute: t.minute(),
        second: t.second(),
    }
}

/// The raw bytes of a binary invoke body.
fn body_bytes<'a>(request: &'a Request<'_>) -> Result<&'a [u8], String> {
    match request.body() {
        InvokeBody::Raw(bytes) => Ok(bytes),
        InvokeBody::Json(_) => Err("se esperaba la imagen como datos binarios".to_string()),
    }
}

fn decode_png(bytes: &[u8]) -> Result<RgbaImage, String> {
    image::load_from_memory_with_format(bytes, ImageFormat::Png)
        .map(|image| image.into_rgba8())
        .map_err(|e| format!("la imagen no es un PNG válido: {e}"))
}

/// The bytes to write for `format`: the PNG as it came (after checking it decodes), or JPEG.
fn encode(png: &[u8], format: Format) -> Result<Vec<u8>, String> {
    let image = decode_png(png)?;
    match format {
        Format::Png => Ok(png.to_vec()),
        Format::Jpg => {
            // JPEG has no alpha; a screen capture is opaque, so dropping it loses nothing.
            let rgb = image::DynamicImage::ImageRgba8(image).into_rgb8();
            let mut out = Vec::new();
            JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY)
                .encode(
                    rgb.as_raw(),
                    rgb.width(),
                    rgb.height(),
                    ExtendedColorType::Rgb8,
                )
                .map_err(|e| format!("no se pudo codificar el JPEG: {e}"))?;
            Ok(out)
        }
    }
}

/// Writes `bytes` to the first free candidate name, creating the folder if needed. The exclusive
/// create means an existing file (even one made a moment ago) is never overwritten.
fn write_unique(options: &SaveOptions, stamp: Stamp, bytes: &[u8]) -> Result<PathBuf, String> {
    std::fs::create_dir_all(&options.folder)
        .map_err(|e| format!("no se pudo crear {}: {e}", options.folder.display()))?;
    for path in output::candidates(options, stamp) {
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                if let Err(e) = file.write_all(bytes) {
                    drop(file);
                    let _ = std::fs::remove_file(&path);
                    return Err(format!("no se pudo escribir {}: {e}", path.display()));
                }
                return Ok(path);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("no se pudo guardar {}: {e}", path.display())),
        }
    }
    Err("hay demasiadas capturas con el mismo nombre".to_string())
}

/// Raw RGBA of the rectangle `x, y, w, h` (frame pixels) of `image`; `None` when it is empty
/// or reaches outside the image.
fn crop_rgba(image: &RgbaImage, x: u32, y: u32, w: u32, h: u32) -> Option<Vec<u8>> {
    let right = x.checked_add(w)?;
    let bottom = y.checked_add(h)?;
    if w == 0 || h == 0 || right > image.width() || bottom > image.height() {
        return None;
    }
    Some(
        image::imageops::crop_imm(image, x, y, w, h)
            .to_image()
            .into_raw(),
    )
}

/// The original pixels of the selection (`w * h * 4` RGBA bytes), so the webview composes its
/// annotations over untainted pixels at full frame resolution.
#[tauri::command]
pub fn frame_crop(app: AppHandle, x: u32, y: u32, w: u32, h: u32) -> Result<Response, String> {
    let frame = app
        .state::<Frames>()
        .current()
        .ok_or("no hay una captura para recortar")?;
    crop_rgba(&frame.image, x, y, w, h)
        .map(Response::new)
        .ok_or_else(|| "la selección está fuera de la pantalla capturada".to_string())
}

/// Passes `result` through; an error also raises the failure notification (always shown), on
/// top of the inline message the overlay draws from the returned error.
fn notified<T>(app: &AppHandle, result: Result<T, String>) -> Result<T, String> {
    if let Err(message) = &result {
        crate::notify::failure(app, message);
    }
    result
}

/// Copies the PNG in the request body to the clipboard as an image.
#[tauri::command]
pub async fn output_copy(app: AppHandle, request: Request<'_>) -> Result<(), String> {
    let result = copy(&app, &request);
    notified(&app, result)
}

fn copy(app: &AppHandle, request: &Request<'_>) -> Result<(), String> {
    let image = decode_png(body_bytes(request)?)?;
    let (w, h) = image.dimensions();
    app.clipboard()
        .write_image(&tauri::image::Image::new_owned(image.into_raw(), w, h))
        .map_err(|e| format!("no se pudo copiar al portapapeles: {e}"))?;
    crate::notify::show(app, Notice::Copied, "Captura copiada al portapapeles.");
    Ok(())
}

/// Saves the PNG in the request body as a new file; returns its path.
#[tauri::command]
pub async fn output_save(app: AppHandle, request: Request<'_>) -> Result<String, String> {
    let result = save(&app, &request);
    notified(&app, result)
}

fn save(app: &AppHandle, request: &Request<'_>) -> Result<String, String> {
    let options = app
        .state::<Save>()
        .0
        .lock()
        .map_err(|_| "los ajustes de guardado no están disponibles")?
        .clone()
        .ok_or("no se encontró la carpeta Imágenes")?;
    let bytes = encode(body_bytes(request)?, options.format)?;
    let path = write_unique(&options, now(), &bytes)?;
    if crate::settings::current(app).reveal_after_save {
        reveal(&path);
    }
    let name = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    crate::notify::saved(app, &format!("Captura guardada: {name}"), &path);
    Ok(path.display().to_string())
}

/// Shows the saved file in the file manager (see `ceibo_shot_core::reveal`). A file manager that
/// cannot start is logged: the screenshot is already saved.
pub(crate) fn reveal(path: &Path) {
    let plan = ceibo_shot_core::reveal::command(Platform::current(), path);
    let mut command = std::process::Command::new(plan.program);
    add_args(&mut command, &plan);
    match command.spawn() {
        // Reap the child so it does not linger as a zombie.
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        Err(e) => eprintln!(
            "ceibo-shot: cannot show the file with {}: {e}",
            plan.program
        ),
    }
}

/// Explorer wants its `/select,"path"` argument untouched, so it is passed raw.
#[cfg(windows)]
fn add_args(command: &mut std::process::Command, plan: &ceibo_shot_core::reveal::Command) {
    use std::os::windows::process::CommandExt;
    if plan.raw_args {
        for arg in &plan.args {
            command.raw_arg(arg);
        }
    } else {
        command.args(&plan.args);
    }
}

#[cfg(not(windows))]
fn add_args(command: &mut std::process::Command, plan: &ceibo_shot_core::reveal::Command) {
    command.args(&plan.args);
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

    fn png_of(w: u32, h: u32) -> Vec<u8> {
        let image = RgbaImage::from_fn(w, h, |x, y| image::Rgba([x as u8, y as u8, 9, 255]));
        let mut out = std::io::Cursor::new(Vec::new());
        image
            .write_to(&mut out, ImageFormat::Png)
            .expect("encode png");
        out.into_inner()
    }

    /// A fresh folder under the system temp dir, removed by the caller.
    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ceibo-shot-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn crop_returns_the_selected_pixels() {
        let image = RgbaImage::from_fn(4, 3, |x, y| image::Rgba([x as u8, y as u8, 0, 255]));
        let raw = crop_rgba(&image, 1, 1, 2, 2).expect("crop");
        assert_eq!(raw.len(), 2 * 2 * 4);
        assert_eq!(&raw[0..4], &[1, 1, 0, 255]);
        assert_eq!(&raw[12..16], &[2, 2, 0, 255]);
    }

    #[test]
    fn crop_rejects_empty_and_outside_rectangles() {
        let image = RgbaImage::new(4, 3);
        assert!(crop_rgba(&image, 0, 0, 0, 1).is_none());
        assert!(crop_rgba(&image, 0, 0, 5, 1).is_none());
        assert!(crop_rgba(&image, 3, 0, 2, 1).is_none());
        assert!(crop_rgba(&image, u32::MAX, 0, 2, 1).is_none());
        assert!(crop_rgba(&image, 0, 0, 4, 3).is_some());
    }

    #[test]
    fn png_passes_through_and_jpg_is_reencoded() {
        let png = png_of(8, 6);
        assert_eq!(encode(&png, Format::Png).expect("png"), png);
        let jpg = encode(&png, Format::Jpg).expect("jpg");
        assert_eq!(&jpg[..2], &[0xFF, 0xD8]);
        let back = image::load_from_memory_with_format(&jpg, ImageFormat::Jpeg).expect("decode");
        assert_eq!((back.width(), back.height()), (8, 6));
    }

    #[test]
    fn garbage_is_not_an_image() {
        assert!(encode(b"not a png", Format::Png).is_err());
        assert!(decode_png(&[]).is_err());
    }

    #[test]
    fn saving_twice_in_the_same_second_keeps_both_files() {
        let folder = scratch("collide");
        let options = SaveOptions {
            folder: folder.join("nested"),
            format: Format::Png,
        };
        let first = write_unique(&options, STAMP, b"one").expect("first");
        let second = write_unique(&options, STAMP, b"two").expect("second");
        assert_eq!(
            first.file_name().and_then(|n| n.to_str()),
            Some("Ceibo Shot 2026-12-04 at 21.03.15.png")
        );
        assert_eq!(
            second.file_name().and_then(|n| n.to_str()),
            Some("Ceibo Shot 2026-12-04 at 21.03.15 (2).png")
        );
        assert_eq!(std::fs::read(&first).expect("read"), b"one");
        assert_eq!(std::fs::read(&second).expect("read"), b"two");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn an_unwritable_folder_is_an_error() {
        let folder = scratch("blocked");
        std::fs::create_dir_all(&folder).expect("dir");
        let file = folder.join("a-file");
        std::fs::write(&file, b"x").expect("file");
        // A folder path under a regular file cannot be created.
        let options = SaveOptions {
            folder: file.join("sub"),
            format: Format::Png,
        };
        assert!(write_unique(&options, STAMP, b"x").is_err());
        let _ = std::fs::remove_dir_all(&folder);
    }
}
