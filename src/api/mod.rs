use actix_web::{web, HttpResponse};
use futures_util::StreamExt;
use log::error;

pub mod media;
pub mod post;
pub mod projects;
pub mod sitemap;
pub mod users;

pub enum PayloadReadError {
    StreamError,
    TooLarge,
}

impl PayloadReadError {
    pub fn into_response(self, limit_label: &str) -> HttpResponse {
        match self {
            Self::StreamError => HttpResponse::BadRequest().body("Invalid upload stream"),
            Self::TooLarge => {
                HttpResponse::PayloadTooLarge().body(format!("File exceeds {limit_label} limit"))
            }
        }
    }
}

/// Reads an Actix request payload stream into memory up to `max_bytes`.
pub async fn read_bounded_payload(
    payload: &mut web::Payload,
    max_bytes: usize,
) -> Result<Vec<u8>, PayloadReadError> {
    let mut bytes = Vec::new();
    while let Some(chunk) = payload.next().await {
        let chunk = chunk.map_err(|err| {
            error!("Error reading upload payload stream: {err}");
            PayloadReadError::StreamError
        })?;
        if bytes.len() + chunk.len() > max_bytes {
            return Err(PayloadReadError::TooLarge);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// Validates a single URL path segment so it cannot traverse directories.
pub fn is_safe_path_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment != "."
        && !segment.contains("..")
        && !segment.contains('/')
        && !segment.contains('\\')
}
