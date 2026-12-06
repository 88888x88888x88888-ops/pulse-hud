use crate::config::AppConfig;
use crate::store::{RepoAsset, RepoReferrer, RepoRelease, RepoSummary, SourceStatus};
use chrono::Utc;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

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

fn gh_get_json<T: serde::de::DeserializeOwned>(url: &str, token: &str) -> Result<T, String> {
    let mut req = ureq::get(url)
        .timeout(Duration::from_secs(12))
        .set("User-Agent", "PulseHUD/1.0")
        .set("Accept", "application/vnd.github+json");
    if !token.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", token.trim()));
    }
    let resp = req.call().map_err(|e| format!("{url}: {e}"))?;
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

    let repos_url = format!("https://api.github.com/users/{user}/repos?per_page=100&sort=updated");
    let raw_repos: Vec<GhRepo> = match gh_get_json(&repos_url, &cfg.github_token) {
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
            gh_get_json(&rel_url, &cfg.github_token).unwrap_or_default();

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
        if !cfg.github_token.trim().is_empty() {
            let tv_url = format!("https://api.github.com/repos/{}/traffic/views", r.full_name);
            if let Ok(tv) = gh_get_json::<GhTrafficViews>(&tv_url, &cfg.github_token) {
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
            if let Ok(cl) = gh_get_json::<GhTrafficClones>(&cl_url, &cfg.github_token) {
                clones_total = cl.count;
            }

            let rf_url = format!(
                "https://api.github.com/repos/{}/traffic/popular/referrers",
                r.full_name
            );
            if let Ok(rfs) = gh_get_json::<Vec<GhReferrer>>(&rf_url, &cfg.github_token) {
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
