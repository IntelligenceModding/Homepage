use actix_web::web::{Json, Path, Query};
use actix_web::{delete, get, patch, post, put, web, Error, HttpResponse, Scope};
use log::error;
use serde::{Deserialize, Serialize};

use crate::auth::AdminUser;
use crate::definitions::{BlogPostInput, BlogPostResponse};
use crate::storage::database_manager::DatabaseManager;

#[derive(Deserialize)]
struct PostFilterQuery {
    category: Option<String>,
    q: Option<String>,
}

#[derive(Deserialize)]
struct LikeRequest {
    #[serde(default = "default_like_delta")]
    delta: i32,
}

fn default_like_delta() -> i32 {
    1
}

#[derive(Serialize)]
struct LikeResponse {
    likes: i32,
}

pub fn blog_service() -> Scope {
    web::scope("/api/v1/posts")
        .service(posts_get)
        .service(post_get)
        .service(post_like)
        .service(post_create)
        .service(post_update_put)
        .service(post_update_patch)
        .service(post_delete)
}

#[get("")]
async fn posts_get(
    query: Query<PostFilterQuery>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let posts = match database_manager.fetch_posts().await {
        Ok(posts) => posts,
        Err(err) => {
            error!("Failed to fetch blog posts: {err}");
            return Ok(HttpResponse::InternalServerError().finish());
        }
    };

    let needle = query.q.as_deref().map(str::to_lowercase);

    let filtered: Vec<BlogPostResponse> = posts
        .into_iter()
        .filter(|post| {
            if let Some(ref category) = query.category {
                if !category.is_empty()
                    && !post
                        .categories
                        .iter()
                        .any(|c| c.eq_ignore_ascii_case(category))
                {
                    return false;
                }
            }
            if let Some(ref q) = needle {
                if !q.is_empty() {
                    let matches = post.title.to_lowercase().contains(q)
                        || post.excerpt.to_lowercase().contains(q)
                        || post.author.name.to_lowercase().contains(q)
                        || post
                            .categories
                            .iter()
                            .any(|c| c.to_lowercase().contains(q));
                    if !matches {
                        return false;
                    }
                }
            }
            true
        })
        .map(BlogPostResponse::from)
        .collect();

    Ok(HttpResponse::Ok().json(filtered))
}

#[get("/{slugOrId}")]
async fn post_get(
    path: Path<String>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let found_post = match database_manager.fetch_post(path.into_inner()).await {
        Ok(post) => post,
        Err(err) => {
            error!("Failed to fetch blog post: {err}");
            return Ok(HttpResponse::InternalServerError().finish());
        }
    };

    match found_post {
        Some(mut post) => {
            if database_manager
                .increment_post_views(post.id.clone())
                .await
                .is_ok()
            {
                post.views += 1;
            }
            Ok(HttpResponse::Ok().json(BlogPostResponse::from(post)))
        }
        None => Ok(HttpResponse::NotFound().finish()),
    }
}

#[post("/{slugOrId}/like")]
async fn post_like(
    path: Path<String>,
    body: Option<Json<LikeRequest>>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let delta = body
        .map(|b| b.delta.clamp(-1, 1))
        .filter(|d| *d != 0)
        .unwrap_or(1);

    match database_manager
        .adjust_post_likes(path.into_inner(), delta)
        .await
    {
        Ok(Some(likes)) => Ok(HttpResponse::Ok().json(LikeResponse { likes })),
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Failed to update post likes: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[post("")]
async fn post_create(
    AdminUser(admin): AdminUser,
    body: Json<BlogPostInput>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let content = body.into_inner().into_content(&admin, 0, 0);
    if content.title.is_empty() || content.slug.is_empty() {
        return Ok(HttpResponse::BadRequest().body("Post title is required"));
    }

    match database_manager.create_post(content).await {
        Ok(Some(created)) => Ok(HttpResponse::Created().json(BlogPostResponse::from(created))),
        Ok(None) => Ok(HttpResponse::InternalServerError().finish()),
        Err(err) => {
            error!("Could not create blog post: {err}");
            Ok(HttpResponse::Conflict().body(format!("Could not create blog post: {err}")))
        }
    }
}

async fn apply_post_update(
    AdminUser(admin): AdminUser,
    key: String,
    body: BlogPostInput,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let existing = match database_manager.fetch_post(key).await {
        Ok(Some(post)) => post,
        Ok(None) => return Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Failed to fetch blog post for update: {err}");
            return Ok(HttpResponse::InternalServerError().finish());
        }
    };

    let content = body.into_content(&admin, existing.likes, existing.views);
    if content.title.is_empty() || content.slug.is_empty() {
        return Ok(HttpResponse::BadRequest().body("Post title is required"));
    }

    match database_manager.update_post(existing.id, content).await {
        Ok(Some(updated)) => Ok(HttpResponse::Ok().json(BlogPostResponse::from(updated))),
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Could not update blog post: {err}");
            Ok(HttpResponse::InternalServerError().body(format!("Could not update post: {err}")))
        }
    }
}

#[put("/{slugOrId}")]
async fn post_update_put(
    admin: AdminUser,
    path: Path<String>,
    body: Json<BlogPostInput>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    apply_post_update(admin, path.into_inner(), body.into_inner(), database_manager).await
}

#[patch("/{slugOrId}")]
async fn post_update_patch(
    admin: AdminUser,
    path: Path<String>,
    body: Json<BlogPostInput>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    apply_post_update(admin, path.into_inner(), body.into_inner(), database_manager).await
}

#[delete("/{slugOrId}")]
async fn post_delete(
    _admin: AdminUser,
    path: Path<String>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    match database_manager.delete_post(path.into_inner()).await {
        Ok(Some(_)) => Ok(HttpResponse::NoContent().finish()),
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Could not delete blog post: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}
