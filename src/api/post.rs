use actix_web::web::{Json, Path, Query};
use actix_web::{delete, get, patch, post, put, web, Error, HttpResponse, Scope};
use log::error;
use serde::{Deserialize, Serialize};

use crate::auth::AdminUser;
use crate::definitions::{record_id_key_to_string, BlogPostInput, BlogPostResponse};
use crate::storage::database_manager::DatabaseManager;

#[derive(Deserialize)]
struct PostFilterQuery {
    category: Option<String>,
    author: Option<String>,
    sort: Option<String>,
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

async fn resolve_blog_author_id(
    requested: Option<&str>,
    fallback_id: Option<String>,
    database_manager: &DatabaseManager,
) -> Result<Option<String>, Box<HttpResponse>> {
    match requested.map(str::trim).filter(|s| !s.is_empty()) {
        Some(key) => match database_manager.fetch_user(key.to_string()).await {
            Ok(Some(found)) => Ok(Some(record_id_key_to_string(&found.id.key))),
            Ok(None) => Err(Box::new(
                HttpResponse::BadRequest().body("Selected author user does not exist"),
            )),
            Err(err) => {
                error!("Failed to validate blog author user: {err}");
                Err(Box::new(HttpResponse::InternalServerError().finish()))
            }
        },
        None => Ok(fallback_id),
    }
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
    let users = database_manager.fetch_users().await.unwrap_or_default();

    let needle = query.q.as_deref().map(str::to_lowercase);

    let mut filtered: Vec<BlogPostResponse> = posts
        .into_iter()
        .map(|post| BlogPostResponse::from_record(post, &users))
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
            if let Some(ref author_filter) = query.author {
                let needle_author = author_filter.trim();
                if !needle_author.is_empty() {
                    let matches_author = post.author.id == needle_author
                        || post.author.name.eq_ignore_ascii_case(needle_author);
                    if !matches_author {
                        return false;
                    }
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
        .collect();

    match query.sort.as_deref().map(str::trim) {
        Some("author" | "author_asc") => {
            filtered.sort_by(|a, b| {
                a.author
                    .name
                    .to_lowercase()
                    .cmp(&b.author.name.to_lowercase())
                    .then_with(|| b.published_at.cmp(&a.published_at))
            });
        }
        Some("author_desc") => {
            filtered.sort_by(|a, b| {
                b.author
                    .name
                    .to_lowercase()
                    .cmp(&a.author.name.to_lowercase())
                    .then_with(|| b.published_at.cmp(&a.published_at))
            });
        }
        Some("oldest") => {
            filtered.sort_by(|a, b| a.published_at.cmp(&b.published_at));
        }
        Some("title") => {
            filtered.sort_by_key(|a| a.title.to_lowercase());
        }
        _ => {}
    }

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
            let users = database_manager.fetch_users().await.unwrap_or_default();
            Ok(HttpResponse::Ok().json(BlogPostResponse::from_record(post, &users)))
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
    let payload = body.into_inner();
    let fallback_id = Some(record_id_key_to_string(&admin.id.key));
    let resolved_author_id = match resolve_blog_author_id(
        payload.author_id.as_deref(),
        fallback_id,
        &database_manager,
    )
    .await
    {
        Ok(id) => id,
        Err(resp) => return Ok(*resp),
    };

    let content = payload.into_content(resolved_author_id, 0, 0);
    if content.title.is_empty() || content.slug.is_empty() {
        return Ok(HttpResponse::BadRequest().body("Post title is required"));
    }

    match database_manager.create_post(content).await {
        Ok(Some(created)) => {
            let users = database_manager.fetch_users().await.unwrap_or_default();
            Ok(HttpResponse::Created().json(BlogPostResponse::from_record(created, &users)))
        }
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

    let fallback_id = existing
        .author_id
        .filter(|id| !id.trim().is_empty())
        .or_else(|| Some(record_id_key_to_string(&admin.id.key)));
    let resolved_author_id = match resolve_blog_author_id(
        body.author_id.as_deref(),
        fallback_id,
        &database_manager,
    )
    .await
    {
        Ok(id) => id,
        Err(resp) => return Ok(*resp),
    };

    let content = body.into_content(resolved_author_id, existing.likes, existing.views);
    if content.title.is_empty() || content.slug.is_empty() {
        return Ok(HttpResponse::BadRequest().body("Post title is required"));
    }

    match database_manager.update_post(existing.id, content).await {
        Ok(Some(updated)) => {
            let users = database_manager.fetch_users().await.unwrap_or_default();
            Ok(HttpResponse::Ok().json(BlogPostResponse::from_record(updated, &users)))
        }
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
