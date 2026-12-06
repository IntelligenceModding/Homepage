use std::env;
use std::fmt::Write;

use actix_web::http::header;
use actix_web::web::Data;
use actix_web::{get, HttpRequest, HttpResponse};
use log::error;

use crate::storage::database_manager::DatabaseManager;

struct SitemapEntry<'a> {
    loc: String,
    lastmod: Option<&'a str>,
    changefreq: &'a str,
    priority: &'a str,
}

fn resolve_site_base_url(req: &HttpRequest) -> String {
    if let Ok(url) = env::var("SITE_URL") {
        let trimmed = url.trim().trim_end_matches('/');
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }

    let conn = req.connection_info();
    let scheme = conn.scheme();
    let host = conn.host();
    format!("{scheme}://{host}")
}

fn normalize_lastmod(raw: &str) -> Option<&str> {
    let trimmed = raw.trim();
    let date = trimmed.get(..10)?;
    let bytes = date.as_bytes();
    if bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[8..10].iter().all(u8::is_ascii_digit)
    {
        Some(date)
    } else {
        None
    }
}

fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn build_sitemap_xml(
    base_url: &str,
    projects: &[(String, String)],
    posts: &[(String, String)],
) -> String {
    let base = base_url.trim_end_matches('/');

    let latest_project_date = projects
        .iter()
        .filter_map(|(_, updated)| normalize_lastmod(updated))
        .max();
    let latest_post_date = posts
        .iter()
        .filter_map(|(_, published)| normalize_lastmod(published))
        .max();
    let latest_overall = latest_project_date.max(latest_post_date);

    let mut entries: Vec<SitemapEntry<'_>> = vec![
        SitemapEntry {
            loc: format!("{base}/"),
            lastmod: latest_overall,
            changefreq: "weekly",
            priority: "1.0",
        },
        SitemapEntry {
            loc: format!("{base}/blog"),
            lastmod: latest_post_date,
            changefreq: "weekly",
            priority: "0.8",
        },
        SitemapEntry {
            loc: format!("{base}/team"),
            lastmod: None,
            changefreq: "monthly",
            priority: "0.6",
        },
        SitemapEntry {
            loc: format!("{base}/imprint"),
            lastmod: None,
            changefreq: "yearly",
            priority: "0.3",
        },
        SitemapEntry {
            loc: format!("{base}/privacy"),
            lastmod: None,
            changefreq: "yearly",
            priority: "0.3",
        },
    ];

    for (slug, updated_at) in projects {
        let slug = slug.trim();
        if slug.is_empty() {
            continue;
        }
        entries.push(SitemapEntry {
            loc: format!("{base}/projects/{slug}"),
            lastmod: normalize_lastmod(updated_at),
            changefreq: "weekly",
            priority: "0.8",
        });
    }

    for (slug, published_at) in posts {
        let slug = slug.trim();
        if slug.is_empty() {
            continue;
        }
        entries.push(SitemapEntry {
            loc: format!("{base}/blog/{slug}"),
            lastmod: normalize_lastmod(published_at),
            changefreq: "monthly",
            priority: "0.7",
        });
    }

    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );

    for entry in entries {
        let _ = writeln!(xml, "  <url>");
        let _ = writeln!(xml, "    <loc>{}</loc>", escape_xml(&entry.loc));
        if let Some(lastmod) = entry.lastmod {
            let _ = writeln!(xml, "    <lastmod>{lastmod}</lastmod>");
        }
        let _ = writeln!(xml, "    <changefreq>{}</changefreq>", entry.changefreq);
        let _ = writeln!(xml, "    <priority>{}</priority>", entry.priority);
        let _ = writeln!(xml, "  </url>");
    }

    xml.push_str("</urlset>\n");
    xml
}

async fn render_sitemap(req: HttpRequest, db: Data<DatabaseManager>) -> HttpResponse {
    let projects = match db.fetch_projects().await {
        Ok(list) => list
            .into_iter()
            .map(|p| (p.slug, p.updated_at))
            .collect::<Vec<_>>(),
        Err(err) => {
            error!("Error fetching projects for sitemap: {err}");
            return HttpResponse::InternalServerError().body("Failed to generate sitemap");
        }
    };

    let posts = match db.fetch_posts().await {
        Ok(list) => list
            .into_iter()
            .map(|p| (p.slug, p.published_at))
            .collect::<Vec<_>>(),
        Err(err) => {
            error!("Error fetching blog posts for sitemap: {err}");
            return HttpResponse::InternalServerError().body("Failed to generate sitemap");
        }
    };

    let xml = build_sitemap_xml(&resolve_site_base_url(&req), &projects, &posts);

    HttpResponse::Ok()
        .insert_header((header::CONTENT_TYPE, "application/xml; charset=utf-8"))
        .insert_header((header::CACHE_CONTROL, "public, max-age=300"))
        .body(xml)
}

#[get("/api/v1/sitemap.xml")]
pub async fn api_sitemap(req: HttpRequest, db: Data<DatabaseManager>) -> HttpResponse {
    render_sitemap(req, db).await
}

#[get("/sitemap.xml")]
pub async fn root_sitemap(req: HttpRequest, db: Data<DatabaseManager>) -> HttpResponse {
    render_sitemap(req, db).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_sitemap_with_static_and_dynamic_entries() {
        let projects = vec![
            (
                "advanced-peripherals".to_string(),
                "2026-12-01T14:00:00Z".to_string(),
            ),
            ("better-moss".to_string(), "2026-11-28".to_string()),
        ];
        let posts = vec![("dev-update-1".to_string(), "2026-12-02".to_string())];

        let xml = build_sitemap_xml("https://intelligence-modding.de/", &projects, &posts);

        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(xml.contains("<loc>https://intelligence-modding.de/</loc>"));
        assert!(xml.contains("<loc>https://intelligence-modding.de/blog</loc>"));
        assert!(xml.contains("<loc>https://intelligence-modding.de/team</loc>"));
        assert!(xml.contains("<loc>https://intelligence-modding.de/projects/advanced-peripherals</loc>"));
        assert!(xml.contains("<lastmod>2026-12-01</lastmod>"));
        assert!(xml.contains("<loc>https://intelligence-modding.de/blog/dev-update-1</loc>"));
        assert!(xml.contains("<lastmod>2026-12-02</lastmod>"));
        assert!(xml.ends_with("</urlset>\n"));
    }

    #[test]
    fn escapes_xml_and_ignores_invalid_dates() {
        assert_eq!(escape_xml("a&b<c>\"d'"), "a&amp;b&lt;c&gt;&quot;d&apos;");
        assert_eq!(normalize_lastmod("2026-12-06T12:34:56Z"), Some("2026-12-06"));
        assert_eq!(normalize_lastmod("not-a-date"), None);
    }
}
