use crate::autoposter::fetch_autoposter_snapshot;
use crate::config::{save_config, AppConfig};
use crate::github::{fetch_github_snapshot, resolve_github_token};
use crate::store::{
    merge_autoposter_snapshot, merge_github_snapshot, merge_threads_snapshot, merge_votby_snapshot,
    merge_yoomoney_snapshot, save_history, SnapshotHistory,
};
use crate::threads::fetch_threads_api;
use crate::tray::show_tray_balloon;
use crate::updater::{check_latest_release, has_wired_ethernet, should_run_weekly_check, unix_now_secs};
use crate::votby::fetch_votby_snapshot;
use crate::yoomoney::fetch_yoomoney;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub enum RefreshTarget {
    All,
    GitHub,
    Threads,
    YooMoney,
    Votby,
    Autoposter,
}

pub fn spawn_poller(
    cfg_lock: Arc<RwLock<AppConfig>>,
    cfg_path: PathBuf,
    hist_lock: Arc<RwLock<SnapshotHistory>>,
    hist_path: PathBuf,
    rx: Receiver<RefreshTarget>,
) {
    std::thread::spawn(move || {
        let start_time = Instant::now();
        let mut last_gh = Instant::now() - Duration::from_secs(3600);
        let mut last_th = Instant::now() - Duration::from_secs(3600);
        let mut last_ym = Instant::now() - Duration::from_secs(3600);
        let mut last_vb = Instant::now() - Duration::from_secs(3600);
        let mut last_ap = Instant::now() - Duration::from_secs(3600);
        let mut last_upd_probe = Instant::now() - Duration::from_secs(21_600);
        let mut first_tick = true;

        loop {
            let manual = if first_tick {
                first_tick = false;
                Some(RefreshTarget::All)
            } else {
                rx.recv_timeout(Duration::from_secs(10)).ok()
            };
            let cfg = cfg_lock.read().map(|g| g.clone()).unwrap_or_default();

            let gh_mins = if resolve_github_token(&cfg).is_empty() {
                cfg.github_interval_mins.max(15)
            } else {
                cfg.github_interval_mins.max(1)
            };
            let do_gh = matches!(manual, Some(RefreshTarget::All | RefreshTarget::GitHub))
                || last_gh.elapsed() >= Duration::from_secs(gh_mins * 60);
            let do_th = matches!(manual, Some(RefreshTarget::All | RefreshTarget::Threads))
                || last_th.elapsed() >= Duration::from_secs(cfg.threads_interval_mins.max(1) * 60);
            let do_ym = matches!(manual, Some(RefreshTarget::All | RefreshTarget::YooMoney))
                || last_ym.elapsed() >= Duration::from_secs(cfg.yoomoney_interval_mins.max(1) * 60);
            let do_vb = matches!(manual, Some(RefreshTarget::All | RefreshTarget::Votby))
                || last_vb.elapsed() >= Duration::from_secs(cfg.votby_interval_mins.max(1) * 60);
            let do_ap = matches!(manual, Some(RefreshTarget::All | RefreshTarget::Autoposter))
                || last_ap.elapsed() >= Duration::from_secs(cfg.autoposter_interval_mins.max(1) * 60);

            let mut changed = false;

            if do_gh {
                last_gh = Instant::now();
                let (repos, views_map, status) = fetch_github_snapshot(&cfg);
                if let Ok(mut h) = hist_lock.write() {
                    merge_github_snapshot(&mut h, repos, views_map, status);
                    changed = true;
                }
            }

            if do_th {
                last_th = Instant::now();
                let (handle, followers, posts, status) = fetch_threads_api(&cfg);
                if !posts.is_empty() || status.state == "error" || status.state == "ok" {
                    if let Ok(mut h) = hist_lock.write() {
                        merge_threads_snapshot(&mut h, handle, followers, posts, status);
                        changed = true;
                    }
                }
            }

            if do_ym {
                last_ym = Instant::now();
                let (ops, fundraise, status) = fetch_yoomoney(&cfg);
                let arrived = if let Ok(mut h) = hist_lock.write() {
                    changed = true;
                    merge_yoomoney_snapshot(&mut h, ops, fundraise, status)
                } else {
                    Vec::new()
                };

                if cfg.yoomoney_notify_tray && !arrived.is_empty() {
                    let sum: f64 = arrived.iter().map(|d| d.amount).sum();
                    let note = arrived
                        .first()
                        .map(|d| d.message.clone())
                        .unwrap_or_default();
                    let title = if cfg.lang == "ru" {
                        format!("Новый донат ЮMoney: +{} ₽", sum.round() as i64)
                    } else {
                        format!("New YooMoney Tip: +{} RUB", sum.round() as i64)
                    };
                    let body = if note.is_empty() {
                        format!("PulseHUD ({})", arrived.len())
                    } else {
                        note
                    };
                    show_tray_balloon(&title, &body);
                }
            }

            if do_vb {
                last_vb = Instant::now();
                let (ideas, summary, status) = fetch_votby_snapshot(&cfg);
                if let Ok(mut h) = hist_lock.write() {
                    merge_votby_snapshot(&mut h, ideas, summary, status);
                    changed = true;
                }
            }

            if do_ap {
                last_ap = Instant::now();
                let (summary, status) = fetch_autoposter_snapshot(&cfg);
                if let Ok(mut h) = hist_lock.write() {
                    merge_autoposter_snapshot(&mut h, summary, status);
                    changed = true;
                }
            }

            // Weekly GitHub Releases auto-check (wired Ethernet only)
            if start_time.elapsed() >= Duration::from_secs(20)
                && last_upd_probe.elapsed() >= Duration::from_secs(6 * 3600)
            {
                last_upd_probe = Instant::now();
                let now = unix_now_secs();
                if should_run_weekly_check(cfg.last_update_check_ts, now) && has_wired_ethernet() {
                    let res = check_latest_release(cfg.lang == "ru");
                    if let Ok(mut wcfg) = cfg_lock.write() {
                        wcfg.last_update_check_ts = now;
                        let _ = save_config(&cfg_path, &wcfg);
                    }
                    if let Ok(mut h) = hist_lock.write() {
                        h.available_update = Some(res.clone());
                        h.revision = h.revision.saturating_add(1);
                        changed = true;
                    }
                    if res.available {
                        let title = if cfg.lang == "ru" {
                            format!("PulseHUD: доступна v{}", res.latest_version)
                        } else {
                            format!("PulseHUD v{} available", res.latest_version)
                        };
                        let body = if cfg.lang == "ru" {
                            "Откройте Настройки → Обновления для установки."
                        } else {
                            "Open Settings → Updates to install."
                        };
                        show_tray_balloon(&title, body);
                    }
                }
            }

            if changed {
                if let Ok(h) = hist_lock.read() {
                    let _ = save_history(&hist_path, &h);
                }
            }
        }
    });
}
