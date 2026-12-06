use crate::config::AppConfig;
use crate::store::{DonationRecord, FundraiseProgress, SourceStatus};
use chrono::Utc;
use serde::Deserialize;
use std::time::Duration;

#[derive(Deserialize)]
struct YmHistoryResponse {
    operations: Option<Vec<YmOperation>>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct YmOperation {
    operation_id: String,
    status: String,
    datetime: String,
    title: Option<String>,
    amount: Option<f64>,
    direction: Option<String>,
    label: Option<String>,
    message: Option<String>,
    comment: Option<String>,
}

pub fn fetch_yoomoney(
    cfg: &AppConfig,
) -> (Vec<DonationRecord>, Option<FundraiseProgress>, SourceStatus) {
    let want_oauth = cfg.yoomoney_mode == "oauth" || cfg.yoomoney_mode == "both";
    let want_fundraise = cfg.yoomoney_mode == "fundraise" || cfg.yoomoney_mode == "both";

    let mut records = Vec::new();
    let mut err_msgs = Vec::new();
    let mut any_configured = false;

    if want_oauth && !cfg.yoomoney_token.trim().is_empty() {
        any_configured = true;
        match fetch_oauth_history(cfg.yoomoney_token.trim(), cfg.yoomoney_label.trim()) {
            Ok(list) => records = list,
            Err(e) => err_msgs.push(e),
        }
    }

    let fundraise = if want_fundraise && !cfg.yoomoney_fundraise_url.trim().is_empty() {
        any_configured = true;
        Some(fetch_fundraise_page(cfg.yoomoney_fundraise_url.trim()))
    } else if !cfg.yoomoney_fundraise_url.trim().is_empty() {
        Some(FundraiseProgress {
            url: cfg.yoomoney_fundraise_url.trim().to_string(),
            status: "not_configured".into(),
            ..Default::default()
        })
    } else {
        Some(FundraiseProgress::default())
    };

    let status = if !any_configured {
        SourceStatus {
            state: "unconfigured".into(),
            last_sync_at: None,
            message: "YooMoney token / URL not configured".into(),
        }
    } else if !err_msgs.is_empty() {
        SourceStatus {
            state: "error".into(),
            last_sync_at: Some(Utc::now().to_rfc3339()),
            message: err_msgs.join("; "),
        }
    } else {
        SourceStatus {
            state: "ok".into(),
            last_sync_at: Some(Utc::now().to_rfc3339()),
            message: format!("Checked ({} ops)", records.len()),
        }
    };

    (records, fundraise, status)
}

fn fetch_oauth_history(token: &str, label: &str) -> Result<Vec<DonationRecord>, String> {
    let mut params = vec![
        ("type", "deposition"),
        ("records", "50"),
        ("details", "true"),
    ];
    if !label.is_empty() {
        params.push(("label", label));
    }

    let resp = ureq::post("https://yoomoney.ru/api/operation-history")
        .timeout(Duration::from_secs(12))
        .set("Authorization", &format!("Bearer {token}"))
        .send_form(&params)
        .map_err(|e| format!("YooMoney HTTP error: {e}"))?;

    let body: YmHistoryResponse = resp.into_json().map_err(|e| e.to_string())?;
    if let Some(err) = body.error {
        return Err(format!("YooMoney API error: {err}"));
    }

    let list = body
        .operations
        .unwrap_or_default()
        .into_iter()
        .filter(|op| op.status == "success" && op.direction.as_deref().unwrap_or("in") == "in")
        .map(|op| DonationRecord {
            operation_id: op.operation_id,
            amount: op.amount.unwrap_or(0.0),
            currency: "RUB".to_string(),
            datetime: op.datetime,
            title: op.title.unwrap_or_else(|| "ЮMoney".into()),
            message: op.message.or(op.comment).unwrap_or_default(),
            label: op.label.unwrap_or_default(),
            is_new: false,
        })
        .collect();

    Ok(list)
}

fn extract_json_number_after_key(html: &str, key: &str) -> Option<f64> {
    let pattern = format!("\"{key}\":");
    let pos = html.find(&pattern)?;
    let rest = html[pos + pattern.len()..].trim_start();
    let num_str: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    num_str.parse::<f64>().ok()
}

pub fn fetch_fundraise_page(url: &str) -> FundraiseProgress {
    let now = Utc::now().to_rfc3339();
    let res = ureq::get(url)
        .timeout(Duration::from_secs(10))
        .set("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .call();

    let html = match res {
        Ok(r) => match r.into_string() {
            Ok(s) => s,
            Err(e) => {
                return FundraiseProgress {
                    url: url.to_string(),
                    status: "error".into(),
                    checked_at: now,
                    error: Some(e.to_string()),
                    ..Default::default()
                };
            }
        },
        Err(e) => {
            return FundraiseProgress {
                url: url.to_string(),
                status: "error".into(),
                checked_at: now,
                error: Some(e.to_string()),
                ..Default::default()
            };
        }
    };

    let collected = extract_json_number_after_key(&html, "collectedAmount")
        .or_else(|| extract_json_number_after_key(&html, "currentAmount"));
    let goal = extract_json_number_after_key(&html, "goalAmount")
        .or_else(|| extract_json_number_after_key(&html, "targetAmount"));

    let status = if collected.is_some() || goal.is_some() {
        "ok".to_string()
    } else {
        "counter_hidden".to_string()
    };

    FundraiseProgress {
        url: url.to_string(),
        collected,
        goal,
        currency: "RUB".to_string(),
        supporters: None,
        status,
        checked_at: now,
        error: None,
    }
}

#[derive(Deserialize)]
struct YmOAuthTokenResp {
    access_token: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

pub fn extract_oauth_code(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidate = if let Some(idx) = trimmed.find("code=") {
        let after = &trimmed[idx + 5..];
        after.split(['&', '#']).next().unwrap_or("").trim()
    } else if !trimmed.contains(char::is_whitespace) && !trimmed.contains("://") {
        trimmed
    } else {
        return None;
    };
    if candidate.is_empty() {
        None
    } else {
        Some(candidate.to_string())
    }
}

pub fn exchange_oauth_code(
    client_id: &str,
    client_secret: &str,
    redirect_uri: &str,
    code_or_url: &str,
) -> Result<String, String> {
    let cid = client_id.trim();
    let redir = redirect_uri.trim();
    if cid.is_empty() {
        return Err("client_id is required".into());
    }
    if !redir.starts_with("https://") {
        return Err("redirect_uri must start with https://".into());
    }
    let code = extract_oauth_code(code_or_url)
        .ok_or_else(|| "Could not find authorization code (paste full redirect URL with ?code=... or raw code)".to_string())?;

    let mut params = vec![
        ("code", code.as_str()),
        ("client_id", cid),
        ("grant_type", "authorization_code"),
        ("redirect_uri", redir),
    ];
    let secret_trim = client_secret.trim();
    if !secret_trim.is_empty() {
        params.push(("client_secret", secret_trim));
    }

    let resp = ureq::post("https://yoomoney.ru/oauth/token")
        .timeout(Duration::from_secs(15))
        .send_form(&params)
        .map_err(|e| format!("YooMoney token exchange HTTP error: {e}"))?;

    let parsed: YmOAuthTokenResp = resp.into_json().map_err(|e| e.to_string())?;
    if let Some(token) = parsed.access_token {
        if !token.trim().is_empty() {
            return Ok(token);
        }
    }
    let err = parsed.error.unwrap_or_else(|| "empty_token".into());
    let desc = parsed.error_description.unwrap_or_default();
    Err(if desc.is_empty() { err } else { format!("{err}: {desc}") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_fundraise_numbers_safely() {
        let html = r#"<script>window.__DATA__={"collectedAmount":4500.5,"goalAmount":10000};</script>"#;
        assert_eq!(extract_json_number_after_key(html, "collectedAmount"), Some(4500.5));
        assert_eq!(extract_json_number_after_key(html, "goalAmount"), Some(10000.0));
        assert_eq!(extract_json_number_after_key(html, "missing"), None);
    }

    #[test]
    fn extracts_oauth_code_from_url_and_raw_value() {
        assert_eq!(
            extract_oauth_code("https://example.com/apps-catalog/?code=ABC_123.xyz&state=1"),
            Some("ABC_123.xyz".to_string())
        );
        assert_eq!(
            extract_oauth_code("  RAW_CODE_999  "),
            Some("RAW_CODE_999".to_string())
        );
        assert_eq!(extract_oauth_code("https://example.com/no-code"), None);
    }
}
