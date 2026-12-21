//! Product pictures. Every upload is decoded and encoded again, so only real images are stored
//! and phone metadata such as the GPS position is dropped.

use std::io::Cursor;
use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader, Rgb, RgbImage};

use crate::bail_user;
use crate::error::{Error, Result};
use crate::util::random_hex;

const MAX_BYTES: usize = 20 * 1024 * 1024;
const MAX_PIXELS: u64 = 40_000_000;
/// Longest side of the stored picture.
const LARGE: u32 = 1000;
/// Side of the square thumbnail shown in lists.
const THUMB: u32 = 240;
const QUALITY: u8 = 85;

/// Names look like p0123456789abcdef.jpg. Pictures imported from the older site are .webp.
pub fn valid_name(file: &str) -> bool {
    let Some((stem, ext)) = file.split_once('.') else { return false };
    matches!(ext, "jpg" | "webp")
        && stem.len() == 17
        && stem.starts_with('p')
        && stem[1..].bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn thumb_name(file: &str) -> String {
    file.replace('.', "_t.")
}

pub fn url(file: Option<&str>, thumb: bool) -> Option<String> {
    let file = file.filter(|f| valid_name(f))?;
    Some(format!("/uploads/products/{}", if thumb { thumb_name(file) } else { file.to_owned() }))
}

/// Checks and re-encodes an uploaded picture. Returns the new file name.
pub fn store(bytes: &[u8], dir: &Path) -> Result<String> {
    if bytes.len() > MAX_BYTES {
        bail_user!("حجم الصورة كبير جداً (الحد 20 ميغابايت)");
    }
    let invalid = || Error::user("الملف ليس صورة صالحة — استخدم JPG أو PNG أو WebP");
    let mut decoder = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?.into_decoder().map_err(|_| invalid())?;
    let (w, h) = decoder.dimensions();
    if u64::from(w) * u64::from(h) > MAX_PIXELS {
        bail_user!("أبعاد الصورة كبيرة جداً");
    }
    let orientation = decoder.orientation().map_err(|_| invalid())?;
    let mut img = DynamicImage::from_decoder(decoder).map_err(|_| invalid())?;
    img.apply_orientation(orientation);
    let img = DynamicImage::ImageRgb8(on_white(&img));

    std::fs::create_dir_all(dir)?;
    let name = format!("p{}.jpg", random_hex(8));
    let large = if img.width().max(img.height()) > LARGE { img.resize(LARGE, LARGE, FilterType::Lanczos3) } else { img.clone() };
    let side = THUMB.min(img.width()).min(img.height());
    write(&large, &dir.join(&name))?;
    write(&img.resize_to_fill(side, side, FilterType::Lanczos3), &dir.join(thumb_name(&name)))?;
    Ok(name)
}

/// JPEG has no transparency: transparent areas become white, not black.
fn on_white(img: &DynamicImage) -> RgbImage {
    if !img.color().has_alpha() {
        return img.to_rgb8();
    }
    let rgba = img.to_rgba8();
    RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [r, g, b, a] = rgba.get_pixel(x, y).0;
        let over = |v: u8| ((u32::from(v) * u32::from(a) + 255 * (255 - u32::from(a))) / 255) as u8;
        Rgb([over(r), over(g), over(b)])
    })
}

fn write(img: &DynamicImage, path: &Path) -> Result<()> {
    let mut out = Vec::new();
    img.write_with_encoder(JpegEncoder::new_with_quality(&mut out, QUALITY))?;
    std::fs::write(path, out)?;
    Ok(())
}

/// Removes pictures and their thumbnails. A file that is already gone is not an error.
pub fn delete_all(dir: &Path, files: &[String]) {
    for file in files.iter().filter(|f| valid_name(f)) {
        for name in [file.clone(), thumb_name(file)] {
            let _ = std::fs::remove_file(dir.join(name));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_file_names_are_accepted() {
        assert_eq!(url(Some("p9ea9e17fd41dd0b1.webp"), true).unwrap(), "/uploads/products/p9ea9e17fd41dd0b1_t.webp");
        assert!(url(Some("../../.env"), false).is_none());
        assert!(url(Some("p9ea9e17fd41dd0b1.php"), false).is_none());
        assert!(url(None, false).is_none());
    }

    #[test]
    fn pictures_are_resized_and_get_a_square_thumbnail() {
        let dir = std::env::temp_dir().join(format!("aromenza-test-{}", random_hex(4)));
        let mut png = Vec::new();
        DynamicImage::new_rgba8(1600, 800).write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let name = store(&png, &dir).unwrap();
        let large = image::open(dir.join(&name)).unwrap();
        let thumb = image::open(dir.join(thumb_name(&name))).unwrap();
        assert_eq!((large.width(), large.height()), (1000, 500));
        assert_eq!((thumb.width(), thumb.height()), (240, 240));
        assert!(large.to_rgb8().get_pixel(10, 10).0[0] > 250, "transparent pixels must become white");
        delete_all(&dir, &[name]);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn other_files_are_refused() {
        assert!(matches!(store(b"<?php echo 1;", &std::env::temp_dir()), Err(Error::User(_))));
    }
}
