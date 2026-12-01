use std::sync::Arc;

use log::{info, warn};
use surrealdb::engine::any::{self, Any};
use surrealdb::opt::auth::{Database, Namespace, Root};
use surrealdb::types::RecordId;
use surrealdb::Surreal;

use crate::definitions::{
    hash_password, record_id_key_to_string, resolve_user_by_key, BlogPostContent, BlogPostRecord,
    ProjectContent, ProjectRecord, User, UserData, DEFAULT_AVATAR,
};
use crate::seed;

#[derive(Clone)]
pub struct DatabaseManager {
    database: Arc<Surreal<Any>>,
}

fn normalize_db_endpoint(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.contains("://") {
        trimmed.to_string()
    } else if trimmed.starts_with("localhost")
        || trimmed.starts_with("127.0.0.1")
        || trimmed.starts_with("0.0.0.0")
        || trimmed.starts_with("[::1]")
    {
        format!("ws://{trimmed}")
    } else {
        format!("wss://{trimmed}")
    }
}

impl DatabaseManager {
    pub(crate) async fn init(
        db_host: String,
        db_user: String,
        db_pass: String,
        db_database: String,
        db_namespace: String,
        db_auth_scope: String,
    ) -> surrealdb::Result<Self> {
        let endpoint = normalize_db_endpoint(&db_host);
        info!(
            "Connecting to SurrealDB 4 {} (ns={}, db={}, scope={}) as {}...",
            endpoint, db_namespace, db_database, db_auth_scope, db_user
        );

        let db = any::connect(&endpoint).await?;

        match db_auth_scope.trim().to_ascii_lowercase().as_str() {
            "root" => {
                db.signin(Root {
                    username: db_user,
                    password: db_pass,
                })
                .await?;
            }
            "namespace" | "ns" => {
                db.signin(Namespace {
                    namespace: db_namespace.clone(),
                    username: db_user,
                    password: db_pass,
                })
                .await?;
            }
            "database" | "db" => {
                db.signin(Database {
                    namespace: db_namespace.clone(),
                    database: db_database.clone(),
                    username: db_user,
                    password: db_pass,
                })
                .await?;
            }
            _ => {
                // Auto mode: try database-scoped user first, then namespace, then root
                let db_auth = db
                    .signin(Database {
                        namespace: db_namespace.clone(),
                        database: db_database.clone(),
                        username: db_user.clone(),
                        password: db_pass.clone(),
                    })
                    .await;

                if let Err(db_err) = db_auth {
                    warn!("Database-level signin failed ({db_err}); trying namespace-level auth...");
                    let ns_auth = db
                        .signin(Namespace {
                            namespace: db_namespace.clone(),
                            username: db_user.clone(),
                            password: db_pass.clone(),
                        })
                        .await;

                    if let Err(ns_err) = ns_auth {
                        warn!("Namespace-level signin failed ({ns_err}); trying root auth...");
                        db.signin(Root {
                            username: db_user,
                            password: db_pass,
                        })
                        .await?;
                    }
                }
            }
        }

        db.use_ns(db_namespace).use_db(db_database).await?;

        info!("Connected to SurrealDB 4 successfully. Initializing schema...");

        let manager = Self {
            database: Arc::new(db),
        };
        manager.init_schema().await?;

        Ok(manager)
    }

    async fn init_schema(&self) -> surrealdb::Result<()> {
        let schema_sql = r#"
            DEFINE TABLE IF NOT EXISTS user SCHEMALESS;
            DEFINE INDEX IF NOT EXISTS user_name_idx ON TABLE user FIELDS name UNIQUE;
            DEFINE INDEX IF NOT EXISTS user_email_idx ON TABLE user FIELDS email UNIQUE;

            DEFINE TABLE IF NOT EXISTS project SCHEMALESS;
            DEFINE INDEX IF NOT EXISTS project_slug_idx ON TABLE project FIELDS slug UNIQUE;

            DEFINE TABLE IF NOT EXISTS post SCHEMALESS;
            DEFINE INDEX IF NOT EXISTS post_slug_idx ON TABLE post FIELDS slug UNIQUE;

            REMOVE TABLE IF EXISTS app_setting;
            REMOVE TABLE IF EXISTS team_member;
            REMOVE TABLE IF EXISTS partner;
            UPDATE project UNSET features;
            UPDATE user UNSET firstname, lastname;
            UPDATE post UNSET author, content;
        "#;

        self.database.query(schema_sql).await?.check()?;
        Ok(())
    }

    pub async fn bootstrap_admin(
        &self,
        username: String,
        email: String,
        password: String,
    ) -> Result<(), String> {
        let existing = self
            .fetch_users()
            .await
            .map_err(|e| format!("failed to inspect users table: {e}"))?;

        if !existing.is_empty() {
            return Ok(());
        }

        let hashed = hash_password(&password)?;
        let admin = UserData {
            admin: Some(true),
            name: Some(username.clone()),
            email: Some(email),
            password: Some(hashed),
            avatar: Some(DEFAULT_AVATAR.to_string()),
        };

        self.add_user(admin)
            .await
            .map_err(|e| format!("failed to bootstrap admin user: {e}"))?;

        info!("Bootstrapped initial admin user '{}'", username);
        Ok(())
    }

    pub async fn seed_default_content(&self) -> surrealdb::Result<()> {
        if self.fetch_projects().await?.is_empty() {
            info!("Seeding default projects into SurrealDB...");
            for project in seed::default_projects() {
                let _ = self.create_project(project).await?;
            }
        }

        if self.fetch_posts().await?.is_empty() {
            info!("Seeding default blog posts into SurrealDB...");
            let users = self.fetch_users().await.unwrap_or_default();
            let default_author_id = resolve_user_by_key(&users, "Srendi")
                .or_else(|| users.iter().find(|u| u.admin))
                .or_else(|| users.first())
                .map(|u| record_id_key_to_string(&u.id.key));
            for post in seed::default_blog_posts(default_author_id) {
                let _ = self.create_post(post).await?;
            }
        }

        Ok(())
    }

    // ========================================================================
    // Users
    // ========================================================================

    pub async fn fetch_users(&self) -> surrealdb::Result<Vec<User>> {
        let users: Vec<User> = self
            .database
            .query("SELECT * FROM user ORDER BY name ASC")
            .await?
            .take(0)?;
        Ok(users)
    }

    pub async fn fetch_user(&self, name_or_email: String) -> surrealdb::Result<Option<User>> {
        let users: Vec<User> = self
            .database
            .query(
                "SELECT * FROM user WHERE name = $name OR email = $name OR id = type::record(\"user\", $name) LIMIT 1",
            )
            .bind(("name", name_or_email))
            .await?
            .take(0)?;

        Ok(users.into_iter().next())
    }

    pub async fn delete_user(&self, id: String) -> surrealdb::Result<Option<User>> {
        let Some(existing) = self.fetch_user(id).await? else {
            return Ok(None);
        };
        let deleted: Option<User> = self.database.delete(existing.id).await?;
        Ok(deleted)
    }

    pub async fn add_user(&self, user: UserData) -> surrealdb::Result<Vec<User>> {
        self.database.insert("user").content(user).await
    }

    pub async fn update_user(&self, user: &User) -> surrealdb::Result<Option<User>> {
        self.database
            .update(user.id.clone())
            .merge(UserData {
                name: Some(user.name.clone()),
                admin: Some(user.admin),
                email: Some(user.email.clone()),
                password: Some(user.password.clone()),
                avatar: user.avatar.clone(),
            })
            .await
    }

    // ========================================================================
    // Projects
    // ========================================================================

    pub async fn fetch_projects(&self) -> surrealdb::Result<Vec<ProjectRecord>> {
        let projects: Vec<ProjectRecord> = self
            .database
            .query("SELECT * FROM project ORDER BY sort_order ASC, title ASC")
            .await?
            .take(0)?;
        Ok(projects)
    }

    pub async fn fetch_project(&self, slug_or_id: String) -> surrealdb::Result<Option<ProjectRecord>> {
        let projects: Vec<ProjectRecord> = self
            .database
            .query(
                "SELECT * FROM project WHERE slug = $key OR id = type::record(\"project\", $key) LIMIT 1",
            )
            .bind(("key", slug_or_id))
            .await?
            .take(0)?;
        Ok(projects.into_iter().next())
    }

    pub async fn create_project(
        &self,
        project: ProjectContent,
    ) -> surrealdb::Result<Option<ProjectRecord>> {
        self.database.create("project").content(project).await
    }

    pub async fn update_project(
        &self,
        id: RecordId,
        project: ProjectContent,
    ) -> surrealdb::Result<Option<ProjectRecord>> {
        self.database.update(id).content(project).await
    }

    pub async fn update_project_author(
        &self,
        id: RecordId,
        author_id: Option<String>,
    ) -> surrealdb::Result<Option<ProjectRecord>> {
        let updated: Vec<ProjectRecord> = match author_id {
            Some(aid) => self
                .database
                .query("UPDATE $id SET author_id = $author_id RETURN AFTER")
                .bind(("id", id))
                .bind(("author_id", aid))
                .await?
                .take(0)?,
            None => self
                .database
                .query("UPDATE $id UNSET author_id RETURN AFTER")
                .bind(("id", id))
                .await?
                .take(0)?,
        };
        Ok(updated.into_iter().next())
    }

    pub async fn delete_project(
        &self,
        slug_or_id: String,
    ) -> surrealdb::Result<Option<ProjectRecord>> {
        let Some(existing) = self.fetch_project(slug_or_id).await? else {
            return Ok(None);
        };
        self.database.delete(existing.id).await
    }

    // ========================================================================
    // Blog Posts
    // ========================================================================

    pub async fn fetch_posts(&self) -> surrealdb::Result<Vec<BlogPostRecord>> {
        let posts: Vec<BlogPostRecord> = self
            .database
            .query("SELECT * FROM post ORDER BY published_at DESC, title ASC")
            .await?
            .take(0)?;
        Ok(posts)
    }

    pub async fn fetch_post(&self, slug_or_id: String) -> surrealdb::Result<Option<BlogPostRecord>> {
        let posts: Vec<BlogPostRecord> = self
            .database
            .query(
                "SELECT * FROM post WHERE slug = $key OR id = type::record(\"post\", $key) LIMIT 1",
            )
            .bind(("key", slug_or_id))
            .await?
            .take(0)?;
        Ok(posts.into_iter().next())
    }

    pub async fn create_post(
        &self,
        post: BlogPostContent,
    ) -> surrealdb::Result<Option<BlogPostRecord>> {
        self.database.create("post").content(post).await
    }

    pub async fn update_post(
        &self,
        id: RecordId,
        post: BlogPostContent,
    ) -> surrealdb::Result<Option<BlogPostRecord>> {
        self.database.update(id).content(post).await
    }

    pub async fn delete_post(
        &self,
        slug_or_id: String,
    ) -> surrealdb::Result<Option<BlogPostRecord>> {
        let Some(existing) = self.fetch_post(slug_or_id).await? else {
            return Ok(None);
        };
        self.database.delete(existing.id).await
    }

    pub async fn increment_post_views(&self, id: RecordId) -> surrealdb::Result<()> {
        self.database
            .query("UPDATE $id SET views += 1")
            .bind(("id", id))
            .await?
            .check()?;
        Ok(())
    }

    pub async fn adjust_post_likes(
        &self,
        slug_or_id: String,
        delta: i32,
    ) -> surrealdb::Result<Option<i32>> {
        let Some(existing) = self.fetch_post(slug_or_id).await? else {
            return Ok(None);
        };
        let next_likes = (existing.likes + delta).max(0);
        let updated: Vec<BlogPostRecord> = self
            .database
            .query("UPDATE $id SET likes = $likes RETURN AFTER")
            .bind(("id", existing.id))
            .bind(("likes", next_likes))
            .await?
            .take(0)?;
        Ok(updated.into_iter().next().map(|p| p.likes))
    }
}
