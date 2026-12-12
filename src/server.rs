use crate::config::{resolve_data_dir, save_config, AppConfig};
use crate::poller::RefreshTarget;
use crate::store::{
    build_dashboard, merge_threads_snapshot, save_history, SnapshotHistory, SourceStatus,
};
use crate::threads::{normalize_extension_ingest, ExtensionIngestPayload};
use crate::tray::AppEvent;
use crate::updater::{apply_update, check_latest_release, unix_now_secs};
use crate::win32::{copy_png_to_clipboard, list_monitors, set_autostart};
use crate::yoomoney::exchange_oauth_code;
use base64::Engine as _;
use chrono::{Local, Utc};
use rust_embed::Embed;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, RwLock};
use tao::event_loop::EventLoopProxy;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

#[derive(Embed)]
#[folder = "ui/dist"]
struct UiAssets;

#[derive(Deserialize, Default)]
struct RefreshBody {
    source: Option<String>,
}

#[derive(Deserialize)]
struct ConfigPatch {
    lang: Option<String>,
    autostart: Option<bool>,
    default_monitor: Option<usize>,
    default_view: Option<String>,
    default_period: Option<String>,
    default_repo: Option<String>,
    fullscreen_on_start: Option<bool>,
    always_on_top: Option<bool>,
    lan_access: Option<bool>,
    demo_mode: Option<bool>,
    github_username: Option<String>,
    github_repos_filter: Option<String>,
    github_token: Option<String>,
    github_interval_mins: Option<u64>,
    threads_mode: Option<String>,
    threads_user_id: Option<String>,
    threads_token: Option<String>,
    threads_interval_mins: Option<u64>,
    yoomoney_mode: Option<String>,
    yoomoney_token: Option<String>,
    yoomoney_label: Option<String>,
    yoomoney_fundraise_url: Option<String>,
    yoomoney_interval_mins: Option<u64>,
    yoomoney_notify_tray: Option<bool>,
    votby_profile: Option<String>,
    votby_interval_mins: Option<u64>,
    autoposter_dir: Option<String>,
    autoposter_repo: Option<String>,
    autoposter_interval_mins: Option<u64>,
    layouts_json: Option<String>,
}

#[derive(Deserialize)]
struct WindowActionBody {
    action: String,
    monitor_id: Option<usize>,
    value: Option<bool>,
    url: Option<String>,
}

#[derive(Deserialize)]
struct YooMoneyOAuthExchangeBody {
    client_id: String,
    #[serde(default)]
    client_secret: String,
    redirect_uri: String,
    code_or_url: String,
}

#[derive(Deserialize)]
struct ExportPngBody {
    #[serde(default)]
    data_url: Option<String>,
    filename: Option<String>,
    mode: Option<String>,
}

const MAX_EXPORT_PNG_BYTES: usize = 25 * 1024 * 1024;
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

fn decode_png_data_url(data_url: &str) -> Result<Vec<u8>, String> {
    let trimmed = data_url.trim();
    let b64 = if let Some(rest) = trimmed.strip_prefix("data:image/png;base64,") {
        rest.trim()
    } else if trimmed.starts_with("data:") {
        return Err("Only PNG data URLs are supported".to_string());
    } else {
        trimmed
    };
    if b64.is_empty() {
        return Err("Empty PNG payload".to_string());
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .map_err(|e| format!("Invalid base64 PNG: {e}"))?;
    if bytes.len() > MAX_EXPORT_PNG_BYTES {
        return Err("PNG payload exceeds 25 MB limit".to_string());
    }
    if bytes.len() < PNG_SIGNATURE.len() || bytes[..8] != PNG_SIGNATURE {
        return Err("Invalid PNG file header".to_string());
    }
    Ok(bytes)
}

fn sanitize_png_filename(raw: Option<&str>) -> String {
    let fallback = format!("pulsehud-{}.png", Local::now().format("%Y-%m-%d_%H-%M-%S"));
    let Some(name_raw) = raw else {
        return fallback;
    };
    let leaf = name_raw
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .trim();
    let cleaned: String = leaf
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    let cleaned = cleaned.trim_matches('.').to_string();
    if cleaned.is_empty() {
        return fallback;
    }
    if cleaned.to_ascii_lowercase().ends_with(".png") {
        cleaned
    } else {
        format!("{cleaned}.png")
    }
}

fn resolve_scr_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("Scr")))
        .unwrap_or_else(|| resolve_data_dir().join("Scr"))
}

fn unique_scr_path(scr_dir: &std::path::Path, filename: &str) -> PathBuf {
    let candidate = scr_dir.join(filename);
    if !candidate.exists() {
        return candidate;
    }
    let stem = candidate
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("pulsehud");
    let ts = Local::now().format("%H-%M-%S");
    let mut path = scr_dir.join(format!("{stem}_{ts}.png"));
    let mut counter = 1u32;
    while path.exists() {
        path = scr_dir.join(format!("{stem}_{ts}_{counter}.png"));
        counter += 1;
    }
    path
}

fn json_response<T: serde::Serialize>(val: &T, status: u16) -> Response<std::io::Cursor<Vec<u8>>> {
    let body = serde_json::to_vec(val).unwrap_or_else(|_| b"{}".to_vec());
    let hdr = Header::from_bytes("Content-Type", "application/json; charset=utf-8").unwrap();
    Response::from_data(body)
        .with_status_code(StatusCode(status))
        .with_header(hdr)
}

fn cors_json_response<T: serde::Serialize>(
    val: &T,
    status: u16,
    origin: Option<&str>,
) -> Response<std::io::Cursor<Vec<u8>>> {
    let mut resp = json_response(val, status);
    let allow_origin = match origin {
        Some(o)
            if o.starts_with("chrome-extension://")
                || o.starts_with("https://www.threads.com")
                || o.starts_with("https://www.threads.net")
                || o.starts_with("http://127.0.0.1") =>
        {
            o.to_string()
        }
        _ => "http://127.0.0.1".to_string(),
    };
    resp.add_header(Header::from_bytes("Access-Control-Allow-Origin", allow_origin).unwrap());
    resp.add_header(
        Header::from_bytes(
            "Access-Control-Allow-Headers",
            "Content-Type, X-PulseHUD-Token",
        )
        .unwrap(),
    );
    resp.add_header(
        Header::from_bytes("Access-Control-Allow-Methods", "POST, GET, OPTIONS").unwrap(),
    );
    resp
}

fn read_body(req: &mut Request) -> String {
    let mut s = String::new();
    let _ = req.as_reader().read_to_string(&mut s);
    s
}

fn parse_query(url: &str) -> (&str, HashMap<String, String>) {
    let mut map = HashMap::new();
    if let Some((path, q)) = url.split_once('?') {
        for pair in q.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                map.insert(k.to_string(), v.to_string());
            }
        }
        (path, map)
    } else {
        (url, map)
    }
}

fn guess_mime(path: &str) -> &'static str {
    if path.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if path.ends_with(".js") {
        "application/javascript; charset=utf-8"
    } else if path.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".json") {
        "application/json; charset=utf-8"
    } else {
        "application/octet-stream"
    }
}

pub fn spawn_http_server(
    cfg_lock: Arc<RwLock<AppConfig>>,
    cfg_path: PathBuf,
    hist_lock: Arc<RwLock<SnapshotHistory>>,
    hist_path: PathBuf,
    refresh_tx: Sender<RefreshTarget>,
    proxy: EventLoopProxy<AppEvent>,
) -> u16 {
    let initial_cfg = cfg_lock.read().map(|g| g.clone()).unwrap_or_default();
    let bind_host = if initial_cfg.lan_access {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    };

    let server = {
        let mut bound = None;
        for attempt in 0..10 {
            if let Ok(s) = Server::http(format!("{bind_host}:{}", initial_cfg.port)) {
                bound = Some(s);
                break;
            }
            if attempt < 9 {
                std::thread::sleep(std::time::Duration::from_millis(150));
            }
        }
        bound
            .or_else(|| Server::http(format!("{bind_host}:0")).ok())
            .expect("Failed to start PulseHUD HTTP server")
    };

    let actual_port = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(initial_cfg.port);
    let ui_desktop = crate::win32::current_desktop_name();

    std::thread::spawn(move || {
        for mut req in server.incoming_requests() {
            let origin = req
                .headers()
                .iter()
                .find(|h| h.field.equiv("Origin"))
                .map(|h| h.value.as_str().to_string());

            if req.method() == &Method::Options {
                let resp = cors_json_response(&serde_json::json!({"ok": true}), 204, origin.as_deref());
                let _ = req.respond(resp);
                continue;
            }

            let url_owned = req.url().to_string();
            let (path, query) = parse_query(&url_owned);

            match (req.method(), path) {
                (&Method::Get, "/api/health") => {
                    let rev = hist_lock.read().map(|h| h.revision).unwrap_or(0);
                    let _ = req.respond(json_response(
                        &serde_json::json!({
                            "ok": true,
                            "version": env!("CARGO_PKG_VERSION"),
                            "revision": rev,
                            "port": actual_port,
                            "desktop": ui_desktop
                        }),
                        200,
                    ));
                }
                (&Method::Post, "/api/wake") => {
                    if let Some(req_desktop) = query.get("desktop") {
                        let trimmed = req_desktop.trim();
                        if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case(&ui_desktop) {
                            let _ = req.respond(json_response(
                                &serde_json::json!({
                                    "ok": false,
                                    "reason": "different_desktop",
                                    "desktop": ui_desktop
                                }),
                                409,
                            ));
                            continue;
                        }
                    }
                    let ok = crate::tray::trigger_ui_wake(&proxy, 1500);
                    let status = if ok { 200 } else { 503 };
                    let _ = req.respond(json_response(&serde_json::json!({ "ok": ok }), status));
                }
                (&Method::Get, "/api/revision") => {
                    let rev = hist_lock.read().map(|h| h.revision).unwrap_or(0);
                    let _ = req.respond(json_response(&serde_json::json!({ "revision": rev }), 200));
                }
                (&Method::Get, "/api/monitors") => {
                    let _ = req.respond(json_response(&list_monitors(), 200));
                }
                (&Method::Get, "/api/config") => {
                    let dto = cfg_lock.read().map(|c| c.to_dto()).unwrap();
                    let _ = req.respond(json_response(&dto, 200));
                }
                (&Method::Post, "/api/config") => {
                    let body = read_body(&mut req);
                    let patch: ConfigPatch = match serde_json::from_str(&body) {
                        Ok(p) => p,
                        Err(e) => {
                            let _ = req.respond(json_response(&serde_json::json!({"error": e.to_string()}), 400));
                            continue;
                        }
                    };
                    if let Some(a) = patch.autostart {
                        let _ = set_autostart(a);
                    }
                    let mut trigger_gh = false;
                    let mut trigger_vb = false;
                    let mut trigger_ap = false;
                    let dto = if let Ok(mut cfg) = cfg_lock.write() {
                        if let Some(v) = patch.lang { cfg.lang = v; }
                        if let Some(v) = patch.default_monitor { cfg.default_monitor = v; }
                        if let Some(v) = patch.default_view { cfg.default_view = v; }
                        if let Some(v) = patch.default_period {
                            if matches!(v.as_str(), "7d" | "30d" | "90d" | "1y" | "all") {
                                cfg.default_period = v;
                            }
                        }
                        if let Some(v) = patch.default_repo {
                            let clean = v.trim();
                            if !clean.is_empty() {
                                cfg.default_repo = clean.to_string();
                            }
                        }
                        if let Some(v) = patch.fullscreen_on_start { cfg.fullscreen_on_start = v; }
                        if let Some(v) = patch.always_on_top { cfg.always_on_top = v; }
                        if let Some(v) = patch.lan_access { cfg.lan_access = v; }
                        if let Some(v) = patch.demo_mode { cfg.demo_mode = v; }
                        if let Some(v) = patch.github_username {
                            if v != cfg.github_username { trigger_gh = true; }
                            cfg.github_username = v;
                        }
                        if let Some(v) = patch.github_repos_filter {
                            if v != cfg.github_repos_filter { trigger_gh = true; }
                            cfg.github_repos_filter = v;
                        }
                        if let Some(v) = patch.github_token {
                            if !v.trim().is_empty() {
                                cfg.github_token = v;
                                trigger_gh = true;
                            }
                        }
                        if let Some(v) = patch.github_interval_mins { cfg.github_interval_mins = v.max(1); }
                        if let Some(v) = patch.threads_mode { cfg.threads_mode = v; }
                        if let Some(v) = patch.threads_user_id { cfg.threads_user_id = v; }
                        if let Some(v) = patch.threads_token {
                            if !v.trim().is_empty() { cfg.threads_token = v; }
                        }
                        if let Some(v) = patch.threads_interval_mins { cfg.threads_interval_mins = v.max(1); }
                        if let Some(v) = patch.yoomoney_mode { cfg.yoomoney_mode = v; }
                        if let Some(v) = patch.yoomoney_token {
                            if !v.trim().is_empty() { cfg.yoomoney_token = v; }
                        }
                        if let Some(v) = patch.yoomoney_label { cfg.yoomoney_label = v; }
                        if let Some(v) = patch.yoomoney_fundraise_url { cfg.yoomoney_fundraise_url = v; }
                        if let Some(v) = patch.yoomoney_interval_mins { cfg.yoomoney_interval_mins = v.max(1); }
                        if let Some(v) = patch.yoomoney_notify_tray { cfg.yoomoney_notify_tray = v; }
                        if let Some(v) = patch.votby_profile {
                            if v != cfg.votby_profile { trigger_vb = true; }
                            cfg.votby_profile = v;
                        }
                        if let Some(v) = patch.votby_interval_mins { cfg.votby_interval_mins = v.max(1); }
                        if let Some(v) = patch.autoposter_dir {
                            if v != cfg.autoposter_dir { trigger_ap = true; }
                            cfg.autoposter_dir = v;
                        }
                        if let Some(v) = patch.autoposter_repo {
                            if v != cfg.autoposter_repo { trigger_ap = true; }
                            cfg.autoposter_repo = v;
                        }
                        if let Some(v) = patch.autoposter_interval_mins { cfg.autoposter_interval_mins = v.max(1); }
                        if let Some(v) = patch.layouts_json { cfg.layouts_json = v; }

                        let _ = save_config(&cfg_path, &cfg);
                        cfg.to_dto()
                    } else {
                        continue;
                    };
                    if trigger_gh {
                        let _ = refresh_tx.send(RefreshTarget::All);
                    } else {
                        if trigger_vb {
                            let _ = refresh_tx.send(RefreshTarget::Votby);
                        }
                        if trigger_ap {
                            let _ = refresh_tx.send(RefreshTarget::Autoposter);
                        }
                    }
                    let _ = req.respond(json_response(&dto, 200));
                }
                (&Method::Get, "/api/dashboard") => {
                    let period = query.get("period").map(|s| s.as_str()).unwrap_or("30d");
                    let repo = query.get("repo").map(|s| s.as_str()).unwrap_or("all");
                    let mut cfg = cfg_lock.read().map(|c| c.clone()).unwrap_or_default();
                    if let Some(q_lang) = query.get("lang") {
                        if q_lang == "ru" || q_lang == "en" {
                            cfg.lang = q_lang.clone();
                        }
                    }
                    let hist = hist_lock.read().map(|h| h.clone()).unwrap_or_default();
                    let dto = build_dashboard(&hist, &cfg, period, repo);
                    let _ = req.respond(json_response(&dto, 200));
                }
                (&Method::Post, "/api/refresh") => {
                    let body = read_body(&mut req);
                    let parsed: RefreshBody = serde_json::from_str(&body).unwrap_or_default();
                    let target = match parsed.source.as_deref() {
                        Some("github") => RefreshTarget::GitHub,
                        Some("threads") => RefreshTarget::Threads,
                        Some("yoomoney") => RefreshTarget::YooMoney,
                        Some("votby") => RefreshTarget::Votby,
                        Some("autoposter") => RefreshTarget::Autoposter,
                        _ => RefreshTarget::All,
                    };
                    let _ = refresh_tx.send(target);
                    let _ = req.respond(json_response(&serde_json::json!({ "ok": true }), 200));
                }
                (&Method::Post, "/api/threads/ingest") => {
                    let provided_token = req
                        .headers()
                        .iter()
                        .find(|h| h.field.equiv("X-PulseHUD-Token"))
                        .map(|h| h.value.as_str().trim().to_string())
                        .unwrap_or_default();
                    let expected_token = cfg_lock
                        .read()
                        .map(|c| c.extension_token.clone())
                        .unwrap_or_default();

                    if provided_token.is_empty() || provided_token != expected_token {
                        let _ = req.respond(cors_json_response(
                            &serde_json::json!({"error": "Invalid X-PulseHUD-Token"}),
                            401,
                            origin.as_deref(),
                        ));
                        continue;
                    }

                    let body = read_body(&mut req);
                    let payload: ExtensionIngestPayload = match serde_json::from_str(&body) {
                        Ok(p) => p,
                        Err(e) => {
                            let _ = req.respond(cors_json_response(
                                &serde_json::json!({"error": e.to_string()}),
                                400,
                                origin.as_deref(),
                            ));
                            continue;
                        }
                    };
                    let (handle, followers, posts) = normalize_extension_ingest(payload);
                    let cnt = posts.len();
                    if let Ok(mut h) = hist_lock.write() {
                        merge_threads_snapshot(
                            &mut h,
                            handle,
                            followers,
                            posts,
                            SourceStatus {
                                state: "ok".into(),
                                last_sync_at: Some(Utc::now().to_rfc3339()),
                                message: format!("Chrome Extension synced {cnt} posts"),
                            },
                        );
                        let _ = save_history(&hist_path, &h);
                    }
                    let _ = req.respond(cors_json_response(
                        &serde_json::json!({ "ok": true, "ingested": cnt }),
                        200,
                        origin.as_deref(),
                    ));
                }
                (&Method::Post, "/api/window") => {
                    let body = read_body(&mut req);
                    if let Ok(act) = serde_json::from_str::<WindowActionBody>(&body) {
                        match act.action.as_str() {
                            "move_monitor" => {
                                if let Some(id) = act.monitor_id {
                                    let _ = proxy.send_event(AppEvent::MoveToMonitor(id));
                                }
                            }
                            "fullscreen" => {
                                let _ = proxy.send_event(AppEvent::ToggleFullscreen(act.value));
                            }
                            "always_on_top" => {
                                let _ = proxy.send_event(AppEvent::ToggleAlwaysOnTop(act.value));
                            }
                            "minimize" => {
                                let _ = proxy.send_event(AppEvent::MinimizeWindow);
                            }
                            "maximize" => {
                                let _ = proxy.send_event(AppEvent::ToggleMaximize);
                            }
                            "close_to_tray" => {
                                let _ = proxy.send_event(AppEvent::HideWindow);
                            }
                            "open_url" => {
                                if let Some(url) = act.url {
                                    let _ = proxy.send_event(AppEvent::OpenUrl(url));
                                }
                            }
                            "open_extension_dir" => {
                                let _ = proxy.send_event(AppEvent::OpenExtensionDir);
                            }
                            _ => {}
                        }
                    }
                    let _ = req.respond(json_response(&serde_json::json!({ "ok": true }), 200));
                }
                (&Method::Post, "/api/yoomoney/oauth/exchange") => {
                    let body = read_body(&mut req);
                    let parsed: YooMoneyOAuthExchangeBody = match serde_json::from_str(&body) {
                        Ok(v) => v,
                        Err(e) => {
                            let _ = req.respond(json_response(
                                &serde_json::json!({"ok": false, "message": e.to_string()}),
                                400,
                            ));
                            continue;
                        }
                    };
                    let is_ru = cfg_lock.read().map(|c| c.lang == "ru").unwrap_or(true);
                    match exchange_oauth_code(
                        &parsed.client_id,
                        &parsed.client_secret,
                        &parsed.redirect_uri,
                        &parsed.code_or_url,
                    ) {
                        Ok(token) => {
                            if let Ok(mut cfg) = cfg_lock.write() {
                                cfg.yoomoney_token = token;
                                let _ = save_config(&cfg_path, &cfg);
                            }
                            let _ = refresh_tx.send(RefreshTarget::YooMoney);
                            let msg = if is_ru {
                                "OAuth-токен ЮMoney получен и сохранён!"
                            } else {
                                "YooMoney OAuth token saved!"
                            };
                            let _ = req.respond(json_response(
                                &serde_json::json!({ "ok": true, "message": msg }),
                                200,
                            ));
                        }
                        Err(err) => {
                            let _ = req.respond(json_response(
                                &serde_json::json!({ "ok": false, "message": err }),
                                400,
                            ));
                        }
                    }
                }
                (&Method::Post, "/api/updater/check") => {
                    let is_ru = cfg_lock.read().map(|c| c.lang == "ru").unwrap_or(true);
                    let res = check_latest_release(is_ru);
                    if let Ok(mut cfg) = cfg_lock.write() {
                        cfg.last_update_check_ts = unix_now_secs();
                        let _ = save_config(&cfg_path, &cfg);
                    }
                    if let Ok(mut h) = hist_lock.write() {
                        h.available_update = Some(res.clone());
                        h.revision = h.revision.saturating_add(1);
                        let _ = save_history(&hist_path, &h);
                    }
                    let _ = req.respond(json_response(&res, 200));
                }
                (&Method::Post, "/api/updater/apply") => {
                    let is_ru = cfg_lock.read().map(|c| c.lang == "ru").unwrap_or(true);
                    let res = match apply_update(is_ru) {
                        Ok(msg) => serde_json::json!({"ok": true, "message": msg}),
                        Err(err) => serde_json::json!({"ok": false, "message": err}),
                    };
                    let _ = req.respond(json_response(&res, 200));
                }
                (&Method::Post, "/api/export/png") => {
                    let body = read_body(&mut req);
                    let parsed: ExportPngBody = match serde_json::from_str(&body) {
                        Ok(v) => v,
                        Err(e) => {
                            let _ = req.respond(json_response(
                                &serde_json::json!({"ok": false, "error": e.to_string()}),
                                400,
                            ));
                            continue;
                        }
                    };
                    let want_window = parsed.mode.as_deref().unwrap_or("window") == "window";
                    let mut scope = "window";
                    let png_bytes = if want_window {
                        match crate::win32::capture_window_png(crate::win32::get_main_hwnd()) {
                            Ok(b) => b,
                            Err(win_err) => {
                                if let Some(ref du) = parsed.data_url {
                                    scope = "chart";
                                    match decode_png_data_url(du) {
                                        Ok(b) => b,
                                        Err(e) => {
                                            let _ = req.respond(json_response(
                                                &serde_json::json!({"ok": false, "error": format!("{win_err}; fallback: {e}")}),
                                                400,
                                            ));
                                            continue;
                                        }
                                    }
                                } else {
                                    let _ = req.respond(json_response(
                                        &serde_json::json!({"ok": false, "error": win_err}),
                                        500,
                                    ));
                                    continue;
                                }
                            }
                        }
                    } else if let Some(ref du) = parsed.data_url {
                        scope = "chart";
                        match decode_png_data_url(du) {
                            Ok(b) => b,
                            Err(e) => {
                                let _ = req.respond(json_response(
                                    &serde_json::json!({"ok": false, "error": e}),
                                    400,
                                ));
                                continue;
                            }
                        }
                    } else {
                        let _ = req.respond(json_response(
                            &serde_json::json!({"ok": false, "error": "Missing PNG payload"}),
                            400,
                        ));
                        continue;
                    };
                    let scr_dir = resolve_scr_dir();
                    if let Err(e) = std::fs::create_dir_all(&scr_dir) {
                        let _ = req.respond(json_response(
                            &serde_json::json!({"ok": false, "error": format!("Failed to create Scr folder: {e}")}),
                            500,
                        ));
                        continue;
                    }
                    let base_name = sanitize_png_filename(parsed.filename.as_deref());
                    let target_path = unique_scr_path(&scr_dir, &base_name);
                    if let Err(e) = std::fs::write(&target_path, &png_bytes) {
                        let _ = req.respond(json_response(
                            &serde_json::json!({"ok": false, "error": format!("Failed to write PNG: {e}")}),
                            500,
                        ));
                        continue;
                    }
                    let clipboard_ok = copy_png_to_clipboard(&png_bytes).is_ok();
                    let out_name = target_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(&base_name)
                        .to_string();
                    let _ = req.respond(json_response(
                        &serde_json::json!({
                            "ok": true,
                            "path": target_path.to_string_lossy(),
                            "filename": out_name,
                            "clipboard": clipboard_ok,
                            "scope": scope
                        }),
                        200,
                    ));
                }
                _ => {
                    let rel = path.trim_start_matches('/');
                    let asset_path = if rel.is_empty() { "index.html" } else { rel };
                    let file = UiAssets::get(asset_path).or_else(|| UiAssets::get("index.html"));
                    if let Some(content) = file {
                        let mime = guess_mime(if UiAssets::get(asset_path).is_some() {
                            asset_path
                        } else {
                            "index.html"
                        });
                        let hdr = Header::from_bytes("Content-Type", mime).unwrap();
                        let _ = req.respond(Response::from_data(content.data.into_owned()).with_header(hdr));
                    } else {
                        let _ = req.respond(Response::from_string("Not found").with_status_code(404));
                    }
                }
            }
        }
    });

    actual_port
}

#[cfg(test)]
mod tests {
    use super::{decode_png_data_url, sanitize_png_filename};
    use base64::Engine as _;

    #[test]
    fn decode_png_data_url_accepts_valid_and_rejects_invalid() {
        let mut raw = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];
        let b64 = base64::engine::general_purpose::STANDARD.encode(&raw);
        let data_url = format!("data:image/png;base64,{b64}");
        let decoded = decode_png_data_url(&data_url).unwrap();
        assert_eq!(decoded, raw);

        raw[0] = b'X';
        let bad_url = format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(&raw)
        );
        assert!(decode_png_data_url(&bad_url).is_err());
        assert!(decode_png_data_url("data:image/jpeg;base64,AAAA").is_err());
    }

    #[test]
    fn sanitize_png_filename_prevents_traversal() {
        assert_eq!(sanitize_png_filename(Some("../../evil/card")), "card.png");
        assert_eq!(sanitize_png_filename(Some("pulsehud-30d.png")), "pulsehud-30d.png");
        let fallback = sanitize_png_filename(Some("../../../"));
        assert!(fallback.starts_with("pulsehud-") && fallback.ends_with(".png"));
    }
}
