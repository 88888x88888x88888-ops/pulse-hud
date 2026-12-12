use crate::config::AppConfig;
use crate::store::{SourceStatus, VotbyIdeaRecord, VotbySummary};
use chrono::Utc;
use serde_json::Value;
use std::time::Duration;

fn is_uuid(candidate: &str) -> bool {
    let bytes = candidate.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (idx, &b) in bytes.iter().enumerate() {
        if matches!(idx, 8 | 13 | 18 | 23) {
            if b != b'-' {
                return false;
            }
        } else if !b.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

/// Extracts a UUID from either a raw UUID or a votby.ru profile URL
/// such as `https://votby.ru/profile/5db06bb1-119d-43f1-975e-6e6978129ee2`.
pub fn extract_votby_user_id(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    if is_uuid(trimmed) {
        return Some(trimmed.to_ascii_lowercase());
    }
    let bytes = trimmed.as_bytes();
    if bytes.len() < 36 {
        return None;
    }
    for start in 0..=bytes.len() - 36 {
        if let Some(slice) = trimmed.get(start..start + 36) {
            if is_uuid(slice) {
                return Some(slice.to_ascii_lowercase());
            }
        }
    }
    None
}

struct ParsedPage {
    ideas: Vec<VotbyIdeaRecord>,
    user_name: String,
    followers_count: u64,
    total_user_ideas: u64,
    pagination_total: u64,
}

fn parse_votby_page(body: &Value) -> Result<ParsedPage, String> {
    let items = body
        .get("items")
        .or_else(|| body.get("data"))
        .and_then(|v| v.as_array())
        .ok_or_else(|| "votby.ru response missing items[]".to_string())?;

    let pagination_total = body
        .get("pagination")
        .and_then(|p| p.get("total"))
        .and_then(|v| v.as_u64())
        .unwrap_or(items.len() as u64);

    let mut ideas = Vec::with_capacity(items.len());
    let mut user_name = String::new();
    let mut followers_count = 0u64;
    let mut total_user_ideas = 0u64;

    for item in items {
        let id = item
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if id.is_empty() {
            continue;
        }

        if let Some(u) = item.get("user") {
            if user_name.is_empty() {
                user_name = u
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
            }
            followers_count = followers_count
                .max(u.get("followersCount").and_then(|v| v.as_u64()).unwrap_or(0));
            total_user_ideas = total_user_ideas
                .max(u.get("ideasCount").and_then(|v| v.as_u64()).unwrap_or(0));
        }

        let stats = item.get("stats");
        let views = stats.and_then(|s| s.get("views")).and_then(|v| v.as_u64()).unwrap_or(0);
        let likes = stats.and_then(|s| s.get("likes")).and_then(|v| v.as_u64()).unwrap_or(0);
        let bookmarks = stats.and_then(|s| s.get("bookmarks")).and_then(|v| v.as_u64()).unwrap_or(0);
        let comments = stats.and_then(|s| s.get("comments")).and_then(|v| v.as_u64()).unwrap_or(0);

        let mut ready_to_pay = 0u64;
        let mut ready_to_use = 0u64;
        let mut ready_to_participate = 0u64;
        let mut ready_to_invest = 0u64;
        let poll = item.get("poll");
        if let Some(poll_items) = poll.and_then(|p| p.get("items")).and_then(|v| v.as_array()) {
            for opt in poll_items {
                let opt_id = opt.get("id").and_then(|v| v.as_str()).unwrap_or("").trim();
                let opt_title = opt
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_lowercase();
                let votes = opt.get("votes").and_then(|v| v.as_u64()).unwrap_or(0);
                match opt_id {
                    "readyToPay" => ready_to_pay += votes,
                    "readyToUse" => ready_to_use += votes,
                    "readyToParticipate" => ready_to_participate += votes,
                    "readyToInvest" => ready_to_invest += votes,
                    _ if opt_title.contains("платить") || opt_title.contains("pay") => {
                        ready_to_pay += votes;
                    }
                    _ if opt_title.contains("использовать") || opt_title.contains("use") => {
                        ready_to_use += votes;
                    }
                    _ if opt_title.contains("участвовать")
                        || opt_title.contains("participat") =>
                    {
                        ready_to_participate += votes;
                    }
                    _ if opt_title.contains("инвестировать") || opt_title.contains("invest") => {
                        ready_to_invest += votes;
                    }
                    _ => {}
                }
            }
        }
        let option_sum = ready_to_pay + ready_to_use + ready_to_participate + ready_to_invest;
        let votes_total = poll
            .and_then(|p| p.get("total"))
            .and_then(|v| v.as_u64())
            .unwrap_or(option_sum);

        ideas.push(VotbyIdeaRecord {
            url: format!("https://votby.ru/ideas/{id}"),
            id,
            title: item
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string(),
            category: item
                .get("category")
                .and_then(|c| c.get("title"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string(),
            platform: item
                .get("platform")
                .and_then(|p| p.get("title"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string(),
            stage: item
                .get("stage")
                .and_then(|s| s.get("title"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string(),
            created_at: item
                .get("createdAt")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            updated_at: item
                .get("updatedAt")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            last_comment_at: String::new(),
            views,
            likes,
            bookmarks,
            comments,
            votes_total,
            ready_to_pay,
            ready_to_use,
            ready_to_participate,
            ready_to_invest,
        });
    }

    Ok(ParsedPage {
        ideas,
        user_name,
        followers_count,
        total_user_ideas,
        pagination_total,
    })
}

fn summarize_ideas(
    user_id: String,
    user_name: String,
    followers_count: u64,
    total_user_ideas: u64,
    ideas: &[VotbyIdeaRecord],
) -> VotbySummary {
    let mut sum = VotbySummary {
        user_id,
        user_name,
        followers_count,
        total_user_ideas: total_user_ideas.max(ideas.len() as u64),
        published_count: ideas.len() as u64,
        ..Default::default()
    };
    for idea in ideas {
        sum.total_views += idea.views;
        sum.total_likes += idea.likes;
        sum.total_bookmarks += idea.bookmarks;
        sum.total_comments += idea.comments;
        sum.total_votes += idea.votes_total;
        sum.ready_to_pay += idea.ready_to_pay;
        sum.ready_to_use += idea.ready_to_use;
        sum.ready_to_participate += idea.ready_to_participate;
        sum.ready_to_invest += idea.ready_to_invest;
    }
    sum
}

pub fn parse_latest_comment_at(body: &Value) -> Option<String> {
    let items = body
        .get("items")
        .or_else(|| body.get("data"))
        .and_then(|v| v.as_array())?;
    items
        .iter()
        .filter_map(|c| {
            c.get("createdAt")
                .or_else(|| c.get("updatedAt"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        })
        .max()
}

pub fn sort_ideas_by_last_comment(ideas: &mut [VotbyIdeaRecord]) {
    ideas.sort_by(|a, b| {
        let a_has = !a.last_comment_at.is_empty();
        let b_has = !b.last_comment_at.is_empty();
        b_has
            .cmp(&a_has)
            .then_with(|| b.last_comment_at.cmp(&a.last_comment_at))
            .then_with(|| b.created_at.cmp(&a.created_at))
    });
}

fn fetch_idea_latest_comment(agent: &ureq::Agent, idea_id: &str) -> Option<String> {
    let url = format!("https://votby.ru/api/ideas/{idea_id}/comments?limit=10");
    let resp = agent
        .get(&url)
        .set("Accept", "application/json")
        .set("User-Agent", concat!("PulseHUD/", env!("CARGO_PKG_VERSION")))
        .call()
        .ok()?;
    let body: Value = resp.into_json().ok()?;
    parse_latest_comment_at(&body)
}

pub fn fetch_votby_snapshot(cfg: &AppConfig) -> (Vec<VotbyIdeaRecord>, VotbySummary, SourceStatus) {
    let profile = cfg.votby_profile.trim();
    if profile.is_empty() {
        return (
            Vec::new(),
            VotbySummary::default(),
            SourceStatus {
                state: "unconfigured".to_string(),
                last_sync_at: None,
                message: "Votby profile not configured".to_string(),
            },
        );
    }

    let Some(user_id) = extract_votby_user_id(profile) else {
        return (
            Vec::new(),
            VotbySummary::default(),
            SourceStatus {
                state: "error".to_string(),
                last_sync_at: Some(Utc::now().to_rfc3339()),
                message: "Invalid votby.ru profile URL or UUID".to_string(),
            },
        );
    };

    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(15))
        .build();

    let limit = 100usize;
    let mut offset = 0usize;
    let mut all_ideas: Vec<VotbyIdeaRecord> = Vec::new();
    let mut user_name = String::new();
    let mut followers_count = 0u64;
    let mut total_user_ideas = 0u64;

    loop {
        let url = format!(
            "https://votby.ru/api/ideas?userId={user_id}&offset={offset}&limit={limit}"
        );
        let resp = match agent
            .get(&url)
            .set("Accept", "application/json")
            .set("User-Agent", concat!("PulseHUD/", env!("CARGO_PKG_VERSION")))
            .call()
        {
            Ok(r) => r,
            Err(ureq::Error::Status(code, _)) => {
                return (
                    Vec::new(),
                    VotbySummary::default(),
                    SourceStatus {
                        state: "error".to_string(),
                        last_sync_at: Some(Utc::now().to_rfc3339()),
                        message: format!("votby.ru HTTP {code}"),
                    },
                );
            }
            Err(e) => {
                return (
                    Vec::new(),
                    VotbySummary::default(),
                    SourceStatus {
                        state: "error".to_string(),
                        last_sync_at: Some(Utc::now().to_rfc3339()),
                        message: format!("votby.ru request failed: {e}"),
                    },
                );
            }
        };

        let body: Value = match resp.into_json() {
            Ok(v) => v,
            Err(e) => {
                return (
                    Vec::new(),
                    VotbySummary::default(),
                    SourceStatus {
                        state: "error".to_string(),
                        last_sync_at: Some(Utc::now().to_rfc3339()),
                        message: format!("votby.ru JSON error: {e}"),
                    },
                );
            }
        };

        let page = match parse_votby_page(&body) {
            Ok(p) => p,
            Err(msg) => {
                return (
                    Vec::new(),
                    VotbySummary::default(),
                    SourceStatus {
                        state: "error".to_string(),
                        last_sync_at: Some(Utc::now().to_rfc3339()),
                        message: msg,
                    },
                );
            }
        };

        if user_name.is_empty() && !page.user_name.is_empty() {
            user_name = page.user_name;
        }
        followers_count = followers_count.max(page.followers_count);
        total_user_ideas = total_user_ideas.max(page.total_user_ideas);

        let batch_len = page.ideas.len();
        all_ideas.extend(page.ideas);

        if batch_len == 0 || (all_ideas.len() as u64) >= page.pagination_total || offset >= 500 {
            break;
        }
        offset += limit;
    }

    for idea in &mut all_ideas {
        if idea.comments > 0 {
            if let Some(ts) = fetch_idea_latest_comment(&agent, &idea.id) {
                idea.last_comment_at = ts;
            }
        }
    }

    sort_ideas_by_last_comment(&mut all_ideas);

    let summary = summarize_ideas(user_id, user_name, followers_count, total_user_ideas, &all_ideas);
    let msg = format!(
        "Synced {} published ideas ({} views)",
        summary.published_count, summary.total_views
    );
    (
        all_ideas,
        summary,
        SourceStatus {
            state: "ok".to_string(),
            last_sync_at: Some(Utc::now().to_rfc3339()),
            message: msg,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extracts_uuid_from_url_and_raw() {
        let uuid = "5db06bb1-119d-43f1-975e-6e6978129ee2";
        assert_eq!(extract_votby_user_id(uuid).as_deref(), Some(uuid));
        assert_eq!(
            extract_votby_user_id("https://votby.ru/profile/5db06bb1-119d-43f1-975e-6e6978129ee2")
                .as_deref(),
            Some(uuid)
        );
        assert_eq!(
            extract_votby_user_id("  HTTPS://VOTBY.RU/profile/5DB06BB1-119D-43F1-975E-6E6978129EE2?tab=ideas ")
                .as_deref(),
            Some(uuid)
        );
        assert_eq!(extract_votby_user_id("not-a-uuid"), None);
        assert_eq!(extract_votby_user_id(""), None);
    }

    #[test]
    fn parses_votby_api_response_with_all_poll_options() {
        let sample = json!({
            "items": [
                {
                    "id": "d64ad91e-1f2d-4b0f-bbdb-4262afad168a",
                    "createdAt": "2026-11-28T10:00:00.000Z",
                    "updatedAt": "2026-12-06T09:00:00.000Z",
                    "title": "Multi-Monitor Tray Dimmer",
                    "category": { "title": "Разработка и IT-инструменты" },
                    "platform": { "title": "Десктопное приложение" },
                    "stage": { "title": "Действующий проект" },
                    "stats": {
                        "likes": 6,
                        "views": 77,
                        "comments": 14,
                        "bookmarks": 2
                    },
                    "poll": {
                        "total": 8,
                        "items": [
                            { "id": "readyToPay", "title": "Готов платить", "votes": 1 },
                            { "id": "readyToUse", "title": "Готов использовать", "votes": 5 },
                            { "id": "readyToParticipate", "title": "Готов участвовать", "votes": 2 },
                            { "id": "readyToInvest", "title": "Готов инвестировать", "votes": 0 }
                        ]
                    },
                    "user": {
                        "id": "5db06bb1-119d-43f1-975e-6e6978129ee2",
                        "name": "DiM",
                        "followersCount": 3,
                        "ideasCount": 6
                    }
                }
            ],
            "pagination": { "total": 1, "offset": 0, "limit": 100 }
        });

        let parsed = parse_votby_page(&sample).unwrap();
        assert_eq!(parsed.ideas.len(), 1);
        let idea = &parsed.ideas[0];
        assert_eq!(idea.views, 77);
        assert_eq!(idea.likes, 6);
        assert_eq!(idea.bookmarks, 2);
        assert_eq!(idea.comments, 14);
        assert_eq!(idea.votes_total, 8);
        assert_eq!(idea.ready_to_pay, 1);
        assert_eq!(idea.ready_to_use, 5);
        assert_eq!(idea.ready_to_participate, 2);
        assert_eq!(idea.ready_to_invest, 0);
        assert_eq!(idea.url, "https://votby.ru/ideas/d64ad91e-1f2d-4b0f-bbdb-4262afad168a");

        let summary = summarize_ideas(
            "5db06bb1-119d-43f1-975e-6e6978129ee2".into(),
            parsed.user_name,
            parsed.followers_count,
            parsed.total_user_ideas,
            &parsed.ideas,
        );
        assert_eq!(summary.user_name, "DiM");
        assert_eq!(summary.published_count, 1);
        assert_eq!(summary.total_user_ideas, 6);
        assert_eq!(summary.total_votes, 8);
        assert_eq!(summary.ready_to_use, 5);
    }

    #[test]
    fn parses_latest_comment_timestamp_from_comments_response() {
        let resp = json!({
            "items": [
                { "id": "1", "createdAt": "2026-12-07T15:50:54.594Z" },
                { "id": "2", "createdAt": "2026-12-07T16:35:43.538Z" },
                { "id": "3", "createdAt": "2026-12-07T16:01:00.000Z" }
            ]
        });
        assert_eq!(
            parse_latest_comment_at(&resp).as_deref(),
            Some("2026-12-07T16:35:43.538Z")
        );
        assert_eq!(parse_latest_comment_at(&json!({ "items": [] })), None);
    }

    #[test]
    fn sorts_ideas_by_latest_comment_descending_with_fallback() {
        let mut ideas = vec![
            VotbyIdeaRecord {
                id: "no-comments-newer".into(),
                created_at: "2026-12-07T12:00:00Z".into(),
                ..Default::default()
            },
            VotbyIdeaRecord {
                id: "older-comment".into(),
                created_at: "2026-12-07T08:00:00Z".into(),
                last_comment_at: "2026-12-07T14:00:00Z".into(),
                ..Default::default()
            },
            VotbyIdeaRecord {
                id: "latest-comment".into(),
                created_at: "2026-12-06T08:00:00Z".into(),
                last_comment_at: "2026-12-07T18:30:00Z".into(),
                ..Default::default()
            },
            VotbyIdeaRecord {
                id: "no-comments-older".into(),
                created_at: "2026-12-05T12:00:00Z".into(),
                ..Default::default()
            },
        ];
        sort_ideas_by_last_comment(&mut ideas);
        let ordered: Vec<&str> = ideas.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(
            ordered,
            vec![
                "latest-comment",
                "older-comment",
                "no-comments-newer",
                "no-comments-older"
            ]
        );
    }
}
