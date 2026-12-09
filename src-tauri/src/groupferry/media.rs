//! Image validation and derived fingerprints for the GroupFerry plugin.
//!
//! The panel only sends bytes; the host owns the file name, MIME type and the
//! on-disk representation. A 64-bit difference hash survives the PNG
//! re-encoding the WeChat runner performs, so harvested screenshots can be
//! matched against the user's original uploads.

use std::fs;
use std::io::Cursor;
use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat};
use md5::Md5;
use sha2::{Digest, Sha256};

pub const MAX_IMAGE_SIDE: u32 = 480;
pub const THUMB_QUALITY: u8 = 78;
pub const AVATAR_SIDE: u32 = 96;
pub const AVATAR_QUALITY: u8 = 86;
pub const MAX_AVATAR_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct SavedImage {
    pub filename: String,
    pub original_name: String,
    pub mime: String,
    pub size: i64,
    pub width: i64,
    pub height: i64,
    pub sha256: String,
    pub content_hash: String,
}

pub fn save_image(
    data: &[u8],
    original_name: &str,
    asset_dir: &Path,
    thumb_dir: &Path,
    asset_id: &str,
    max_bytes: usize,
) -> Result<SavedImage, String> {
    let original_name = safe_filename(original_name);
    if data.is_empty() {
        return Err("收到空文件".into());
    }
    if data.len() > max_bytes {
        return Err(format!(
            "「{}」超过单张 {} MB 限制",
            original_name,
            max_bytes / (1024 * 1024)
        ));
    }

    let format = image::guess_format(data)
        .map_err(|_| format!("「{original_name}」不是可识别的图片"))?;
    let (mime, suffix) = match format {
        ImageFormat::Png => ("image/png", ".png"),
        ImageFormat::Jpeg => ("image/jpeg", ".jpg"),
        ImageFormat::WebP => ("image/webp", ".webp"),
        ImageFormat::Gif => ("image/gif", ".gif"),
        ImageFormat::Bmp => ("image/bmp", ".bmp"),
        _ => return Err("暂不支持这个图片格式，请使用 PNG / JPG / WEBP / GIF".into()),
    };

    let image = image::load_from_memory_with_format(data, format)
        .map_err(|error| format!("「{original_name}」不是可识别的图片：{error}"))?;
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return Err("图片尺寸无效".into());
    }

    fs::create_dir_all(asset_dir).map_err(|error| error.to_string())?;
    fs::create_dir_all(thumb_dir).map_err(|error| error.to_string())?;
    let filename = format!("{asset_id}{suffix}");
    fs::write(asset_dir.join(&filename), data).map_err(|error| error.to_string())?;
    write_thumbnail(&image, &thumb_dir.join(format!("{asset_id}.jpg")))?;

    let digest = Sha256::digest(data);
    Ok(SavedImage {
        filename,
        original_name,
        mime: mime.into(),
        size: data.len() as i64,
        width: width as i64,
        height: height as i64,
        sha256: hex::encode(digest),
        content_hash: perceptual_hash(&image),
    })
}

/// Turn a runner-cropped chat avatar into a square JPEG.
///
/// The runner only sends the header crop; the host owns the filename, so a
/// group name can never be used as a path. Anything smaller than 16px is
/// rejected instead of being upscaled into a blurry placeholder.
pub fn save_avatar(
    data: &[u8],
    avatar_dir: &Path,
    group_id: &str,
) -> Result<String, String> {
    if data.is_empty() {
        return Err("头像数据为空".into());
    }
    if data.len() > MAX_AVATAR_BYTES {
        return Err("头像超过 2 MB 限制".into());
    }
    let format = image::guess_format(data)
        .map_err(|_| "头像不是可识别的图片".to_string())?;
    let image = image::load_from_memory_with_format(data, format)
        .map_err(|error| format!("头像无法解码：{error}"))?;
    let (width, height) = image.dimensions();
    if width < 16 || height < 16 {
        return Err("头像尺寸过小".into());
    }
    let square = image.resize_to_fill(AVATAR_SIDE, AVATAR_SIDE, FilterType::Lanczos3);
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut Cursor::new(&mut bytes), AVATAR_QUALITY)
        .encode_image(&DynamicImage::ImageRgb8(square.to_rgb8()))
        .map_err(|error| error.to_string())?;
    fs::create_dir_all(avatar_dir).map_err(|error| error.to_string())?;
    let filename = format!("{group_id}.jpg");
    fs::write(avatar_dir.join(&filename), &bytes).map_err(|error| error.to_string())?;
    let digest = format!("{:x}", Md5::digest(&bytes));
    Ok(format!("{filename}|{digest}"))
}

pub fn write_thumbnail(image: &DynamicImage, target: &Path) -> Result<(), String> {
    let thumb = image.thumbnail(MAX_IMAGE_SIDE, MAX_IMAGE_SIDE).to_rgb8();
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut Cursor::new(&mut bytes), THUMB_QUALITY)
        .encode_image(&DynamicImage::ImageRgb8(thumb))
        .map_err(|error| error.to_string())?;
    fs::write(target, bytes).map_err(|error| error.to_string())
}

pub fn ensure_thumbnail(
    source: &Path,
    target: &Path,
) -> Result<Vec<u8>, String> {
    if target.is_file() {
        return fs::read(target).map_err(|error| error.to_string());
    }
    let image = image::open(source).map_err(|error| error.to_string())?;
    write_thumbnail(&image, target)?;
    fs::read(target).map_err(|error| error.to_string())
}

/// 64-bit difference hash followed by 3 average RGB bytes, mirroring the
/// Python implementation so existing harvest data keeps matching.
pub fn perceptual_hash(image: &DynamicImage) -> String {
    let gray = image.resize_exact(9, 8, FilterType::Lanczos3).to_luma8();
    let mut bits: u64 = 0;
    for row in 0..8u32 {
        for column in 0..8u32 {
            bits = (bits << 1)
                | u64::from(
                    gray.get_pixel(column, row)[0] > gray.get_pixel(column + 1, row)[0],
                );
        }
    }
    let rgb = image.resize_exact(1, 1, FilterType::Lanczos3).to_rgb8();
    let pixel = rgb.get_pixel(0, 0);
    format!(
        "{bits:016x}{:02x}{:02x}{:02x}",
        pixel[0], pixel[1], pixel[2]
    )
}

pub fn hash_distance(left: &str, right: &str) -> u32 {
    if left.len() == 22 && right.len() == 22 {
        let (Ok(left_bits), Ok(right_bits)) = (
            u64::from_str_radix(&left[..16], 16),
            u64::from_str_radix(&right[..16], 16),
        ) else {
            return 64;
        };
        let mut channels = [0u32; 3];
        for (index, slot) in channels.iter_mut().enumerate() {
            let start = 16 + index * 2;
            let (Ok(a), Ok(b)) = (
                u8::from_str_radix(&left[start..start + 2], 16),
                u8::from_str_radix(&right[start..start + 2], 16),
            ) else {
                return 64;
            };
            *slot = u32::from(a.abs_diff(b));
        }
        if channels.iter().any(|value| *value > 18) {
            return 64;
        }
        return (left_bits ^ right_bits).count_ones();
    }
    let (Ok(left_bits), Ok(right_bits)) = (
        u64::from_str_radix(left, 16),
        u64::from_str_radix(right, 16),
    ) else {
        return 64;
    };
    (left_bits ^ right_bits).count_ones()
}

pub fn safe_filename(name: &str) -> String {
    let base = Path::new(name)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("image");
    let mut clean = String::with_capacity(base.len());
    for character in base.chars() {
        if character.is_alphanumeric() || matches!(character, '.' | '-' | '_') {
            clean.push(character);
        } else {
            clean.push('_');
        }
    }
    let clean = clean.trim_matches(['.', '_']).to_string();
    let clean: String = clean.chars().take(120).collect();
    if clean.is_empty() {
        "image".into()
    } else {
        clean
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};

    fn gradient(width: u32, height: u32) -> DynamicImage {
        DynamicImage::ImageRgb8(RgbImage::from_fn(width, height, |x, y| {
            Rgb([(x * 4) as u8, (y * 4) as u8, ((x + y) * 2) as u8])
        }))
    }

    #[test]
    fn hash_is_stable_for_the_same_image() {
        let image = gradient(80, 60);
        assert_eq!(perceptual_hash(&image), perceptual_hash(&image.clone()));
        assert_eq!(perceptual_hash(&image).len(), 22);
    }

    #[test]
    fn distance_rejects_unrelated_images_but_accepts_reencodes() {
        let first = perceptual_hash(&gradient(80, 60));
        let second = perceptual_hash(&gradient(79, 61));
        assert!(hash_distance(&first, &second) <= 8);
        let unrelated = perceptual_hash(&DynamicImage::ImageRgb8(RgbImage::from_fn(
            80,
            60,
            |x, y| Rgb([255 - (x * 3) as u8, (y * 2) as u8, 128]),
        )));
        assert!(hash_distance(&first, &unrelated) > 8);
    }

    #[test]
    fn filename_strips_paths_and_separators() {
        assert_eq!(safe_filename("../../a b\\c.png"), "c.png");
        assert_eq!(safe_filename(""), "image");
    }
}
