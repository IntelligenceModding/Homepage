use std::path::Path;

use actix_web::http::header;
use actix_web::web::Json;
use actix_web::{delete, get, patch, post, put, web, Error, HttpResponse, Scope};
use log::error;

use crate::api::{is_safe_path_segment, read_bounded_payload};
use crate::auth::AdminUser;
use crate::definitions::{
    hash_password, normalize_avatar_url, AuthorUser, PublicUser, User, UserData,
};
use crate::storage::database_manager::DatabaseManager;
use crate::storage::storage_manager::StorageManager;

const MAX_AVATAR_BYTES: usize = 5 * 1024 * 1024; // 5 MiB

pub fn user_service() -> Scope {
    web::scope("/api/v1/users")
        .service(users_get)
        .service(users_authors_get)
        .service(user_exists)
        .service(user_get)
        .service(user_delete)
        .service(user_post)
        .service(user_patch)
        .service(user_picture_put)
        .service(user_picture_get)
}

#[get("/authors")]
async fn users_authors_get(
    _user: User,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    match database_manager.fetch_users().await {
        Ok(users) => {
            let authors: Vec<AuthorUser> = users.into_iter().map(AuthorUser::from).collect();
            Ok(HttpResponse::Ok().json(authors))
        }
        Err(err) => {
            error!("Failed to fetch author users: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[get("")]
async fn users_get(
    _admin: AdminUser,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    match database_manager.fetch_users().await {
        Ok(users) => {
            let public_users: Vec<PublicUser> = users.into_iter().map(PublicUser::from).collect();
            Ok(HttpResponse::Ok().json(public_users))
        }
        Err(err) => {
            error!("Failed to fetch users: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[get("/{userId}")]
async fn user_get(
    user: User,
    path: web::Path<String>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let user_id = path.into_inner();
    if !user.admin && !user.compare(&user_id) {
        return Ok(HttpResponse::Forbidden().finish());
    }

    match database_manager.fetch_user(user_id).await {
        Ok(Some(found_user)) => Ok(HttpResponse::Ok().json(PublicUser::from(found_user))),
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Failed to fetch user: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[delete("/{userId}")]
async fn user_delete(
    _admin: AdminUser,
    path: web::Path<String>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    match database_manager.delete_user(path.into_inner()).await {
        Ok(Some(_)) => Ok(HttpResponse::Ok().finish()),
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Failed to delete user: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[post("")]
async fn user_post(
    _admin: AdminUser,
    body: Json<UserData>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let mut new_user = body.into_inner();

    let name_ok = new_user
        .name
        .as_deref()
        .is_some_and(|n| !n.trim().is_empty());
    let email_ok = new_user
        .email
        .as_deref()
        .is_some_and(|e| !e.trim().is_empty());
    let Some(raw_password) = new_user.password.as_deref().filter(|p| !p.is_empty()) else {
        return Ok(HttpResponse::BadRequest().body("Username, email, and password are required"));
    };
    if !name_ok || !email_ok {
        return Ok(HttpResponse::BadRequest().body("Username, email, and password are required"));
    }

    let hashed = match hash_password(raw_password) {
        Ok(h) => h,
        Err(err) => {
            error!("Could not hash password: {err}");
            return Ok(HttpResponse::InternalServerError().finish());
        }
    };
    new_user.password = Some(hashed);
    new_user.admin = Some(new_user.admin.unwrap_or(false));
    new_user.avatar = normalize_avatar_url(new_user.avatar.as_deref());

    match database_manager.add_user(new_user).await {
        Ok(created) => {
            let public_created: Vec<PublicUser> =
                created.into_iter().map(PublicUser::from).collect();
            Ok(HttpResponse::Created().json(public_created))
        }
        Err(err) => {
            error!("Could not create user: {err}");
            Ok(HttpResponse::Conflict().body(format!("Could not create user: {err}")))
        }
    }
}

#[get("/exists/{userId}")]
async fn user_exists(
    _user: User,
    path: web::Path<String>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    match database_manager.fetch_user(path.into_inner()).await {
        Ok(Some(_)) => Ok(HttpResponse::Ok().finish()),
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Failed to check user existence: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[patch("/{userId}")]
async fn user_patch(
    user: User,
    body: Json<UserData>,
    path: web::Path<String>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let user_id = path.into_inner();
    if !user.admin && !user.compare(&user_id) {
        return Ok(HttpResponse::Forbidden().finish());
    }

    let mut modified_user = match database_manager.fetch_user(user_id).await {
        Ok(Some(found)) => found,
        Ok(None) => return Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Failed to fetch user for patch: {err}");
            return Ok(HttpResponse::InternalServerError().finish());
        }
    };

    let patch = body.into_inner();
    if let Some(name) = patch.name.filter(|n| !n.trim().is_empty()) {
        modified_user.name = name;
    }
    if user.admin {
        if let Some(admin) = patch.admin {
            modified_user.admin = admin;
        }
    }
    if let Some(email) = patch.email.filter(|e| !e.trim().is_empty()) {
        modified_user.email = email;
    }
    if let Some(password) = patch.password.filter(|p| !p.is_empty()) {
        match hash_password(&password) {
            Ok(hashed) => modified_user.password = hashed,
            Err(err) => {
                error!("Could not hash updated password: {err}");
                return Ok(HttpResponse::InternalServerError().finish());
            }
        }
    }
    if let Some(avatar) = patch.avatar {
        modified_user.avatar = normalize_avatar_url(Some(&avatar));
    }

    match database_manager.update_user(&modified_user).await {
        Ok(Some(updated_user)) => Ok(HttpResponse::Ok().json(PublicUser::from(updated_user))),
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Couldn't patch user: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[put("/{userId}/image")]
async fn user_picture_put(
    user: User,
    mut payload: web::Payload,
    path: web::Path<String>,
    storage_manager: web::Data<StorageManager>,
) -> Result<HttpResponse, Error> {
    let user_id = path.into_inner();
    if !user.admin && !user.compare(&user_id) {
        return Ok(HttpResponse::Forbidden().finish());
    }
    if !is_safe_path_segment(&user_id) {
        return Ok(HttpResponse::BadRequest().finish());
    }

    let bytes = match read_bounded_payload(&mut payload, MAX_AVATAR_BYTES).await {
        Ok(b) => b,
        Err(err) => return Ok(err.into_response("5 MiB")),
    };

    let storage_rel = format!("userimages/{user_id}");
    match storage_manager.put(Path::new(&storage_rel), &bytes).await {
        Ok(()) => Ok(HttpResponse::Ok().finish()),
        Err(err) => {
            error!("Couldn't save picture: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[get("/{userId}/image")]
async fn user_picture_get(
    path: web::Path<String>,
    database_manager: web::Data<DatabaseManager>,
    storage_manager: web::Data<StorageManager>,
) -> Result<HttpResponse, Error> {
    let user_id = path.into_inner();
    if !is_safe_path_segment(&user_id) {
        return Ok(HttpResponse::BadRequest().finish());
    }

    let storage_rel = format!("userimages/{user_id}");
    match storage_manager.get(Path::new(&storage_rel)).await {
        Ok(Some(data)) => Ok(HttpResponse::Ok().content_type("image/png").body(data)),
        Ok(None) => {
            if let Ok(Some(found_user)) = database_manager.fetch_user(user_id).await {
                if let Some(avatar_url) = normalize_avatar_url(found_user.avatar.as_deref()) {
                    return Ok(HttpResponse::Found()
                        .insert_header((header::LOCATION, avatar_url))
                        .finish());
                }
            }
            Ok(HttpResponse::NotFound().finish())
        }
        Err(err) => {
            error!("Couldn't serve picture: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}
