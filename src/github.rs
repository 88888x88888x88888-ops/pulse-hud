use crate::config::AppConfig;
use crate::store::{RepoAsset, RepoReferrer, RepoRelease, RepoSummary, SourceStatus};
use chrono::Utc;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::process::Command;
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Deserialize)]
struct GhRepo {
    name: String,
    full_name: String,
    stargazers_count: u64,
    forks_count: u64,
    open_issues_count: u64,
    fork: bool,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    size: u64,
    download_count: u64,
    updated_at: String,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    published_at: Option<String>,
    draft: bool,
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhTrafficDay {
    timestamp: String,
    count: u64,
    uniques: u64,
}

#[derive(Deserialize)]
struct GhTrafficViews {
    count: u64,
    uniques: u64,
    views: Vec<GhTrafficDay>,
}

#[derive(Deserialize)]
struct GhTrafficClones {
    count: u64,
}

#[derive(Deserialize)]
struct GhReferrer {
    referrer: String,
    count: u64,
    uniques: u64,
}

pub(crate) fn resolve_gh_cli_token() -> String {
    let mut cmd = Command::new("gh");
    cmd.args(["auth", "token"]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    if let Ok(out) = cmd.output() {
        if out.status.success() {
            let token = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !token.is_empty() {
                return token;
            }
        }
    }
    String::new()
}

pub fn resolve_github_token(cfg: &AppConfig) -> String {
    let explicit = cfg.github_token.trim();
    if !explicit.is_empty() {
        return explicit.to_string();
    }
    for key in ["GITHUB_TOKEN", "GH_TOKEN"] {
        if let Ok(val) = std::env::var(key) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    resolve_gh_cli_token()
}

pub(crate) fn gh_get_json<T: serde::de::DeserializeOwned>(url: &str, token: &str) -> Result<T, String> {
    let mut req = ureq::get(url)
        .timeout(Duration::from_secs(12))
        .set("User-Agent", "PulseHUD/1.0")
        .set("Accept", "application/vnd.github+json");
    if !token.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", token.trim()));
    }
    let resp = req.call().map_err(|e| match e {
        ureq::Error::Status(code, resp) => {
            if code == 403 && resp.header("x-ratelimit-remaining") == Some("0") {
                "GitHub API rate limit exceeded (HTTP 403). Add a GitHub Token (PAT) in Settings for 5,000 req/h.".to_string()
            } else if code == 401 {
                "GitHub Token rejected (HTTP 401). Check or regenerate PAT in Settings.".to_string()
            } else {
                format!("{url}: status code {code}")
            }
        }
        other => format!("{url}: {other}"),
    })?;
    resp.into_json::<T>().map_err(|e| e.to_string())
}

pub fn fetch_github_snapshot(
    cfg: &AppConfig,
) -> (
    Vec<RepoSummary>,
    HashMap<String, Vec<(String, u64, u64)>>,
    SourceStatus,
) {
    let user = cfg.github_username.trim();
    if user.is_empty() {
        return (
            Vec::new(),
            HashMap::new(),
            SourceStatus {
                state: "unconfigured".into(),
                last_sync_at: None,
                message: "GitHub username not set".into(),
            },
        );
    }

    let filter_set: HashSet<String> = cfg
        .github_repos_filter
        .split(',')
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let effective_token = resolve_github_token(cfg);
    let repos_url = format!("https://api.github.com/users/{user}/repos?per_page=100&sort=updated");
    let raw_repos: Vec<GhRepo> = match gh_get_json(&repos_url, &effective_token) {
        Ok(list) => list,
        Err(e) => {
            return (
                Vec::new(),
                HashMap::new(),
                SourceStatus {
                    state: "error".into(),
                    last_sync_at: Some(Utc::now().to_rfc3339()),
                    message: e,
                },
            )
        }
    };

    let mut out_repos = Vec::new();
    let mut daily_views_map: HashMap<String, Vec<(String, u64, u64)>> = HashMap::new();

    for r in raw_repos.into_iter().filter(|r| !r.fork) {
        if !filter_set.is_empty() && !filter_set.contains(&r.name.to_lowercase()) {
            continue;
        }

        let rel_url = format!(
            "https://api.github.com/repos/{}/releases?per_page=20",
            r.full_name
        );
        let raw_releases: Vec<GhRelease> =
            gh_get_json(&rel_url, &effective_token).unwrap_or_default();

        let mut total_downloads = 0u64;
        let mut releases = Vec::new();
        for rel in raw_releases.into_iter().filter(|x| !x.draft) {
            let mut rel_dl = 0u64;
            let assets: Vec<RepoAsset> = rel
                .assets
                .into_iter()
                .map(|a| {
                    rel_dl += a.download_count;
                    RepoAsset {
                        name: a.name,
                        size_bytes: a.size,
                        downloads: a.download_count,
                        updated_at: a.updated_at,
                    }
                })
                .collect();
            total_downloads += rel_dl;
            releases.push(RepoRelease {
                tag: rel.tag_name,
                name: rel.name.unwrap_or_default(),
                published_at: rel.published_at.unwrap_or_default(),
                total_downloads: rel_dl,
                assets,
            });
        }

        let latest_tag = releases
            .first()
            .map(|x| x.tag.clone())
            .unwrap_or_default();
        let latest_published_at = releases
            .first()
            .map(|x| x.published_at.clone())
            .unwrap_or_default();

        let mut views_total = 0u64;
        let mut views_uniques = 0u64;
        let mut clones_total = 0u64;
        let mut referrers = Vec::new();

        // Traffic API requires PAT with repo/public_repo scope
        if !effective_token.is_empty() {
            let tv_url = format!("https://api.github.com/repos/{}/traffic/views", r.full_name);
            if let Ok(tv) = gh_get_json::<GhTrafficViews>(&tv_url, &effective_token) {
                views_total = tv.count;
                views_uniques = tv.uniques;
                let days: Vec<(String, u64, u64)> = tv
                    .views
                    .into_iter()
                    .map(|d| {
                        (
                            d.timestamp.get(0..10).unwrap_or("").to_string(),
                            d.count,
                            d.uniques,
                        )
                    })
                    .filter(|(ds, _, _)| ds.len() == 10)
                    .collect();
                daily_views_map.insert(r.name.clone(), days);
            }

            let cl_url = format!("https://api.github.com/repos/{}/traffic/clones", r.full_name);
            if let Ok(cl) = gh_get_json::<GhTrafficClones>(&cl_url, &effective_token) {
                clones_total = cl.count;
            }

            let rf_url = format!(
                "https://api.github.com/repos/{}/traffic/popular/referrers",
                r.full_name
            );
            if let Ok(rfs) = gh_get_json::<Vec<GhReferrer>>(&rf_url, &effective_token) {
                referrers = rfs
                    .into_iter()
                    .map(|x| RepoReferrer {
                        referrer: x.referrer,
                        count: x.count,
                        uniques: x.uniques,
                    })
                    .collect();
            }
        }

        out_repos.push(RepoSummary {
            name: r.name,
            full_name: r.full_name,
            stars: r.stargazers_count,
            forks: r.forks_count,
            open_issues: r.open_issues_count,
            total_downloads,
            views_total,
            views_uniques,
            clones_total,
            latest_tag,
            latest_published_at,
            releases,
            referrers,
        });
    }

    out_repos.sort_by(|a, b| b.total_downloads.cmp(&a.total_downloads));
    let count = out_repos.len();
    (
        out_repos,
        daily_views_map,
        SourceStatus {
            state: "ok".into(),
            last_sync_at: Some(Utc::now().to_rfc3339()),
            message: format!("Synced {count} repositories"),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_github_token_prefers_explicit_config_token() {
        let mut cfg = AppConfig::default();
        cfg.github_token = "  ghp_explicit_test_token  ".into();
        assert_eq!(resolve_github_token(&cfg), "ghp_explicit_test_token");
    }
}
