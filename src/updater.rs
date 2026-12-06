use serde::{Deserialize, Serialize};
use std::fs;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const REPO_LATEST_URL: &str =
    "https://api.github.com/repos/88888x88888x88888-ops/pulse-hud/releases/latest";

pub const WEEKLY_CHECK_INTERVAL_SECS: u64 = 7 * 86_400;

pub fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn should_run_weekly_check(last_check_ts: u64, now_ts: u64) -> bool {
    now_ts.saturating_sub(last_check_ts) >= WEEKLY_CHECK_INTERVAL_SECS
}

pub fn is_physical_wired_adapter(if_type: u32, oper_status_up: bool, has_gateway: bool, name: &str, desc: &str) -> bool {
    if !oper_status_up || if_type != 6 || !has_gateway {
        return false;
    }
    const VIRTUAL_KEYWORDS: &[&str] = &[
        "vpn", "tun", "tap", "wintun", "wireguard", "tailscale", "zerotier",
        "virtual", "vethernet", "hyper-v", "vmware", "vbox", "sing-", "clash",
        "xray", "radmin", "hamachi", "nordlynx", "amnezia", "outline", "nekoray", "mihomo",
    ];
    let hay = format!("{name} {desc}").to_ascii_lowercase();
    !VIRTUAL_KEYWORDS.iter().any(|kw| hay.contains(kw))
}

#[cfg(windows)]
pub fn has_wired_ethernet() -> bool {
    use std::ffi::c_void;

    const AF_INET: u32 = 2;
    const GAA_FLAG_INCLUDE_GATEWAYS: u32 = 0x0080;
    const IF_OPER_STATUS_UP: i32 = 1;
    const ERROR_BUFFER_OVERFLOW: u32 = 111;

    #[repr(C)]
    struct SockAddrIn {
        sin_family: u16,
        sin_port: u16,
        sin_addr: [u8; 4],
        sin_zero: [u8; 8],
    }
    #[repr(C)]
    struct SocketAddress {
        lp_sockaddr: *const SockAddrIn,
        i_sockaddr_length: i32,
    }
    #[repr(C)]
    struct IpAdapterUnicastAddress {
        length: u32,
        flags: u32,
        next: *const IpAdapterUnicastAddress,
        address: SocketAddress,
    }
    #[repr(C)]
    struct IpAdapterAddresses {
        length: u32,
        if_index: u32,
        next: *const IpAdapterAddresses,
        adapter_name: *const u8,
        first_unicast_address: *const IpAdapterUnicastAddress,
        first_anycast_address: *const c_void,
        first_multicast_address: *const c_void,
        first_dns_server_address: *const c_void,
        dns_suffix: *const u16,
        description: *const u16,
        friendly_name: *const u16,
        physical_address: [u8; 8],
        physical_address_length: u32,
        flags: u32,
        mtu: u32,
        if_type: u32,
        oper_status: i32,
        ipv6_if_index: u32,
        zone_indices: [u32; 16],
        first_prefix: *const c_void,
        transmit_link_speed: u64,
        receive_link_speed: u64,
        first_wins_server_address: *const c_void,
        first_gateway_address: *const c_void,
    }

    #[link(name = "iphlpapi")]
    extern "system" {
        fn GetAdaptersAddresses(
            family: u32,
            flags: u32,
            reserved: *mut c_void,
            adapter_addresses: *mut IpAdapterAddresses,
            size_pointer: *mut u32,
        ) -> u32;
    }

    unsafe fn wide_to_str(ptr: *const u16) -> String {
        if ptr.is_null() {
            return String::new();
        }
        let mut len = 0usize;
        while *ptr.add(len) != 0 && len < 512 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len))
    }

    unsafe {
        let mut size: u32 = 16384;
        let mut buf: Vec<u8> = vec![0u8; size as usize];
        let mut ret = GetAdaptersAddresses(
            AF_INET,
            GAA_FLAG_INCLUDE_GATEWAYS,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut IpAdapterAddresses,
            &mut size,
        );
        if ret == ERROR_BUFFER_OVERFLOW {
            buf.resize(size as usize, 0);
            ret = GetAdaptersAddresses(
                AF_INET,
                GAA_FLAG_INCLUDE_GATEWAYS,
                std::ptr::null_mut(),
                buf.as_mut_ptr() as *mut IpAdapterAddresses,
                &mut size,
            );
        }
        if ret != 0 {
            return false;
        }

        let mut cur = buf.as_ptr() as *const IpAdapterAddresses;
        while !cur.is_null() {
            let a = &*cur;
            let name = wide_to_str(a.friendly_name);
            let desc = wide_to_str(a.description);
            if is_physical_wired_adapter(
                a.if_type,
                a.oper_status == IF_OPER_STATUS_UP,
                !a.first_gateway_address.is_null(),
                &name,
                &desc,
            ) {
                let mut uni = a.first_unicast_address;
                while !uni.is_null() {
                    let u = &*uni;
                    if !u.address.lp_sockaddr.is_null() {
                        let sa = &*u.address.lp_sockaddr;
                        if sa.sin_family as u32 == AF_INET {
                            let o = sa.sin_addr;
                            let is_link_local = o[0] == 127 || o[0] == 0 || (o[0] == 169 && o[1] == 254);
                            if !is_link_local {
                                return true;
                            }
                        }
                    }
                    uni = u.next;
                }
            }
            cur = a.next;
        }
        false
    }
}

#[cfg(not(windows))]
pub fn has_wired_ethernet() -> bool {
    false
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    assets: Vec<GhAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub available: bool,
    pub download_url: Option<String>,
    pub message: String,
}

fn parse_ver(v: &str) -> (u32, u32, u32) {
    let clean = v.trim().trim_start_matches(['v', 'V']);
    let mut it = clean.split('.').map(|s| s.parse::<u32>().unwrap_or(0));
    (
        it.next().unwrap_or(0),
        it.next().unwrap_or(0),
        it.next().unwrap_or(0),
    )
}

pub fn check_latest_release(is_ru: bool) -> UpdateCheckResult {
    let cur = env!("CARGO_PKG_VERSION").to_string();
    let resp = ureq::get(REPO_LATEST_URL)
        .timeout(Duration::from_secs(10))
        .set("User-Agent", "PulseHUD/1.0")
        .call();

    let rel: GhRelease = match resp {
        Ok(r) => match r.into_json() {
            Ok(v) => v,
            Err(e) => {
                return UpdateCheckResult {
                    current_version: cur,
                    latest_version: String::new(),
                    available: false,
                    download_url: None,
                    message: format!("Parse error: {e}"),
                };
            }
        },
        Err(e) => {
            return UpdateCheckResult {
                current_version: cur,
                latest_version: String::new(),
                available: false,
                download_url: None,
                message: if is_ru {
                    format!("Не удалось проверить релизы: {e}")
                } else {
                    format!("Could not check GitHub Releases: {e}")
                },
            };
        }
    };

    let latest_clean = rel.tag_name.trim_start_matches(['v', 'V']).to_string();
    let available = parse_ver(&latest_clean) > parse_ver(&cur);
    let exe_asset = rel
        .assets
        .into_iter()
        .find(|a| a.name.eq_ignore_ascii_case("pulse-hud.exe"))
        .map(|a| a.browser_download_url);

    let message = if available {
        if is_ru {
            format!("Доступна новая версия v{latest_clean}")
        } else {
            format!("Update available: v{latest_clean}")
        }
    } else if is_ru {
        "У вас последняя версия".to_string()
    } else {
        "You are on the latest version".to_string()
    };

    UpdateCheckResult {
        current_version: cur,
        latest_version: latest_clean,
        available,
        download_url: exe_asset,
        message,
    }
}

pub fn apply_update(is_ru: bool) -> Result<String, String> {
    let check = check_latest_release(is_ru);
    if !check.available {
        return Ok(check.message);
    }
    let url = check
        .download_url
        .ok_or_else(|| "pulse-hud.exe asset missing in release".to_string())?;

    let resp = ureq::get(&url)
        .timeout(Duration::from_secs(60))
        .set("User-Agent", "PulseHUD/1.0")
        .call()
        .map_err(|e| e.to_string())?;

    let mut bytes = Vec::new();
    use std::io::Read;
    resp.into_reader()
        .take(50 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;

    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let new_exe = exe.with_extension("exe.new");
    fs::write(&new_exe, &bytes).map_err(|e| e.to_string())?;

    let script = exe.with_extension("update.cmd");
    let cmd_body = format!(
        "@echo off\r\nping -n 2 127.0.0.1 >nul\r\nmove /Y \"{}\" \"{}\"\r\nstart \"\" \"{}\"\r\ndel \"%~f0\"\r\n",
        new_exe.display(),
        exe.display(),
        exe.display()
    );
    fs::write(&script, cmd_body).map_err(|e| e.to_string())?;

    const CREATE_NO_WINDOW: u32 = 0x08000000;
    Command::new("cmd")
        .args(["/C", &script.to_string_lossy()])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| e.to_string())?;

    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekly_check_respects_7_day_window() {
        let now = 1_800_000_000u64;
        assert!(should_run_weekly_check(0, now));
        assert!(!should_run_weekly_check(now - (WEEKLY_CHECK_INTERVAL_SECS - 1), now));
        assert!(should_run_weekly_check(now - WEEKLY_CHECK_INTERVAL_SECS, now));
        assert!(should_run_weekly_check(now - WEEKLY_CHECK_INTERVAL_SECS - 60, now));
    }

    #[test]
    fn wired_filter_rejects_wifi_and_vpn_adapters() {
        assert!(is_physical_wired_adapter(6, true, true, "Ethernet 2", "Realtek PCIe GbE"));
        assert!(!is_physical_wired_adapter(71, true, true, "Wi-Fi", "Intel Wireless"));
        assert!(!is_physical_wired_adapter(6, true, true, "vEthernet (WSL)", "Hyper-V Virtual"));
        assert!(!is_physical_wired_adapter(6, false, true, "Ethernet", "Realtek PCIe GbE"));
        assert!(!is_physical_wired_adapter(6, true, false, "Ethernet", "Realtek PCIe GbE"));
    }
}
