use std::cmp::Reverse;
use std::collections::HashMap;

use log::warn;
use reqwest::header::AUTHORIZATION;
use serde::Deserialize;

use crate::api::media::store_image_bytes;
use crate::definitions::{slugify, today_iso, LatestRelease, ProjectLink};
use crate::storage::storage_manager::StorageManager;
use crate::sync::helpers::{
    clean_curseforge_version, curseforge_loader_name, encode_url_param, format_downloads,
    is_core_api_key, iso_date_prefix, normalize_loaders, normalize_mc_versions,
    parse_modrinth_slug_or_id, parse_rfc3339_millis, parse_stable_mc_tuple, CurseForgeTarget,
};
use crate::sync::{ModrinthProjectImport, ReleaseSyncer};

const CURSEFORGE_MINECRAFT_GAME_ID: u32 = 432;

pub(crate) struct SyncedReleasePatch {
    pub title: Option<String>,
    pub short_description: Option<String>,
    pub body_markdown: Option<String>,
    pub icon_url: Option<String>,
    pub latest_version: String,
    pub created_at: Option<String>,
    pub updated_at: String,
    pub published_millis: i64,
    pub raw_downloads: Option<u64>,
    pub downloads: Option<String>,
    pub partial_downloads: bool,
    pub downloads_only: bool,
    pub raw_game_versions: Vec<String>,
    pub minecraft_versions: Option<Vec<String>>,
    pub display_version: Option<String>,
    pub mod_loaders: Option<Vec<String>>,
    pub license: Option<String>,
    pub latest_release: LatestRelease,
}

fn non_empty_trimmed(raw: Option<String>) -> Option<String> {
    raw.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

// ============================================================================
// Upstream API DTOs
// ============================================================================

#[derive(Deserialize)]
struct ModrinthProject {
    #[serde(default)]
    slug: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    project_type: String,
    #[serde(default)]
    icon_url: Option<String>,
    downloads: u64,
    #[serde(default)]
    published: Option<String>,
    #[serde(default)]
    updated: Option<String>,
    #[serde(default)]
    source_url: Option<String>,
    #[serde(default)]
    wiki_url: Option<String>,
    #[serde(default)]
    discord_url: Option<String>,
    #[serde(default)]
    game_versions: Vec<String>,
    #[serde(default)]
    loaders: Vec<String>,
    license: Option<ModrinthLicense>,
}

#[derive(Deserialize)]
struct ModrinthLicense {
    id: String,
}

#[derive(Deserialize)]
struct ModrinthVersion {
    version_number: String,
    version_type: String,
    date_published: String,
    #[serde(default)]
    changelog: Option<String>,
    #[serde(default)]
    game_versions: Vec<String>,
    #[serde(default)]
    loaders: Vec<String>,
    #[serde(default)]
    files: Vec<ModrinthFile>,
}

#[derive(Deserialize)]
struct ModrinthFile {
    url: String,
    filename: String,
    #[serde(default)]
    primary: bool,
}

#[derive(Deserialize)]
struct GitHubRepo {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    description: Option<String>,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    published_at: Option<String>,
    created_at: Option<String>,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    download_count: u64,
}

#[derive(Deserialize)]
struct CurseForgeListResponse<T> {
    data: Vec<T>,
}

#[derive(Deserialize)]
struct CurseForgeDataResponse<T> {
    data: T,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurseForgeMod {
    id: u64,
    slug: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    logo: Option<CurseForgeModLogo>,
    #[serde(default)]
    date_created: Option<String>,
    #[serde(default)]
    download_count: u64,
    #[serde(default)]
    links: Option<CurseForgeModLinks>,
    #[serde(default)]
    latest_files: Vec<CurseForgeFile>,
    #[serde(default)]
    latest_files_indexes: Vec<CurseForgeFileIndex>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurseForgeModLogo {
    #[serde(default)]
    url: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurseForgeModLinks {
    website_url: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurseForgeFileIndex {
    game_version: String,
    mod_loader: Option<u32>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct CurseForgeFile {
    id: u64,
    #[serde(default)]
    is_available: Option<bool>,
    #[serde(default)]
    display_name: String,
    file_name: String,
    #[serde(default = "default_cf_release_type")]
    release_type: u8,
    file_date: String,
    download_url: Option<String>,
    #[serde(default)]
    game_versions: Vec<String>,
}

fn default_cf_release_type() -> u8 {
    1
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
struct CurseForgeAuthorProject {
    id: u64,
    name: String,
    slug: String,
    #[serde(default)]
    total_downloads: u64,
}

#[derive(Deserialize)]
struct CfWidgetProject {
    id: u64,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    thumbnail: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    license: String,
    #[serde(default)]
    downloads: Option<CfWidgetDownloads>,
    #[serde(default)]
    urls: Option<CfWidgetUrls>,
    #[serde(default)]
    files: Vec<CfWidgetFile>,
    #[serde(default)]
    versions: HashMap<String, Vec<CfWidgetFile>>,
}

#[derive(Deserialize)]
struct CfWidgetDownloads {
    #[serde(default)]
    total: u64,
}

#[derive(Deserialize)]
struct CfWidgetUrls {
    curseforge: Option<String>,
    project: Option<String>,
}

#[derive(Deserialize, Clone)]
struct CfWidgetFile {
    id: u64,
    #[serde(default)]
    url: String,
    #[serde(default)]
    display: String,
    #[serde(default)]
    name: String,
    #[serde(rename = "type", default)]
    release_type: String,
    #[serde(default)]
    versions: Vec<String>,
    #[serde(default)]
    uploaded_at: String,
}

// ============================================================================
// Upstream Fetchers
// ============================================================================

impl ReleaseSyncer {
    pub(crate) async fn fetch_from_modrinth(&self, slug: &str) -> Result<SyncedReleasePatch, String> {
        let project_url = format!("https://api.modrinth.com/v2/project/{slug}");
        let versions_url = format!("https://api.modrinth.com/v2/project/{slug}/version");

        let proj_res = self
            .client
            .get(&project_url)
            .send()
            .await
            .map_err(|e| format!("Modrinth project request failed: {e}"))?;

        if !proj_res.status().is_success() {
            return Err(format!(
                "Modrinth project '{slug}' returned HTTP {}",
                proj_res.status()
            ));
        }

        let project_meta: ModrinthProject = proj_res
            .json()
            .await
            .map_err(|e| format!("Invalid Modrinth project JSON: {e}"))?;

        let ver_res = self
            .client
            .get(&versions_url)
            .send()
            .await
            .map_err(|e| format!("Modrinth versions request failed: {e}"))?;

        if !ver_res.status().is_success() {
            return Err(format!(
                "Modrinth versions for '{slug}' returned HTTP {}",
                ver_res.status()
            ));
        }

        let versions: Vec<ModrinthVersion> = ver_res
            .json()
            .await
            .map_err(|e| format!("Invalid Modrinth versions JSON: {e}"))?;

        let chosen = versions
            .iter()
            .enumerate()
            .max_by_key(|(idx, v)| (parse_rfc3339_millis(&v.date_published), Reverse(*idx)))
            .map(|(_, v)| v)
            .ok_or_else(|| format!("Modrinth project '{slug}' has no published versions"))?;

        let primary_file = chosen
            .files
            .iter()
            .find(|f| f.primary)
            .or_else(|| chosen.files.first());

        let (download_url, file_name) = match primary_file {
            Some(f) => (f.url.clone(), f.filename.clone()),
            None => (
                format!(
                    "https://modrinth.com/project/{slug}/version/{}",
                    chosen.version_number
                ),
                format!("{slug}-{}.jar", chosen.version_number),
            ),
        };

        let published_millis = parse_rfc3339_millis(&chosen.date_published);
        let published_at = iso_date_prefix(&chosen.date_published);
        let (mc_buckets, display_version) = normalize_mc_versions(&project_meta.game_versions);
        let loaders = normalize_loaders(&project_meta.loaders);
        let license = project_meta
            .license
            .map(|l| l.id)
            .filter(|id| !id.is_empty() && id != "LicenseRef-All-Rights-Reserved");

        let latest_release = LatestRelease {
            version_number: chosen.version_number.clone(),
            release_type: chosen.version_type.clone(),
            published_at: published_at.clone(),
            download_url,
            file_name,
            changelog: chosen.changelog.clone().unwrap_or_default(),
            source: "modrinth".to_string(),
            game_versions: chosen.game_versions.clone(),
            loaders: normalize_loaders(&chosen.loaders),
        };

        let created_at = project_meta
            .published
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(iso_date_prefix);

        Ok(SyncedReleasePatch {
            title: non_empty_trimmed(Some(project_meta.title)),
            short_description: non_empty_trimmed(Some(project_meta.description)),
            body_markdown: non_empty_trimmed(Some(project_meta.body)),
            icon_url: non_empty_trimmed(project_meta.icon_url),
            latest_version: chosen.version_number.clone(),
            created_at,
            updated_at: published_at,
            published_millis,
            raw_downloads: Some(project_meta.downloads),
            downloads: Some(format_downloads(project_meta.downloads)),
            partial_downloads: false,
            downloads_only: false,
            raw_game_versions: project_meta.game_versions,
            minecraft_versions: (!mc_buckets.is_empty()).then_some(mc_buckets),
            display_version,
            mod_loaders: (!loaders.is_empty()).then_some(loaders),
            license,
            latest_release,
        })
    }

    pub(crate) async fn download_and_store_icon(
        &self,
        icon_url: &str,
        storage_manager: &StorageManager,
    ) -> Result<String, String> {
        let res = self
            .client
            .get(icon_url)
            .send()
            .await
            .map_err(|e| format!("failed to download icon: {e}"))?;

        if !res.status().is_success() {
            return Err(format!("icon URL returned HTTP {}", res.status()));
        }

        let header_ct = res
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(ToString::to_string);

        let inferred_ct = header_ct.unwrap_or_else(|| {
            let lower = icon_url.to_ascii_lowercase();
            if lower.contains(".webp") {
                "image/webp".to_string()
            } else if lower.contains(".jpg") || lower.contains(".jpeg") {
                "image/jpeg".to_string()
            } else if lower.contains(".gif") {
                "image/gif".to_string()
            } else if lower.contains(".svg") {
                "image/svg+xml".to_string()
            } else {
                "image/png".to_string()
            }
        });

        let bytes = res
            .bytes()
            .await
            .map_err(|e| format!("failed to read icon bytes: {e}"))?
            .to_vec();

        store_image_bytes(storage_manager, &inferred_ct, bytes)
            .await
            .map(|saved| saved.url)
            .map_err(|_| "failed to persist imported icon".to_string())
    }

    pub async fn import_from_modrinth(
        &self,
        url_or_slug: &str,
        storage_manager: &StorageManager,
    ) -> Result<ModrinthProjectImport, String> {
        let lookup = parse_modrinth_slug_or_id(url_or_slug).ok_or_else(|| {
            "Enter a valid Modrinth project URL (e.g. https://modrinth.com/mod/advancedperipherals) or slug".to_string()
        })?;

        let project_url = format!("https://api.modrinth.com/v2/project/{lookup}");
        let proj_res = self
            .client
            .get(&project_url)
            .send()
            .await
            .map_err(|e| format!("Modrinth project request failed: {e}"))?;

        if !proj_res.status().is_success() {
            return Err(format!(
                "Modrinth project '{lookup}' returned HTTP {}",
                proj_res.status()
            ));
        }

        let project_meta: ModrinthProject = proj_res
            .json()
            .await
            .map_err(|e| format!("Invalid Modrinth project JSON: {e}"))?;

        let canonical_slug = if !project_meta.slug.trim().is_empty() {
            project_meta.slug.trim().to_string()
        } else {
            slugify(&project_meta.title)
        };

        let modrinth_path_type = match project_meta.project_type.to_ascii_lowercase().as_str() {
            "modpack" => "modpack",
            "resourcepack" => "resourcepack",
            "shader" => "shader",
            "datapack" => "datapack",
            "plugin" => "plugin",
            _ => "mod",
        };

        let mapped_project_type = match modrinth_path_type {
            "modpack" => "modpack",
            "resourcepack" => "resource-pack",
            _ => "mod",
        };

        // Fetch versions (non-fatal if a newly created project has none yet)
        let versions_url = format!("https://api.modrinth.com/v2/project/{lookup}/version");
        let versions: Vec<ModrinthVersion> = match self.client.get(&versions_url).send().await {
            Ok(res) if res.status().is_success() => res.json().await.unwrap_or_default(),
            _ => Vec::new(),
        };

        let chosen = versions
            .iter()
            .enumerate()
            .max_by_key(|(idx, v)| (parse_rfc3339_millis(&v.date_published), Reverse(*idx)))
            .map(|(_, v)| v);

        let latest_release = chosen.map(|v| {
            let primary_file = v
                .files
                .iter()
                .find(|f| f.primary)
                .or_else(|| v.files.first());

            let (download_url, file_name) = match primary_file {
                Some(f) => (f.url.clone(), f.filename.clone()),
                None => (
                    format!(
                        "https://modrinth.com/{modrinth_path_type}/{canonical_slug}/version/{}",
                        v.version_number
                    ),
                    format!("{canonical_slug}-{}.jar", v.version_number),
                ),
            };

            LatestRelease {
                version_number: v.version_number.clone(),
                release_type: v.version_type.clone(),
                published_at: iso_date_prefix(&v.date_published),
                download_url,
                file_name,
                changelog: v.changelog.clone().unwrap_or_default(),
                source: "modrinth".to_string(),
                game_versions: v.game_versions.clone(),
                loaders: normalize_loaders(&v.loaders),
            }
        });

        let (mc_buckets, display_version_opt) = normalize_mc_versions(&project_meta.game_versions);
        let loaders = if mapped_project_type == "resource-pack" {
            Vec::new()
        } else {
            normalize_loaders(&project_meta.loaders)
        };

        let license = project_meta
            .license
            .map(|l| l.id)
            .filter(|id| !id.is_empty() && id != "LicenseRef-All-Rights-Reserved")
            .unwrap_or_else(|| "MIT".to_string());

        let created_at = project_meta
            .published
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(iso_date_prefix)
            .unwrap_or_else(today_iso);

        let updated_at = latest_release
            .as_ref()
            .map(|r| r.published_at.clone())
            .or_else(|| {
                project_meta
                    .updated
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(iso_date_prefix)
            })
            .unwrap_or_else(|| created_at.clone());

        let latest_version = latest_release
            .as_ref()
            .map(|r| r.version_number.clone())
            .unwrap_or_else(|| "v1.0.0".to_string());

        // Download and self-host the icon (auto-converts PNG -> WebP)
        let mut icon_imported = false;
        let icon = match project_meta
            .icon_url
            .as_deref()
            .map(str::trim)
            .filter(|u| !u.is_empty())
        {
            Some(remote_url) => match self.download_and_store_icon(remote_url, storage_manager).await {
                Ok(local_url) => {
                    icon_imported = true;
                    local_url
                }
                Err(err) => {
                    warn!("Could not self-host Modrinth icon for '{canonical_slug}': {err}");
                    remote_url.to_string()
                }
            },
            None => "/intelligence_small.webp".to_string(),
        };

        // Build external links
        let mut links = vec![ProjectLink {
            label: "Modrinth".to_string(),
            url: format!("https://modrinth.com/{modrinth_path_type}/{canonical_slug}"),
            platform: "modrinth".to_string(),
        }];

        let mut push_unique_link = |label: &str, raw_url: Option<&str>, platform: &str| {
            let Some(url) = raw_url.map(str::trim).filter(|u| {
                !u.is_empty() && (u.starts_with("https://") || u.starts_with("http://"))
            }) else {
                return;
            };
            if links.iter().any(|existing| existing.url.eq_ignore_ascii_case(url)) {
                return;
            }
            links.push(ProjectLink {
                label: label.to_string(),
                url: url.to_string(),
                platform: platform.to_string(),
            });
        };

        if let Some(src) = project_meta.source_url.as_deref() {
            if src.to_ascii_lowercase().contains("github.com/") {
                push_unique_link("GitHub", Some(src), "github");
            } else {
                push_unique_link("Source", Some(src), "website");
            }
        }
        push_unique_link("Documentation", project_meta.wiki_url.as_deref(), "wiki");
        push_unique_link("Discord", project_meta.discord_url.as_deref(), "website");

        Ok(ModrinthProjectImport {
            title: project_meta.title.trim().to_string(),
            slug: slugify(&canonical_slug),
            short_description: project_meta.description.trim().to_string(),
            body_markdown: project_meta.body,
            project_type: mapped_project_type.to_string(),
            minecraft_versions: mc_buckets,
            display_version: display_version_opt.unwrap_or_default(),
            mod_loaders: loaders,
            icon,
            icon_imported,
            downloads: format_downloads(project_meta.downloads),
            latest_version,
            created_at,
            updated_at,
            license,
            links,
            latest_release,
        })
    }

    async fn lookup_curseforge_core_mod(
        &self,
        target: &CurseForgeTarget,
        token: &str,
    ) -> Result<CurseForgeMod, String> {
        match target {
            CurseForgeTarget::ModId(mod_id) => {
                let url = format!("https://api.curseforge.com/v1/mods/{mod_id}");
                let res = self
                    .client
                    .get(&url)
                    .header("x-api-key", token)
                    .send()
                    .await
                    .map_err(|e| format!("CurseForge mod request failed: {e}"))?;

                if matches!(res.status().as_u16(), 401 | 403) {
                    return Err("CurseForge Core API key was rejected (HTTP 401/403)".to_string());
                }
                if !res.status().is_success() {
                    return Err(format!(
                        "CurseForge mod '{mod_id}' returned HTTP {}",
                        res.status()
                    ));
                }

                let wrapper: CurseForgeDataResponse<CurseForgeMod> = res
                    .json()
                    .await
                    .map_err(|e| format!("Invalid CurseForge mod JSON: {e}"))?;
                Ok(wrapper.data)
            }
            CurseForgeTarget::Slug { slug, class_id, .. } => {
                let mut attempts = Vec::with_capacity(2);
                if let Some(cid) = class_id {
                    attempts.push(Some(*cid));
                }
                attempts.push(None);

                let encoded_slug = encode_url_param(slug);
                for cid in attempts {
                    let search_url = match cid {
                        Some(id) => format!(
                            "https://api.curseforge.com/v1/mods/search?gameId={CURSEFORGE_MINECRAFT_GAME_ID}&slug={encoded_slug}&classId={id}"
                        ),
                        None => format!(
                            "https://api.curseforge.com/v1/mods/search?gameId={CURSEFORGE_MINECRAFT_GAME_ID}&slug={encoded_slug}"
                        ),
                    };

                    let res = self
                        .client
                        .get(&search_url)
                        .header("x-api-key", token)
                        .send()
                        .await
                        .map_err(|e| format!("CurseForge search request failed: {e}"))?;

                    if matches!(res.status().as_u16(), 401 | 403) {
                        return Err(
                            "CurseForge Core API key was rejected (HTTP 401/403)".to_string()
                        );
                    }
                    if !res.status().is_success() {
                        return Err(format!(
                            "CurseForge search for '{slug}' returned HTTP {}",
                            res.status()
                        ));
                    }

                    let wrapper: CurseForgeListResponse<CurseForgeMod> = res
                        .json()
                        .await
                        .map_err(|e| format!("Invalid CurseForge search JSON: {e}"))?;

                    if let Some(found) = wrapper
                        .data
                        .into_iter()
                        .find(|m| m.slug.eq_ignore_ascii_case(slug))
                    {
                        return Ok(found);
                    }
                }

                Err(format!("CurseForge project '{slug}' not found"))
            }
        }
    }

    async fn fetch_from_curseforge_core(
        &self,
        target: &CurseForgeTarget,
        token: &str,
        fetch_description: bool,
    ) -> Result<SyncedReleasePatch, String> {
        let cf_mod = self.lookup_curseforge_core_mod(target, token).await?;

        let body_markdown = if fetch_description {
            let desc_url = format!("https://api.curseforge.com/v1/mods/{}/description", cf_mod.id);
            match self
                .client
                .get(&desc_url)
                .header("x-api-key", token)
                .send()
                .await
            {
                Ok(res) if res.status().is_success() => res
                    .json::<CurseForgeDataResponse<String>>()
                    .await
                    .ok()
                    .and_then(|w| non_empty_trimmed(Some(w.data))),
                _ => None,
            }
        } else {
            None
        };

        let files_url = format!(
            "https://api.curseforge.com/v1/mods/{}/files?pageSize=20",
            cf_mod.id
        );
        let files_res = self
            .client
            .get(&files_url)
            .header("x-api-key", token)
            .send()
            .await
            .map_err(|e| format!("CurseForge files request failed: {e}"))?;

        let files: Vec<CurseForgeFile> = if files_res.status().is_success() {
            files_res
                .json::<CurseForgeListResponse<CurseForgeFile>>()
                .await
                .map(|w| w.data)
                .unwrap_or_else(|_| cf_mod.latest_files.clone())
        } else {
            cf_mod.latest_files.clone()
        };

        let chosen = files
            .iter()
            .filter(|f| f.is_available.unwrap_or(true))
            .max_by_key(|f| (parse_rfc3339_millis(&f.file_date), f.id))
            .or_else(|| files.first())
            .ok_or_else(|| format!("CurseForge project '{}' has no published files", cf_mod.slug))?;

        let changelog_url = format!(
            "https://api.curseforge.com/v1/mods/{}/files/{}/changelog",
            cf_mod.id, chosen.id
        );
        let changelog = match self
            .client
            .get(&changelog_url)
            .header("x-api-key", token)
            .send()
            .await
        {
            Ok(res) if res.status().is_success() => res
                .json::<CurseForgeDataResponse<String>>()
                .await
                .map(|w| w.data)
                .unwrap_or_default(),
            _ => String::new(),
        };

        let version_number = clean_curseforge_version(&chosen.display_name, &chosen.file_name);
        let release_type = match chosen.release_type {
            2 => "beta",
            3 => "alpha",
            _ => "release",
        }
        .to_string();

        let fallback_page_url = cf_mod
            .links
            .as_ref()
            .and_then(|l| l.website_url.as_deref())
            .filter(|u| !u.trim().is_empty())
            .map(|u| format!("{}/files/{}", u.trim_end_matches('/'), chosen.id))
            .unwrap_or_else(|| {
                format!(
                    "https://www.curseforge.com/projects/{}/files/{}",
                    cf_mod.id, chosen.id
                )
            });

        let download_url = chosen
            .download_url
            .clone()
            .filter(|u| !u.trim().is_empty())
            .unwrap_or(fallback_page_url);

        let published_millis = parse_rfc3339_millis(&chosen.file_date);
        let published_at = iso_date_prefix(&chosen.file_date);

        let mut all_game_versions = chosen.game_versions.clone();
        all_game_versions.extend(cf_mod.latest_files_indexes.iter().map(|i| i.game_version.clone()));
        let (mc_buckets, display_version) = normalize_mc_versions(&all_game_versions);

        let mut raw_loaders = chosen.game_versions.clone();
        for idx in &cf_mod.latest_files_indexes {
            if let Some(loader) = curseforge_loader_name(idx.mod_loader) {
                raw_loaders.push(loader.to_string());
            }
        }
        let loaders = normalize_loaders(&raw_loaders);

        let file_mc_versions: Vec<String> = chosen
            .game_versions
            .iter()
            .filter(|v| parse_stable_mc_tuple(v).is_some())
            .cloned()
            .collect();
        let file_loaders = normalize_loaders(&chosen.game_versions);

        let latest_release = LatestRelease {
            version_number: version_number.clone(),
            release_type,
            published_at: published_at.clone(),
            download_url,
            file_name: chosen.file_name.clone(),
            changelog,
            source: "curseforge".to_string(),
            game_versions: file_mc_versions,
            loaders: file_loaders,
        };

        let created_at = cf_mod
            .date_created
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(iso_date_prefix);

        Ok(SyncedReleasePatch {
            title: non_empty_trimmed(cf_mod.name),
            short_description: non_empty_trimmed(cf_mod.summary),
            body_markdown,
            icon_url: non_empty_trimmed(cf_mod.logo.and_then(|l| l.url)),
            latest_version: version_number,
            created_at,
            updated_at: published_at,
            published_millis,
            raw_downloads: Some(cf_mod.download_count),
            downloads: Some(format_downloads(cf_mod.download_count)),
            partial_downloads: false,
            downloads_only: false,
            raw_game_versions: all_game_versions,
            minecraft_versions: (!mc_buckets.is_empty()).then_some(mc_buckets),
            display_version,
            mod_loaders: (!loaders.is_empty()).then_some(loaders),
            license: None,
            latest_release,
        })
    }

    async fn lookup_author_project(
        &self,
        project_title: &str,
        target: &CurseForgeTarget,
        author_token: &str,
    ) -> Result<Option<CurseForgeAuthorProject>, String> {
        let res = self
            .client
            .get("https://authors.curseforge.com/_api/projects")
            .header("X-Api-Token", author_token)
            .send()
            .await
            .map_err(|e| format!("CurseForge Author API request failed: {e}"))?;

        if matches!(res.status().as_u16(), 401 | 403) {
            return Err("CurseForge Author token was rejected (HTTP 401/403)".to_string());
        }
        if !res.status().is_success() {
            return Err(format!(
                "CurseForge Author API returned HTTP {}",
                res.status()
            ));
        }

        let list: Vec<CurseForgeAuthorProject> = res
            .json()
            .await
            .map_err(|e| format!("Invalid CurseForge Author API JSON: {e}"))?;

        let title_slug = slugify(project_title);
        let matched = list.into_iter().find(|p| match target {
            CurseForgeTarget::ModId(id) => p.id == *id,
            CurseForgeTarget::Slug { slug, .. } => {
                let target_slug = slugify(slug);
                let item_name_slug = slugify(&p.name);
                p.slug.eq_ignore_ascii_case(slug)
                    || item_name_slug == target_slug
                    || (!title_slug.is_empty() && item_name_slug == title_slug)
            }
        });

        Ok(matched)
    }

    async fn fetch_cfwidget_patch(
        &self,
        cfw_path: &str,
        author_downloads_override: Option<u64>,
    ) -> Result<SyncedReleasePatch, String> {
        let url = format!("https://api.cfwidget.com/{}", cfw_path.trim_start_matches('/'));
        let res = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("CurseForge widget feed request failed: {e}"))?;

        if !res.status().is_success() {
            return Err(format!(
                "CurseForge widget feed for '{cfw_path}' returned HTTP {}",
                res.status()
            ));
        }

        let widget: CfWidgetProject = res
            .json()
            .await
            .map_err(|e| format!("Invalid CurseForge widget JSON: {e}"))?;

        let chosen = widget
            .files
            .iter()
            .max_by_key(|f| (parse_rfc3339_millis(&f.uploaded_at), f.id))
            .ok_or_else(|| format!("CurseForge project {} has no published files", widget.id))?;

        let version_number = clean_curseforge_version(&chosen.display, &chosen.name);
        let release_type = match chosen.release_type.to_ascii_lowercase().as_str() {
            "beta" => "beta",
            "alpha" => "alpha",
            _ => "release",
        }
        .to_string();

        let base_project_url = widget
            .urls
            .as_ref()
            .and_then(|u| u.curseforge.as_deref().or(u.project.as_deref()))
            .filter(|u| !u.trim().is_empty())
            .map(|u| u.trim_end_matches('/').to_string())
            .unwrap_or_else(|| format!("https://www.curseforge.com/projects/{}", widget.id));

        let download_url = if !chosen.url.trim().is_empty() {
            chosen.url.clone()
        } else {
            format!("{base_project_url}/files/{}", chosen.id)
        };

        let published_millis = parse_rfc3339_millis(&chosen.uploaded_at);
        let published_at = iso_date_prefix(&chosen.uploaded_at);

        let mut all_game_versions: Vec<String> = widget.versions.keys().cloned().collect();
        all_game_versions.extend(chosen.versions.clone());
        let (mc_buckets, display_version) = normalize_mc_versions(&all_game_versions);

        let raw_loaders: Vec<String> = widget
            .files
            .iter()
            .flat_map(|f| f.versions.iter().cloned())
            .collect();
        let loaders = normalize_loaders(&raw_loaders);

        let file_mc_versions: Vec<String> = chosen
            .versions
            .iter()
            .filter(|v| parse_stable_mc_tuple(v).is_some())
            .cloned()
            .collect();
        let file_loaders = normalize_loaders(&chosen.versions);

        let widget_downloads = widget.downloads.map(|d| d.total).unwrap_or(0);
        let raw_dl = author_downloads_override
            .unwrap_or(widget_downloads)
            .max(widget_downloads);

        let license = {
            let trimmed = widget.license.trim();
            if trimmed.is_empty()
                || trimmed.eq_ignore_ascii_case("All Rights Reserved")
                || trimmed.eq_ignore_ascii_case("Custom License")
            {
                None
            } else {
                Some(trimmed.to_string())
            }
        };

        let file_name = if !chosen.name.trim().is_empty() {
            chosen.name.clone()
        } else {
            format!("curseforge-{}-{version_number}.jar", widget.id)
        };

        let latest_release = LatestRelease {
            version_number: version_number.clone(),
            release_type,
            published_at: published_at.clone(),
            download_url,
            file_name,
            changelog: String::new(),
            source: "curseforge".to_string(),
            game_versions: file_mc_versions,
            loaders: file_loaders,
        };

        let created_at = widget
            .created_at
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(iso_date_prefix);

        Ok(SyncedReleasePatch {
            title: non_empty_trimmed(widget.title),
            short_description: non_empty_trimmed(widget.summary),
            body_markdown: non_empty_trimmed(widget.description),
            icon_url: non_empty_trimmed(widget.thumbnail),
            latest_version: version_number,
            created_at,
            updated_at: published_at,
            published_millis,
            raw_downloads: Some(raw_dl),
            downloads: Some(format_downloads(raw_dl)),
            partial_downloads: false,
            downloads_only: false,
            raw_game_versions: all_game_versions,
            minecraft_versions: (!mc_buckets.is_empty()).then_some(mc_buckets),
            display_version,
            mod_loaders: (!loaders.is_empty()).then_some(loaders),
            license,
            latest_release,
        })
    }

    pub(crate) async fn fetch_from_curseforge(
        &self,
        project_title: &str,
        target: &CurseForgeTarget,
        tokens: &[String],
        fetch_description: bool,
    ) -> Result<SyncedReleasePatch, String> {
        let mut auth_error: Option<String> = None;

        for token in tokens.iter().filter(|t| is_core_api_key(t)) {
            match self
                .fetch_from_curseforge_core(target, token, fetch_description)
                .await
            {
                Ok(patch) => return Ok(patch),
                Err(err) => auth_error = Some(err),
            }
        }

        for token in tokens.iter().filter(|t| !is_core_api_key(t)) {
            match self.lookup_author_project(project_title, target, token).await {
                Ok(Some(author_proj)) => {
                    match self
                        .fetch_cfwidget_patch(
                            &author_proj.id.to_string(),
                            Some(author_proj.total_downloads),
                        )
                        .await
                    {
                        Ok(patch) => return Ok(patch),
                        Err(err) => {
                            warn!(
                                "CFWidget lookup failed for CurseForge project {} ({}); falling back to Author API download count ({}): {err}",
                                author_proj.id, author_proj.slug, author_proj.total_downloads
                            );
                            return Ok(SyncedReleasePatch {
                                title: non_empty_trimmed(Some(author_proj.name)),
                                short_description: None,
                                body_markdown: None,
                                icon_url: None,
                                latest_version: String::new(),
                                created_at: None,
                                updated_at: today_iso(),
                                published_millis: 0,
                                raw_downloads: Some(author_proj.total_downloads),
                                downloads: Some(format_downloads(author_proj.total_downloads)),
                                partial_downloads: false,
                                downloads_only: true,
                                raw_game_versions: vec![],
                                minecraft_versions: None,
                                display_version: None,
                                mod_loaders: None,
                                license: None,
                                latest_release: LatestRelease {
                                    version_number: String::new(),
                                    release_type: "release".to_string(),
                                    published_at: today_iso(),
                                    download_url: format!(
                                        "https://www.curseforge.com/projects/{}",
                                        author_proj.id
                                    ),
                                    file_name: String::new(),
                                    changelog: String::new(),
                                    source: "curseforge".to_string(),
                                    game_versions: vec![],
                                    loaders: vec![],
                                },
                            });
                        }
                    }
                }
                Ok(None) => {}
                Err(err) => auth_error = Some(err),
            }
        }

        if let Some(err) = auth_error {
            return Err(err);
        }

        match target {
            CurseForgeTarget::ModId(id) => self.fetch_cfwidget_patch(&id.to_string(), None).await,
            CurseForgeTarget::Slug { category, slug, .. } => {
                let path = format!("minecraft/{category}/{slug}");
                self.fetch_cfwidget_patch(&path, None).await.map_err(|_| {
                    if tokens.is_empty() {
                        format!(
                            "CurseForge project '{slug}' requires the project author's CurseForge token"
                        )
                    } else {
                        format!(
                            "Project '{slug}' is not owned by the configured CurseForge token"
                        )
                    }
                })
            }
        }
    }

    pub(crate) async fn fetch_from_github(
        &self,
        owner: &str,
        repo: &str,
        fetch_metadata: bool,
        fetch_description: bool,
    ) -> Result<SyncedReleasePatch, String> {
        let list_url = format!("https://api.github.com/repos/{owner}/{repo}/releases?per_page=30");
        let mut req = self.client.get(&list_url);
        if let Some(ref token) = self.github_token {
            req = req.header(AUTHORIZATION, format!("Bearer {token}"));
        }

        let res = req
            .send()
            .await
            .map_err(|e| format!("GitHub releases request failed: {e}"))?;

        if !res.status().is_success() {
            return Err(format!(
                "GitHub releases for '{owner}/{repo}' returned HTTP {}",
                res.status()
            ));
        }

        let list: Vec<GitHubRelease> = res
            .json()
            .await
            .map_err(|e| format!("Invalid GitHub releases JSON: {e}"))?;

        let published: Vec<GitHubRelease> = list.into_iter().filter(|r| !r.draft).collect();

        let total_asset_downloads: u64 = published
            .iter()
            .flat_map(|r| &r.assets)
            .filter(|a| {
                let lower = a.name.to_ascii_lowercase();
                !lower.contains("sources") && !lower.contains("javadoc")
            })
            .map(|a| a.download_count)
            .sum();

        let release = published
            .into_iter()
            .enumerate()
            .max_by_key(|(idx, r)| {
                let ts = r
                    .published_at
                    .as_deref()
                    .or(r.created_at.as_deref())
                    .map(parse_rfc3339_millis)
                    .unwrap_or(0);
                (ts, Reverse(*idx))
            })
            .map(|(_, r)| r)
            .ok_or_else(|| format!("GitHub repo '{owner}/{repo}' has no published releases"))?;

        let preferred_asset = release
            .assets
            .iter()
            .find(|a| {
                let lower = a.name.to_ascii_lowercase();
                (lower.ends_with(".jar") || lower.ends_with(".mrpack") || lower.ends_with(".zip"))
                    && !lower.contains("sources")
                    && !lower.contains("javadoc")
            })
            .or_else(|| release.assets.first());

        let (download_url, file_name) = match preferred_asset {
            Some(a) => (a.browser_download_url.clone(), a.name.clone()),
            None => (
                release.html_url.clone(),
                format!("{repo}-{}", release.tag_name),
            ),
        };

        let raw_date = release
            .published_at
            .as_deref()
            .or(release.created_at.as_deref());
        let published_millis = raw_date.map(parse_rfc3339_millis).unwrap_or(0);
        let published_at = raw_date.map(iso_date_prefix).unwrap_or_else(today_iso);

        let latest_release = LatestRelease {
            version_number: release.tag_name.clone(),
            release_type: if release.prerelease {
                "beta".to_string()
            } else {
                "release".to_string()
            },
            published_at: published_at.clone(),
            download_url,
            file_name,
            changelog: release.body.unwrap_or_default(),
            source: "github".to_string(),
            game_versions: vec![],
            loaders: vec![],
        };

        let (title, short_description) = if fetch_metadata {
            let repo_url = format!("https://api.github.com/repos/{owner}/{repo}");
            let mut repo_req = self.client.get(&repo_url);
            if let Some(ref token) = self.github_token {
                repo_req = repo_req.header(AUTHORIZATION, format!("Bearer {token}"));
            }
            match repo_req.send().await {
                Ok(r) if r.status().is_success() => r
                    .json::<GitHubRepo>()
                    .await
                    .map(|m| (non_empty_trimmed(m.name), non_empty_trimmed(m.description)))
                    .unwrap_or((None, None)),
                _ => (None, None),
            }
        } else {
            (None, None)
        };

        let body_markdown = if fetch_description {
            let readme_url = format!("https://api.github.com/repos/{owner}/{repo}/readme");
            let mut readme_req = self
                .client
                .get(&readme_url)
                .header(reqwest::header::ACCEPT, "application/vnd.github.raw+json");
            if let Some(ref token) = self.github_token {
                readme_req = readme_req.header(AUTHORIZATION, format!("Bearer {token}"));
            }
            match readme_req.send().await {
                Ok(r) if r.status().is_success() => {
                    r.text().await.ok().and_then(|t| non_empty_trimmed(Some(t)))
                }
                _ => None,
            }
        } else {
            None
        };

        Ok(SyncedReleasePatch {
            title,
            short_description,
            body_markdown,
            icon_url: None,
            latest_version: release.tag_name,
            created_at: None,
            updated_at: published_at,
            published_millis,
            raw_downloads: (total_asset_downloads > 0).then_some(total_asset_downloads),
            downloads: (total_asset_downloads > 0)
                .then(|| format_downloads(total_asset_downloads)),
            partial_downloads: true,
            downloads_only: false,
            raw_game_versions: vec![],
            minecraft_versions: None,
            display_version: None,
            mod_loaders: None,
            license: None,
            latest_release,
        })
    }
}
