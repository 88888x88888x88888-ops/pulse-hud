use crate::config::AppConfig;
use crate::github::{gh_get_json, resolve_gh_cli_token, resolve_github_token};
use crate::store::{AutoposterPostItem, AutoposterSummary, AutoposterWorkflowRun, SourceStatus};
use base64::Engine as _;
use chrono::{Local, NaiveDateTime, Utc};
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct AutoposterYamlCfg {
    pub post_send: bool,
    pub actions_auto_refresh: bool,
    pub content_languages: Vec<String>,
    pub post_late_hours: i64,
}

#[derive(Deserialize)]
struct GhRunsResponse {
    #[serde(default)]
    workflow_runs: Vec<GhRunItem>,
}

#[derive(Deserialize)]
struct GhRunItem {
    id: u64,
    status: Option<String>,
    conclusion: Option<String>,
    event: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    html_url: Option<String>,
}

#[derive(Deserialize)]
struct GhContentEntry {
    name: String,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct GhContentFile {
    content: Option<String>,
    encoding: Option<String>,
}

pub fn normalize_repo_slug(raw: &str) -> String {
    let mut s = raw.trim();
    for prefix in ["https://github.com/", "http://github.com/", "github.com/"] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest;
            break;
        }
    }
    let s = s.trim_matches('/').trim_end_matches(".git");
    let parts: Vec<&str> = s.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() >= 2 {
        format!("{}/{}", parts[0], parts[1])
    } else {
        String::new()
    }
}

fn parse_bool(val: &str) -> bool {
    matches!(val.trim().to_ascii_lowercase().as_str(), "yes" | "true" | "1" | "да")
}

fn parse_yaml_list_or_scalar(val: &str) -> Vec<String> {
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let inner = trimmed
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(trimmed);
    inner
        .split(',')
        .map(|part| part.trim().trim_matches('"').trim_matches('\'').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn parse_autoposter_yaml(raw: &str) -> AutoposterYamlCfg {
    let mut out = AutoposterYamlCfg {
        post_late_hours: 12,
        ..Default::default()
    };
    for line in raw.lines() {
        let clean = line.trim();
        if clean.is_empty() || clean.starts_with('#') {
            continue;
        }
        let Some((k, v)) = clean.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = v.split('#').next().unwrap_or("").trim().trim_matches('"').trim_matches('\'');
        match key {
            "post_send" => out.post_send = parse_bool(val),
            "actions_auto_refresh_tokens" => out.actions_auto_refresh = parse_bool(val),
            "content_language" => out.content_languages = parse_yaml_list_or_scalar(v.split('#').next().unwrap_or("")),
            "post_late_hours" => {
                if let Ok(h) = val.parse::<i64>() {
                    out.post_late_hours = h.max(1);
                }
            }
            _ => {}
        }
    }
    out
}

fn parse_local_publish_dt(raw: &str) -> Option<NaiveDateTime> {
    let s = raw.trim();
    for fmt in ["%Y-%m-%d %H:%M", "%Y-%m-%dT%H:%M", "%Y-%m-%d %H:%M:%S", "%d.%m.%Y %H:%M"] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(s, fmt) {
            return Some(dt);
        }
    }
    None
}

fn count_embeds_and_strip(line: &str) -> (usize, String) {
    let mut count = 0usize;
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while !rest.is_empty() {
        if let Some(pos) = rest.find("![") {
            out.push_str(&rest[..pos]);
            let after = &rest[pos..];
            if after.starts_with("![[") {
                if let Some(end) = after.find("]]") {
                    count += 1;
                    rest = &after[end + 2..];
                    continue;
                }
            } else if let Some(mid) = after.find("](") {
                if let Some(end) = after[mid + 2..].find(')') {
                    count += 1;
                    rest = &after[mid + 2 + end + 1..];
                    continue;
                }
            }
            out.push_str("![");
            rest = &after[2..];
        } else {
            out.push_str(rest);
            break;
        }
    }
    (count, out)
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut iter = s.chars();
    let collected: String = iter.by_ref().take(max_chars).collect();
    if iter.next().is_some() {
        format!("{}…", collected.trim_end())
    } else {
        collected
    }
}

pub fn parse_post_markdown(
    filename: &str,
    raw: &str,
    is_published: bool,
    now_local: NaiveDateTime,
    late_hours: i64,
) -> AutoposterPostItem {
    let normalized = raw.replace("\r\n", "\n");
    let trimmed = normalized.trim_start_matches('\u{FEFF}');

    let mut front_lines = "";
    let mut body = trimmed;
    if let Some(after_open) = trimmed.strip_prefix("---\n") {
        if let Some(end_idx) = after_open.find("\n---\n") {
            front_lines = &after_open[..end_idx];
            body = &after_open[end_idx + 5..];
        } else if let Some(end_idx) = after_open.find("\n---") {
            front_lines = &after_open[..end_idx];
            body = after_open[end_idx + 4..].trim_start_matches('\n');
        }
    }

    let mut publish_at = String::new();
    let mut approved = false;
    let mut language = String::new();
    let mut networks = Vec::new();
    let mut published_url: Option<String> = None;
    let mut has_front_image = false;

    for line in front_lines.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim().trim_matches('"').trim_matches('\'');
        match key {
            "publish" => publish_at = val.to_string(),
            "approved" => approved = parse_bool(val),
            "language" => language = val.to_ascii_lowercase(),
            "networks" => networks = parse_yaml_list_or_scalar(v),
            "published_threads" if !val.is_empty() => published_url = Some(val.to_string()),
            "image" if !val.is_empty() => has_front_image = true,
            _ => {}
        }
    }

    let mut has_comment = false;
    let mut root_lines = Vec::new();
    let mut media_count = if has_front_image { 1 } else { 0 };
    let mut in_root = true;

    for line in body.lines() {
        let lt = line.trim();
        if lt.starts_with("---") {
            let tail = lt.trim_start_matches('-').trim().to_ascii_lowercase();
            if tail.starts_with("comment") || tail.starts_with("комментарий") {
                has_comment = true;
                in_root = false;
                continue;
            }
            if tail.is_empty() {
                in_root = false;
                continue;
            }
        }
        let (cnt, cleaned_line) = count_embeds_and_strip(line);
        media_count += cnt;
        if in_root {
            let c = cleaned_line.trim();
            if !c.is_empty() {
                root_lines.push(c.to_string());
            }
        }
    }

    let preview_raw = root_lines.join(" ");
    let preview_compact = preview_raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let preview = truncate_chars(&preview_compact, 160);

    let state = if is_published || published_url.is_some() {
        "published".to_string()
    } else if !approved || publish_at.is_empty() {
        "draft".to_string()
    } else if let Some(dt) = parse_local_publish_dt(&publish_at) {
        if dt > now_local {
            "scheduled".to_string()
        } else if (now_local - dt).num_hours() >= late_hours {
            "overdue".to_string()
        } else {
            "due".to_string()
        }
    } else {
        "draft".to_string()
    };

    AutoposterPostItem {
        id: filename.trim_end_matches(".md").to_string(),
        filename: filename.to_string(),
        publish_at,
        approved,
        language,
        networks,
        preview,
        media_count,
        has_comment,
        state,
        published_url,
    }
}

fn decode_gh_file_content(file: &GhContentFile) -> Option<String> {
    let raw_b64 = file.content.as_deref()?;
    if file.encoding.as_deref().unwrap_or("base64") != "base64" {
        return Some(raw_b64.to_string());
    }
    let clean: String = raw_b64.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    let bytes = base64::engine::general_purpose::STANDARD.decode(clean).ok()?;
    String::from_utf8(bytes).ok()
}

fn fetch_from_github(repo: &str, token: &str, now_local: NaiveDateTime) -> Result<AutoposterSummary, String> {
    let runs_url = format!("https://api.github.com/repos/{repo}/actions/workflows/autoposter.yml/runs?per_page=3");
    let runs_resp: GhRunsResponse = gh_get_json(&runs_url, token)?;
    let last_run = runs_resp.workflow_runs.into_iter().next().map(|r| AutoposterWorkflowRun {
        id: r.id,
        status: r.status.unwrap_or_default(),
        conclusion: r.conclusion.unwrap_or_default(),
        event: r.event.unwrap_or_default(),
        created_at: r.created_at.unwrap_or_default(),
        updated_at: r.updated_at.unwrap_or_default(),
        html_url: r.html_url.unwrap_or_else(|| format!("https://github.com/{repo}/actions")),
    });

    let cfg_url = format!("https://api.github.com/repos/{repo}/contents/autoposter.yaml");
    let cfg_file: GhContentFile = gh_get_json(&cfg_url, token)?;
    let yaml_text = decode_gh_file_content(&cfg_file).unwrap_or_default();
    let yaml = parse_autoposter_yaml(&yaml_text);

    let posts_url = format!("https://api.github.com/repos/{repo}/contents/posts");
    let entries: Vec<GhContentEntry> = gh_get_json(&posts_url, token)?;
    let mut upcoming = Vec::new();
    for entry in entries
        .into_iter()
        .filter(|e| e.kind == "file" && e.name.ends_with(".md") && !e.name.starts_with('_'))
        .take(15)
    {
        let item_url = format!("https://api.github.com/repos/{repo}/contents/posts/{}", entry.name);
        if let Ok(file) = gh_get_json::<GhContentFile>(&item_url, token) {
            if let Some(md) = decode_gh_file_content(&file) {
                upcoming.push(parse_post_markdown(&entry.name, &md, false, now_local, yaml.post_late_hours));
            }
        }
    }

    let pub_url = format!("https://api.github.com/repos/{repo}/contents/posts/published");
    let mut published_count = 0usize;
    let mut recent_published = Vec::new();
    if let Ok(pub_entries) = gh_get_json::<Vec<GhContentEntry>>(&pub_url, token) {
        let mut names: Vec<String> = pub_entries
            .into_iter()
            .filter(|e| e.kind == "file" && e.name.ends_with(".md") && !e.name.starts_with('_'))
            .map(|e| e.name)
            .collect();
        published_count = names.len();
        names.sort_by(|a, b| b.cmp(a));
        for name in names.into_iter().take(5) {
            let item_url = format!("https://api.github.com/repos/{repo}/contents/posts/published/{name}");
            if let Ok(file) = gh_get_json::<GhContentFile>(&item_url, token) {
                if let Some(md) = decode_gh_file_content(&file) {
                    recent_published.push(parse_post_markdown(&name, &md, true, now_local, yaml.post_late_hours));
                }
            }
        }
    }

    Ok(finalize_summary(
        "github",
        repo.to_string(),
        String::new(),
        yaml,
        last_run,
        upcoming,
        recent_published,
        published_count,
    ))
}

pub fn read_local_autoposter(root: &Path, now_local: NaiveDateTime) -> Result<AutoposterSummary, String> {
    let cfg_path = root.join("autoposter.yaml");
    let yaml_raw = fs::read_to_string(&cfg_path)
        .map_err(|e| format!("Cannot read {}: {e}", cfg_path.display()))?;
    let yaml = parse_autoposter_yaml(&yaml_raw);

    let mut upcoming = Vec::new();
    let posts_dir = root.join("posts");
    if let Ok(rd) = fs::read_dir(&posts_dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                    if name.ends_with(".md") && !name.starts_with('_') {
                        if let Ok(md) = fs::read_to_string(&path) {
                            upcoming.push(parse_post_markdown(name, &md, false, now_local, yaml.post_late_hours));
                        }
                    }
                }
            }
        }
    }

    let pub_dir = posts_dir.join("published");
    let mut pub_files = Vec::new();
    if let Ok(rd) = fs::read_dir(&pub_dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                    if name.ends_with(".md") && !name.starts_with('_') {
                        pub_files.push((name.to_string(), path));
                    }
                }
            }
        }
    }
    let published_count = pub_files.len();
    pub_files.sort_by(|a, b| b.0.cmp(&a.0));
    let mut recent_published = Vec::new();
    for (name, path) in pub_files.into_iter().take(5) {
        if let Ok(md) = fs::read_to_string(&path) {
            recent_published.push(parse_post_markdown(&name, &md, true, now_local, yaml.post_late_hours));
        }
    }

    Ok(finalize_summary(
        "local",
        String::new(),
        root.to_string_lossy().to_string(),
        yaml,
        None,
        upcoming,
        recent_published,
        published_count,
    ))
}

#[allow(clippy::too_many_arguments)]
fn finalize_summary(
    source_mode: &str,
    repo: String,
    local_dir: String,
    yaml: AutoposterYamlCfg,
    last_run: Option<AutoposterWorkflowRun>,
    mut upcoming: Vec<AutoposterPostItem>,
    mut recent_published: Vec<AutoposterPostItem>,
    published_count: usize,
) -> AutoposterSummary {
    upcoming.sort_by(|a, b| {
        let a_draft = a.state == "draft";
        let b_draft = b.state == "draft";
        a_draft
            .cmp(&b_draft)
            .then_with(|| a.publish_at.cmp(&b.publish_at))
            .then_with(|| a.filename.cmp(&b.filename))
    });
    recent_published.sort_by(|a, b| {
        b.publish_at
            .cmp(&a.publish_at)
            .then_with(|| b.filename.cmp(&a.filename))
    });

    let queued_count = upcoming
        .iter()
        .filter(|p| matches!(p.state.as_str(), "scheduled" | "due"))
        .count();
    let draft_count = upcoming.iter().filter(|p| p.state == "draft").count();
    let overdue_count = upcoming.iter().filter(|p| p.state == "overdue").count();

    AutoposterSummary {
        source_mode: source_mode.to_string(),
        post_send: yaml.post_send,
        actions_auto_refresh: yaml.actions_auto_refresh,
        content_languages: yaml.content_languages,
        repo,
        local_dir,
        queued_count,
        draft_count,
        overdue_count,
        published_count,
        last_run,
        upcoming,
        recent_published,
    }
}

pub fn fetch_autoposter_snapshot(cfg: &AppConfig) -> (AutoposterSummary, SourceStatus) {
    let repo = normalize_repo_slug(&cfg.autoposter_repo);
    let local_raw = cfg.autoposter_dir.trim();
    let local_path = if !local_raw.is_empty() && Path::new(local_raw).is_dir() {
        Some(Path::new(local_raw))
    } else {
        None
    };

    if repo.is_empty() && local_path.is_none() {
        return (
            AutoposterSummary::default(),
            SourceStatus {
                state: "unconfigured".into(),
                last_sync_at: None,
                message: "Autoposter repository or folder not set".into(),
            },
        );
    }

    let now_local = Local::now().naive_local();
    let token = resolve_github_token(cfg);

    if !repo.is_empty() {
        let primary = fetch_from_github(&repo, &token, now_local).or_else(|err| {
            let cli_token = resolve_gh_cli_token();
            if !cli_token.is_empty() && cli_token != token {
                fetch_from_github(&repo, &cli_token, now_local)
            } else {
                Err(err)
            }
        });
        match primary {
            Ok(mut gh_sum) => {
                if let Some(lp) = local_path {
                    gh_sum.source_mode = "hybrid".to_string();
                    gh_sum.local_dir = lp.to_string_lossy().to_string();
                }
                let msg = format!(
                    "{}: {} queued, {} published",
                    repo, gh_sum.queued_count, gh_sum.published_count
                );
                return (
                    gh_sum,
                    SourceStatus {
                        state: "ok".into(),
                        last_sync_at: Some(Utc::now().to_rfc3339()),
                        message: msg,
                    },
                );
            }
            Err(gh_err) => {
                if let Some(lp) = local_path {
                    if let Ok(mut local_sum) = read_local_autoposter(lp, now_local) {
                        local_sum.repo = repo.clone();
                        return (
                            local_sum,
                            SourceStatus {
                                state: "ok".into(),
                                last_sync_at: Some(Utc::now().to_rfc3339()),
                                message: format!("Local fallback (GitHub API: {gh_err})"),
                            },
                        );
                    }
                }
                return (
                    AutoposterSummary::default(),
                    SourceStatus {
                        state: "error".into(),
                        last_sync_at: Some(Utc::now().to_rfc3339()),
                        message: gh_err,
                    },
                );
            }
        }
    }

    match read_local_autoposter(local_path.unwrap(), now_local) {
        Ok(local_sum) => {
            let msg = format!(
                "Local: {} queued, {} published",
                local_sum.queued_count, local_sum.published_count
            );
            (
                local_sum,
                SourceStatus {
                    state: "ok".into(),
                    last_sync_at: Some(Utc::now().to_rfc3339()),
                    message: msg,
                },
            )
        }
        Err(e) => (
            AutoposterSummary::default(),
            SourceStatus {
                state: "error".into(),
                last_sync_at: Some(Utc::now().to_rfc3339()),
                message: e,
            },
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn normalizes_github_repo_slug() {
        assert_eq!(
            normalize_repo_slug("https://github.com/88888x88888x88888-ops/threads-autoposter.git"),
            "88888x88888x88888-ops/threads-autoposter"
        );
        assert_eq!(
            normalize_repo_slug("88888x88888x88888-ops/threads-autoposter/"),
            "88888x88888x88888-ops/threads-autoposter"
        );
        assert_eq!(normalize_repo_slug("invalid"), "");
    }

    #[test]
    fn parses_autoposter_yaml_fields() {
        let yaml = r#"
content_language: [ru, en]
post_send: yes
post_late_hours: 12
actions_auto_refresh_tokens: yes
"#;
        let parsed = parse_autoposter_yaml(yaml);
        assert!(parsed.post_send);
        assert!(parsed.actions_auto_refresh);
        assert_eq!(parsed.content_languages, vec!["ru", "en"]);
        assert_eq!(parsed.post_late_hours, 12);
    }

    #[test]
    fn parses_scheduled_draft_overdue_and_published_posts() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 8)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();

        let sched_md = "---\npublish: 2026-12-08 11:00\napproved: yes\nnetworks: [threads]\nlanguage: ru\n---\n\n![](https://example.com/a.png)\n![](https://example.com/b.png)\n\nОсновной текст поста.\n\n--- comment after 2 min\n\nhttps://github.com/test/repo\n";
        let item = parse_post_markdown("pinshot.md", sched_md, false, now, 12);
        assert_eq!(item.state, "scheduled");
        assert!(item.approved);
        assert_eq!(item.language, "ru");
        assert_eq!(item.media_count, 2);
        assert!(item.has_comment);
        assert_eq!(item.preview, "Основной текст поста.");

        let draft_md = "---\npublish: 2026-12-09 12:00\napproved: no\nnetworks: [threads]\nlanguage: en\n---\n\nDraft text.\n";
        let draft = parse_post_markdown("draft.md", draft_md, false, now, 12);
        assert_eq!(draft.state, "draft");
        assert!(!draft.approved);

        let overdue_md = "---\npublish: 2026-12-07 10:00\napproved: yes\nnetworks: [threads]\nlanguage: ru\n---\n\nLate post.\n";
        let overdue = parse_post_markdown("late.md", overdue_md, false, now, 12);
        assert_eq!(overdue.state, "overdue");

        let pub_md = "---\npublish: 2026-12-07 14:45\napproved: yes\nnetworks: [threads]\nlanguage: ru\npublished_threads: https://www.threads.com/@888x88x8/post/DgpW_sMFCZ4\n---\n\nОпубликовано!\n";
        let published = parse_post_markdown("done.md", pub_md, true, now, 12);
        assert_eq!(published.state, "published");
        assert_eq!(
            published.published_url.as_deref(),
            Some("https://www.threads.com/@888x88x8/post/DgpW_sMFCZ4")
        );
    }

    #[test]
    fn reads_local_autoposter_directory() {
        let dir = std::env::temp_dir().join(format!("pulsehud_ap_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("posts").join("published")).unwrap();
        fs::write(
            dir.join("autoposter.yaml"),
            "content_language: [ru, en]\npost_send: yes\nactions_auto_refresh_tokens: yes\n",
        )
        .unwrap();
        fs::write(
            dir.join("posts").join("2026-12-08-next.md"),
            "---\npublish: 2026-12-08 11:00\napproved: yes\nnetworks: [threads]\nlanguage: ru\n---\n\nСледующий пост\n",
        )
        .unwrap();
        fs::write(
            dir.join("posts").join("published").join("2026-12-07-prev.md"),
            "---\npublish: 2026-12-07 14:45\napproved: yes\nnetworks: [threads]\nlanguage: ru\npublished_threads: https://www.threads.com/@u/post/1\n---\n\nПрошлый пост\n",
        )
        .unwrap();

        let now = NaiveDate::from_ymd_opt(2026, 12, 8)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        let sum = read_local_autoposter(&dir, now).unwrap();
        assert_eq!(sum.source_mode, "local");
        assert!(sum.post_send);
        assert!(sum.actions_auto_refresh);
        assert_eq!(sum.queued_count, 1);
        assert_eq!(sum.published_count, 1);
        assert_eq!(sum.upcoming.len(), 1);
        assert_eq!(sum.recent_published.len(), 1);

        let _ = fs::remove_dir_all(&dir);
    }
}
