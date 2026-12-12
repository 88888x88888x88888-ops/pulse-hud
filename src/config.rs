use crate::win32;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub lang: String,
    pub default_monitor: usize,
    pub default_view: String,
    #[serde(default = "default_period_val")]
    pub default_period: String,
    #[serde(default = "default_repo_val")]
    pub default_repo: String,
    pub fullscreen_on_start: bool,
    pub always_on_top: bool,
    pub lan_access: bool,
    pub port: u16,
    pub demo_mode: bool,

    pub github_username: String,
    pub github_repos_filter: String,
    pub github_token: String,
    pub github_interval_mins: u64,

    pub threads_mode: String,
    pub threads_user_id: String,
    pub threads_token: String,
    pub extension_token: String,
    pub threads_interval_mins: u64,

    pub yoomoney_mode: String,
    pub yoomoney_token: String,
    pub yoomoney_label: String,
    pub yoomoney_fundraise_url: String,
    pub yoomoney_interval_mins: u64,
    pub yoomoney_notify_tray: bool,
    pub votby_profile: String,
    pub votby_interval_mins: u64,
    #[serde(default)]
    pub autoposter_dir: String,
    #[serde(default)]
    pub autoposter_repo: String,
    #[serde(default = "default_autoposter_interval")]
    pub autoposter_interval_mins: u64,
    #[serde(default)]
    pub layouts_json: String,
    pub last_update_check_ts: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppConfigDto {
    pub lang: String,
    pub autostart: bool,
    pub default_monitor: usize,
    pub default_view: String,
    pub default_period: String,
    pub default_repo: String,
    pub fullscreen_on_start: bool,
    pub always_on_top: bool,
    pub lan_access: bool,
    pub port: u16,
    pub demo_mode: bool,
    pub github_username: String,
    pub github_repos_filter: String,
    pub has_github_token: bool,
    pub github_interval_mins: u64,
    pub threads_mode: String,
    pub threads_user_id: String,
    pub has_threads_token: bool,
    pub extension_token: String,
    pub threads_interval_mins: u64,
    pub yoomoney_mode: String,
    pub has_yoomoney_token: bool,
    pub yoomoney_label: String,
    pub yoomoney_fundraise_url: String,
    pub yoomoney_interval_mins: u64,
    pub yoomoney_notify_tray: bool,
    pub votby_profile: String,
    pub votby_interval_mins: u64,
    pub autoposter_dir: String,
    pub autoposter_repo: String,
    pub autoposter_interval_mins: u64,
    pub layouts_json: String,
    pub last_update_check_ts: u64,
}

fn default_period_val() -> String {
    "30d".to_string()
}

fn default_repo_val() -> String {
    "all".to_string()
}

fn default_autoposter_interval() -> u64 {
    5
}

fn generate_extension_token() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(123456789);
    format!("ph_{:016x}{:08x}", nanos, std::process::id())
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            lang: if win32::default_lang_is_ru() {
                "ru".to_string()
            } else {
                "en".to_string()
            },
            default_monitor: 0,
            default_view: "analytics".to_string(),
            default_period: default_period_val(),
            default_repo: default_repo_val(),
            fullscreen_on_start: false,
            always_on_top: false,
            lan_access: true,
            port: 18420,
            demo_mode: false,

            github_username: String::new(),
            github_repos_filter: String::new(),
            github_token: String::new(),
            github_interval_mins: 5,

            threads_mode: "both".to_string(),
            threads_user_id: String::new(),
            threads_token: String::new(),
            extension_token: generate_extension_token(),
            threads_interval_mins: 15,

            yoomoney_mode: "both".to_string(),
            yoomoney_token: String::new(),
            yoomoney_label: String::new(),
            yoomoney_fundraise_url: String::new(),
            yoomoney_interval_mins: 3,
            yoomoney_notify_tray: true,
            votby_profile: String::new(),
            votby_interval_mins: 15,
            autoposter_dir: String::new(),
            autoposter_repo: String::new(),
            autoposter_interval_mins: default_autoposter_interval(),
            layouts_json: String::new(),
            last_update_check_ts: 0,
        }
    }
}

impl AppConfig {
    pub fn to_dto(&self) -> AppConfigDto {
        AppConfigDto {
            lang: self.lang.clone(),
            autostart: win32::is_autostart_enabled(),
            default_monitor: self.default_monitor,
            default_view: self.default_view.clone(),
            default_period: self.default_period.clone(),
            default_repo: self.default_repo.clone(),
            fullscreen_on_start: self.fullscreen_on_start,
            always_on_top: self.always_on_top,
            lan_access: self.lan_access,
            port: self.port,
            demo_mode: self.demo_mode,
            github_username: self.github_username.clone(),
            github_repos_filter: self.github_repos_filter.clone(),
            has_github_token: !self.github_token.trim().is_empty(),
            github_interval_mins: self.github_interval_mins,
            threads_mode: self.threads_mode.clone(),
            threads_user_id: self.threads_user_id.clone(),
            has_threads_token: !self.threads_token.trim().is_empty(),
            extension_token: self.extension_token.clone(),
            threads_interval_mins: self.threads_interval_mins,
            yoomoney_mode: self.yoomoney_mode.clone(),
            has_yoomoney_token: !self.yoomoney_token.trim().is_empty(),
            yoomoney_label: self.yoomoney_label.clone(),
            yoomoney_fundraise_url: self.yoomoney_fundraise_url.clone(),
            yoomoney_interval_mins: self.yoomoney_interval_mins,
            yoomoney_notify_tray: self.yoomoney_notify_tray,
            votby_profile: self.votby_profile.clone(),
            votby_interval_mins: self.votby_interval_mins,
            autoposter_dir: self.autoposter_dir.clone(),
            autoposter_repo: self.autoposter_repo.clone(),
            autoposter_interval_mins: self.autoposter_interval_mins,
            layouts_json: self.layouts_json.clone(),
            last_update_check_ts: self.last_update_check_ts,
        }
    }
}

pub fn resolve_data_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let local_cfg = dir.join("config.json");
            let test_write = dir.join(".write_probe");
            if local_cfg.exists() || fs::write(&test_write, b"").is_ok() {
                let _ = fs::remove_file(&test_write);
                return dir.to_path_buf();
            }
        }
    }
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
    let dir = PathBuf::from(appdata).join("PulseHUD");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn parse_config_str(raw: &str) -> Option<AppConfig> {
    let clean = raw.trim_start_matches('\u{FEFF}').trim();
    if clean.is_empty() {
        return None;
    }
    serde_json::from_str::<AppConfig>(clean).ok()
}

pub fn load_config(path: &Path) -> AppConfig {
    let bak_path = path.with_extension("json.bak");
    for attempt in 0..3 {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Some(mut cfg) = parse_config_str(&raw) {
                if cfg.extension_token.trim().is_empty() {
                    cfg.extension_token = generate_extension_token();
                    let _ = save_config(path, &cfg);
                }
                return cfg;
            }
        }
        if attempt < 2 {
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
    }

    if let Ok(raw_bak) = fs::read_to_string(&bak_path) {
        if let Some(mut cfg) = parse_config_str(&raw_bak) {
            if cfg.extension_token.trim().is_empty() {
                cfg.extension_token = generate_extension_token();
            }
            let _ = save_config(path, &cfg);
            return cfg;
        }
    }

    if !path.exists() && !bak_path.exists() {
        let cfg = AppConfig::default();
        let _ = save_config(path, &cfg);
        return cfg;
    }

    // Primary and backup both unreadable/corrupt: return defaults in memory without clobbering user file
    AppConfig::default()
}

pub fn save_config(path: &Path, cfg: &AppConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if let Ok(existing_raw) = fs::read_to_string(path) {
        if parse_config_str(&existing_raw).is_some() {
            let bak = path.with_extension("json.bak");
            let _ = fs::copy(path, bak);
        }
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    if fs::rename(&tmp, path).is_err() {
        fs::copy(&tmp, path).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&tmp);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_config_with_utf8_bom() {
        let dir = std::env::temp_dir().join(format!("pulsehud_cfg_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("config.json");
        let content = "\u{FEFF}{\"lang\":\"en\",\"github_username\":\"demo\",\"port\":19000}";
        fs::write(&path, content).unwrap();
        let loaded = load_config(&path);
        assert_eq!(loaded.lang, "en");
        assert_eq!(loaded.github_username, "demo");
        assert_eq!(loaded.port, 19000);
        assert!(loaded.extension_token.starts_with("ph_"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_config_recovers_from_backup_when_primary_corrupt() {
        let dir = std::env::temp_dir().join(format!("pulsehud_cfg_bak_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("config.json");
        let bak_path = path.with_extension("json.bak");
        fs::write(&bak_path, "{\"github_username\":\"88888\",\"extension_token\":\"ph_abc\"}").unwrap();
        fs::write(&path, "{broken json").unwrap();
        let loaded = load_config(&path);
        assert_eq!(loaded.github_username, "88888");
        assert_eq!(loaded.extension_token, "ph_abc");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_config_defaults_and_roundtrips_period_repo() {
        let dir = std::env::temp_dir().join(format!("pulsehud_cfg_prefs_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("config.json");
        fs::write(&path, "{\"github_username\":\"88888\",\"extension_token\":\"ph_xyz\"}").unwrap();
        let mut loaded = load_config(&path);
        assert_eq!(loaded.default_period, "30d");
        assert_eq!(loaded.default_repo, "all");

        loaded.default_period = "7d".to_string();
        loaded.default_repo = "pulse-hud".to_string();
        save_config(&path, &loaded).unwrap();
        let reloaded = load_config(&path);
        assert_eq!(reloaded.default_period, "7d");
        assert_eq!(reloaded.default_repo, "pulse-hud");
        let _ = fs::remove_dir_all(&dir);
    }
}
