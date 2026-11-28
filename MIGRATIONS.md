# SurrealDB Migration Guide

Run these SurrealQL statements against an existing SurrealDB 4 instance when upgrading to the current backend release.

> **Note:** On startup, `DatabaseManager::init_schema()` also removes unused tables and clears deprecated fields automatically, so running this script manually is optional if the backend connects with table/record write privileges.

## What Changed

1. **Removed `team_member`, `partner`, and `app_setting` tables** — Team members and partners are now maintained statically in `frontend/src/data/teamData.ts`, and CurseForge tokens are stored per-project (`project.curseforge_token`) rather than globally.
2. **Removed `project.features`** — The Key Features bullet list has been removed from project pages and the project editor in favor of the Markdown project description (`body_markdown`).
3. **Added optional `project.curseforge_token`** — Per-project CurseForge Author API token (`Option<String>`), configured in `/studio`.

## SurrealQL Migration

```surql
-- Switch to your configured namespace & database
USE NS intelligence DB intelligence;

-- 1. Drop removed tables
REMOVE TABLE IF EXISTS team_member;
REMOVE TABLE IF EXISTS partner;
REMOVE TABLE IF EXISTS app_setting;

-- 2. Remove deprecated 'features' field from existing project records
UPDATE project UNSET features;
```

## Running via CLI / Docker

If running SurrealDB via `docker-compose.dev.yml`:

```bash
docker compose -f docker-compose.dev.yml exec -T surrealdb \
  /surreal sql --endpoint ws://127.0.0.1:8000 \
  --username intelligence --password intelligence \
  --namespace intelligence --database intelligence <<'SURQL'
REMOVE TABLE IF EXISTS team_member;
REMOVE TABLE IF EXISTS partner;
REMOVE TABLE IF EXISTS app_setting;
UPDATE project UNSET features;
SURQL
```
