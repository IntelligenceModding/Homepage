use std::collections::{BTreeMap, BTreeSet};

use crate::definitions::ProjectLink;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CurseForgeTarget {
    Slug {
        category: String,
        slug: String,
        class_id: Option<u32>,
    },
    ModId(u64),
}

pub fn split_tokens(raw: &str) -> Vec<String> {
    raw.split([',', ';', '\n', '\r'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect()
}

pub fn mask_token(token: &str) -> String {
    let tokens = split_tokens(token);
    let Some(first) = tokens.first() else {
        return String::new();
    };

    let chars: Vec<char> = first.chars().collect();
    let masked = if chars.len() > 10 {
        let prefix: String = chars[..6].iter().collect();
        let suffix: String = chars[chars.len() - 4..].iter().collect();
        format!("{prefix}...{suffix}")
    } else {
        "••••••••".to_string()
    };

    if tokens.len() > 1 {
        format!("{masked} (+{})", tokens.len() - 1)
    } else {
        masked
    }
}

pub fn parse_rfc3339_millis(raw: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(raw.trim())
        .map(|dt| dt.timestamp_millis())
        .unwrap_or(0)
}

fn strip_url_query_and_slash(url: &str) -> &str {
    let trimmed = url.trim().trim_end_matches('/');
    trimmed
        .split(['?', '#'])
        .next()
        .unwrap_or(trimmed)
        .trim_end_matches('/')
}

pub fn extract_modrinth_slug(links: &[ProjectLink]) -> Option<String> {
    for link in links {
        if let Some(slug) = extract_modrinth_slug_from_url(&link.url) {
            return Some(slug);
        }
    }
    None
}

pub fn extract_modrinth_slug_from_url(url: &str) -> Option<String> {
    let clean = strip_url_query_and_slash(url);
    let lower = clean.to_ascii_lowercase();
    if let Some(pos) = lower.find("modrinth.com/") {
        let rest = &clean[pos + "modrinth.com/".len()..];
        let segments: Vec<&str> = rest.split('/').filter(|s| !s.is_empty()).collect();
        if segments.len() >= 2
            && matches!(
                segments[0].to_ascii_lowercase().as_str(),
                "mod" | "modpack" | "resourcepack" | "shader" | "datapack" | "plugin" | "project"
            )
        {
            return Some(segments[1].to_string());
        }
    }
    None
}

pub fn parse_modrinth_slug_or_id(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    if trimmed.to_ascii_lowercase().contains("modrinth.com/") {
        return extract_modrinth_slug_from_url(trimmed);
    }

    let candidate = trimmed.trim_matches('/');
    if !candidate.is_empty()
        && candidate.len() <= 128
        && candidate
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
    {
        Some(candidate.to_string())
    } else {
        None
    }
}

pub fn curseforge_category_class_id(category: &str) -> Option<u32> {
    match category {
        "mc-mods" => Some(6),
        "modpacks" => Some(4471),
        "texture-packs" => Some(12),
        "bukkit-plugins" => Some(5),
        "worlds" => Some(17),
        "customization" => Some(4546),
        "addons" => Some(4559),
        "shaders" => Some(6552),
        "data-packs" => Some(6945),
        _ => None,
    }
}

pub fn extract_curseforge_project(links: &[ProjectLink]) -> Option<CurseForgeTarget> {
    for link in links {
        let clean = strip_url_query_and_slash(&link.url);
        let lower = clean.to_ascii_lowercase();
        if let Some(pos) = lower.find("curseforge.com/") {
            let rest = &clean[pos + "curseforge.com/".len()..];
            let segments: Vec<&str> = rest.split('/').filter(|s| !s.is_empty()).collect();
            if segments.len() >= 3 && segments[0].eq_ignore_ascii_case("minecraft") {
                let category = segments[1].to_ascii_lowercase();
                let slug = segments[2].to_ascii_lowercase();
                if let Some(mod_id) = slug
                    .strip_prefix("project-")
                    .and_then(|num| num.parse::<u64>().ok())
                {
                    return Some(CurseForgeTarget::ModId(mod_id));
                }
                if !slug.is_empty() {
                    let class_id = curseforge_category_class_id(&category);
                    return Some(CurseForgeTarget::Slug {
                        category,
                        slug,
                        class_id,
                    });
                }
            } else if segments.len() >= 2 && segments[0].eq_ignore_ascii_case("projects") {
                if let Ok(mod_id) = segments[1].parse::<u64>() {
                    return Some(CurseForgeTarget::ModId(mod_id));
                }
            }
        }
    }
    None
}

pub fn extract_github_repo(links: &[ProjectLink]) -> Option<(String, String)> {
    for link in links {
        let clean = strip_url_query_and_slash(&link.url);
        let lower = clean.to_ascii_lowercase();
        if let Some(pos) = lower.find("github.com/") {
            let rest = &clean[pos + "github.com/".len()..];
            let segments: Vec<&str> = rest.split('/').filter(|s| !s.is_empty()).collect();
            if segments.len() >= 2 {
                let owner = segments[0].to_string();
                let repo = segments[1].trim_end_matches(".git").to_string();
                if !owner.is_empty() && !repo.is_empty() {
                    return Some((owner, repo));
                }
            }
        }
    }
    None
}

fn strip_archive_ext(raw: &str) -> &str {
    let trimmed = raw.trim();
    for ext in [".jar", ".mrpack", ".zip", ".JAR", ".MRPACK", ".ZIP"] {
        if let Some(stripped) = trimmed.strip_suffix(ext) {
            return stripped.trim();
        }
    }
    trimmed
}

fn starts_like_version(s: &str) -> bool {
    let bytes = s.as_bytes();
    match bytes.first() {
        Some(b'0'..=b'9') => true,
        Some(b'v' | b'V') => matches!(bytes.get(1), Some(b'0'..=b'9')),
        _ => false,
    }
}

pub fn clean_curseforge_version(display_name: &str, file_name: &str) -> String {
    let clean_display = strip_archive_ext(display_name);
    let clean_file = strip_archive_ext(file_name);

    if starts_like_version(clean_display) && !clean_display.contains(' ') {
        return clean_display.to_string();
    }

    if !clean_display.contains(' ') && !clean_display.is_empty() {
        for (i, ch) in clean_display.char_indices() {
            if ch == '-' || ch == '_' {
                let rest = &clean_display[i + ch.len_utf8()..];
                if starts_like_version(rest) {
                    return rest.to_string();
                }
            }
        }
    }

    if !clean_file.is_empty() {
        for (i, ch) in clean_file.char_indices() {
            if ch == '-' || ch == '_' {
                let rest = &clean_file[i + ch.len_utf8()..];
                if starts_like_version(rest) {
                    return rest.to_string();
                }
            }
        }
        if starts_like_version(clean_file) {
            return clean_file.to_string();
        }
    }

    if !clean_display.is_empty() {
        let words: Vec<&str> = clean_display.split_whitespace().collect();
        if let Some(pos) = words.iter().position(|w| starts_like_version(w)) {
            return words[pos..].join("-");
        }
        return clean_display.to_string();
    }

    clean_file.to_string()
}

pub fn format_downloads(count: u64) -> String {
    if count >= 1_000_000 {
        let val = count as f64 / 1_000_000.0;
        if val >= 10.0 {
            format!("{:.0}M+", val.floor())
        } else {
            format!("{:.1}M+", (val * 10.0).round() / 10.0)
        }
    } else if count >= 1_000 {
        let val = count as f64 / 1_000.0;
        if val >= 10.0 {
            format!("{:.0}K+", val.floor())
        } else {
            format!("{:.1}K+", (val * 10.0).round() / 10.0)
        }
    } else {
        format!("{count}")
    }
}

/// Parses a formatted download badge (e.g. `"28M+"`, `"16.5K+"`, `"980+"`) back into an approximate count.
pub fn parse_approx_downloads(formatted: &str) -> u64 {
    let cleaned = formatted.trim().trim_end_matches('+').trim().replace(',', "");
    if cleaned.is_empty() {
        return 0;
    }
    let upper = cleaned.to_ascii_uppercase();
    if let Some(num) = upper.strip_suffix('M') {
        num.trim()
            .parse::<f64>()
            .map(|v| (v * 1_000_000.0) as u64)
            .unwrap_or(0)
    } else if let Some(num) = upper.strip_suffix('K') {
        num.trim()
            .parse::<f64>()
            .map(|v| (v * 1_000.0) as u64)
            .unwrap_or(0)
    } else {
        upper.parse::<u64>().unwrap_or(0)
    }
}

pub(crate) fn parse_stable_mc_tuple(ver: &str) -> Option<(u32, u32, u32, String)> {
    let trimmed = ver.trim();
    let parts: Vec<&str> = trimmed.split('.').collect();
    if !(2..=3).contains(&parts.len()) {
        return None;
    }
    if !parts
        .iter()
        .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    let major: u32 = parts[0].parse().ok()?;
    let minor: u32 = parts[1].parse().ok()?;
    let patch: u32 = if parts.len() == 3 {
        parts[2].parse().ok()?
    } else {
        0
    };

    if (major == 1 && minor >= 1) || (25..=40).contains(&major) {
        Some((major, minor, patch, trimmed.to_string()))
    } else {
        None
    }
}

/// Known highest stable patch version for a Minecraft `(major, minor)` release line.
/// When a project supports `0..=max_patch` (every stable patch of that line), it collapses to `major.minor.x`.
fn known_max_patch(major: u32, minor: u32) -> Option<u32> {
    match (major, minor) {
        (1, 21) => Some(11),
        (1, 20) => Some(6),
        (1, 19) => Some(4),
        (1, 18) => Some(2),
        (1, 17) => Some(1),
        (1, 16) => Some(5),
        (1, 15) => Some(2),
        (1, 14) => Some(4),
        (1, 13) => Some(2),
        (1, 12) => Some(2),
        (26, 1) => Some(2),
        _ => None,
    }
}

fn format_mc_tuple(major: u32, minor: u32, patch: u32) -> String {
    if patch == 0 {
        format!("{major}.{minor}")
    } else {
        format!("{major}.{minor}.{patch}")
    }
}

fn parse_wildcard_family(ver: &str) -> Option<(u32, u32)> {
    let trimmed = ver.trim();
    let base = trimmed
        .strip_suffix(".x")
        .or_else(|| trimmed.strip_suffix(".X"))
        .or_else(|| trimmed.strip_suffix(".*"))?;
    let mut parts = base.split('.');
    let major: u32 = parts.next()?.parse().ok()?;
    let minor: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    if (major == 1 && minor >= 1) || (25..=40).contains(&major) {
        Some((major, minor))
    } else {
        None
    }
}

pub fn normalize_mc_versions(game_versions: &[String]) -> (Vec<String>, Option<String>) {
    let mut parsed: Vec<(u32, u32, u32, String)> = Vec::new();
    let mut families: BTreeMap<(u32, u32), BTreeSet<u32>> = BTreeMap::new();
    let mut wildcards: BTreeSet<(u32, u32)> = BTreeSet::new();

    for ver in game_versions {
        let trimmed = ver.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some((major, minor)) = parse_wildcard_family(trimmed) {
            wildcards.insert((major, minor));
            families.entry((major, minor)).or_default();
            parsed.push((major, minor, 0, format!("{major}.{minor}")));
            if let Some(max_p) = known_max_patch(major, minor) {
                parsed.push((major, minor, max_p, format_mc_tuple(major, minor, max_p)));
            }
            continue;
        }

        if let Some((start_raw, end_raw)) = trimmed.split_once('-') {
            if let (Some(s), Some(e)) = (
                parse_stable_mc_tuple(start_raw),
                parse_stable_mc_tuple(end_raw),
            ) {
                if (s.0, s.1) == (e.0, e.1) && s.2 <= e.2 && (e.2 - s.2) <= 50 {
                    let entry = families.entry((s.0, s.1)).or_default();
                    for p in s.2..=e.2 {
                        entry.insert(p);
                        parsed.push((s.0, s.1, p, format_mc_tuple(s.0, s.1, p)));
                    }
                    continue;
                }
            }
        }

        if let Some((major, minor, patch, label)) = parse_stable_mc_tuple(trimmed) {
            families.entry((major, minor)).or_default().insert(patch);
            parsed.push((major, minor, patch, label));
        }
    }

    parsed.sort_by_key(|(maj, min, pat, _)| (*maj, *min, *pat));
    parsed.dedup_by_key(|(maj, min, pat, _)| (*maj, *min, *pat));

    let mut tags: Vec<String> = Vec::new();

    for (&(major, minor), patches) in families.iter().rev() {
        let is_full_line = wildcards.contains(&(major, minor))
            || known_max_patch(major, minor).is_some_and(|max_p| {
                max_p >= 1
                    && patches.contains(&0)
                    && (0..=max_p).all(|p| patches.contains(&p))
            });

        if is_full_line {
            tags.push(format!("{major}.{minor}.x"));
            continue;
        }

        let sorted_patches: Vec<u32> = patches.iter().copied().collect();
        let mut runs: Vec<(u32, u32)> = Vec::new();
        for p in sorted_patches {
            match runs.last_mut() {
                Some((_, end)) if p == *end + 1 => *end = p,
                _ => runs.push((p, p)),
            }
        }

        for (start, end) in runs.into_iter().rev() {
            if start == end {
                tags.push(format_mc_tuple(major, minor, start));
            } else {
                tags.push(format!(
                    "{}-{}",
                    format_mc_tuple(major, minor, start),
                    format_mc_tuple(major, minor, end)
                ));
            }
        }
    }

    let display = match (parsed.first(), parsed.last()) {
        (Some(first), Some(last)) if (first.0, first.1, first.2) == (last.0, last.1, last.2) => {
            Some(first.3.clone())
        }
        (Some(first), Some(last)) => Some(format!("{} - {}", first.3, last.3)),
        _ => None,
    };

    (tags, display)
}

pub fn normalize_loaders(loaders: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for raw in loaders {
        let mapped = match raw.trim().to_ascii_lowercase().as_str() {
            "fabric" => Some("Fabric"),
            "forge" => Some("Forge"),
            "neoforge" => Some("NeoForge"),
            "quilt" => Some("Quilt"),
            _ => None,
        };
        if let Some(name) = mapped {
            if !out.iter().any(|existing| existing == name) {
                out.push(name.to_string());
            }
        }
    }
    out
}

pub(crate) fn curseforge_loader_name(loader_id: Option<u32>) -> Option<&'static str> {
    match loader_id {
        Some(1) => Some("Forge"),
        Some(4) => Some("Fabric"),
        Some(5) => Some("Quilt"),
        Some(6) => Some("NeoForge"),
        _ => None,
    }
}

pub(crate) fn iso_date_prefix(raw: &str) -> String {
    raw.get(..10).unwrap_or(raw).to_string()
}

pub(crate) fn is_core_api_key(token: &str) -> bool {
    token.starts_with("$2a$") || token.starts_with("$2b$") || token.starts_with("$2y$")
}

pub(crate) fn encode_url_param(input: &str) -> String {
    input
        .bytes()
        .flat_map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                vec![b as char]
            }
            _ => format!("%{b:02X}").chars().collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::cmp::Reverse;

    use super::*;

    fn link(url: &str) -> ProjectLink {
        ProjectLink {
            label: "Link".into(),
            url: url.into(),
            platform: "modrinth".into(),
        }
    }

    #[test]
    fn extracts_modrinth_slug_across_project_types() {
        assert_eq!(
            extract_modrinth_slug(&[link("https://modrinth.com/mod/advancedperipherals")]),
            Some("advancedperipherals".to_string())
        );
        assert_eq!(
            extract_modrinth_slug(&[link("https://modrinth.com/modpack/novissima/")]),
            Some("novissima".to_string())
        );
        assert_eq!(
            extract_modrinth_slug(&[link(
                "https://modrinth.com/resourcepack/better-carpets?tab=versions"
            )]),
            Some("better-carpets".to_string())
        );
        assert_eq!(
            extract_modrinth_slug(&[link("https://modrinth.com/organization/intelligence")]),
            None
        );
    }

    #[test]
    fn extracts_curseforge_projects_and_ignores_member_pages() {
        assert_eq!(
            extract_curseforge_project(&[link(
                "https://www.curseforge.com/minecraft/mc-mods/advanced-peripherals"
            )]),
            Some(CurseForgeTarget::Slug {
                category: "mc-mods".into(),
                slug: "advanced-peripherals".into(),
                class_id: Some(6),
            })
        );
        assert_eq!(
            extract_curseforge_project(&[link(
                "https://www.curseforge.com/minecraft/modpacks/intelligence-new-horizon/"
            )]),
            Some(CurseForgeTarget::Slug {
                category: "modpacks".into(),
                slug: "intelligence-new-horizon".into(),
                class_id: Some(4471),
            })
        );
        assert_eq!(
            extract_curseforge_project(&[link(
                "https://www.curseforge.com/minecraft/modpacks/project-413512"
            )]),
            Some(CurseForgeTarget::ModId(413512))
        );
        assert_eq!(
            extract_curseforge_project(&[link("https://www.curseforge.com/projects/431725")]),
            Some(CurseForgeTarget::ModId(431725))
        );
        assert_eq!(
            extract_curseforge_project(&[link(
                "https://www.curseforge.com/members/unhappywithoutu/projects"
            )]),
            None
        );
    }

    #[test]
    fn cleans_curseforge_version_strings() {
        assert_eq!(
            clean_curseforge_version("AP 1.21.1-0.8.2r", "AdvancedPeripherals-1.21.1-0.8.2r.jar"),
            "1.21.1-0.8.2r"
        );
        assert_eq!(
            clean_curseforge_version(
                "AdvancedPeripherals-1.21.1-0.8.2r.jar",
                "AdvancedPeripherals-1.21.1-0.8.2r.jar"
            ),
            "1.21.1-0.8.2r"
        );
        assert_eq!(
            clean_curseforge_version(
                "Intelligence: New Horizon 1.9.0b",
                "Intelligence new horizon-1.9.0b.zip"
            ),
            "1.9.0b"
        );
        assert_eq!(
            clean_curseforge_version("v2.4.1", "Intelligence-New-Horizon-2.4.1.zip"),
            "v2.4.1"
        );
        assert_eq!(
            clean_curseforge_version(
                "Climbing Claws 1.3.0",
                "climbing-claws-1.3.0-forge-mc1.21.1.jar"
            ),
            "1.3.0-forge-mc1.21.1"
        );
    }

    #[test]
    fn extracts_github_owner_and_repo() {
        assert_eq!(
            extract_github_repo(&[link(
                "https://github.com/IntelligenceModding/AdvancedPeripherals"
            )]),
            Some((
                "IntelligenceModding".to_string(),
                "AdvancedPeripherals".to_string()
            ))
        );
        assert_eq!(
            extract_github_repo(&[link("https://github.com/IntelligenceModding")]),
            None
        );
    }

    #[test]
    fn picks_newest_timestamp_even_when_marked_alpha_or_beta() {
        let versions = [
            ("1.20.1-0.7.48r", "release", "2026-06-10T20:40:40.180838Z"),
            ("1.21.1-0.7.62b", "beta", "2026-06-10T22:20:39.499949Z"),
            ("1.21.1-0.8.2a", "alpha", "2026-10-04T18:16:03.766608Z"),
        ];
        let chosen = versions
            .iter()
            .enumerate()
            .max_by_key(|(idx, (_, _, date))| (parse_rfc3339_millis(date), Reverse(*idx)))
            .map(|(_, v)| *v)
            .unwrap();
        assert_eq!(chosen.0, "1.21.1-0.8.2a");
    }

    #[test]
    fn formats_and_parses_download_counts_cleanly() {
        assert_eq!(format_downloads(28_400_000), "28M+");
        assert_eq!(format_downloads(2_650), "2.7K+");
        assert_eq!(format_downloads(190_400), "190K+");
        assert_eq!(format_downloads(560), "560");

        assert_eq!(parse_approx_downloads("28M+"), 28_000_000);
        assert_eq!(parse_approx_downloads("16.5K+"), 16_500);
        assert_eq!(parse_approx_downloads("980+"), 980);
    }

    #[test]
    fn normalizes_versions_and_loaders() {
        let versions = vec![
            "1.21.1".into(),
            "1.21.2".into(),
            "1.21.3".into(),
            "1.21.4".into(),
            "1.20.1".into(),
            "1.19".into(),
            "1.19.1".into(),
            "1.19.2".into(),
            "1.19.3".into(),
            "1.19.4".into(),
            "24w33a".into(),
            "NeoForge".into(),
        ];
        let (tags, display) = normalize_mc_versions(&versions);
        assert_eq!(tags, vec!["1.21.1-1.21.4", "1.20.1", "1.19.x"]);
        assert_eq!(display, Some("1.19 - 1.21.4".to_string()));

        let ap_versions: Vec<String> = [
            "1.16", "1.16.5", "1.17.1", "1.18", "1.18.1", "1.18.2", "1.19.2", "1.19.3",
            "1.20.1", "1.20.4", "1.21.1",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let (ap_tags, ap_display) = normalize_mc_versions(&ap_versions);
        assert_eq!(
            ap_tags,
            vec![
                "1.21.1",
                "1.20.4",
                "1.20.1",
                "1.19.2-1.19.3",
                "1.18.x",
                "1.17.1",
                "1.16.5",
                "1.16"
            ]
        );
        assert_eq!(ap_display, Some("1.16 - 1.21.1".to_string()));

        let with_26: Vec<String> = [
            "1.17", "1.17.1", "1.21", "1.21.1", "1.21.2", "1.21.3", "1.21.4", "1.21.5",
            "1.21.6", "1.21.7", "1.21.8", "1.21.9", "1.21.10", "1.21.11", "26.1", "26.1.1",
            "26.1.2", "26.2", "26.3",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let (tags_26, display_26) = normalize_mc_versions(&with_26);
        assert_eq!(tags_26, vec!["26.3", "26.2", "26.1.x", "1.21.x", "1.17.x"]);
        assert_eq!(display_26, Some("1.17 - 26.3".to_string()));

        let loaders = normalize_loaders(&[
            "neoforge".into(),
            "forge".into(),
            "minecraft".into(),
            "fabric".into(),
        ]);
        assert_eq!(loaders, vec!["NeoForge", "Forge", "Fabric"]);
    }

    #[test]
    fn parses_modrinth_urls_slugs_and_ids() {
        assert_eq!(
            parse_modrinth_slug_or_id("https://modrinth.com/mod/advancedperipherals"),
            Some("advancedperipherals".to_string())
        );
        assert_eq!(
            parse_modrinth_slug_or_id("https://modrinth.com/resourcepack/better-carpets/?tab=versions"),
            Some("better-carpets".to_string())
        );
        assert_eq!(
            parse_modrinth_slug_or_id("  thorium-reactors  "),
            Some("thorium-reactors".to_string())
        );
        assert_eq!(
            parse_modrinth_slug_or_id("SOw6jD6x"),
            Some("SOw6jD6x".to_string())
        );
        assert_eq!(parse_modrinth_slug_or_id("../etc/passwd"), None);
        assert_eq!(parse_modrinth_slug_or_id(""), None);
    }
}
