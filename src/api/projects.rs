use actix_web::web::{Json, Path, Query};
use actix_web::{delete, get, patch, post, put, web, Error, HttpResponse, Scope};
use log::error;
use serde::Deserialize;

use crate::auth::AdminUser;
use crate::definitions::{ProjectInput, ProjectLink, ProjectResponse};
use crate::storage::database_manager::DatabaseManager;
use crate::sync::{ReleaseSyncer, SyncSourcePreference};

#[derive(Deserialize)]
struct ProjectFilterQuery {
    #[serde(rename = "type")]
    project_type: Option<String>,
    version: Option<String>,
    loader: Option<String>,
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
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PreviewSyncRequest {
    title: Option<String>,
    links: Vec<ProjectLink>,
    curseforge_token: Option<String>,
    source: Option<String>,
}

pub fn projects_service() -> Scope {
    web::scope("/api/v1/projects")
        .service(projects_get)
        .service(projects_preview_sync)
        .service(projects_sync_all)
        .service(project_sync_one)
        .service(project_get)
        .service(project_create)
        .service(project_update_put)
        .service(project_update_patch)
        .service(project_delete)
}

#[post("/preview-sync")]
async fn projects_preview_sync(
    _admin: AdminUser,
    body: Json<PreviewSyncRequest>,
    release_syncer: web::Data<ReleaseSyncer>,
) -> Result<HttpResponse, Error> {
    let payload = body.into_inner();
    let pref = SyncSourcePreference::from_opt_str(payload.source.as_deref());
    match release_syncer
        .preview_sync(
            payload.title.as_deref(),
            &payload.links,
            payload.curseforge_token.as_deref(),
            pref,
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

    let needle = query.q.as_deref().map(str::to_lowercase);

    let filtered: Vec<ProjectResponse> = projects
        .into_iter()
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
            if let Some(ref q) = needle {
                if !q.is_empty() {
                    let matches = p.title.to_lowercase().contains(q)
                        || p.short_description.to_lowercase().contains(q)
                        || p.slug.to_lowercase().contains(q);
                    if !matches {
                        return false;
                    }
                }
            }
            true
        })
        .map(ProjectResponse::from)
        .collect();

    Ok(HttpResponse::Ok().json(filtered))
}

#[get("/{slugOrId}")]
async fn project_get(
    path: Path<String>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    match database_manager.fetch_project(path.into_inner()).await {
        Ok(Some(project)) => Ok(HttpResponse::Ok().json(ProjectResponse::from(project))),
        Ok(None) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => {
            error!("Failed to fetch project: {err}");
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

#[post("")]
async fn project_create(
    _admin: AdminUser,
    body: Json<ProjectInput>,
    database_manager: web::Data<DatabaseManager>,
) -> Result<HttpResponse, Error> {
    let content = body.into_inner().into_content(None, None);
    if content.title.is_empty() || content.slug.is_empty() {
        return Ok(HttpResponse::BadRequest().body("Project title is required"));
    }

    match database_manager.create_project(content).await {
        Ok(Some(created)) => Ok(HttpResponse::Created().json(ProjectResponse::from(created))),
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

    let content = body.into_content(existing.curseforge_token, existing.created_at);
    if content.title.is_empty() || content.slug.is_empty() {
        return Ok(HttpResponse::BadRequest().body("Project title is required"));
    }

    match database_manager.update_project(existing.id, content).await {
        Ok(Some(updated)) => Ok(HttpResponse::Ok().json(ProjectResponse::from(updated))),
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
    let source_raw = req_body.source.as_deref().or(query.source.as_deref());
    let pref = SyncSourcePreference::from_opt_str(source_raw);

    match release_syncer
        .sync_project_with_source(
            &database_manager,
            existing,
            req_body.links,
            req_body.curseforge_token,
            pref,
        )
        .await
    {
        Ok(updated) => Ok(HttpResponse::Ok().json(ProjectResponse::from(updated))),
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
