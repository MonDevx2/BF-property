use crate::error::{AppError, AppResult};
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024; // 5 MB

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
        _ => "outside",
    }
}

pub async fn save_image_bytes(
    upload_dir: &Path,
    category: &str,
    bytes: &[u8],
) -> AppResult<String> {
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

    let dir = upload_dir.join(category);
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to create upload dir: {e}")))?;

    let filename = format!("{}.{ext}", Uuid::new_v4());
    let path: PathBuf = dir.join(&filename);
    tokio::fs::write(&path, bytes)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to save uploaded file: {e}")))?;

    Ok(format!("/uploads/{category}/{filename}"))
}

pub async fn remove_local_upload_if_owned(upload_dir: &Path, url: &str) {
    let Some(rel) = url.strip_prefix("/uploads/") else {
        return;
    };
    // Never remove shared seed assets or traverse upward
    if rel.starts_with("seed/") || rel.contains("..") {
        return;
    }
    let full = upload_dir.join(rel);
    if full.exists() {
        if let Err(e) = tokio::fs::remove_file(&full).await {
            tracing::warn!(error = %e, path = %full.display(), "Failed to delete uploaded image");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_jpeg_png_webp_magic_bytes() {
        assert_eq!(detect_image_extension(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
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
        assert_eq!(sanitize_category(Some("../evil")), "outside");
        assert_eq!(sanitize_category(None), "outside");
    }
}
