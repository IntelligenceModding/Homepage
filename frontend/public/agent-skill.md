---
name: intelligence-modding-content
description: Browse Intelligence Modding Minecraft projects, latest synced releases, authors, and blog articles via the public read-only JSON API.
---

# Intelligence Modding Content Skill

Use this skill when a user asks about Intelligence Modding's Minecraft mods, modpacks, resource packs, supported Minecraft versions, mod loaders (NeoForge, Forge, Fabric), release updates, or development blog articles.

## Base URL

`https://intelligence-modding.de`

## Public Read-Only Endpoints

All read endpoints below are unauthenticated and return `application/json`:

- `GET /api/v1/projects` — List all published projects with descriptions, categories (`mod`, `modpack`, `resource-pack`), Minecraft versions, mod loaders, authors, links, and synced latest releases.
- `GET /api/v1/projects/{slug}` — Retrieve full details for a single project (for example, `GET /api/v1/projects/advanced-peripherals`), including its Markdown body and release metadata.
- `GET /api/v1/posts` — List all published development blog articles with excerpts, categories, authors, and timestamps.
- `GET /api/v1/posts/{slug}` — Retrieve a single blog article with its full Markdown content.
- `GET /api/v1/users/authors` — List public author profiles associated with projects and blog articles.
- `GET /api/v1/health` — Verify API availability and service version.

## Machine-Readable References

- OpenAPI 3.1 schema: `https://intelligence-modding.de/openapi.json`
- Site overview for LLMs: `https://intelligence-modding.de/llms.txt`
