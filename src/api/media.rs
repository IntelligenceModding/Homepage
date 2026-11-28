use std::path::Path;

use actix_web::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use actix_web::{delete, get, post, web, Error, HttpRequest, HttpResponse, Scope};
use log::error;
use serde::Serialize;
use uuid::Uuid;

use crate::api::{is_safe_path_segment, read_bounded_payload};
use crate::auth::AdminUser;
use crate::storage::storage_manager::StorageManager;

const MAX_UPLOAD_BYTES: usize = 10 * 1024 * 1024; // 10 MiB

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MediaUploadResponse {
    url: String,
    filename: String,
    content_type: String,
    size: usize,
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

    let Some((ext, normalized_ct)) = extension_for_content_type(raw_ct) else {
        return Ok(HttpResponse::UnsupportedMediaType()
            .body("Only PNG, JPEG, WebP, GIF, and SVG image uploads are supported"));
    };

    let bytes = match read_bounded_payload(&mut payload, MAX_UPLOAD_BYTES).await {
        Ok(b) => b,
        Err(err) => return Ok(err.into_response("10 MiB")),
    };

    if bytes.is_empty() {
        return Ok(HttpResponse::BadRequest().body("Empty upload payload"));
    }

    let filename = format!("{}.{ext}", Uuid::new_v4());
    let storage_rel = format!("media/{filename}");

    match storage_manager.put(Path::new(&storage_rel), &bytes).await {
        Ok(()) => Ok(HttpResponse::Created().json(MediaUploadResponse {
            url: format!("/api/v1/media/{filename}"),
            filename,
            content_type: normalized_ct.to_string(),
            size: bytes.len(),
        })),
        Err(err) => {
            error!("Failed to store media upload: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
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
