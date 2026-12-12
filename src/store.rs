use crate::config::AppConfig;
use crate::updater::UpdateCheckResult;
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RepoAsset {
    pub name: String,
    pub size_bytes: u64,
    pub downloads: u64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RepoRelease {
    pub tag: String,
    pub name: String,
    pub published_at: String,
    pub total_downloads: u64,
    pub assets: Vec<RepoAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RepoReferrer {
    pub referrer: String,
    pub count: u64,
    pub uniques: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RepoSummary {
    pub name: String,
    pub full_name: String,
    pub stars: u64,
    pub forks: u64,
    pub open_issues: u64,
    pub total_downloads: u64,
    pub views_total: u64,
    pub views_uniques: u64,
    pub clones_total: u64,
    pub latest_tag: String,
    pub latest_published_at: String,
    pub releases: Vec<RepoRelease>,
    pub referrers: Vec<RepoReferrer>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RepoDailyBucket {
    pub downloads_total: u64,
    pub downloads_delta: u64,
    pub views: u64,
    pub uniques: u64,
    pub stars: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ThreadsPostRecord {
    pub id: String,
    pub permalink: String,
    pub text: String,
    pub published_at: String,
    pub views: u64,
    pub likes: u64,
    pub replies: u64,
    pub reposts: u64,
    pub quotes: u64,
    pub shares: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ThreadsDailyBucket {
    pub views: u64,
    pub posts: u64,
    pub followers: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DonationRecord {
    pub operation_id: String,
    pub amount: f64,
    pub currency: String,
    pub datetime: String,
    pub title: String,
    pub message: String,
    pub label: String,
    #[serde(default)]
    pub is_new: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundraiseProgress {
    pub url: String,
    pub collected: Option<f64>,
    pub goal: Option<f64>,
    pub currency: String,
    pub supporters: Option<u64>,
    pub status: String,
    pub checked_at: String,
    pub error: Option<String>,
}

impl Default for FundraiseProgress {
    fn default() -> Self {
        Self {
            url: String::new(),
            collected: None,
            goal: None,
            currency: "RUB".to_string(),
            supporters: None,
            status: "not_configured".to_string(),
            checked_at: String::new(),
            error: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceStatus {
    pub state: String,
    pub last_sync_at: Option<String>,
    pub message: String,
}

impl Default for SourceStatus {
    fn default() -> Self {
        Self {
            state: "unconfigured".to_string(),
            last_sync_at: None,
            message: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VotbyIdeaRecord {
    pub id: String,
    pub url: String,
    pub title: String,
    pub category: String,
    pub platform: String,
    pub stage: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub last_comment_at: String,
    pub views: u64,
    pub likes: u64,
    pub bookmarks: u64,
    pub comments: u64,
    pub votes_total: u64,
    pub ready_to_pay: u64,
    pub ready_to_use: u64,
    pub ready_to_participate: u64,
    pub ready_to_invest: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VotbySummary {
    pub user_id: String,
    pub user_name: String,
    pub followers_count: u64,
    pub total_user_ideas: u64,
    pub published_count: u64,
    pub total_views: u64,
    pub total_likes: u64,
    pub total_bookmarks: u64,
    pub total_comments: u64,
    pub total_votes: u64,
    pub ready_to_pay: u64,
    pub ready_to_use: u64,
    pub ready_to_participate: u64,
    pub ready_to_invest: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutoposterWorkflowRun {
    pub id: u64,
    pub status: String,
    pub conclusion: String,
    pub event: String,
    pub created_at: String,
    pub updated_at: String,
    pub html_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutoposterPostItem {
    pub id: String,
    pub filename: String,
    pub publish_at: String,
    pub approved: bool,
    pub language: String,
    pub networks: Vec<String>,
    pub preview: String,
    pub media_count: usize,
    pub has_comment: bool,
    pub state: String,
    pub published_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutoposterSummary {
    pub source_mode: String,
    pub post_send: bool,
    pub actions_auto_refresh: bool,
    pub content_languages: Vec<String>,
    pub repo: String,
    pub local_dir: String,
    pub queued_count: usize,
    pub draft_count: usize,
    pub overdue_count: usize,
    pub published_count: usize,
    pub last_run: Option<AutoposterWorkflowRun>,
    pub upcoming: Vec<AutoposterPostItem>,
    pub recent_published: Vec<AutoposterPostItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SourcesMap {
    pub github: SourceStatus,
    pub threads: SourceStatus,
    pub yoomoney: SourceStatus,
    #[serde(default)]
    pub votby: SourceStatus,
    #[serde(default)]
    pub autoposter: SourceStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SnapshotHistory {
    pub revision: u64,
    pub repos: Vec<RepoSummary>,
    pub repo_daily: BTreeMap<String, BTreeMap<String, RepoDailyBucket>>, // repo_name -> date -> bucket
    pub threads_handle: String,
    pub threads_followers: u64,
    pub threads_posts: HashMap<String, ThreadsPostRecord>,
    pub threads_daily: BTreeMap<String, ThreadsDailyBucket>,
    pub donations: HashMap<String, DonationRecord>,
    pub fundraise: FundraiseProgress,
    pub sources: SourcesMap,
    #[serde(default)]
    pub votby_ideas: Vec<VotbyIdeaRecord>,
    #[serde(default)]
    pub votby_summary: VotbySummary,
    #[serde(default)]
    pub autoposter: AutoposterSummary,
    #[serde(default)]
    pub available_update: Option<UpdateCheckResult>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KpiMetricDto {
    pub value: f64,
    pub delta_pct: Option<f64>,
    pub secondary: String,
    pub sparkline: Vec<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KpiSetDto {
    pub downloads: KpiMetricDto,
    pub github_views: KpiMetricDto,
    pub stars: KpiMetricDto,
    pub threads_views: KpiMetricDto,
    pub threads_eng: KpiMetricDto,
    pub yoomoney: KpiMetricDto,
}

#[derive(Debug, Clone, Serialize)]
pub struct DailyPointDto {
    pub date: String,
    pub github_downloads: u64,
    pub github_views: u64,
    pub github_uniques: u64,
    pub threads_views: u64,
    pub threads_posts: u64,
    pub yoomoney_amount: f64,
    pub yoomoney_count: u64,
    pub release_events: Vec<String>,
    pub thread_events: Vec<String>,
    pub repo_downloads: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThreadsPostDto {
    pub id: String,
    pub permalink: String,
    pub text: String,
    pub published_at: String,
    pub views: u64,
    pub likes: u64,
    pub replies: u64,
    pub reposts: u64,
    pub quotes: u64,
    pub shares: u64,
    pub eng_rate: f64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BestHourDto {
    pub hour: u32,
    pub label: String,
    pub median_views: u64,
    pub post_count: usize,
    pub confidence: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThreadsProfileDto {
    pub handle: String,
    pub followers: u64,
    pub total_posts: usize,
    pub connection_mode: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardDto {
    pub revision: u64,
    pub app_version: String,
    pub demo_mode: bool,
    pub period: String,
    pub selected_repo: String,
    pub generated_at: String,
    pub repos_list: Vec<String>,
    pub kpis: KpiSetDto,
    pub series: Vec<DailyPointDto>,
    pub median_downloads_or_views: u64,
    pub threads_median_views: u64,
    pub repos: Vec<RepoSummary>,
    pub top_referrers: Vec<RepoReferrer>,
    pub threads_profile: ThreadsProfileDto,
    pub threads_posts: Vec<ThreadsPostDto>,
    pub best_hours: Vec<BestHourDto>,
    pub donations: Vec<DonationRecord>,
    pub fundraise: FundraiseProgress,
    pub votby_ideas: Vec<VotbyIdeaRecord>,
    pub votby_summary: VotbySummary,
    pub autoposter: AutoposterSummary,
    pub sources: SourcesMap,
    pub available_update: Option<UpdateCheckResult>,
}

pub fn load_history(path: &Path) -> SnapshotHistory {
    let Ok(raw) = fs::read_to_string(path) else {
        return SnapshotHistory {
            revision: 1,
            ..Default::default()
        };
    };
    let clean = raw.trim_start_matches('\u{FEFF}');
    serde_json::from_str(clean).unwrap_or_else(|_| SnapshotHistory {
        revision: 1,
        ..Default::default()
    })
}

pub fn save_history(path: &Path, history: &SnapshotHistory) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(history).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn merge_github_snapshot(
    hist: &mut SnapshotHistory,
    repos: Vec<RepoSummary>,
    daily_views_by_repo: HashMap<String, Vec<(String, u64, u64)>>,
    sync_status: SourceStatus,
) {
    let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

    for repo in &repos {
        let map = hist.repo_daily.entry(repo.name.clone()).or_default();
        let prev_max_total = map
            .iter()
            .filter(|(d, _)| *d != &today)
            .map(|(_, b)| b.downloads_total)
            .max()
            .unwrap_or(repo.total_downloads);

        let entry = map.entry(today.clone()).or_default();
        entry.downloads_total = repo.total_downloads;
        entry.downloads_delta = repo.total_downloads.saturating_sub(prev_max_total);
        entry.stars = repo.stars;

        if let Some(views) = daily_views_by_repo.get(&repo.name) {
            for (date_str, count, uniques) in views {
                let d_entry = map.entry(date_str.clone()).or_default();
                d_entry.views = d_entry.views.max(*count);
                d_entry.uniques = d_entry.uniques.max(*uniques);
            }
        }
    }

    if sync_status.state != "error" {
        hist.repos = repos;
    }
    hist.sources.github = sync_status;
    hist.revision = hist.revision.saturating_add(1);
}

pub fn merge_threads_snapshot(
    hist: &mut SnapshotHistory,
    handle: Option<String>,
    followers: Option<u64>,
    posts: Vec<ThreadsPostRecord>,
    status: SourceStatus,
) {
    if let Some(h) = handle {
        if !h.trim().is_empty() {
            hist.threads_handle = h;
        }
    }
    if let Some(f) = followers {
        if f > 0 {
            hist.threads_followers = f;
        }
    }

    for post in posts {
        let id = post.id.clone();
        let existing = hist.threads_posts.entry(id).or_default();
        if existing.id.is_empty() {
            *existing = post;
        } else {
            existing.views = existing.views.max(post.views);
            existing.likes = existing.likes.max(post.likes);
            existing.replies = existing.replies.max(post.replies);
            existing.reposts = existing.reposts.max(post.reposts);
            existing.quotes = existing.quotes.max(post.quotes);
            existing.shares = existing.shares.max(post.shares);
            if !post.text.is_empty() {
                existing.text = post.text;
            }
            if !post.permalink.is_empty() {
                existing.permalink = post.permalink;
            }
        }
    }

    // Rebuild per-day Threads totals from accumulated post snapshots
    let mut by_day: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for p in hist.threads_posts.values() {
        let day = p.published_at.get(0..10).unwrap_or("").to_string();
        if day.len() == 10 {
            let entry = by_day.entry(day).or_insert((0, 0));
            entry.0 += p.views;
            entry.1 += 1;
        }
    }
    for (day, (views, posts_count)) in by_day {
        let b = hist.threads_daily.entry(day).or_default();
        b.views = b.views.max(views);
        b.posts = b.posts.max(posts_count);
        b.followers = hist.threads_followers;
    }

    hist.sources.threads = status;
    hist.revision = hist.revision.saturating_add(1);
}

pub fn merge_yoomoney_snapshot(
    hist: &mut SnapshotHistory,
    incoming: Vec<DonationRecord>,
    fundraise: Option<FundraiseProgress>,
    status: SourceStatus,
) -> Vec<DonationRecord> {
    let mut newly_arrived = Vec::new();
    let had_existing = !hist.donations.is_empty();

    for mut rec in incoming {
        if !hist.donations.contains_key(&rec.operation_id) {
            if had_existing {
                rec.is_new = true;
                newly_arrived.push(rec.clone());
            }
            hist.donations.insert(rec.operation_id.clone(), rec);
        }
    }

    if let Some(fr) = fundraise {
        hist.fundraise = fr;
    }
    hist.sources.yoomoney = status;
    hist.revision = hist.revision.saturating_add(1);
    newly_arrived
}

pub fn merge_votby_snapshot(
    hist: &mut SnapshotHistory,
    ideas: Vec<VotbyIdeaRecord>,
    summary: VotbySummary,
    status: SourceStatus,
) {
    // Preserve cached votby metrics if transient network/API errors occur
    if status.state != "error" {
        hist.votby_ideas = ideas;
        hist.votby_summary = summary;
    }
    hist.sources.votby = status;
    hist.revision = hist.revision.saturating_add(1);
}

pub fn merge_autoposter_snapshot(
    hist: &mut SnapshotHistory,
    summary: AutoposterSummary,
    status: SourceStatus,
) {
    if status.state != "error" {
        hist.autoposter = summary;
    }
    hist.sources.autoposter = status;
    hist.revision = hist.revision.saturating_add(1);
}

fn median_u64(vals: &[u64]) -> u64 {
    if vals.is_empty() {
        return 0;
    }
    let mut s = vals.to_vec();
    s.sort_unstable();
    s[s.len() / 2]
}

fn delta_pct(cur: f64, prev: f64) -> Option<f64> {
    if prev <= 0.0 {
        return None;
    }
    Some((((cur - prev) / prev) * 1000.0).round() / 10.0)
}

fn ru_plural(n: usize, one: &str, few: &str, many: &str) -> String {
    let mod100 = n % 100;
    let mod10 = n % 10;
    let word = if mod100 >= 11 && mod100 <= 14 {
        many
    } else if mod10 == 1 {
        one
    } else if (2..=4).contains(&mod10) {
        few
    } else {
        many
    };
    format!("{n} {word}")
}

fn period_days(period: &str) -> Option<i64> {
    match period {
        "7d" => Some(7),
        "30d" => Some(30),
        "90d" => Some(90),
        "1y" => Some(365),
        _ => None,
    }
}

pub fn build_dashboard(
    hist: &SnapshotHistory,
    cfg: &AppConfig,
    period: &str,
    selected_repo: &str,
) -> DashboardDto {
    if cfg.demo_mode {
        return build_demo_dashboard(cfg, period, selected_repo);
    }

    let today = Utc::now().date_naive();
    let days_window = period_days(period).unwrap_or(30);
    let start_date = today - Duration::days(days_window - 1);
    let prev_start = start_date - Duration::days(days_window);

    let explicit_filter: Vec<String> = cfg
        .github_repos_filter
        .split(',')
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    let allow_catalog = selected_repo.eq_ignore_ascii_case("apps-catalog")
        || explicit_filter.iter().any(|f| f == "apps-catalog");

    let mut non_catalog_repos: Vec<RepoSummary> = hist
        .repos
        .iter()
        .filter(|r| allow_catalog || !r.name.eq_ignore_ascii_case("apps-catalog"))
        .cloned()
        .collect();

    if explicit_filter.is_empty() {
        let has_release_repos = non_catalog_repos
            .iter()
            .any(|r| !r.releases.is_empty() || r.total_downloads > 0);
        if has_release_repos {
            non_catalog_repos.retain(|r| {
                !r.releases.is_empty() || r.total_downloads > 0 || r.name == selected_repo
            });
        }
    }

    non_catalog_repos.sort_by(|a, b| {
        b.total_downloads
            .cmp(&a.total_downloads)
            .then_with(|| b.releases.len().cmp(&a.releases.len()))
            .then_with(|| a.name.cmp(&b.name))
    });
    let app_repos = non_catalog_repos;

    let filtered_repos: Vec<RepoSummary> = if selected_repo == "all" {
        app_repos.clone()
    } else {
        app_repos
            .iter()
            .filter(|r| r.name == selected_repo)
            .cloned()
            .collect()
    };

    let mut release_events_map: HashMap<String, Vec<String>> = HashMap::new();
    let mut release_dl_fallback: HashMap<(String, String), u64> = HashMap::new();
    for r in &filtered_repos {
        let tracked_days_with_dl = hist
            .repo_daily
            .get(&r.name)
            .map(|m| m.values().filter(|b| b.downloads_delta > 0).count())
            .unwrap_or(0);
        let use_fallback = tracked_days_with_dl < 2;

        for rel in &r.releases {
            if let Some(d) = rel.published_at.get(0..10) {
                release_events_map
                    .entry(d.to_string())
                    .or_default()
                    .push(format!("{} {} ({})", r.name, rel.tag, rel.total_downloads));
                if use_fallback {
                    *release_dl_fallback
                        .entry((r.name.clone(), d.to_string()))
                        .or_insert(0) += rel.total_downloads;
                }
            }
        }
    }

    let mut thread_events_map: HashMap<String, Vec<String>> = HashMap::new();
    for p in hist.threads_posts.values() {
        if let Some(d) = p.published_at.get(0..10) {
            thread_events_map
                .entry(d.to_string())
                .or_default()
                .push(p.id.clone());
        }
    }

    let mut series = Vec::new();
    let mut cur_views_sum = 0u64;
    let mut prev_views_sum = 0u64;
    let mut cur_threads_views = 0u64;
    let mut prev_threads_views = 0u64;
    let mut cur_dl_delta = 0u64;
    let mut prev_dl_delta = 0u64;

    // Collect donations grouped by date
    let mut don_by_date: HashMap<String, (f64, u64)> = HashMap::new();
    for d in hist.donations.values() {
        if let Some(day) = d.datetime.get(0..10) {
            let e = don_by_date.entry(day.to_string()).or_insert((0.0, 0));
            e.0 += d.amount;
            e.1 += 1;
        }
    }

    for offset in 0..days_window {
        let d = start_date + Duration::days(offset);
        let ds = d.format("%Y-%m-%d").to_string();

        let mut repo_downloads: BTreeMap<String, u64> = BTreeMap::new();
        let mut vw = 0u64;
        let mut unq = 0u64;
        for r in &filtered_repos {
            let mut repo_dl = 0u64;
            if let Some(b) = hist.repo_daily.get(&r.name).and_then(|m| m.get(&ds)) {
                repo_dl = b.downloads_delta;
                vw += b.views;
                unq += b.uniques;
            }
            let fb = release_dl_fallback
                .get(&(r.name.clone(), ds.clone()))
                .copied()
                .unwrap_or(0);
            let repo_eff = repo_dl.max(fb);
            if repo_eff > 0 {
                repo_downloads.insert(r.name.clone(), repo_eff);
            }
        }
        let effective_dl: u64 = repo_downloads.values().sum();
        let tb = hist.threads_daily.get(&ds);
        let tv = tb.map(|x| x.views).unwrap_or(0);
        let tp = tb.map(|x| x.posts).unwrap_or(0);
        let (ym_amt, ym_cnt) = don_by_date.get(&ds).copied().unwrap_or((0.0, 0));

        cur_views_sum += vw;
        cur_threads_views += tv;
        cur_dl_delta += effective_dl;

        series.push(DailyPointDto {
            date: ds.clone(),
            github_downloads: effective_dl,
            github_views: vw,
            github_uniques: unq,
            threads_views: tv,
            threads_posts: tp,
            yoomoney_amount: ym_amt,
            yoomoney_count: ym_cnt,
            release_events: release_events_map.remove(&ds).unwrap_or_default(),
            thread_events: thread_events_map.remove(&ds).unwrap_or_default(),
            repo_downloads,
        });
    }

    // Compute previous period aggregates for honest period-over-period delta
    for offset in 0..days_window {
        let d = prev_start + Duration::days(offset);
        let ds = d.format("%Y-%m-%d").to_string();
        for (repo_name, buckets) in &hist.repo_daily {
            if selected_repo != "all" && repo_name != selected_repo {
                continue;
            }
            if let Some(b) = buckets.get(&ds) {
                prev_dl_delta += b.downloads_delta;
                prev_views_sum += b.views;
            }
        }
        if let Some(tb) = hist.threads_daily.get(&ds) {
            prev_threads_views += tb.views;
        }
    }

    let total_downloads: u64 = filtered_repos.iter().map(|r| r.total_downloads).sum();
    let total_stars: u64 = filtered_repos.iter().map(|r| r.stars).sum();
    let total_views_14d: u64 = if cur_views_sum > 0 {
        cur_views_sum
    } else {
        filtered_repos.iter().map(|r| r.views_total).sum()
    };

    // Referrers aggregation
    let mut ref_map: HashMap<String, (u64, u64)> = HashMap::new();
    for r in &filtered_repos {
        for rf in &r.referrers {
            let e = ref_map.entry(rf.referrer.clone()).or_insert((0, 0));
            e.0 += rf.count;
            e.1 += rf.uniques;
        }
    }
    let mut top_referrers: Vec<RepoReferrer> = ref_map
        .into_iter()
        .map(|(referrer, (count, uniques))| RepoReferrer {
            referrer,
            count,
            uniques,
        })
        .collect();
    top_referrers.sort_by(|a, b| b.count.cmp(&a.count));

    // Threads posts filtering & median viral classification
    let start_str = start_date.format("%Y-%m-%d").to_string();
    let all_threads_views: Vec<u64> = hist.threads_posts.values().map(|p| p.views).collect();
    let threads_median = median_u64(&all_threads_views);

    let mut threads_posts: Vec<ThreadsPostDto> = hist
        .threads_posts
        .values()
        .filter(|p| {
            period == "all"
                || p.published_at.get(0..10).unwrap_or("") >= start_str.as_str()
        })
        .map(|p| {
            let inter = (p.likes + p.replies + p.reposts + p.quotes + p.shares) as f64;
            let eng = if p.views > 0 {
                (inter / p.views as f64) * 100.0
            } else {
                0.0
            };
            let status = if threads_median == 0 {
                "normal"
            } else if p.views >= threads_median * 2 {
                "viral"
            } else if p.views * 10 < threads_median * 7 {
                "below"
            } else {
                "normal"
            };
            ThreadsPostDto {
                id: p.id.clone(),
                permalink: p.permalink.clone(),
                text: p.text.clone(),
                published_at: p.published_at.clone(),
                views: p.views,
                likes: p.likes,
                replies: p.replies,
                reposts: p.reposts,
                quotes: p.quotes,
                shares: p.shares,
                eng_rate: (eng * 100.0).round() / 100.0,
                status: status.to_string(),
            }
        })
        .collect();
    threads_posts.sort_by(|a, b| b.published_at.cmp(&a.published_at));

    let threads_views_sum: u64 = if cur_threads_views > 0 {
        cur_threads_views
    } else {
        threads_posts.iter().map(|p| p.views).sum()
    };
    let avg_eng = if threads_posts.is_empty() {
        0.0
    } else {
        threads_posts.iter().map(|p| p.eng_rate).sum::<f64>() / threads_posts.len() as f64
    };

    // Best posting hours
    let mut hour_buckets: HashMap<u32, Vec<u64>> = HashMap::new();
    for p in &threads_posts {
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&p.published_at) {
            hour_buckets
                .entry(dt.format("%H").to_string().parse().unwrap_or(12))
                .or_default()
                .push(p.views);
        }
    }
    let mut best_hours: Vec<BestHourDto> = hour_buckets
        .into_iter()
        .map(|(h, vals)| {
            let count = vals.len();
            BestHourDto {
                hour: h,
                label: format!("{h:02}:00"),
                median_views: median_u64(&vals),
                post_count: count,
                confidence: if count >= 5 {
                    "high"
                } else if count >= 2 {
                    "medium"
                } else {
                    "low"
                }
                .to_string(),
            }
        })
        .collect();
    best_hours.sort_by(|a, b| b.median_views.cmp(&a.median_views));
    best_hours.truncate(3);

    // Donations sorted newest first
    let mut donations: Vec<DonationRecord> = hist
        .donations
        .values()
        .filter(|d| {
            period == "all" || d.datetime.get(0..10).unwrap_or("") >= start_str.as_str()
        })
        .cloned()
        .collect();
    donations.sort_by(|a, b| b.datetime.cmp(&a.datetime));

    let ym_sum: f64 = donations.iter().map(|d| d.amount).sum();
    let ym_display_sum = if ym_sum > 0.0 {
        ym_sum
    } else {
        hist.fundraise.collected.unwrap_or(0.0)
    };

    let is_ru = cfg.lang == "ru";
    let releases_count: usize = filtered_repos.iter().map(|r| r.releases.len()).sum();
    let clones_count = filtered_repos.iter().map(|r| r.clones_total).sum::<u64>() as usize;
    let forks_count = filtered_repos.iter().map(|r| r.forks).sum::<u64>() as usize;
    let posts_count = threads_posts.len();
    let tips_count = donations.len();

    let kpis = KpiSetDto {
        downloads: KpiMetricDto {
            value: total_downloads as f64,
            delta_pct: delta_pct(cur_dl_delta as f64, prev_dl_delta as f64),
            secondary: if is_ru {
                ru_plural(releases_count, "релиз", "релиза", "релизов")
            } else {
                format!("{releases_count} releases")
            },
            sparkline: series.iter().map(|p| p.github_downloads as f64).collect(),
        },
        github_views: KpiMetricDto {
            value: total_views_14d as f64,
            delta_pct: delta_pct(cur_views_sum as f64, prev_views_sum as f64),
            secondary: if is_ru {
                ru_plural(clones_count, "клон", "клона", "клонов")
            } else {
                format!("{clones_count} clones")
            },
            sparkline: series.iter().map(|p| p.github_views as f64).collect(),
        },
        stars: KpiMetricDto {
            value: total_stars as f64,
            delta_pct: None,
            secondary: if is_ru {
                ru_plural(forks_count, "форк", "форка", "форков")
            } else {
                format!("{forks_count} forks")
            },
            sparkline: vec![total_stars as f64, total_stars as f64],
        },
        threads_views: KpiMetricDto {
            value: threads_views_sum as f64,
            delta_pct: delta_pct(threads_views_sum as f64, prev_threads_views as f64),
            secondary: if is_ru {
                format!("медиана {threads_median}")
            } else {
                format!("median {threads_median}")
            },
            sparkline: series.iter().map(|p| p.threads_views as f64).collect(),
        },
        threads_eng: KpiMetricDto {
            value: (avg_eng * 100.0).round() / 100.0,
            delta_pct: None,
            secondary: if is_ru {
                ru_plural(posts_count, "пост", "поста", "постов")
            } else {
                format!("{posts_count} posts")
            },
            sparkline: series.iter().map(|p| p.threads_posts as f64).collect(),
        },
        yoomoney: KpiMetricDto {
            value: ym_display_sum,
            delta_pct: None,
            secondary: if is_ru {
                ru_plural(tips_count, "поступление", "поступления", "поступлений")
            } else {
                format!("{tips_count} tips")
            },
            sparkline: series.iter().map(|p| p.yoomoney_amount).collect(),
        },
    };

    let mut repos_list: Vec<String> = Vec::with_capacity(app_repos.len());
    for r in &app_repos {
        if !repos_list.contains(&r.name) {
            repos_list.push(r.name.clone());
        }
    }

    DashboardDto {
        revision: hist.revision,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        demo_mode: false,
        period: period.to_string(),
        selected_repo: selected_repo.to_string(),
        generated_at: Utc::now().to_rfc3339(),
        repos_list,
        kpis,
        series,
        median_downloads_or_views: median_u64(
            &app_repos
                .iter()
                .map(|r| r.total_downloads)
                .collect::<Vec<_>>(),
        ),
        threads_median_views: threads_median,
        repos: filtered_repos,
        top_referrers,
        threads_profile: ThreadsProfileDto {
            handle: hist.threads_handle.clone(),
            followers: hist.threads_followers,
            total_posts: hist.threads_posts.len(),
            connection_mode: cfg.threads_mode.clone(),
        },
        threads_posts,
        best_hours,
        donations,
        fundraise: hist.fundraise.clone(),
        votby_ideas: hist.votby_ideas.clone(),
        votby_summary: hist.votby_summary.clone(),
        autoposter: hist.autoposter.clone(),
        sources: hist.sources.clone(),
        available_update: hist.available_update.clone(),
    }
}

fn build_demo_dashboard(cfg: &AppConfig, period: &str, selected_repo: &str) -> DashboardDto {
    let days = period_days(period).unwrap_or(30).min(90) as usize;
    let today = Utc::now().date_naive();
    let is_ru = cfg.lang == "ru";

    let mut series = Vec::with_capacity(days);
    for i in 0..days {
        let d = today - Duration::days((days - 1 - i) as i64);
        let ds = d.format("%Y-%m-%d").to_string();
        let wave = ((i as f64 * 0.45).sin() * 0.4 + 1.0).max(0.3);
        let spike = if i + 4 == days { 2.4 } else if i + 11 == days { 1.8 } else { 1.0 };
        let base_dl = (14.0 * wave * spike).round() as u64;
        let mut repo_downloads = BTreeMap::new();
        if selected_repo == "all" {
            let dl_dimmer = ((base_dl as f64) * 0.46).round() as u64;
            let dl_pin = ((base_dl as f64) * 0.33).round() as u64;
            let dl_dlna = base_dl.saturating_sub(dl_dimmer + dl_pin);
            if dl_dimmer > 0 { repo_downloads.insert("multi-monitor-tray-dimmer".to_string(), dl_dimmer); }
            if dl_pin > 0 { repo_downloads.insert("pinshot".to_string(), dl_pin); }
            if dl_dlna > 0 { repo_downloads.insert("dlna-plus-mini-server".to_string(), dl_dlna); }
        } else if base_dl > 0 {
            repo_downloads.insert(selected_repo.to_string(), base_dl);
        }
        let sum_dl: u64 = repo_downloads.values().sum();
        series.push(DailyPointDto {
            date: ds,
            github_downloads: sum_dl,
            github_views: (185.0 * wave * spike).round() as u64,
            github_uniques: (96.0 * wave * spike).round() as u64,
            threads_views: (740.0 * wave * spike).round() as u64,
            threads_posts: if i % 3 == 0 { 1 } else { 0 },
            yoomoney_amount: if i == days - 2 { 1500.0 } else if i == days - 9 { 500.0 } else { 0.0 },
            yoomoney_count: if i == days - 2 || i == days - 9 { 1 } else { 0 },
            release_events: if i + 4 == days { vec!["dlna-plus-mini-server v1.1.0".to_string()] } else { vec![] },
            thread_events: vec![],
            repo_downloads,
        });
    }

    let repos = vec![
        RepoSummary {
            name: "dlna-plus-mini-server".to_string(),
            full_name: "demo/dlna-plus-mini-server".to_string(),
            stars: 48,
            forks: 6,
            open_issues: 1,
            total_downloads: 342,
            views_total: 1840,
            views_uniques: 920,
            clones_total: 84,
            latest_tag: "v1.1.0".to_string(),
            latest_published_at: today.format("%Y-%m-%dT10:00:00Z").to_string(),
            releases: vec![RepoRelease {
                tag: "v1.1.0".to_string(),
                name: "v1.1.0".to_string(),
                published_at: today.format("%Y-%m-%dT10:00:00Z").to_string(),
                total_downloads: 218,
                assets: vec![
                    RepoAsset { name: "dlna-plus-mini-server-v1.1.0-win64.zip".to_string(), size_bytes: 414_293, downloads: 124, updated_at: String::new() },
                    RepoAsset { name: "dlna-plus-mini-server-v1.1.0-win64-full.zip".to_string(), size_bytes: 51_527_770, downloads: 56, updated_at: String::new() },
                    RepoAsset { name: "dlna-plus-nas-mini-server-v1.1.0.zip".to_string(), size_bytes: 468_815, downloads: 38, updated_at: String::new() },
                ],
            }],
            referrers: vec![
                RepoReferrer { referrer: "threads.com".to_string(), count: 612, uniques: 418 },
                RepoReferrer { referrer: "github.com".to_string(), count: 489, uniques: 312 },
            ],
        },
        RepoSummary {
            name: "pinshot".to_string(),
            full_name: "demo/pinshot".to_string(),
            stars: 63,
            forks: 8,
            open_issues: 2,
            total_downloads: 519,
            views_total: 2410,
            views_uniques: 1320,
            clones_total: 112,
            latest_tag: "v1.1.3".to_string(),
            latest_published_at: (today - Duration::days(3)).format("%Y-%m-%dT12:00:00Z").to_string(),
            releases: vec![RepoRelease {
                tag: "v1.1.3".to_string(),
                name: "v1.1.3".to_string(),
                published_at: String::new(),
                total_downloads: 244,
                assets: vec![
                    RepoAsset { name: "pinshot-v1.1.3-win64.zip".to_string(), size_bytes: 540_120, downloads: 189, updated_at: String::new() },
                    RepoAsset { name: "pinshot.exe".to_string(), size_bytes: 1_120_000, downloads: 55, updated_at: String::new() },
                ],
            }],
            referrers: vec![],
        },
        RepoSummary {
            name: "multi-monitor-tray-dimmer".to_string(),
            full_name: "demo/multi-monitor-tray-dimmer".to_string(),
            stars: 81,
            forks: 9,
            open_issues: 0,
            total_downloads: 740,
            views_total: 2950,
            views_uniques: 1640,
            clones_total: 140,
            latest_tag: "v1.2.1".to_string(),
            latest_published_at: (today - Duration::days(7)).format("%Y-%m-%dT12:00:00Z").to_string(),
            releases: vec![RepoRelease {
                tag: "v1.2.1".to_string(),
                name: "v1.2.1".to_string(),
                published_at: String::new(),
                total_downloads: 320,
                assets: vec![
                    RepoAsset { name: "multi-monitor-tray-dimmer-v1.2.1-win64.zip".to_string(), size_bytes: 492_000, downloads: 270, updated_at: String::new() },
                ],
            }],
            referrers: vec![],
        },
    ];

    let visible_repos: Vec<RepoSummary> = if selected_repo == "all" {
        repos.clone()
    } else {
        repos.iter().filter(|r| r.name == selected_repo).cloned().collect()
    };

    DashboardDto {
        revision: 999,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        demo_mode: true,
        period: period.to_string(),
        selected_repo: selected_repo.to_string(),
        generated_at: Utc::now().to_rfc3339(),
        repos_list: repos.iter().map(|r| r.name.clone()).collect(),
        kpis: KpiSetDto {
            downloads: KpiMetricDto {
                value: visible_repos.iter().map(|r| r.total_downloads as f64).sum(),
                delta_pct: Some(24.6),
                secondary: if is_ru { "по всем сборкам".into() } else { "all releases".into() },
                sparkline: series.iter().map(|p| p.github_downloads as f64).collect(),
            },
            github_views: KpiMetricDto {
                value: visible_repos.iter().map(|r| r.views_total as f64).sum(),
                delta_pct: Some(18.2),
                secondary: if is_ru { "336 клонов".into() } else { "336 clones".into() },
                sparkline: series.iter().map(|p| p.github_views as f64).collect(),
            },
            stars: KpiMetricDto {
                value: visible_repos.iter().map(|r| r.stars as f64).sum(),
                delta_pct: Some(12.4),
                secondary: if is_ru { "23 форка".into() } else { "23 forks".into() },
                sparkline: vec![162.0, 170.0, 178.0, 185.0, 192.0],
            },
            threads_views: KpiMetricDto {
                value: series.iter().map(|p| p.threads_views as f64).sum(),
                delta_pct: Some(31.8),
                secondary: if is_ru { "медиана 1 120".into() } else { "median 1,120".into() },
                sparkline: series.iter().map(|p| p.threads_views as f64).collect(),
            },
            threads_eng: KpiMetricDto {
                value: 2.14,
                delta_pct: Some(6.4),
                secondary: if is_ru { "14 публикаций".into() } else { "14 posts".into() },
                sparkline: vec![1.6, 1.8, 1.95, 2.05, 2.14],
            },
            yoomoney: KpiMetricDto {
                value: 4500.0,
                delta_pct: Some(50.0),
                secondary: if is_ru { "4 поступления".into() } else { "4 tips".into() },
                sparkline: series.iter().map(|p| p.yoomoney_amount).collect(),
            },
        },
        series,
        median_downloads_or_views: 420,
        threads_median_views: 1120,
        repos: visible_repos,
        top_referrers: vec![
            RepoReferrer { referrer: "threads.com".to_string(), count: 612, uniques: 418 },
            RepoReferrer { referrer: "github.com".to_string(), count: 489, uniques: 312 },
            RepoReferrer { referrer: "Google".to_string(), count: 215, uniques: 184 },
        ],
        threads_profile: ThreadsProfileDto {
            handle: "demo_dev".to_string(),
            followers: 842,
            total_posts: 14,
            connection_mode: "demo".to_string(),
        },
        threads_posts: vec![
            ThreadsPostDto {
                id: "demo1".to_string(),
                permalink: "https://www.threads.com".to_string(),
                text: if is_ru {
                    "Выпустил DLNA+ mini-server v1.1.0 для Windows и Synology NAS — 1 МБ без зависимостей".into()
                } else {
                    "Shipped DLNA+ mini-server v1.1.0 for Windows & Synology NAS (~1 MB standalone)".into()
                },
                published_at: (today - Duration::days(2)).format("%Y-%m-%dT18:10:00Z").to_string(),
                views: 4820,
                likes: 94,
                replies: 21,
                reposts: 9,
                quotes: 2,
                shares: 18,
                eng_rate: 2.99,
                status: "viral".to_string(),
            },
            ThreadsPostDto {
                id: "demo2".to_string(),
                permalink: "https://www.threads.com".to_string(),
                text: if is_ru {
                    "Как убрать 14-дневное ограничение статистики просмотров на GitHub".into()
                } else {
                    "Keeping GitHub repo traffic snapshots locally beyond the 14-day retention window".into()
                },
                published_at: (today - Duration::days(5)).format("%Y-%m-%dT13:20:00Z").to_string(),
                views: 1390,
                likes: 31,
                replies: 8,
                reposts: 2,
                quotes: 0,
                shares: 4,
                eng_rate: 3.24,
                status: "normal".to_string(),
            },
        ],
        best_hours: vec![
            BestHourDto { hour: 18, label: "18:00".to_string(), median_views: 3100, post_count: 5, confidence: "high".to_string() },
            BestHourDto { hour: 13, label: "13:00".to_string(), median_views: 1450, post_count: 4, confidence: "medium".to_string() },
        ],
        donations: vec![
            DonationRecord {
                operation_id: "demo_op_1".to_string(),
                amount: 1500.0,
                currency: "RUB".to_string(),
                datetime: (today - Duration::days(1)).format("%Y-%m-%dT16:45:00Z").to_string(),
                title: "Перевод ЮMoney".to_string(),
                message: if is_ru { "Спасибо за утилиты для Windows!".into() } else { "Thanks for the Windows utilities!".into() },
                label: "".to_string(),
                is_new: true,
            },
            DonationRecord {
                operation_id: "demo_op_2".to_string(),
                amount: 500.0,
                currency: "RUB".to_string(),
                datetime: (today - Duration::days(8)).format("%Y-%m-%dT11:20:00Z").to_string(),
                title: "Перевод ЮMoney".to_string(),
                message: "На кофе".to_string(),
                label: "".to_string(),
                is_new: false,
            },
        ],
        fundraise: FundraiseProgress {
            url: "https://yoomoney.ru/fundraise/1LP6PQKIMJN.261125".to_string(),
            collected: Some(4500.0),
            goal: Some(10000.0),
            currency: "RUB".to_string(),
            supporters: Some(4),
            status: "ok".to_string(),
            checked_at: Utc::now().to_rfc3339(),
            error: None,
        },
        votby_ideas: vec![
            VotbyIdeaRecord {
                id: "demo-votby-1".to_string(),
                url: "https://votby.ru/ideas/d64ad91e-1f2d-4b0f-bbdb-4262afad168a".to_string(),
                title: "Multi-Monitor Tray Dimmer".to_string(),
                category: if is_ru { "Разработка и IT-инструменты".into() } else { "Dev & IT Tools".into() },
                platform: if is_ru { "Десктопное приложение".into() } else { "Desktop App".into() },
                stage: if is_ru { "Действующий проект".into() } else { "Live Product".into() },
                created_at: (today - Duration::days(9)).format("%Y-%m-%dT10:00:00Z").to_string(),
                updated_at: Utc::now().to_rfc3339(),
                last_comment_at: (today - Duration::hours(3)).format("%Y-%m-%dT10:00:00Z").to_string(),
                views: 77,
                likes: 6,
                bookmarks: 2,
                comments: 14,
                votes_total: 8,
                ready_to_pay: 1,
                ready_to_use: 5,
                ready_to_participate: 2,
                ready_to_invest: 0,
            },
        ],
        votby_summary: VotbySummary {
            user_id: "5db06bb1-119d-43f1-975e-6e6978129ee2".to_string(),
            user_name: "DiM".to_string(),
            followers_count: 3,
            total_user_ideas: 6,
            published_count: 1,
            total_views: 77,
            total_likes: 6,
            total_bookmarks: 2,
            total_comments: 14,
            total_votes: 8,
            ready_to_pay: 1,
            ready_to_use: 5,
            ready_to_participate: 2,
            ready_to_invest: 0,
        },
        autoposter: AutoposterSummary {
            source_mode: "hybrid".to_string(),
            post_send: true,
            actions_auto_refresh: true,
            content_languages: vec!["ru".to_string(), "en".to_string()],
            repo: "demo/threads-autoposter".to_string(),
            local_dir: String::new(),
            queued_count: 2,
            draft_count: 1,
            overdue_count: 0,
            published_count: 2,
            last_run: Some(AutoposterWorkflowRun {
                id: 1001,
                status: "completed".to_string(),
                conclusion: "success".to_string(),
                event: "schedule".to_string(),
                created_at: Utc::now().to_rfc3339(),
                updated_at: Utc::now().to_rfc3339(),
                html_url: "https://github.com".to_string(),
            }),
            upcoming: vec![
                AutoposterPostItem {
                    id: "demo-ap-1".to_string(),
                    filename: "2026-12-08-pinshot-tray-ru.md".to_string(),
                    publish_at: format!("{} 11:00", today.format("%Y-%m-%d")),
                    approved: true,
                    language: "ru".to_string(),
                    networks: vec!["threads".to_string()],
                    preview: if is_ru {
                        "У всех после Win+Shift+S папка со скриншотами превращается в кладбище файлов?".into()
                    } else {
                        "PinShot v1.1.5 — native tray screenshot renamer in Rust.".into()
                    },
                    media_count: 1,
                    has_comment: true,
                    state: "scheduled".to_string(),
                    published_url: None,
                },
                AutoposterPostItem {
                    id: "demo-ap-2".to_string(),
                    filename: "2026-12-08-ai-diary-offline-en.md".to_string(),
                    publish_at: format!("{} 17:00", today.format("%Y-%m-%d")),
                    approved: true,
                    language: "en".to_string(),
                    networks: vec!["threads".to_string()],
                    preview: "I wanted an Android personal diary I could actually talk to — strictly offline.".into(),
                    media_count: 1,
                    has_comment: true,
                    state: "scheduled".to_string(),
                    published_url: None,
                },
                AutoposterPostItem {
                    id: "demo-ap-3".to_string(),
                    filename: "2026-12-09-apps-catalog-ru.md".to_string(),
                    publish_at: String::new(),
                    approved: false,
                    language: "ru".to_string(),
                    networks: vec!["threads".to_string()],
                    preview: if is_ru {
                        "Черновик: общий каталог бесплатных утилит для Windows и Android.".into()
                    } else {
                        "Draft: catalog of free Windows & Android utilities.".into()
                    },
                    media_count: 1,
                    has_comment: false,
                    state: "draft".to_string(),
                    published_url: None,
                },
            ],
            recent_published: vec![
                AutoposterPostItem {
                    id: "demo-pub-1".to_string(),
                    filename: "2026-12-07-multi-monitor-tray-dimmer-ru.md".to_string(),
                    publish_at: format!("{} 14:45", (today - Duration::days(1)).format("%Y-%m-%d")),
                    approved: true,
                    language: "ru".to_string(),
                    networks: vec!["threads".to_string()],
                    preview: if is_ru {
                        "Собрал себе Multi-Monitor Tray Dimmer — крошечную утилиту в трее на Rust.".into()
                    } else {
                        "Built Multi-Monitor Tray Dimmer — lightweight tray utility in Rust.".into()
                    },
                    media_count: 1,
                    has_comment: true,
                    state: "published".to_string(),
                    published_url: Some("https://www.threads.com".to_string()),
                },
            ],
        },
        sources: SourcesMap {
            github: SourceStatus { state: "demo".into(), last_sync_at: Some(Utc::now().to_rfc3339()), message: "Demo".into() },
            threads: SourceStatus { state: "demo".into(), last_sync_at: Some(Utc::now().to_rfc3339()), message: "Demo".into() },
            yoomoney: SourceStatus { state: "demo".into(), last_sync_at: Some(Utc::now().to_rfc3339()), message: "Demo".into() },
            votby: SourceStatus { state: "demo".into(), last_sync_at: Some(Utc::now().to_rfc3339()), message: "Demo".into() },
            autoposter: SourceStatus { state: "demo".into(), last_sync_at: Some(Utc::now().to_rfc3339()), message: "Demo".into() },
        },
        available_update: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attributes_release_downloads_on_fresh_install() {
        let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
        let mut hist = SnapshotHistory::default();
        hist.repos = vec![RepoSummary {
            name: "pinshot".into(),
            full_name: "demo/pinshot".into(),
            total_downloads: 8,
            releases: vec![RepoRelease {
                tag: "v1.1.3".into(),
                name: "PinShot".into(),
                published_at: format!("{today}T12:00:00Z"),
                total_downloads: 8,
                assets: vec![],
            }],
            ..Default::default()
        }];
        let cfg = AppConfig::default();
        let dto = build_dashboard(&hist, &cfg, "30d", "all");
        let last = dto.series.last().unwrap();
        assert_eq!(last.github_downloads, 8);
        assert_eq!(last.release_events, vec!["pinshot v1.1.3 (8)"]);
    }

    #[test]
    fn formats_russian_plurals_correctly() {
        assert_eq!(ru_plural(1, "пост", "поста", "постов"), "1 пост");
        assert_eq!(ru_plural(2, "релиз", "релиза", "релизов"), "2 релиза");
        assert_eq!(ru_plural(11, "релиз", "релиза", "релизов"), "11 релизов");
        assert_eq!(ru_plural(47, "пост", "поста", "постов"), "47 постов");
    }

    #[test]
    fn deduplicates_donations_and_marks_only_new_tips() {
        let mut hist = SnapshotHistory::default();
        let initial = vec![DonationRecord {
            operation_id: "op1".into(),
            amount: 500.0,
            currency: "RUB".into(),
            datetime: "2026-12-05T10:00:00Z".into(),
            title: "Tip".into(),
            message: "First".into(),
            label: "".into(),
            is_new: false,
        }];
        let arrived1 = merge_yoomoney_snapshot(
            &mut hist,
            initial.clone(),
            None,
            SourceStatus { state: "ok".into(), last_sync_at: None, message: "ok".into() },
        );
        assert!(arrived1.is_empty());

        let second = vec![
            initial[0].clone(),
            DonationRecord {
                operation_id: "op2".into(),
                amount: 1000.0,
                currency: "RUB".into(),
                datetime: "2026-12-06T11:00:00Z".into(),
                title: "Tip".into(),
                message: "Second".into(),
                label: "".into(),
                is_new: false,
            },
        ];
        let arrived2 = merge_yoomoney_snapshot(
            &mut hist,
            second,
            None,
            SourceStatus { state: "ok".into(), last_sync_at: None, message: "ok".into() },
        );
        assert_eq!(arrived2.len(), 1);
        assert_eq!(arrived2[0].operation_id, "op2");
        assert!(arrived2[0].is_new);
    }

    #[test]
    fn preserves_cached_repos_on_github_error() {
        let mut hist = SnapshotHistory::default();
        hist.repos = vec![RepoSummary {
            name: "chto-pozhrat".into(),
            full_name: "demo/chto-pozhrat".into(),
            stars: 5,
            total_downloads: 12,
            ..Default::default()
        }];
        merge_github_snapshot(
            &mut hist,
            Vec::new(),
            HashMap::new(),
            SourceStatus {
                state: "error".into(),
                last_sync_at: Some("2026-12-06T20:00:00Z".into()),
                message: "GitHub API rate limit exceeded (HTTP 403)".into(),
            },
        );
        assert_eq!(hist.repos.len(), 1);
        assert_eq!(hist.repos[0].stars, 5);
        assert_eq!(hist.sources.github.state, "error");
    }

    #[test]
    fn preserves_cached_votby_ideas_on_error() {
        let mut hist = SnapshotHistory::default();
        hist.votby_ideas = vec![VotbyIdeaRecord {
            id: "idea1".into(),
            title: "Tray Dimmer".into(),
            views: 77,
            votes_total: 8,
            ..Default::default()
        }];
        hist.votby_summary = VotbySummary {
            published_count: 1,
            total_views: 77,
            total_votes: 8,
            ..Default::default()
        };
        merge_votby_snapshot(
            &mut hist,
            Vec::new(),
            VotbySummary::default(),
            SourceStatus {
                state: "error".into(),
                last_sync_at: Some("2026-12-07T10:00:00Z".into()),
                message: "votby.ru HTTP 503".into(),
            },
        );
        assert_eq!(hist.votby_ideas.len(), 1);
        assert_eq!(hist.votby_summary.total_views, 77);
        assert_eq!(hist.sources.votby.state, "error");
    }

    #[test]
    fn series_repo_downloads_matches_total_per_day() {
        let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();
        let mut hist = SnapshotHistory::default();
        hist.repos = vec![
            RepoSummary {
                name: "dlna-plus-mini-server".into(),
                total_downloads: 49,
                releases: vec![RepoRelease {
                    tag: "v1.1.3".into(),
                    published_at: format!("{today}T09:00:00Z"),
                    total_downloads: 11,
                    ..Default::default()
                }],
                ..Default::default()
            },
            RepoSummary {
                name: "pinshot".into(),
                total_downloads: 22,
                releases: vec![RepoRelease {
                    tag: "v1.1.6".into(),
                    published_at: format!("{today}T10:00:00Z"),
                    total_downloads: 5,
                    ..Default::default()
                }],
                ..Default::default()
            },
        ];
        let cfg = AppConfig::default();
        let dto = build_dashboard(&hist, &cfg, "7d", "all");
        let last = dto.series.last().unwrap();
        assert_eq!(last.github_downloads, 16);
        assert_eq!(last.repo_downloads.get("dlna-plus-mini-server"), Some(&11));
        assert_eq!(last.repo_downloads.get("pinshot"), Some(&5));
        assert_eq!(last.repo_downloads.values().sum::<u64>(), last.github_downloads);
    }

    #[test]
    fn build_dashboard_excludes_apps_catalog_and_empty_helper_repos() {
        let mut hist = SnapshotHistory::default();
        hist.repos = vec![
            RepoSummary {
                name: "apps-catalog".into(),
                total_downloads: 0,
                ..Default::default()
            },
            RepoSummary {
                name: "diary-models".into(),
                total_downloads: 0,
                ..Default::default()
            },
            RepoSummary {
                name: "chto-pozhrat".into(),
                total_downloads: 3,
                releases: vec![RepoRelease {
                    tag: "v1.0.0".into(),
                    total_downloads: 3,
                    ..Default::default()
                }],
                ..Default::default()
            },
            RepoSummary {
                name: "dlna-plus-mini-server".into(),
                total_downloads: 49,
                releases: vec![RepoRelease {
                    tag: "v1.1.3".into(),
                    total_downloads: 49,
                    ..Default::default()
                }],
                ..Default::default()
            },
            RepoSummary {
                name: "pulse-hud".into(),
                total_downloads: 28,
                releases: vec![RepoRelease {
                    tag: "v1.2.6".into(),
                    total_downloads: 28,
                    ..Default::default()
                }],
                ..Default::default()
            },
            RepoSummary {
                name: "pinshot".into(),
                total_downloads: 22,
                releases: vec![RepoRelease {
                    tag: "v1.1.6".into(),
                    total_downloads: 22,
                    ..Default::default()
                }],
                ..Default::default()
            },
            RepoSummary {
                name: "multi-monitor-tray-dimmer".into(),
                total_downloads: 20,
                releases: vec![RepoRelease {
                    tag: "v1.2.5".into(),
                    total_downloads: 20,
                    ..Default::default()
                }],
                ..Default::default()
            },
            RepoSummary {
                name: "dnevnik-ii".into(),
                total_downloads: 8,
                releases: vec![RepoRelease {
                    tag: "v1.0.0".into(),
                    total_downloads: 8,
                    ..Default::default()
                }],
                ..Default::default()
            },
        ];

        let cfg = AppConfig::default();
        let dto = build_dashboard(&hist, &cfg, "30d", "all");
        assert_eq!(
            dto.repos_list,
            vec![
                "dlna-plus-mini-server",
                "pulse-hud",
                "pinshot",
                "multi-monitor-tray-dimmer",
                "dnevnik-ii",
                "chto-pozhrat",
            ]
        );
        assert_eq!(dto.repos.len(), 6);
    }
}
