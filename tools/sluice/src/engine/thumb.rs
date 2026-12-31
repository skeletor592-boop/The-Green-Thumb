//! Small pictures of pictures, so a room shows what is in it before anything is downloaded.

use image::{ImageReader, Limits, codecs::jpeg::JpegEncoder, imageops::FilterType};
use std::{fs::File, io::BufReader, io::Cursor, path::Path};

/// The longer side, in pixels.
const SIDE: u32 = 192;
const QUALITY: u8 = 72;
/// Larger files are not worth waiting for.
const LARGEST: u64 = 80 << 20;
/// Memory a picture may take while it is made smaller; and what a small one from elsewhere may.
const MEMORY: u64 = 1 << 30;
const SMALL_MEMORY: u64 = 8 << 20;

/// Empty if it is no picture.
pub fn of(path: &Path, size: u64) -> Vec<u8> {
    if size > LARGEST {
        return Vec::new();
    }
    make(path).unwrap_or_default()
}

fn make(path: &Path) -> Option<Vec<u8>> {
    let known = ["png", "jpg", "jpeg", "gif", "bmp", "webp"];
    let ending = path.extension()?.to_string_lossy().to_lowercase();
    if !known.contains(&ending.as_str()) {
        return None;
    }
    let mut reader = ImageReader::new(BufReader::new(File::open(path).ok()?)).with_guessed_format().ok()?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(MEMORY);
    reader.limits(limits);
    let small = reader.decode().ok()?.resize(SIDE, SIDE, FilterType::Triangle).to_rgb8();
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, QUALITY).encode_image(&small).ok()?;
    Some(out)
}

/// Width, height and RGBA. Comes from elsewhere, so it may be anything.
pub fn open(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut reader = ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::Jpeg);
    let mut limits = Limits::default();
    (limits.max_image_width, limits.max_image_height, limits.max_alloc) = (Some(SIDE * 2), Some(SIDE * 2), Some(SMALL_MEMORY));
    reader.limits(limits);
    let picture = reader.decode().ok()?.to_rgba8();
    Some((picture.width(), picture.height(), picture.into_raw()))
}

/// Writes pixels from the clipboard as a PNG.
pub fn png(width: usize, height: usize, rgba: &[u8]) -> Option<Vec<u8>> {
    let mut out = Cursor::new(Vec::new());
    let picture = image::RgbaImage::from_raw(width as u32, height as u32, rgba.to_vec())?;
    picture.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_gets_smaller_and_nonsense_is_no_picture() {
        let dir = crate::engine::disk::tests::Temp::fresh();
        let png = png(400, 200, &[200; 400 * 200 * 4]).unwrap();
        let path = dir.0.join("a.png");
        std::fs::write(&path, &png).unwrap();
        let (w, h, rgba) = open(&of(&path, png.len() as u64)).unwrap();
        assert_eq!((w, h, rgba.len()), (192, 96, 192 * 96 * 4));
        std::fs::write(&path, b"not a picture").unwrap();
        assert!(of(&path, 13).is_empty());
        assert!(open(b"nonsense").is_none());
    }
}
