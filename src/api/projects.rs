use actix_web::web::{Json, Path, Query};
use actix_web::{delete, get, patch, post, put, web, Error, HttpResponse, Scope};
use log::error;
use serde::Deserialize;

use crate::auth::AdminUser;
use crate::definitions::{
    record_id_key_to_string, ProjectInput, ProjectLink, ProjectResponse, User,
};
use crate::storage::database_manager::DatabaseManager;
use crate::storage::storage_manager::StorageManager;
use crate::sync::{ReleaseSyncer, SyncFields, SyncSourcePreference};

#[derive(Deserialize)]
struct ProjectFilterQuery {
    #[serde(rename = "type")]
    project_type: Option<String>,
    version: Option<String>,
    loader: Option<String>,
    author: Option<String>,
    sort: Option<String>,
    q: Option<String>,
}

#[derive(Deserialize, Default)]
struct SyncQuery {
    source: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct SyncProjectRequest {
    links: Option<Vec<ProjectLink>>,
    curseforge_token: Option<String>,
    source: Option<String>,
    fields: Option<SyncFields>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PreviewSyncRequest {
    title: Option<String>,
    links: Vec<ProjectLink>,
    curseforge_token: Option<String>,
    source: Option<String>,
    fields: Option<SyncFields>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModrinthImportRequest {
    url_or_slug: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateProjectAuthorRequest {
    author_id: Option<String>,
}

pub fn projects_service() -> Scope {
    web::scope("/api/v1/projects")
        .service(projects_get)
        .service(projects_import_modrinth)
        .service(projects_preview_sync)
        .service(projects_sync_all)
        .service(project_sync_one)
        .service(project_update_author)
        .service(project_get)
        .service(project_create)
        .service(project_update_put)
        .service(project_update_patch)
        .service(project_delete)
}

async fn resolve_optional_project_author_id(
    requested: Option<&str>,
    when_omitted: Option<String>,
    database_manager: &DatabaseManager,
) -> Result<Option<String>, Box<HttpResponse>> {
    match requested {
        None => Ok(when_omitted),
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            match database_manager.fetch_user(trimmed.to_string()).await {
                Ok(Some(found)) => Ok(Some(record_id_key_to_string(&found.id.key))),
                Ok(None) => Err(Box::new(
                    HttpResponse::BadRequest().body("Selected author user does not exist"),
                )),
                Err(err) => {
                    error!("Failed to validate project author user: {err}");
                    Err(Box::new(HttpResponse::InternalServerError().finish()))
                }
            }
        }
    }
}

#[post("/import/modrinth")]
async fn projects_import_modrinth(
    _admin: AdminUser,
    body: Json<ModrinthImportRequest>,
    release_syncer: web::Data<ReleaseSyncer>,
    storage_manager: web::Data<StorageManager>,
) -> Result<HttpResponse, Error> {
    let payload = body.into_inner();
    match release_syncer
        .import_from_modrinth(&payload.url_or_slug, &storage_manager)
        .await
    {
        Ok(imported) => Ok(HttpResponse::Ok().json(imported)),
        Err(err) => Ok(HttpResponse::BadGateway().body(err)),
    }
}

#[post("/preview-sync")]
async fn projects_preview_sync(
    _admin: AdminUser,
    body: Json<PreviewSyncRequest>,
    release_syncer: web::Data<ReleaseSyncer>,
    storage_manager: web::Data<StorageManager>,
) -> Result<HttpResponse, Error> {
    let payload = body.into_inner();
    let fields = payload.fields.unwrap_or_default();
    if !fields.any_selected() {
        return Ok(HttpResponse::BadRequest().body("Select at least one field to sync"));
    }
    let pref = SyncSourcePreference::from_opt_str(payload.source.as_deref());
    match release_syncer
        .preview_sync(
            payload.title.as_deref(),
            &payload.links,
            payload.curseforge_token.as_deref(),
            pref,
            fields,
            Some(&storage_manager),
        )
        .await
    {
        Ok(preview) => Ok(HttpResponse::Ok().json(preview)),
        Err(err) => Ok(HttpResponse::BadGateway().body(err)),
    }
}

#[get("")]
async fn projects_get(
    query: Query<ProjectFilterQuery>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let projects = match database_manager.fetch_projects().await {
        Ok(list) => list,
        Err(err) => {
            error!("Failed to fetch projects: {err}");
            return Ok(HttpResponse::InternalServerError().finish());
        }
    };
    let users = database_manager.fetch_users().await.unwrap_or_default();

    let needle = query.q.as_deref().map(str::to_lowercase);

    let mut filtered: Vec<ProjectResponse> = projects
        .into_iter()
        .map(|p| ProjectResponse::from_record(p, &users))
        .filter(|p| {
            if let Some(ref ptype) = query.project_type {
                if !ptype.is_empty() && p.project_type != *ptype {
                    return false;
                }
            }
            if let Some(ref version) = query.version {
                if !version.is_empty() && !p.minecraft_versions.iter().any(|v| v == version) {
                    return false;
                }
            }
            if let Some(ref loader) = query.loader {
                if !loader.is_empty()
                    && !p
                        .mod_loaders
                        .iter()
                        .any(|l| l.eq_ignore_ascii_case(loader))
                {
                    return false;
                }
            }
            if let Some(ref author_filter) = query.author {
                let needle_author = author_filter.trim();
                if !needle_author.is_empty() {
                    let matches_author = (!p.author.id.is_empty() && p.author.id == needle_author)
                        || p.author.name.eq_ignore_ascii_case(needle_author);
                    if !matches_author {
                        return false;
                    }
                }
            }
            if let Some(ref q) = needle {
                if !q.is_empty() {
                    let matches_author = p.author.name.to_lowercase().contains(q);
                    let matches = p.title.to_lowercase().contains(q)
                        || p.short_description.to_lowercase().contains(q)
                        || p.slug.to_lowercase().contains(q)
                        || matches_author;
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
                    .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            });
        }
        Some("author_desc") => {
            filtered.sort_by(|a, b| {
                b.author
                    .name
                    .to_lowercase()
                    .cmp(&a.author.name.to_lowercase())
                    .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            });
        }
        Some("updated") => {
            filtered.sort_by(|a, b| {
                b.updated_at
                    .cmp(&a.updated_at)
                    .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            });
        }
        Some("title") => {
            filtered.sort_by_key(|a| a.title.to_lowercase());
        }
        _ => {}
    }

    Ok(HttpResponse::Ok().json(filtered))
}

#[get("/{slugOrId}")]
async fn project_get(
    path: Path<String>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    match database_manager.fetch_project(path.into_inner()).await {
        Ok(Some(project)) => {
            let users = database_manager.fetch_users().await.unwrap_or_default();
            Ok(HttpResponse::Ok().json(ProjectResponse::from_record(project, &users)))
        }
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Failed to fetch project: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[post("")]
async fn project_create(
    AdminUser(user): AdminUser,
    body: Json<ProjectInput>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let payload = body.into_inner();
    let default_author = Some(record_id_key_to_string(&user.id.key));
    let resolved_author_id = match resolve_optional_project_author_id(
        payload.author_id.as_deref(),
        default_author,
        &database_manager,
    )
    .await
    {
        Ok(id) => id,
        Err(resp) => return Ok(*resp),
    };

    let content = payload.into_content(None, None, resolved_author_id);
    if content.title.is_empty() || content.slug.is_empty() {
        return Ok(HttpResponse::BadRequest().body("Project title is required"));
    }

    match database_manager.create_project(content).await {
        Ok(Some(created)) => {
            let users = database_manager.fetch_users().await.unwrap_or_default();
            Ok(HttpResponse::Created().json(ProjectResponse::from_record(created, &users)))
        }
        Ok(None) => Ok(HttpResponse::InternalServerError().finish()),
        Err(err) => {
            error!("Could not create project: {err}");
            Ok(HttpResponse::Conflict().body(format!("Could not create project: {err}")))
        }
    }
}

async fn apply_project_update(
    key: String,
    body: ProjectInput,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let existing = match database_manager.fetch_project(key).await {
        Ok(Some(p)) => p,
        Ok(None) => return Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Failed to fetch project for update: {err}");
            return Ok(HttpResponse::InternalServerError().finish());
        }
    };

    let resolved_author_id = match resolve_optional_project_author_id(
        body.author_id.as_deref(),
        existing.author_id,
        &database_manager,
    )
    .await
    {
        Ok(id) => id,
        Err(resp) => return Ok(*resp),
    };

    let content = body.into_content(
        existing.curseforge_token,
        existing.created_at,
        resolved_author_id,
    );
    if content.title.is_empty() || content.slug.is_empty() {
        return Ok(HttpResponse::BadRequest().body("Project title is required"));
    }

    match database_manager.update_project(existing.id, content).await {
        Ok(Some(updated)) => {
            let users = database_manager.fetch_users().await.unwrap_or_default();
            Ok(HttpResponse::Ok().json(ProjectResponse::from_record(updated, &users)))
        }
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Could not update project: {err}");
            Ok(HttpResponse::InternalServerError().body(format!("Could not update project: {err}")))
        }
    }
}

#[put("/{slugOrId}")]
async fn project_update_put(
    _admin: AdminUser,
    path: Path<String>,
    body: Json<ProjectInput>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    apply_project_update(path.into_inner(), body.into_inner(), database_manager).await
}

#[patch("/{slugOrId}")]
async fn project_update_patch(
    _admin: AdminUser,
    path: Path<String>,
    body: Json<ProjectInput>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    apply_project_update(path.into_inner(), body.into_inner(), database_manager).await
}

/// Allows any authenticated user to set, change, or clear a project's optional author.
#[patch("/{slugOrId}/author")]
async fn project_update_author(
    _user: User,
    path: Path<String>,
    body: Json<UpdateProjectAuthorRequest>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let existing = match database_manager.fetch_project(path.into_inner()).await {
        Ok(Some(p)) => p,
        Ok(None) => return Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Failed to fetch project for author update: {err}");
            return Ok(HttpResponse::InternalServerError().finish());
        }
    };

    let req = body.into_inner();
    let requested_str = req.author_id.as_deref().unwrap_or("");
    let resolved_author_id =
        match resolve_optional_project_author_id(Some(requested_str), None, &database_manager).await
        {
            Ok(id) => id,
            Err(resp) => return Ok(*resp),
        };

    match database_manager
        .update_project_author(existing.id, resolved_author_id)
        .await
    {
        Ok(Some(updated)) => {
            let users = database_manager.fetch_users().await.unwrap_or_default();
            Ok(HttpResponse::Ok().json(ProjectResponse::from_record(updated, &users)))
        }
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Could not update project author: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[post("/sync")]
async fn projects_sync_all(
    _admin: AdminUser,
    query: Query<SyncQuery>,
    database_manager: web::Data<DatabaseManager>,
    release_syncer: web::Data<ReleaseSyncer>,
) -> Result<HttpResponse, Error> {
    let pref = SyncSourcePreference::from_opt_str(query.source.as_deref());
    let summary = release_syncer.sync_all_projects(&database_manager, pref).await;
    Ok(HttpResponse::Ok().json(summary))
}

#[post("/{slugOrId}/sync")]
async fn project_sync_one(
    _admin: AdminUser,
    path: Path<String>,
    query: Query<SyncQuery>,
    body: Option<Json<SyncProjectRequest>>,
    database_manager: web::Data<DatabaseManager>,
    release_syncer: web::Data<ReleaseSyncer>,
    storage_manager: web::Data<StorageManager>,
) -> Result<HttpResponse, Error> {
    let existing = match database_manager.fetch_project(path.into_inner()).await {
        Ok(Some(p)) => p,
        Ok(None) => return Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Failed to fetch project for release sync: {err}");
            return Ok(HttpResponse::InternalServerError().finish());
        }
    };

    let req_body = body.map(Json::into_inner).unwrap_or_default();
    let fields = req_body.fields.unwrap_or_default();
    if !fields.any_selected() {
        return Ok(HttpResponse::BadRequest().body("Select at least one field to sync"));
    }
    let source_raw = req_body.source.as_deref().or(query.source.as_deref());
    let pref = SyncSourcePreference::from_opt_str(source_raw);

    match release_syncer
        .sync_project_with_source(
            &database_manager,
            existing,
            req_body.links,
            req_body.curseforge_token,
            pref,
            fields,
            Some(&storage_manager),
        )
        .await
    {
        Ok(updated) => {
            let users = database_manager.fetch_users().await.unwrap_or_default();
            Ok(HttpResponse::Ok().json(ProjectResponse::from_record(updated, &users)))
        }
        Err(err) => Ok(HttpResponse::BadGateway().body(err)),
    }
}

#[delete("/{slugOrId}")]
async fn project_delete(
    _admin: AdminUser,
    path: Path<String>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    match database_manager.delete_project(path.into_inner()).await {
        Ok(Some(_)) => Ok(HttpResponse::NoContent().finish()),
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Could not delete project: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}
