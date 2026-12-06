use crate::config::AppConfig;
use crate::store::{SourceStatus, ThreadsPostRecord};
use chrono::Utc;
use serde::Deserialize;
use std::time::Duration;

#[derive(Deserialize)]
pub struct ExtensionIngestPayload {
    pub handle: Option<String>,
    pub followers: Option<u64>,
    #[serde(default)]
    pub posts: Vec<ExtensionPostInput>,
}

#[derive(Deserialize)]
pub struct ExtensionPostInput {
    pub id: String,
    #[serde(default)]
    pub permalink: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub published_at: String,
    #[serde(default)]
    pub views: u64,
    #[serde(default)]
    pub likes: u64,
    #[serde(default)]
    pub replies: u64,
    #[serde(default)]
    pub reposts: u64,
    #[serde(default)]
    pub quotes: u64,
    #[serde(default)]
    pub shares: u64,
}

#[derive(Deserialize)]
struct ThreadsListResp {
    data: Vec<ThreadsMediaItem>,
}

#[derive(Deserialize)]
struct ThreadsMediaItem {
    id: String,
    text: Option<String>,
    permalink: Option<String>,
    timestamp: Option<String>,
}

#[derive(Deserialize)]
struct ThreadsInsightsResp {
    data: Vec<ThreadsInsightMetric>,
}

#[derive(Deserialize)]
struct ThreadsInsightMetric {
    name: String,
    values: Vec<ThreadsInsightVal>,
}

#[derive(Deserialize)]
struct ThreadsInsightVal {
    value: Option<u64>,
}

#[derive(Deserialize)]
struct ThreadsMeResp {
    username: Option<String>,
}

pub fn normalize_extension_ingest(payload: ExtensionIngestPayload) -> (Option<String>, Option<u64>, Vec<ThreadsPostRecord>) {
    let posts = payload
        .posts
        .into_iter()
        .filter(|p| !p.id.trim().is_empty())
        .map(|p| ThreadsPostRecord {
            id: p.id,
            permalink: p.permalink,
            text: p.text,
            published_at: if p.published_at.is_empty() {
                Utc::now().to_rfc3339()
            } else {
                p.published_at
            },
            views: p.views,
            likes: p.likes,
            replies: p.replies,
            reposts: p.reposts,
            quotes: p.quotes,
            shares: p.shares,
        })
        .collect();
    (payload.handle, payload.followers, posts)
}

pub fn fetch_threads_api(cfg: &AppConfig) -> (Option<String>, Option<u64>, Vec<ThreadsPostRecord>, SourceStatus) {
    let token = cfg.threads_token.trim();
    if token.is_empty() || cfg.threads_mode == "extension" {
        return (
            None,
            None,
            Vec::new(),
            SourceStatus {
                state: if cfg.threads_mode == "extension" {
                    "ok".into()
                } else {
                    "unconfigured".into()
                },
                last_sync_at: None,
                message: "Waiting for Chrome Extension or Threads API token".into(),
            },
        );
    }

    let me_url = format!("https://graph.threads.net/v1.0/me?fields=id,username&access_token={token}");
    let handle = ureq::get(&me_url)
        .timeout(Duration::from_secs(10))
        .call()
        .ok()
        .and_then(|r| r.into_json::<ThreadsMeResp>().ok())
        .and_then(|m| m.username);

    let uid = if cfg.threads_user_id.trim().is_empty() {
        "me"
    } else {
        cfg.threads_user_id.trim()
    };

    let list_url = format!(
        "https://graph.threads.net/v1.0/{uid}/threads?fields=id,text,permalink,timestamp&limit=25&access_token={token}"
    );
    let list = match ureq::get(&list_url)
        .timeout(Duration::from_secs(12))
        .call()
        .map_err(|e| e.to_string())
        .and_then(|r| r.into_json::<ThreadsListResp>().map_err(|e| e.to_string()))
    {
        Ok(v) => v,
        Err(e) => {
            return (
                handle,
                None,
                Vec::new(),
                SourceStatus {
                    state: "error".into(),
                    last_sync_at: Some(Utc::now().to_rfc3339()),
                    message: e,
                },
            );
        }
    };

    let mut posts = Vec::new();
    for item in list.data {
        let mut rec = ThreadsPostRecord {
            id: item.id.clone(),
            permalink: item.permalink.unwrap_or_default(),
            text: item.text.unwrap_or_default(),
            published_at: item.timestamp.unwrap_or_else(|| Utc::now().to_rfc3339()),
            ..Default::default()
        };

        let ins_url = format!(
            "https://graph.threads.net/v1.0/{}/insights?metric=views,likes,replies,reposts,quotes,shares&access_token={token}",
            item.id
        );
        if let Ok(ins) = ureq::get(&ins_url)
            .timeout(Duration::from_secs(10))
            .call()
            .and_then(|r| Ok(r.into_json::<ThreadsInsightsResp>()))
        {
            if let Ok(metrics) = ins {
                for m in metrics.data {
                    let val = m.values.first().and_then(|v| v.value).unwrap_or(0);
                    match m.name.as_str() {
                        "views" => rec.views = val,
                        "likes" => rec.likes = val,
                        "replies" => rec.replies = val,
                        "reposts" => rec.reposts = val,
                        "quotes" => rec.quotes = val,
                        "shares" => rec.shares = val,
                        _ => {}
                    }
                }
            }
        }
        posts.push(rec);
    }

    let count = posts.len();
    (
        handle,
        None,
        posts,
        SourceStatus {
            state: "ok".into(),
            last_sync_at: Some(Utc::now().to_rfc3339()),
            message: format!("Synced {count} Threads posts via Graph API"),
        },
    )
}
