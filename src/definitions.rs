use argon2::{
    password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier},
    Argon2,
};
use serde::{Deserialize, Serialize};
use surrealdb::types::{RecordId, RecordIdKey, SurrealValue};

pub fn record_id_key_to_string(key: &RecordIdKey) -> String {
    match key {
        RecordIdKey::String(s) => s.clone(),
        RecordIdKey::Number(n) => n.to_string(),
        RecordIdKey::Uuid(u) => u.to_string(),
        other => format!("{other:?}"),
    }
}

pub fn hash_password(plain: &str) -> Result<String, String> {
    if plain.starts_with("$argon2") {
        return Ok(plain.to_string());
    }
    Argon2::default()
        .hash_password(plain.as_bytes())
        .map(|h| h.to_string())
        .map_err(|e| format!("failed to hash password: {e}"))
}

pub fn verify_password(stored: &str, candidate: &str) -> bool {
    if !stored.starts_with("$argon2") {
        return false;
    }
    PasswordHash::new(stored)
        .map(|parsed| {
            Argon2::default()
                .verify_password(candidate.as_bytes(), &parsed)
                .is_ok()
        })
        .unwrap_or(false)
}

pub fn slugify(input: &str) -> String {
    let mut slug = String::with_capacity(input.len());
    let mut prev_dash = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    slug.trim_end_matches('-').to_string()
}

pub fn estimate_read_time_minutes(markdown: &str) -> i32 {
    let words = markdown.split_whitespace().count();
    ((words as f64 / 210.0).ceil() as i32).max(1)
}

pub fn today_iso() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}

pub const DEFAULT_AVATAR: &str = "/intelligence_small.webp";
pub const TEAM_AUTHOR_NAME: &str = "Intelligence Team";
pub const TEAM_AUTHOR_AVATAR: &str = "/intelligence_small.webp";

pub fn normalize_avatar_url(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .filter(|s| s.starts_with('/') || s.starts_with("https://") || s.starts_with("http://"))
        .map(ToString::to_string)
}

// ============================================================================
// Users
// ============================================================================

#[derive(Serialize, Deserialize, Debug, Clone, SurrealValue)]
pub struct UserData {
    pub admin: Option<bool>,
    pub name: Option<String>,
    pub email: Option<String>,
    pub password: Option<String>,
    #[serde(default, alias = "profilePicture", alias = "profile_picture")]
    pub avatar: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, SurrealValue)]
pub struct User {
    pub id: RecordId,
    pub admin: bool,
    pub name: String,
    pub email: String,
    pub password: String,
    pub avatar: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PublicUser {
    pub id: String,
    pub admin: bool,
    pub name: String,
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

impl From<User> for PublicUser {
    fn from(user: User) -> Self {
        let avatar = normalize_avatar_url(user.avatar.as_deref());
        Self {
            id: record_id_key_to_string(&user.id.key),
            admin: user.admin,
            name: user.name,
            email: user.email,
            avatar,
        }
    }
}

/// Safe public user representation attached to blog posts and projects.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AuthorUser {
    pub id: String,
    pub name: String,
    pub avatar: String,
}

impl AuthorUser {
    pub fn team_placeholder() -> Self {
        Self {
            id: String::new(),
            name: TEAM_AUTHOR_NAME.to_string(),
            avatar: TEAM_AUTHOR_AVATAR.to_string(),
        }
    }
}

impl From<&User> for AuthorUser {
    fn from(user: &User) -> Self {
        Self {
            id: record_id_key_to_string(&user.id.key),
            name: user.name.clone(),
            avatar: user.resolved_avatar(),
        }
    }
}

impl From<User> for AuthorUser {
    fn from(user: User) -> Self {
        Self::from(&user)
    }
}

impl User {
    pub fn validate_password(&self, password: &str) -> bool {
        verify_password(&self.password, password)
    }

    pub fn compare(&self, to_compare: &str) -> bool {
        if self.name == to_compare || self.email == to_compare {
            return true;
        }
        record_id_key_to_string(&self.id.key) == to_compare
    }

    pub fn resolved_avatar(&self) -> String {
        normalize_avatar_url(self.avatar.as_deref())
            .unwrap_or_else(|| DEFAULT_AVATAR.to_string())
    }
}

pub fn resolve_user_by_key<'a>(users: &'a [User], key: &str) -> Option<&'a User> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return None;
    }
    let stripped = trimmed.strip_prefix("user:").unwrap_or(trimmed);
    users.iter().find(|u| {
        let id_str = record_id_key_to_string(&u.id.key);
        id_str == trimmed
            || id_str == stripped
            || u.name.eq_ignore_ascii_case(trimmed)
            || u.email.eq_ignore_ascii_case(trimmed)
    })
}

// ============================================================================
// Projects
// ============================================================================

#[derive(Serialize, Deserialize, Debug, Clone, SurrealValue)]
pub struct ProjectLink {
    pub label: String,
    pub url: String,
    pub platform: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, SurrealValue)]
#[serde(rename_all = "camelCase")]
pub struct LatestRelease {
    pub version_number: String,
    pub release_type: String,
    pub published_at: String,
    pub download_url: String,
    pub file_name: String,
    pub changelog: String,
    pub source: String,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct ProjectContent {
    pub slug: String,
    pub title: String,
    pub short_description: String,
    pub body_markdown: String,
    pub long_description: Vec<String>,
    pub project_type: String,
    pub minecraft_versions: Vec<String>,
    pub display_version: String,
    pub mod_loaders: Vec<String>,
    pub icon: String,
    pub downloads: String,
    pub latest_version: String,
    pub created_at: Option<String>,
    pub updated_at: String,
    pub license: String,
    pub links: Vec<ProjectLink>,
    pub curseforge_token: Option<String>,
    pub latest_release: Option<LatestRelease>,
    pub author_id: Option<String>,
    pub featured: bool,
    pub sort_order: i32,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct ProjectRecord {
    pub id: RecordId,
    pub slug: String,
    pub title: String,
    pub short_description: String,
    pub body_markdown: String,
    pub long_description: Vec<String>,
    pub project_type: String,
    pub minecraft_versions: Vec<String>,
    pub display_version: String,
    pub mod_loaders: Vec<String>,
    pub icon: String,
    pub downloads: String,
    pub latest_version: String,
    pub created_at: Option<String>,
    pub updated_at: String,
    pub license: String,
    pub links: Vec<ProjectLink>,
    pub curseforge_token: Option<String>,
    pub latest_release: Option<LatestRelease>,
    pub author_id: Option<String>,
    pub featured: bool,
    pub sort_order: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProjectResponse {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub short_description: String,
    pub body_markdown: String,
    pub long_description: Vec<String>,
    #[serde(rename = "type")]
    pub project_type: String,
    pub minecraft_versions: Vec<String>,
    pub display_version: String,
    pub mod_loaders: Vec<String>,
    pub icon: String,
    pub downloads: String,
    pub latest_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    pub updated_at: String,
    pub license: String,
    pub links: Vec<ProjectLink>,
    pub has_curseforge_token: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curseforge_token_hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_release: Option<LatestRelease>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_id: Option<String>,
    pub author: AuthorUser,
    pub featured: bool,
    pub sort_order: i32,
}

impl ProjectResponse {
    pub fn from_record(r: ProjectRecord, users: &[User]) -> Self {
        let clean_tok = r
            .curseforge_token
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let has_curseforge_token = clean_tok.is_some();
        let curseforge_token_hint = clean_tok.map(crate::sync::mask_token);

        let resolved_user = r
            .author_id
            .as_deref()
            .and_then(|key| resolve_user_by_key(users, key));
        let (author_id, author) = if let Some(user) = resolved_user {
            let author_user = AuthorUser::from(user);
            (Some(author_user.id.clone()), author_user)
        } else {
            (
                r.author_id.filter(|s| !s.trim().is_empty()),
                AuthorUser::team_placeholder(),
            )
        };

        Self {
            id: record_id_key_to_string(&r.id.key),
            slug: r.slug,
            title: r.title,
            short_description: r.short_description,
            body_markdown: r.body_markdown,
            long_description: r.long_description,
            project_type: r.project_type,
            minecraft_versions: r.minecraft_versions,
            display_version: r.display_version,
            mod_loaders: r.mod_loaders,
            icon: r.icon,
            downloads: r.downloads,
            latest_version: r.latest_version,
            created_at: r.created_at,
            updated_at: r.updated_at,
            license: r.license,
            links: r.links,
            has_curseforge_token,
            curseforge_token_hint,
            latest_release: r.latest_release,
            author_id,
            author,
            featured: r.featured,
            sort_order: r.sort_order,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInput {
    pub slug: Option<String>,
    pub title: String,
    #[serde(default)]
    pub short_description: String,
    #[serde(default)]
    pub body_markdown: String,
    #[serde(default)]
    pub long_description: Vec<String>,
    #[serde(rename = "type", default = "default_project_type")]
    pub project_type: String,
    #[serde(default)]
    pub minecraft_versions: Vec<String>,
    #[serde(default)]
    pub display_version: String,
    #[serde(default)]
    pub mod_loaders: Vec<String>,
    #[serde(default = "default_project_icon")]
    pub icon: String,
    #[serde(default = "default_downloads")]
    pub downloads: String,
    #[serde(default = "default_version")]
    pub latest_version: String,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    #[serde(default = "default_license")]
    pub license: String,
    #[serde(default)]
    pub links: Vec<ProjectLink>,
    pub curseforge_token: Option<String>,
    pub latest_release: Option<LatestRelease>,
    pub author_id: Option<String>,
    #[serde(default)]
    pub featured: bool,
    #[serde(default = "default_sort_order")]
    pub sort_order: i32,
}

fn default_project_type() -> String {
    "mod".to_string()
}

fn default_project_icon() -> String {
    "/intelligence_small.webp".to_string()
}

fn default_downloads() -> String {
    "0".to_string()
}

fn default_version() -> String {
    "v1.0.0".to_string()
}

fn default_license() -> String {
    "MIT".to_string()
}

fn default_sort_order() -> i32 {
    100
}

impl ProjectInput {
    pub fn into_content(
        self,
        existing_curseforge_token: Option<String>,
        existing_created_at: Option<String>,
        resolved_author_id: Option<String>,
    ) -> ProjectContent {
        let slug = self
            .slug
            .filter(|s| !s.trim().is_empty())
            .map(|s| slugify(&s))
            .unwrap_or_else(|| slugify(&self.title));

        let body_markdown = if self.body_markdown.trim().is_empty() && !self.long_description.is_empty() {
            self.long_description.join("\n\n")
        } else {
            self.body_markdown
        };

        let long_description = if self.long_description.is_empty() && !body_markdown.trim().is_empty() {
            body_markdown
                .split("\n\n")
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty())
                .collect()
        } else {
            self.long_description
        };

        let curseforge_token = match self.curseforge_token {
            None => existing_curseforge_token,
            Some(raw) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed.to_string())
                }
            }
        };

        let created_at = self
            .created_at
            .map(|d| d.trim().to_string())
            .filter(|d| !d.is_empty())
            .or_else(|| {
                existing_created_at
                    .map(|d| d.trim().to_string())
                    .filter(|d| !d.is_empty())
            })
            .or_else(|| Some(today_iso()));

        ProjectContent {
            slug,
            title: self.title.trim().to_string(),
            short_description: self.short_description.trim().to_string(),
            body_markdown,
            long_description,
            project_type: self.project_type,
            minecraft_versions: self.minecraft_versions,
            display_version: self.display_version,
            mod_loaders: self.mod_loaders,
            icon: self.icon,
            downloads: self.downloads,
            latest_version: self.latest_version,
            created_at,
            updated_at: self.updated_at.filter(|d| !d.trim().is_empty()).unwrap_or_else(today_iso),
            license: self.license,
            links: self.links,
            curseforge_token,
            latest_release: self.latest_release,
            author_id: resolved_author_id,
            featured: self.featured,
            sort_order: self.sort_order,
        }
    }
}

impl ProjectRecord {
    pub fn into_content(self) -> ProjectContent {
        ProjectContent {
            slug: self.slug,
            title: self.title,
            short_description: self.short_description,
            body_markdown: self.body_markdown,
            long_description: self.long_description,
            project_type: self.project_type,
            minecraft_versions: self.minecraft_versions,
            display_version: self.display_version,
            mod_loaders: self.mod_loaders,
            icon: self.icon,
            downloads: self.downloads,
            latest_version: self.latest_version,
            created_at: self.created_at,
            updated_at: self.updated_at,
            license: self.license,
            links: self.links,
            curseforge_token: self.curseforge_token,
            latest_release: self.latest_release,
            author_id: self.author_id,
            featured: self.featured,
            sort_order: self.sort_order,
        }
    }
}

// ============================================================================
// Blog Posts
// ============================================================================

#[derive(Debug, Clone, SurrealValue)]
pub struct BlogPostContent {
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub body_markdown: String,
    pub cover_image: String,
    pub thumbnail_image: String,
    pub author_id: Option<String>,
    pub published_at: String,
    pub read_time_minutes: i32,
    pub categories: Vec<String>,
    pub likes: i32,
    pub views: i32,
    pub featured: bool,
}

#[derive(Debug, Clone, SurrealValue)]
pub struct BlogPostRecord {
    pub id: RecordId,
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub body_markdown: String,
    pub cover_image: String,
    pub thumbnail_image: String,
    pub author_id: Option<String>,
    pub published_at: String,
    pub read_time_minutes: i32,
    pub categories: Vec<String>,
    pub likes: i32,
    pub views: i32,
    pub featured: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BlogPostResponse {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub body_markdown: String,
    pub cover_image: String,
    pub thumbnail_image: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_id: Option<String>,
    pub author: AuthorUser,
    pub published_at: String,
    pub read_time_minutes: i32,
    pub categories: Vec<String>,
    pub likes: i32,
    pub views: i32,
    pub featured: bool,
}

impl BlogPostResponse {
    pub fn from_record(r: BlogPostRecord, users: &[User]) -> Self {
        let resolved_user = r
            .author_id
            .as_deref()
            .and_then(|key| resolve_user_by_key(users, key));

        let (author_id, author) = if let Some(user) = resolved_user {
            let author_user = AuthorUser::from(user);
            (Some(author_user.id.clone()), author_user)
        } else {
            (
                r.author_id.filter(|s| !s.trim().is_empty()),
                AuthorUser::team_placeholder(),
            )
        };

        Self {
            id: record_id_key_to_string(&r.id.key),
            slug: r.slug,
            title: r.title,
            excerpt: r.excerpt,
            body_markdown: r.body_markdown,
            cover_image: r.cover_image,
            thumbnail_image: r.thumbnail_image,
            author_id,
            author,
            published_at: r.published_at,
            read_time_minutes: r.read_time_minutes,
            categories: r.categories,
            likes: r.likes,
            views: r.views,
            featured: r.featured,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BlogPostInput {
    pub slug: Option<String>,
    pub title: String,
    #[serde(default)]
    pub excerpt: String,
    #[serde(default)]
    pub body_markdown: String,
    #[serde(default = "default_cover_image")]
    pub cover_image: String,
    pub thumbnail_image: Option<String>,
    pub author_id: Option<String>,
    pub published_at: Option<String>,
    pub read_time_minutes: Option<i32>,
    #[serde(default)]
    pub categories: Vec<String>,
    pub likes: Option<i32>,
    pub views: Option<i32>,
    #[serde(default)]
    pub featured: bool,
}

fn default_cover_image() -> String {
    "/backgrounds/bg-shrine-overlook.jpg".to_string()
}

impl BlogPostInput {
    pub fn into_content(
        self,
        resolved_author_id: Option<String>,
        existing_likes: i32,
        existing_views: i32,
    ) -> BlogPostContent {
        let slug = self
            .slug
            .filter(|s| !s.trim().is_empty())
            .map(|s| slugify(&s))
            .unwrap_or_else(|| slugify(&self.title));

        let thumbnail_image = self
            .thumbnail_image
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| self.cover_image.clone());

        let read_time_minutes = self
            .read_time_minutes
            .filter(|m| *m > 0)
            .unwrap_or_else(|| estimate_read_time_minutes(&self.body_markdown));

        let published_at = self
            .published_at
            .filter(|d| !d.trim().is_empty())
            .unwrap_or_else(today_iso);

        BlogPostContent {
            slug,
            title: self.title.trim().to_string(),
            excerpt: self.excerpt.trim().to_string(),
            body_markdown: self.body_markdown,
            cover_image: self.cover_image,
            thumbnail_image,
            author_id: resolved_author_id,
            published_at,
            read_time_minutes,
            categories: self.categories,
            likes: self.likes.unwrap_or(existing_likes),
            views: self.views.unwrap_or(existing_views),
            featured: self.featured,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_generates_clean_urls() {
        assert_eq!(slugify("Advanced Peripherals"), "advanced-peripherals");
        assert_eq!(
            slugify("Intelligence: Quarry (Vanillaquarry)"),
            "intelligence-quarry-vanillaquarry"
        );
        assert_eq!(slugify("Artemis' Laboratory Blocks"), "artemis-laboratory-blocks");
    }

    #[test]
    fn argon2_hash_and_verify_roundtrip() {
        let hashed = hash_password("super-secret-pass").expect("hash should succeed");
        assert!(hashed.starts_with("$argon2"));
        assert!(verify_password(&hashed, "super-secret-pass"));
        assert!(!verify_password(&hashed, "wrong-pass"));
        assert!(!verify_password("super-secret-pass", "super-secret-pass"));
    }

    #[test]
    fn estimate_read_time_minimum_one() {
        assert_eq!(estimate_read_time_minutes("hello world"), 1);
        let long_text = "word ".repeat(650);
        assert_eq!(estimate_read_time_minutes(&long_text), 4);
    }

    #[test]
    fn normalize_avatar_accepts_paths_and_http_urls() {
        assert_eq!(
            normalize_avatar_url(Some(" https://github.com/SirEndii.png ")),
            Some("https://github.com/SirEndii.png".to_string())
        );
        assert_eq!(
            normalize_avatar_url(Some("/profile.png")),
            Some("/profile.png".to_string())
        );
        assert_eq!(normalize_avatar_url(Some("javascript:alert(1)")), None);
        assert_eq!(normalize_avatar_url(Some("   ")), None);
        assert_eq!(normalize_avatar_url(None), None);
    }
}
