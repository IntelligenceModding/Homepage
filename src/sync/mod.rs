pub mod helpers;
mod providers;

use std::env;
use std::time::Duration;

use log::{info, warn};
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, USER_AGENT};
use serde::{Deserialize, Serialize};

use crate::definitions::{LatestRelease, ProjectLink, ProjectRecord};
use crate::storage::database_manager::DatabaseManager;
use crate::storage::storage_manager::StorageManager;
pub use crate::sync::helpers::*;
use crate::sync::providers::SyncedReleasePatch;

const DEFAULT_USER_AGENT: &str =
    "IntelligenceModding/homepage (https://github.com/IntelligenceModding)";

fn default_true() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SyncFields {
    #[serde(default)]
    pub description: bool,
    #[serde(default)]
    pub title_and_summary: bool,
    #[serde(default = "default_true")]
    pub releases: bool,
    #[serde(default = "default_true")]
    pub downloads: bool,
    #[serde(default)]
    pub icon: bool,
}

impl Default for SyncFields {
    fn default() -> Self {
        Self {
            description: false,
            title_and_summary: false,
            releases: true,
            downloads: true,
            icon: false,
        }
    }
}

impl SyncFields {
    pub fn any_selected(self) -> bool {
        self.description || self.title_and_summary || self.releases || self.downloads || self.icon
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncSourcePreference {
    Auto,
    CurseForge,
    Modrinth,
    GitHub,
}

impl SyncSourcePreference {
    pub fn from_opt_str(raw: Option<&str>) -> Self {
        match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            Some("curseforge" | "cf") => Self::CurseForge,
            Some("modrinth" | "mr") => Self::Modrinth,
            Some("github" | "gh") => Self::GitHub,
            _ => Self::Auto,
        }
    }
}

#[derive(Clone)]
pub struct ReleaseSyncer {
    pub(crate) client: reqwest::Client,
    pub(crate) github_token: Option<String>,
    pub(crate) curseforge_api_keys: Vec<String>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SyncSummary {
    pub synced: usize,
    pub skipped: usize,
    pub failed: usize,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SyncedReleasePreview {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_markdown: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub latest_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    pub updated_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub downloads: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minecraft_versions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mod_loaders: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    pub latest_release: LatestRelease,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ModrinthProjectImport {
    pub title: String,
    pub slug: String,
    pub short_description: String,
    pub body_markdown: String,
    #[serde(rename = "type")]
    pub project_type: String,
    pub minecraft_versions: Vec<String>,
    pub display_version: String,
    pub mod_loaders: Vec<String>,
    pub icon: String,
    pub icon_imported: bool,
    pub downloads: String,
    pub latest_version: String,
    pub created_at: String,
    pub updated_at: String,
    pub license: String,
    pub links: Vec<ProjectLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_release: Option<LatestRelease>,
}

impl SyncedReleasePreview {
    fn from_patch(patch: SyncedReleasePatch, fields: SyncFields, resolved_icon: Option<String>) -> Self {
        Self {
            title: fields.title_and_summary.then_some(patch.title).flatten(),
            short_description: fields
                .title_and_summary
                .then_some(patch.short_description)
                .flatten(),
            body_markdown: fields.description.then_some(patch.body_markdown).flatten(),
            icon: fields.icon.then_some(resolved_icon).flatten(),
            latest_version: patch.latest_version,
            created_at: patch.created_at,
            updated_at: patch.updated_at,
            downloads: fields.downloads.then_some(patch.downloads).flatten(),
            minecraft_versions: fields
                .releases
                .then_some(patch.minecraft_versions)
                .flatten(),
            display_version: fields.releases.then_some(patch.display_version).flatten(),
            mod_loaders: fields.releases.then_some(patch.mod_loaders).flatten(),
            license: fields.releases.then_some(patch.license).flatten(),
            latest_release: patch.latest_release,
        }
    }
}

impl ReleaseSyncer {
    pub fn new() -> Self {
        let user_agent =
            env::var("SYNC_USER_AGENT").unwrap_or_else(|_| DEFAULT_USER_AGENT.to_string());
        let github_token = env::var("GITHUB_TOKEN")
            .ok()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty());
        let curseforge_api_keys = env::var("CURSEFORGE_API_KEY")
            .ok()
            .map(|raw| split_tokens(&raw))
            .unwrap_or_default();

        if !curseforge_api_keys.is_empty() {
            info!(
                "Loaded {} global CurseForge API key(s) from CURSEFORGE_API_KEY",
                curseforge_api_keys.len()
            );
        }

        let mut headers = HeaderMap::new();
        if let Ok(val) = HeaderValue::from_str(&user_agent) {
            headers.insert(USER_AGENT, val);
        }
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));

        let client = reqwest::Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(15))
            .build()
            .expect("failed to build HTTP client for release sync");

        Self {
            client,
            github_token,
            curseforge_api_keys,
        }
    }

    fn merge_modrinth_and_curseforge(
        mr: SyncedReleasePatch,
        cf: SyncedReleasePatch,
    ) -> SyncedReleasePatch {
        let total_downloads = mr.raw_downloads.unwrap_or(0) + cf.raw_downloads.unwrap_or(0);
        let mut combined_versions = mr.raw_game_versions.clone();
        combined_versions.extend(cf.raw_game_versions.clone());
        let (mc_buckets, display_version) = normalize_mc_versions(&combined_versions);

        let mut combined_loaders = mr.mod_loaders.clone().unwrap_or_default();
        if let Some(cf_loaders) = cf.mod_loaders.as_ref() {
            for loader in cf_loaders {
                if !combined_loaders.iter().any(|l| l == loader) {
                    combined_loaders.push(loader.clone());
                }
            }
        }

        let license = mr.license.clone().or_else(|| cf.license.clone());
        let title = mr.title.clone().or_else(|| cf.title.clone());
        let short_description = mr
            .short_description
            .clone()
            .or_else(|| cf.short_description.clone());
        let body_markdown = mr
            .body_markdown
            .clone()
            .or_else(|| cf.body_markdown.clone());
        let icon_url = mr.icon_url.clone().or_else(|| cf.icon_url.clone());
        let earliest_created = match (mr.created_at.as_deref(), cf.created_at.as_deref()) {
            (Some(a), Some(b)) => Some(a.min(b).to_string()),
            (Some(a), None) => Some(a.to_string()),
            (None, Some(b)) => Some(b.to_string()),
            (None, None) => None,
        };
        let mr_changelog = mr.latest_release.changelog.clone();

        let diff_ms = (cf.published_millis - mr.published_millis).abs();
        let use_cf = if cf.downloads_only {
            false
        } else if diff_ms <= 60_000 {
            cf.latest_release.release_type == "release"
                && mr.latest_release.release_type != "release"
        } else {
            cf.published_millis > mr.published_millis
        };

        let mut winner = if use_cf { cf } else { mr };
        if winner.latest_release.changelog.trim().is_empty() && !mr_changelog.trim().is_empty() {
            winner.latest_release.changelog = mr_changelog;
        }
        winner.title = title;
        winner.short_description = short_description;
        winner.body_markdown = body_markdown;
        winner.icon_url = icon_url;
        winner.created_at = earliest_created;
        winner.raw_downloads = Some(total_downloads);
        winner.downloads = Some(format_downloads(total_downloads));
        winner.partial_downloads = false;
        winner.raw_game_versions = combined_versions;
        winner.minecraft_versions = (!mc_buckets.is_empty()).then_some(mc_buckets);
        if display_version.is_some() {
            winner.display_version = display_version;
        }
        if !combined_loaders.is_empty() {
            winner.mod_loaders = Some(combined_loaders);
        }
        if license.is_some() {
            winner.license = license;
        }
        winner
    }

    async fn resolve_patch_for_links(
        &self,
        slug_for_log: &str,
        project_title: &str,
        links: &[ProjectLink],
        project_cf_token: Option<&str>,
        preference: SyncSourcePreference,
        fields: SyncFields,
    ) -> Result<SyncedReleasePatch, String> {
        let mut cf_tokens = project_cf_token.map(split_tokens).unwrap_or_default();
        for global_key in &self.curseforge_api_keys {
            if !cf_tokens.iter().any(|existing| existing == global_key) {
                cf_tokens.push(global_key.clone());
            }
        }

        match preference {
            SyncSourcePreference::CurseForge => {
                let target = extract_curseforge_project(links).ok_or_else(|| {
                    "Project has no CurseForge project link (e.g. https://www.curseforge.com/minecraft/mc-mods/...)"
                        .to_string()
                })?;
                let mut cf_patch = self
                    .fetch_from_curseforge(project_title, &target, &cf_tokens, fields.description)
                    .await?;
                if let Some(mr_slug) = extract_modrinth_slug(links) {
                    match self.fetch_from_modrinth(&mr_slug).await {
                        Ok(mr_patch) => {
                            let total = cf_patch.raw_downloads.unwrap_or(0)
                                + mr_patch.raw_downloads.unwrap_or(0);
                            cf_patch.raw_downloads = Some(total);
                            cf_patch.downloads = Some(format_downloads(total));
                            if cf_patch.license.is_none() {
                                cf_patch.license = mr_patch.license;
                            }
                            if cf_patch.latest_release.changelog.trim().is_empty()
                                && cf_patch.latest_version == mr_patch.latest_version
                            {
                                cf_patch.latest_release.changelog =
                                    mr_patch.latest_release.changelog;
                            }
                        }
                        Err(_) => {
                            cf_patch.partial_downloads = true;
                        }
                    }
                }
                Ok(cf_patch)
            }
            SyncSourcePreference::Modrinth => {
                let mr_slug = extract_modrinth_slug(links)
                    .ok_or_else(|| "Project has no Modrinth project link".to_string())?;
                let mut mr_patch = self.fetch_from_modrinth(&mr_slug).await?;
                if fields.downloads {
                    if let Some(target) = extract_curseforge_project(links) {
                        match self
                            .fetch_from_curseforge(project_title, &target, &cf_tokens, false)
                            .await
                        {
                            Ok(cf_patch) => {
                                let total = mr_patch.raw_downloads.unwrap_or(0)
                                    + cf_patch.raw_downloads.unwrap_or(0);
                                mr_patch.raw_downloads = Some(total);
                                mr_patch.downloads = Some(format_downloads(total));
                            }
                            Err(_) => {
                                mr_patch.partial_downloads = true;
                            }
                        }
                    }
                }
                Ok(mr_patch)
            }
            SyncSourcePreference::GitHub => {
                let (owner, repo) = extract_github_repo(links)
                    .ok_or_else(|| "Project has no GitHub repository link".to_string())?;
                self.fetch_from_github(
                    &owner,
                    &repo,
                    fields.title_and_summary,
                    fields.description,
                )
                .await
            }
            SyncSourcePreference::Auto => {
                let mut last_err = None;
                let has_mr = extract_modrinth_slug(links);
                let has_cf = extract_curseforge_project(links);

                let mut mr_patch = None;
                let mut cf_patch = None;

                if let Some(ref mr_slug) = has_mr {
                    match self.fetch_from_modrinth(mr_slug).await {
                        Ok(found) => mr_patch = Some(found),
                        Err(err) => {
                            warn!("Modrinth sync failed for '{slug_for_log}': {err}");
                            last_err = Some(err);
                        }
                    }
                }

                // Only fetch CurseForge HTML description if requested and Modrinth didn't already supply one.
                let need_cf_desc = fields.description
                    && mr_patch
                        .as_ref()
                        .and_then(|p| p.body_markdown.as_ref())
                        .is_none();

                // Always attempt CurseForge lookup when linked so CurseForge downloads and releases
                // are combined (via Author token, Core API key, or public CFWidget mirror).
                if let Some(ref target) = has_cf {
                    match self
                        .fetch_from_curseforge(project_title, target, &cf_tokens, need_cf_desc)
                        .await
                    {
                        Ok(found) => cf_patch = Some(found),
                        Err(err) => {
                            if mr_patch.is_none() {
                                if !cf_tokens.is_empty() {
                                    warn!("CurseForge sync failed for '{slug_for_log}': {err}");
                                }
                                last_err = Some(err);
                            }
                        }
                    }
                }

                match (mr_patch, cf_patch) {
                    (Some(mr), Some(cf)) => Ok(Self::merge_modrinth_and_curseforge(mr, cf)),
                    (Some(mut mr), None) => {
                        if has_cf.is_some() {
                            mr.partial_downloads = true;
                        }
                        Ok(mr)
                    }
                    (None, Some(mut cf)) => {
                        if has_mr.is_some() {
                            cf.partial_downloads = true;
                        }
                        Ok(cf)
                    }
                    (None, None) => {
                        if let Some((owner, repo)) = extract_github_repo(links) {
                            match self
                                .fetch_from_github(
                                    &owner,
                                    &repo,
                                    fields.title_and_summary,
                                    fields.description,
                                )
                                .await
                            {
                                Ok(found) => return Ok(found),
                                Err(err) => {
                                    warn!("GitHub sync failed for '{slug_for_log}': {err}");
                                    last_err = Some(err);
                                }
                            }
                        }

                        Err(last_err.unwrap_or_else(|| {
                            "Project has no Modrinth, CurseForge, or GitHub repository link"
                                .to_string()
                        }))
                    }
                }
            }
        }
    }

    async fn resolve_synced_icon(
        &self,
        icon_url: Option<&str>,
        storage: Option<&StorageManager>,
    ) -> Option<String> {
        let url = icon_url?.trim();
        if url.is_empty() {
            return None;
        }
        if let Some(store) = storage {
            match self.download_and_store_icon(url, store).await {
                Ok(local_url) => return Some(local_url),
                Err(err) => warn!("Failed to import synced icon '{url}': {err}; keeping remote URL"),
            }
        }
        Some(url.to_string())
    }

    pub async fn preview_sync(
        &self,
        title: Option<&str>,
        links: &[ProjectLink],
        curseforge_token: Option<&str>,
        preference: SyncSourcePreference,
        fields: SyncFields,
        storage: Option<&StorageManager>,
    ) -> Result<SyncedReleasePreview, String> {
        let patch = self
            .resolve_patch_for_links(
                "preview",
                title.unwrap_or(""),
                links,
                curseforge_token,
                preference,
                fields,
            )
            .await?;
        let resolved_icon = if fields.icon {
            self.resolve_synced_icon(patch.icon_url.as_deref(), storage)
                .await
        } else {
            None
        };
        Ok(SyncedReleasePreview::from_patch(patch, fields, resolved_icon))
    }

    pub async fn sync_project_with_source(
        &self,
        db: &DatabaseManager,
        mut project: ProjectRecord,
        links_override: Option<Vec<ProjectLink>>,
        token_override: Option<String>,
        preference: SyncSourcePreference,
        fields: SyncFields,
        storage: Option<&StorageManager>,
    ) -> Result<ProjectRecord, String> {
        if let Some(override_links) = links_override.filter(|l| !l.is_empty()) {
            project.links = override_links;
        }
        if let Some(tok) = token_override
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
        {
            project.curseforge_token = Some(tok);
        }

        let patch = self
            .resolve_patch_for_links(
                &project.slug,
                &project.title,
                &project.links,
                project.curseforge_token.as_deref(),
                preference,
                fields,
            )
            .await?;

        let resolved_icon = if fields.icon {
            self.resolve_synced_icon(patch.icon_url.as_deref(), storage)
                .await
        } else {
            None
        };

        let record_id = project.id.clone();
        let is_resource_pack = project.project_type == "resource-pack";
        let existing_approx_downloads = parse_approx_downloads(&project.downloads);
        let mut content = project.into_content();

        if fields.title_and_summary {
            if let Some(title) = patch.title {
                content.title = title;
            }
            if let Some(summary) = patch.short_description {
                content.short_description = summary;
            }
        }

        if fields.description {
            if let Some(body) = patch.body_markdown {
                content.long_description = body
                    .split("\n\n")
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .collect();
                content.body_markdown = body;
            }
        }

        if fields.icon {
            if let Some(icon) = resolved_icon {
                content.icon = icon;
            }
        }

        if fields.releases && !patch.downloads_only {
            content.latest_version = patch.latest_version;
            content.updated_at = patch.updated_at;
            if content
                .created_at
                .as_deref()
                .is_none_or(|d| d.trim().is_empty())
            {
                if let Some(created) = patch.created_at {
                    content.created_at = Some(created);
                }
            }
            if let Some(versions) = patch.minecraft_versions {
                content.minecraft_versions = versions;
            }
            if let Some(display) = patch.display_version {
                content.display_version = display;
            }
            if !is_resource_pack {
                if let Some(loaders) = patch.mod_loaders {
                    content.mod_loaders = loaders;
                }
            }
            if let Some(license) = patch.license {
                content.license = license;
            }
            content.latest_release = Some(patch.latest_release);
        }

        // Update downloads whenever all linked platforms succeeded, or when a partial fetch exceeds existing count
        if fields.downloads {
            if let (Some(raw_dl), Some(formatted_dl)) = (patch.raw_downloads, patch.downloads) {
                if !patch.partial_downloads || raw_dl >= existing_approx_downloads {
                    content.downloads = formatted_dl;
                }
            }
        }

        db.update_project(record_id, content)
            .await
            .map_err(|e| format!("Failed to persist synced release in SurrealDB: {e}"))?
            .ok_or_else(|| "Project vanished during sync update".to_string())
    }

    pub async fn sync_all_projects(
        &self,
        db: &DatabaseManager,
        preference: SyncSourcePreference,
    ) -> SyncSummary {
        let projects = match db.fetch_projects().await {
            Ok(list) => list,
            Err(err) => {
                warn!("Release sync could not load projects from SurrealDB: {err}");
                return SyncSummary {
                    synced: 0,
                    skipped: 0,
                    failed: 1,
                };
            }
        };

        let mut synced = 0;
        let mut skipped = 0;
        let mut failed = 0;

        for project in projects {
            let has_source = match preference {
                SyncSourcePreference::CurseForge => extract_curseforge_project(&project.links).is_some(),
                SyncSourcePreference::Modrinth => extract_modrinth_slug(&project.links).is_some(),
                SyncSourcePreference::GitHub => extract_github_repo(&project.links).is_some(),
                SyncSourcePreference::Auto => {
                    extract_modrinth_slug(&project.links).is_some()
                        || extract_curseforge_project(&project.links).is_some()
                        || extract_github_repo(&project.links).is_some()
                }
            };
            if !has_source {
                skipped += 1;
                continue;
            }

            let slug = project.slug.clone();
            match self
                .sync_project_with_source(
                    db,
                    project,
                    None,
                    None,
                    preference,
                    SyncFields::default(),
                    None,
                )
                .await
            {
                Ok(updated) => {
                    info!(
                        "Synced '{}' -> {} [{} downloads] ({})",
                        slug,
                        updated.latest_version,
                        updated.downloads,
                        updated
                            .latest_release
                            .as_ref()
                            .map(|r| r.source.as_str())
                            .unwrap_or("unknown")
                    );
                    synced += 1;
                }
                Err(err) => {
                    warn!("Release sync failed for '{slug}': {err}");
                    failed += 1;
                }
            }

            tokio::time::sleep(Duration::from_millis(200)).await;
        }

        SyncSummary {
            synced,
            skipped,
            failed,
        }
    }
}

pub fn spawn_background_sync(db: DatabaseManager, syncer: ReleaseSyncer, interval_minutes: u64) {
    if interval_minutes == 0 {
        info!("Background release sync is disabled (SYNC_INTERVAL_MINUTES=0)");
        return;
    }

    info!("Starting background Modrinth/CurseForge/GitHub release sync every {interval_minutes} minutes");

    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(10)).await;
        let mut interval = tokio::time::interval(Duration::from_secs(interval_minutes * 60));
        loop {
            interval.tick().await;
            let summary = syncer
                .sync_all_projects(&db, SyncSourcePreference::Auto)
                .await;
            info!(
                "Background release sync finished: synced={}, skipped={}, failed={}",
                summary.synced, summary.skipped, summary.failed
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn live_curseforge_sync_when_env_token_provided() {
        let Ok(token) = std::env::var("TEST_CF_TOKEN") else {
            return;
        };
        if token.trim().is_empty() {
            return;
        }

        let syncer = ReleaseSyncer::new();

        let ap_links = vec![
            ProjectLink {
                label: "CurseForge".into(),
                url: "https://www.curseforge.com/minecraft/mc-mods/advanced-peripherals".into(),
                platform: "curseforge".into(),
            },
            ProjectLink {
                label: "Modrinth".into(),
                url: "https://modrinth.com/mod/advancedperipherals".into(),
                platform: "modrinth".into(),
            },
        ];

        let ap_cf = syncer
            .preview_sync(
                Some("Advanced Peripherals"),
                &ap_links,
                Some(&token),
                SyncSourcePreference::CurseForge,
                SyncFields::default(),
                None,
            )
            .await
            .expect("AP CurseForge sync should succeed");
        assert!(ap_cf.latest_version.starts_with("1.21.1-0.8.2"));
        assert_eq!(ap_cf.latest_release.source, "curseforge");

        let ap_auto = syncer
            .preview_sync(
                Some("Advanced Peripherals"),
                &ap_links,
                Some(&token),
                SyncSourcePreference::Auto,
                SyncFields::default(),
                None,
            )
            .await
            .expect("AP Auto sync should succeed");
        assert!(ap_auto.latest_version.starts_with("1.21.1-0.8.2"));
        assert!(ap_auto.downloads.is_some());

        let inh_links = vec![ProjectLink {
            label: "CurseForge".into(),
            url: "https://www.curseforge.com/minecraft/modpacks/intelligence-new-horizon".into(),
            platform: "curseforge".into(),
        }];

        let inh_cf = syncer
            .preview_sync(
                Some("Intelligence - New Horizon"),
                &inh_links,
                Some(&token),
                SyncSourcePreference::Auto,
                SyncFields::default(),
                None,
            )
            .await
            .expect("INH Auto/CurseForge sync should succeed");
        assert_eq!(inh_cf.latest_release.source, "curseforge");
        assert_eq!(inh_cf.latest_version, "1.9.0b");
    }

    #[tokio::test]
    async fn live_global_curseforge_api_key_from_dotenv() {
        if std::env::var("LIVE_CF_TEST").ok().as_deref() != Some("1") {
            return;
        }
        dotenvy::dotenv().ok();
        let syncer = ReleaseSyncer::new();
        assert!(
            !syncer.curseforge_api_keys.is_empty(),
            "CURSEFORGE_API_KEY must be set in .env"
        );
        let core_count = syncer
            .curseforge_api_keys
            .iter()
            .filter(|k| is_core_api_key(k))
            .count();
        println!(
            "Loaded {} CURSEFORGE_API_KEY entry/entries ({core_count} Core API key)",
            syncer.curseforge_api_keys.len()
        );
        assert!(
            core_count >= 1,
            "CURSEFORGE_API_KEY was not recognized as a Core API key ($2a$/$2b$/$2y$); check single-quoting in .env!"
        );

        let anvil_links = vec![ProjectLink {
            label: "CurseForge".into(),
            url: "https://www.curseforge.com/minecraft/mc-mods/no-additional-repair-cost".into(),
            platform: "curseforge".into(),
        }];
        let anvil = syncer
            .preview_sync(
                Some("No Additional Repair Cost Anvil"),
                &anvil_links,
                None,
                SyncSourcePreference::CurseForge,
                SyncFields::default(),
                None,
            )
            .await
            .expect("no-additional-repair-cost-anvil CurseForge sync should succeed via global key");
        println!(
            "no-additional-repair-cost-anvil -> version={}, downloads={:?}, mc={:?}, display={:?}, source={}",
            anvil.latest_version,
            anvil.downloads,
            anvil.minecraft_versions,
            anvil.display_version,
            anvil.latest_release.source
        );
        assert_eq!(anvil.latest_release.source, "curseforge");
        assert!(!anvil.latest_version.is_empty());
        assert!(anvil.downloads.is_some());

        let ap_links = vec![
            ProjectLink {
                label: "CurseForge".into(),
                url: "https://www.curseforge.com/minecraft/mc-mods/advanced-peripherals".into(),
                platform: "curseforge".into(),
            },
            ProjectLink {
                label: "Modrinth".into(),
                url: "https://modrinth.com/mod/advancedperipherals".into(),
                platform: "modrinth".into(),
            },
        ];
        let ap = syncer
            .preview_sync(
                Some("Advanced Peripherals"),
                &ap_links,
                None,
                SyncSourcePreference::Auto,
                SyncFields::default(),
                None,
            )
            .await
            .expect("Advanced Peripherals Auto sync should succeed via global key");
        println!(
            "advanced-peripherals -> version={}, downloads={:?}, mc={:?}, display={:?}, source={}",
            ap.latest_version,
            ap.downloads,
            ap.minecraft_versions,
            ap.display_version,
            ap.latest_release.source
        );
        assert!(ap.downloads.is_some());
    }
}
