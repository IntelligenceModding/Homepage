use std::io::Cursor;
use std::path::Path;

use actix_web::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use actix_web::{delete, get, post, web, Error, HttpRequest, HttpResponse, Scope};
use image::ImageFormat;
use log::error;
use serde::Serialize;
use uuid::Uuid;

use crate::api::{is_safe_path_segment, read_bounded_payload};
use crate::auth::AdminUser;
use crate::storage::storage_manager::StorageManager;

const MAX_UPLOAD_BYTES: usize = 10 * 1024 * 1024; // 10 MiB

fn convert_png_to_webp(png_bytes: &[u8]) -> Result<Vec<u8>, String> {
    let img = image::load_from_memory_with_format(png_bytes, ImageFormat::Png)
        .map_err(|e| format!("invalid PNG image: {e}"))?;
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::WebP)
        .map_err(|e| format!("failed to encode WebP image: {e}"))?;
    Ok(out.into_inner())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaUploadResponse {
    pub url: String,
    pub filename: String,
    pub content_type: String,
    pub size: usize,
}

pub enum MediaStoreError {
    UnsupportedType(String),
    BadRequest(String),
    TooLarge(String),
    Internal,
}

pub async fn store_image_bytes(
    storage_manager: &StorageManager,
    raw_content_type: &str,
    mut bytes: Vec<u8>,
) -> Result<MediaUploadResponse, MediaStoreError> {
    let Some((mut ext, mut normalized_ct)) = extension_for_content_type(raw_content_type) else {
        return Err(MediaStoreError::UnsupportedType(
            "Only PNG, JPEG, WebP, GIF, and SVG image uploads are supported".to_string(),
        ));
    };

    if bytes.is_empty() {
        return Err(MediaStoreError::BadRequest("Empty upload payload".to_string()));
    }

    if bytes.len() > MAX_UPLOAD_BYTES {
        return Err(MediaStoreError::TooLarge("File exceeds 10 MiB limit".to_string()));
    }

    if normalized_ct == "image/png" {
        let raw_png = bytes;
        let converted = tokio::task::spawn_blocking(move || convert_png_to_webp(&raw_png)).await;
        match converted {
            Ok(Ok(webp_bytes)) => {
                bytes = webp_bytes;
                ext = "webp";
                normalized_ct = "image/webp";
            }
            Ok(Err(err)) => {
                return Err(MediaStoreError::BadRequest(err));
            }
            Err(err) => {
                error!("PNG to WebP conversion task failed: {err}");
                return Err(MediaStoreError::Internal);
            }
        }
    }

    let filename = format!("{}.{ext}", Uuid::new_v4());
    let storage_rel = format!("media/{filename}");

    storage_manager
        .put(Path::new(&storage_rel), &bytes)
        .await
        .map_err(|err| {
            error!("Failed to store media upload: {err}");
            MediaStoreError::Internal
        })?;

    Ok(MediaUploadResponse {
        url: format!("/api/v1/media/{filename}"),
        filename,
        content_type: normalized_ct.to_string(),
        size: bytes.len(),
    })
}

pub fn media_service() -> Scope {
    web::scope("/api/v1/media")
        .service(media_upload)
        .service(media_get)
        .service(media_delete)
}

fn extension_for_content_type(content_type: &str) -> Option<(&'static str, &'static str)> {
    let mime = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    match mime.as_str() {
        "image/png" => Some(("png", "image/png")),
        "image/jpeg" | "image/jpg" => Some(("jpg", "image/jpeg")),
        "image/webp" => Some(("webp", "image/webp")),
        "image/gif" => Some(("gif", "image/gif")),
        "image/svg+xml" => Some(("svg", "image/svg+xml")),
        _ => None,
    }
}

fn content_type_for_filename(filename: &str) -> &'static str {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else if lower.ends_with(".svg") {
        "image/svg+xml"
    } else {
        "application/octet-stream"
    }
}

fn is_valid_filename(filename: &str) -> bool {
    is_safe_path_segment(filename)
        && filename
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

#[post("")]
async fn media_upload(
    _admin: AdminUser,
    req: HttpRequest,
    mut payload: web::Payload,
    storage_manager: web::Data<StorageManager>,
) -> Result<HttpResponse, Error> {
    let raw_ct = req
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("image/png");

    let bytes = match read_bounded_payload(&mut payload, MAX_UPLOAD_BYTES).await {
        Ok(b) => b,
        Err(err) => return Ok(err.into_response("10 MiB")),
    };

    match store_image_bytes(&storage_manager, raw_ct, bytes).await {
        Ok(saved) => Ok(HttpResponse::Created().json(saved)),
        Err(MediaStoreError::UnsupportedType(msg)) => {
            Ok(HttpResponse::UnsupportedMediaType().body(msg))
        }
        Err(MediaStoreError::BadRequest(msg)) => Ok(HttpResponse::BadRequest().body(msg)),
        Err(MediaStoreError::TooLarge(msg)) => Ok(HttpResponse::PayloadTooLarge().body(msg)),
        Err(MediaStoreError::Internal) => Ok(HttpResponse::InternalServerError().finish()),
    }
}

#[get("/{filename}")]
async fn media_get(
    path: web::Path<String>,
    storage_manager: web::Data<StorageManager>,
) -> Result<HttpResponse, Error> {
    let filename = path.into_inner();
    if !is_valid_filename(&filename) {
        return Ok(HttpResponse::BadRequest().finish());
    }

    let storage_rel = format!("media/{filename}");
    match storage_manager.get(Path::new(&storage_rel)).await {
        Ok(Some(data)) => Ok(HttpResponse::Ok()
            .insert_header((CONTENT_TYPE, content_type_for_filename(&filename)))
            .insert_header((CACHE_CONTROL, "public, max-age=31536000, immutable"))
            .body(data)),
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Failed to serve media '{filename}': {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[delete("/{filename}")]
async fn media_delete(
    _admin: AdminUser,
    path: web::Path<String>,
    storage_manager: web::Data<StorageManager>,
) -> Result<HttpResponse, Error> {
    let filename = path.into_inner();
    if !is_valid_filename(&filename) {
        return Ok(HttpResponse::BadRequest().finish());
    }

    let storage_rel = format!("media/{filename}");
    match storage_manager.delete(Path::new(&storage_rel)).await {
        Ok(()) => Ok(HttpResponse::NoContent().finish()),
        Err(_) => Ok(HttpResponse::NotFound().finish()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn converts_rgba_png_to_valid_webp() {
        let mut img = RgbaImage::new(4, 4);
        img.put_pixel(0, 0, Rgba([91, 33, 182, 255]));
        img.put_pixel(1, 1, Rgba([0, 238, 255, 128]));

        let mut png_buf = Cursor::new(Vec::new());
        img.write_to(&mut png_buf, ImageFormat::Png)
            .expect("should encode PNG");

        let webp = convert_png_to_webp(png_buf.get_ref()).expect("should convert PNG to WebP");
        assert!(webp.len() > 12);
        assert_eq!(&webp[0..4], b"RIFF");
        assert_eq!(&webp[8..12], b"WEBP");

        let decoded = image::load_from_memory_with_format(&webp, ImageFormat::WebP)
            .expect("should decode WebP")
            .to_rgba8();
        assert_eq!(decoded.get_pixel(0, 0), &Rgba([91, 33, 182, 255]));
        assert_eq!(decoded.get_pixel(1, 1), &Rgba([0, 238, 255, 128]));
    }

    #[test]
    fn rejects_invalid_png_bytes() {
        assert!(convert_png_to_webp(b"not a png").is_err());
    }
}
