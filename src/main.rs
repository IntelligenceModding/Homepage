use std::env;
use std::io::{Error, ErrorKind};
use std::sync::Arc;

use actix_cors::Cors;
use actix_web::http::header;
use actix_web::web::Data;
use actix_web::{get, App, HttpResponse, HttpServer};
use dotenvy::dotenv;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey};
use log::{info, warn};
use serde::Serialize;

use crate::auth::auth_service;
use crate::storage::database_manager::DatabaseManager;
use crate::storage::s3_storage_manager::S3SystemStorage;
use crate::storage::storage_manager::StorageManager;
use crate::sync::{spawn_background_sync, ReleaseSyncer};

mod api;
mod auth;
mod definitions;
mod seed;
mod storage;
mod sync;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    version: &'static str,
}

#[get("/api/v1/health")]
async fn health() -> HttpResponse {
    HttpResponse::Ok().json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

#[actix_web::main]
async fn main() -> Result<(), Error> {
    dotenv().ok();

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:6969".to_string());
    let file_path = env::var("FILE_PATH").unwrap_or_else(|_| "./storage".to_string());
    let cors_origin = env::var("CORS_ORIGIN").ok();

    let storage_manager = Data::new(StorageManager::new(Arc::new(S3SystemStorage::new(
        file_path,
    ))));

    let db_host = get_env_var("DB_HOST")?;
    let db_user = get_env_var("DB_USER")?;
    let db_pass = get_env_var("DB_PASS")?;
    let db_database = get_env_var("DB_DATABASE")?;
    let db_namespace = env::var("DB_NAMESPACE").unwrap_or_else(|_| db_database.clone());
    let db_auth_scope = env::var("DB_AUTH_SCOPE").unwrap_or_else(|_| "auto".to_string());

    let jwt_secret = get_env_var("JWT_SECRET")?;
    let encoding_key = EncodingKey::from_secret(jwt_secret.as_ref())
        .map_err(|e| Error::new(ErrorKind::InvalidInput, format!("invalid JWT_SECRET: {e}")))?;
    let decoding_key = DecodingKey::from_secret(jwt_secret.as_ref())
        .map_err(|e| Error::new(ErrorKind::InvalidInput, format!("invalid JWT_SECRET: {e}")))?;
    let auth_manager = Data::new(auth::AuthManager::new(
        Algorithm::HS256,
        encoding_key,
        decoding_key,
    ));

    let db_manager = DatabaseManager::init(
        db_host,
        db_user,
        db_pass,
        db_database,
        db_namespace,
        db_auth_scope,
    )
    .await
    .map_err(|e| Error::other(format!("couldn't initialize SurrealDB 4 database: {e}")))?;

    if let (Ok(admin_user), Ok(admin_pass)) = (env::var("ADMIN_USER"), env::var("ADMIN_PASS")) {
        let admin_email =
            env::var("ADMIN_EMAIL").unwrap_or_else(|_| format!("{admin_user}@intelligence.local"));
        if let Err(err) = db_manager
            .bootstrap_admin(admin_user, admin_email, admin_pass)
            .await
        {
            warn!("Admin bootstrap skipped/failed: {err}");
        }
    }

    if env::var("SEED_DEFAULT_DATA")
        .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
        .unwrap_or(false)
    {
        if let Err(err) = db_manager.seed_default_content().await {
            warn!("Failed to seed default content: {err}");
        }
    }

    let sync_interval_minutes: u64 = env::var("SYNC_INTERVAL_MINUTES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30);
    let release_syncer = ReleaseSyncer::new();
    spawn_background_sync(
        db_manager.clone(),
        release_syncer.clone(),
        sync_interval_minutes,
    );

    let db_data = Data::new(db_manager);
    let syncer_data = Data::new(release_syncer);

    info!("Starting Intelligence Homepage API server on {bind_addr}");

    HttpServer::new(move || {
        let cors = match cors_origin.as_deref() {
            Some("*") | None => Cors::permissive(),
            Some(origins) => {
                let mut builder = Cors::default()
                    .allowed_methods(vec!["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"])
                    .allowed_headers(vec![
                        header::AUTHORIZATION,
                        header::CONTENT_TYPE,
                        header::ACCEPT,
                    ])
                    .max_age(3600);
                for origin in origins.split(',').map(str::trim).filter(|o| !o.is_empty()) {
                    builder = builder.allowed_origin(origin);
                }
                builder
            }
        };

        App::new()
            .wrap(cors)
            .app_data(auth_manager.clone())
            .app_data(storage_manager.clone())
            .app_data(db_data.clone())
            .app_data(syncer_data.clone())
            .service(health)
            .service(auth_service())
            .service(api::users::user_service())
            .service(api::projects::projects_service())
            .service(api::post::blog_service())
            .service(api::media::media_service())
    })
    .workers(2)
    .bind(&bind_addr)?
    .run()
    .await
}

fn get_env_var(key: &str) -> Result<String, Error> {
    env::var(key).map_err(|e| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("couldn't interpret {key}: {e}"),
        )
    })
}
