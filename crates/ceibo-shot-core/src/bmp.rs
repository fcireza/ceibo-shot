//! A minimal BMP encoder for the frozen screen frame.
//!
//! The overlay shows the captured screen in a webview. PNG would cost tens of milliseconds to
//! encode a 5K frame; an uncompressed top-down 32-bit BMP is a header plus a channel swap, so
//! the overlay can appear inside the 150 ms budget (S7). The final image is cropped from the
//! original pixels, so nothing is lost.

const FILE_HEADER: usize = 14;
const INFO_HEADER: usize = 40;
/// Offset of the pixel data in the file.
pub const PIXEL_OFFSET: usize = FILE_HEADER + INFO_HEADER;

/// Encodes tightly packed RGBA8 pixels (row-major, top row first) as a 32-bit BMP.
///
/// Returns `None` when a dimension is zero, the buffer length is not `width * height * 4`,
/// or the file would not fit the 32-bit BMP size fields.
pub fn rgba_to_bmp(width: u32, height: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    if width == 0 || height == 0 {
        return None;
    }
    let pixel_bytes = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)?;
    if rgba.len() != pixel_bytes || i32::try_from(height).is_err() || i32::try_from(width).is_err()
    {
        return None;
    }
    let file_size = u32::try_from(PIXEL_OFFSET.checked_add(pixel_bytes)?).ok()?;
    let mut out = Vec::with_capacity(file_size as usize);
    // BITMAPFILEHEADER
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(PIXEL_OFFSET as u32).to_le_bytes());
    // BITMAPINFOHEADER; a negative height means rows are stored top-down.
    out.extend_from_slice(&(INFO_HEADER as u32).to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(-(height as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // planes
    out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB, no compression
    out.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes()); // 72 dpi
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&[0; 8]); // palette counts
    let (pixels, _) = rgba.as_chunks::<4>();
    for [r, g, b, _] in pixels {
        out.extend_from_slice(&[*b, *g, *r, 255]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u32_at(b: &[u8], i: usize) -> u32 {
        u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
    }

    #[test]
    fn writes_a_top_down_32_bit_header() {
        let bmp = rgba_to_bmp(2, 1, &[1, 2, 3, 4, 5, 6, 7, 8]).expect("bmp");
        assert_eq!(&bmp[0..2], b"BM");
        assert_eq!(u32_at(&bmp, 2) as usize, bmp.len());
        assert_eq!(bmp.len(), PIXEL_OFFSET + 8);
        assert_eq!(u32_at(&bmp, 10) as usize, PIXEL_OFFSET);
        assert_eq!(u32_at(&bmp, 18), 2);
        assert_eq!(u32_at(&bmp, 22) as i32, -1);
        assert_eq!(u16::from_le_bytes([bmp[28], bmp[29]]), 32);
    }

    #[test]
    fn swaps_to_bgr_and_makes_pixels_opaque() {
        let bmp = rgba_to_bmp(2, 1, &[1, 2, 3, 4, 5, 6, 7, 8]).expect("bmp");
        assert_eq!(&bmp[PIXEL_OFFSET..], &[3, 2, 1, 255, 7, 6, 5, 255]);
    }

    #[test]
    fn rejects_empty_or_mismatched_buffers() {
        assert!(rgba_to_bmp(0, 1, &[]).is_none());
        assert!(rgba_to_bmp(1, 0, &[]).is_none());
        assert!(rgba_to_bmp(2, 2, &[0; 15]).is_none());
        assert!(rgba_to_bmp(2, 2, &[0; 17]).is_none());
    }
}
