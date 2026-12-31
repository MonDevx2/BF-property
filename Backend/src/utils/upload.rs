use crate::error::{AppError, AppResult};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, ImageReader, Limits};
use std::io::Cursor;
use std::path::{Component, Path, PathBuf};
use uuid::Uuid;

pub const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024; // 5 MB
const MAX_DIMENSION: u32 = 1600;
const THUMB_DIMENSION: u32 = 480;
const MAX_DECODE_DIMENSION: u32 = 8192;
const MAX_DECODE_ALLOC_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct SavedImage {
    pub original: String,
    pub thumbnail: String,
}

pub fn detect_image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some("png");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    None
}

pub fn sanitize_category(raw: Option<&str>) -> &'static str {
    match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("inside") => "inside",
        Some("avatars") | Some("avatar") => "avatars",
        Some("chat") => "chat",
        _ => "outside",
    }
}

fn is_safe_segment(seg: &str) -> bool {
    !seg.is_empty()
        && seg.len() <= 200
        && seg != "."
        && seg != ".."
        && seg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')
}

/// Strictly validates `/uploads/<cat>/<file>` URLs against traversal or absolute path tricks.
pub fn is_safe_upload_url(url: &str) -> bool {
    if url.len() > 220 {
        return false;
    }
    let Some(rel) = url.strip_prefix("/uploads/") else {
        return false;
    };
    if rel.starts_with('/') || rel.contains('\\') || rel.contains('?') || rel.contains('#') {
        return false;
    }
    let mut parts = rel.split('/');
    let (Some(cat), Some(file), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    matches!(cat, "outside" | "inside" | "avatars" | "seed" | "chat") && is_safe_segment(file)
}

/// Allows safe local `/uploads/...`, `/images/...`, or clean `https://` image URLs only.
pub fn is_safe_image_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.len() > 500 {
        return false;
    }
    if trimmed
        .bytes()
        .any(|b| b <= 0x20 || b == b'<' || b == b'>' || b == b'"' || b == b'\'' || b == b'\\')
    {
        return false;
    }
    if trimmed.starts_with("/uploads/") {
        return is_safe_upload_url(trimmed);
    }
    if let Some(rel) = trimmed.strip_prefix("/images/") {
        if rel.is_empty() || rel.starts_with('/') || rel.contains("..") {
            return false;
        }
        return rel.split('/').all(is_safe_segment);
    }
    if let Some(rest) = trimmed.strip_prefix("https://") {
        return !rest.is_empty() && !rest.starts_with('/') && !rest.contains("..");
    }
    false
}

/// Validates virtual/video tour links (HTTPS URLs only, no traversal or injection chars).
pub fn is_safe_tour_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.len() > 500 {
        return false;
    }
    if trimmed
        .bytes()
        .any(|b| b <= 0x20 || b == b'<' || b == b'>' || b == b'"' || b == b'\'' || b == b'\\')
    {
        return false;
    }
    let Some(rest) = trimmed.strip_prefix("https://") else {
        return false;
    };
    if rest.is_empty() || rest.starts_with('/') || rest.contains("..") {
        return false;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty() && host.contains('.') && !host.starts_with('.') && !host.ends_with('.')
}

fn encode_optimized(img: &DynamicImage, keep_png: bool) -> Result<(Vec<u8>, &'static str), String> {
    let mut buf = Vec::new();
    if keep_png {
        img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        Ok((buf, "png"))
    } else {
        let rgb = img.to_rgb8();
        let mut encoder = JpegEncoder::new_with_quality(&mut buf, 85);
        encoder.encode_image(&rgb).map_err(|e| e.to_string())?;
        Ok((buf, "jpg"))
    }
}

fn optimize_and_thumb(raw: &[u8], orig_ext: &str) -> Option<(Vec<u8>, Vec<u8>, &'static str)> {
    let mut reader = ImageReader::new(Cursor::new(raw))
        .with_guessed_format()
        .ok()?;
    let format = reader.format()?;
    if !matches!(
        format,
        ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP
    ) {
        return None;
    }

    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_DECODE_DIMENSION);
    limits.max_image_height = Some(MAX_DECODE_DIMENSION);
    limits.max_alloc = Some(MAX_DECODE_ALLOC_BYTES);
    reader.limits(limits);

    let decoded = reader.decode().ok()?;
    let main_img = if decoded.width() > MAX_DIMENSION || decoded.height() > MAX_DIMENSION {
        decoded.resize(MAX_DIMENSION, MAX_DIMENSION, FilterType::Lanczos3)
    } else {
        decoded
    };
    let thumb_img = main_img.thumbnail(THUMB_DIMENSION, THUMB_DIMENSION);
    let keep_png = orig_ext == "png" && format == ImageFormat::Png;
    let (main_bytes, out_ext) = encode_optimized(&main_img, keep_png).ok()?;
    let (thumb_bytes, _) = encode_optimized(&thumb_img, keep_png).ok()?;
    Some((main_bytes, thumb_bytes, out_ext))
}

/// Shrinks a photo to a JPEG for places that must not be public: it is not stored in the upload folder.
pub async fn private_photo(bytes: Vec<u8>) -> AppResult<Vec<u8>> {
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(AppError::BadRequest(
            "Image size must not exceed 5 MB".to_string(),
        ));
    }
    if detect_image_extension(&bytes).is_none() {
        return Err(AppError::BadRequest(
            "Only JPEG, PNG, and WebP images are allowed".to_string(),
        ));
    }
    let (jpeg, _, _) = tokio::task::spawn_blocking(move || optimize_and_thumb(&bytes, "jpg"))
        .await
        .map_err(|e| AppError::Internal(format!("Image processing task failed: {e}")))?
        .ok_or_else(|| AppError::BadRequest("Invalid or unsupported image file".to_string()))?;
    Ok(jpeg)
}

/// A photo of a payment slip as a JPEG data URL
pub async fn slip_data_url(bytes: Vec<u8>) -> AppResult<String> {
    let jpeg = private_photo(bytes).await?;
    Ok(format!("data:image/jpeg;base64,{}", STANDARD.encode(jpeg)))
}

pub async fn save_image_bytes(
    upload_dir: &Path,
    category: &str,
    bytes: &[u8],
) -> AppResult<SavedImage> {
    if bytes.is_empty() {
        return Err(AppError::BadRequest("Uploaded file is empty".to_string()));
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(AppError::BadRequest(
            "Image size must not exceed 5 MB".to_string(),
        ));
    }
    let ext = detect_image_extension(bytes).ok_or_else(|| {
        AppError::BadRequest("Only JPEG, PNG, and WebP images are allowed".to_string())
    })?;
    let safe_cat = sanitize_category(Some(category));

    let owned_bytes = bytes.to_vec();
    let (main_bytes, thumb_bytes, out_ext) =
        tokio::task::spawn_blocking(move || optimize_and_thumb(&owned_bytes, ext))
            .await
            .map_err(|e| AppError::Internal(format!("Image processing task failed: {e}")))?
            .ok_or_else(|| AppError::BadRequest("Invalid or unsupported image file".to_string()))?;

    let dir = upload_dir.join(safe_cat);
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to create upload dir: {e}")))?;

    let stem = Uuid::new_v4();
    let main_name = format!("{stem}.{out_ext}");
    let thumb_name = format!("{stem}_thumb.{out_ext}");
    let main_path: PathBuf = dir.join(&main_name);
    let thumb_path: PathBuf = dir.join(&thumb_name);
    tokio::fs::write(&main_path, main_bytes)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to save uploaded image: {e}")))?;
    tokio::fs::write(&thumb_path, thumb_bytes)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to save thumbnail image: {e}")))?;
    Ok(SavedImage {
        original: format!("/uploads/{safe_cat}/{main_name}"),
        thumbnail: format!("/uploads/{safe_cat}/{thumb_name}"),
    })
}

pub async fn remove_local_upload_if_owned(upload_dir: &Path, url: &str) {
    if !is_safe_upload_url(url) || url.starts_with("/uploads/seed/") {
        return;
    }
    let Some(rel) = url.strip_prefix("/uploads/") else {
        return;
    };
    let rel_path = Path::new(rel);
    if !rel_path
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
    {
        return;
    }

    let Ok(canonical_root) = tokio::fs::canonicalize(upload_dir).await else {
        return;
    };
    let full = canonical_root.join(rel_path);
    let Some(parent) = full.parent() else {
        return;
    };
    let Ok(canonical_parent) = tokio::fs::canonicalize(parent).await else {
        return;
    };
    if !canonical_parent.starts_with(&canonical_root) {
        return;
    }
    let Some(file_name) = full.file_name() else {
        return;
    };
    let safe_full = canonical_parent.join(file_name);

    if safe_full.is_file() {
        if let Err(e) = tokio::fs::remove_file(&safe_full).await {
            tracing::warn!(error = %e, path = %safe_full.display(), "Failed to delete uploaded image");
        }
    }
    // Remove sibling *_thumb.<ext> if present
    if let (Some(stem), Some(ext)) = (
        safe_full.file_stem().and_then(|s| s.to_str()),
        safe_full.extension().and_then(|e| e.to_str()),
    ) {
        if !stem.ends_with("_thumb") {
            let thumb = canonical_parent.join(format!("{stem}_thumb.{ext}"));
            if thumb.is_file() {
                let _ = tokio::fs::remove_file(&thumb).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_jpeg_png_webp_magic_bytes() {
        assert_eq!(
            detect_image_extension(&[0xFF, 0xD8, 0xFF, 0xE0]),
            Some("jpg")
        );
        assert_eq!(
            detect_image_extension(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00]),
            Some("png")
        );
        assert_eq!(
            detect_image_extension(b"RIFF\x12\x34\x56\x78WEBPVP8 "),
            Some("webp")
        );
        assert_eq!(detect_image_extension(b"GIF89a..."), None);
        assert_eq!(detect_image_extension(b"not-an-image"), None);
    }

    #[test]
    fn sanitizes_upload_category() {
        assert_eq!(sanitize_category(Some("inside")), "inside");
        assert_eq!(sanitize_category(Some("avatar")), "avatars");
        assert_eq!(sanitize_category(Some("chat")), "chat");
        assert_eq!(sanitize_category(Some("../evil")), "outside");
        assert_eq!(sanitize_category(None), "outside");
    }

    #[test]
    fn validates_safe_upload_and_image_urls() {
        assert!(is_safe_upload_url("/uploads/outside/abc-123.jpg"));
        assert!(is_safe_upload_url("/uploads/chat/floorplan-1.png"));
        assert!(is_safe_upload_url("/uploads/seed/house-1.jpg"));
        assert!(!is_safe_upload_url("/uploads//tmp/canary.txt"));
        assert!(!is_safe_upload_url("/uploads/outside/../seed/a.jpg"));
        assert!(!is_safe_upload_url("/uploads/evil/a.jpg"));
        assert!(is_safe_image_url("/images/types/condo.jpg"));
        assert!(is_safe_image_url("https://cdn.example.com/a.jpg"));
        assert!(!is_safe_image_url("javascript:alert(1)"));
        assert!(!is_safe_image_url("data:image/svg+xml,<svg/>"));
        assert!(!is_safe_image_url("http://evil.com/a.jpg"));
    }

    #[test]
    fn validates_safe_tour_urls() {
        assert!(is_safe_tour_url("https://www.youtube.com/watch?v=abc123"));
        assert!(is_safe_tour_url("https://my.matterport.com/show/?m=xyz"));
        assert!(!is_safe_tour_url("http://www.youtube.com/watch?v=abc"));
        assert!(!is_safe_tour_url("javascript:alert(1)"));
        assert!(!is_safe_tour_url("https://example.com/../bad"));
        assert!(!is_safe_tour_url("https://bad<script>.com/x"));
    }

    #[test]
    fn rejects_polyglot_or_truncated_image_headers() {
        let fake_png = [
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, b'<', b's',
            b'c', b'r',
        ];
        assert!(optimize_and_thumb(&fake_png, "png").is_none());
    }

    #[test]
    fn resizes_large_image_and_generates_thumbnail() {
        let img = image::RgbaImage::new(2000, 1200);
        let mut raw = Vec::new();
        DynamicImage::ImageRgba8(img)
            .write_to(&mut Cursor::new(&mut raw), ImageFormat::Png)
            .unwrap();
        let (main_bytes, thumb_bytes, ext) = optimize_and_thumb(&raw, "png").unwrap();
        assert_eq!(ext, "png");
        let main_dec = image::load_from_memory(&main_bytes).unwrap();
        let thumb_dec = image::load_from_memory(&thumb_bytes).unwrap();
        assert!(main_dec.width() <= 1600 && main_dec.height() <= 1600);
        assert!(thumb_dec.width() <= 480 && thumb_dec.height() <= 480);
    }
}
