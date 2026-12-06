#![allow(non_snake_case, non_camel_case_types)]

use serde::Serialize;
use std::ffi::c_void;
use std::mem;
use std::ptr;

#[derive(Debug, Clone, Serialize)]
pub struct MonitorInfoDto {
    pub id: usize,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub mon_x: i32,
    pub mon_y: i32,
    pub mon_width: i32,
    pub mon_height: i32,
    pub primary: bool,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
struct MONITORINFOEXW {
    cb_size: u32,
    rc_monitor: RECT,
    rc_work: RECT,
    dw_flags: u32,
    sz_device: [u16; 32],
}

#[repr(C)]
struct ACCENT_POLICY {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32,
    animation_id: u32,
}

#[repr(C)]
struct WINDOWCOMPOSITIONATTRIBDATA {
    attrib: u32,
    pv_data: *mut c_void,
    cb_data: usize,
}

pub const HWND_TOPMOST: isize = -1;
pub const HWND_NOTOPMOST: isize = -2;
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_SHOWWINDOW: u32 = 0x0040;
pub const SW_SHOW: i32 = 5;
pub const SW_RESTORE: i32 = 9;
pub const WM_USER_WAKE: u32 = 0x0400 + 77;

const MONITOR_DEFAULTTONEAREST: u32 = 2;
const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const HKEY_CURRENT_USER: isize = -2147483647i32 as isize;
const KEY_SET_VALUE: u32 = 0x0002;
const KEY_QUERY_VALUE: u32 = 0x0001;
const REG_SZ: u32 = 1;
const ERROR_ALREADY_EXISTS: u32 = 183;

#[link(name = "user32")]
extern "system" {
    fn EnumDisplayMonitors(
        hdc: isize,
        lprc_clip: *const RECT,
        lpfn_enum: extern "system" fn(isize, isize, *mut RECT, isize) -> i32,
        dw_data: isize,
    ) -> i32;
    fn MonitorFromWindow(hwnd: isize, dw_flags: u32) -> isize;
    fn GetMonitorInfoW(hmonitor: isize, lpmi: *mut MONITORINFOEXW) -> i32;
    fn GetWindowRect(hwnd: isize, lp_rect: *mut RECT) -> i32;
    fn SetWindowPos(
        hwnd: isize,
        hwnd_insert_after: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        u_flags: u32,
    ) -> i32;
    pub fn ShowWindow(hwnd: isize, n_cmd_show: i32) -> i32;
    pub fn SetForegroundWindow(hwnd: isize) -> i32;
    pub fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> isize;
    pub fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
    fn CreateMutexW(
        lp_mutex_attributes: *const c_void,
        b_initial_owner: i32,
        lp_name: *const u16,
    ) -> isize;
    fn GetLastError() -> u32;
    fn GetModuleHandleW(lp_module_name: *const u16) -> isize;
    fn GetProcAddress(hmodule: isize, lp_proc_name: *const u8) -> *const c_void;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: isize,
        dw_attribute: u32,
        pv_attribute: *const c_void,
        cb_attribute: u32,
    ) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(
        hkey: isize,
        lp_sub_key: *const u16,
        ul_options: u32,
        sam_desired: u32,
        phk_result: *mut isize,
    ) -> i32;
    fn RegSetValueExW(
        hkey: isize,
        lp_value_name: *const u16,
        reserved: u32,
        dw_type: u32,
        lp_data: *const u8,
        cb_data: u32,
    ) -> i32;
    fn RegDeleteValueW(hkey: isize, lp_value_name: *const u16) -> i32;
    fn RegQueryValueExW(
        hkey: isize,
        lp_value_name: *const u16,
        lp_reserved: *mut u32,
        lp_type: *mut u32,
        lp_data: *mut u8,
        lpcb_data: *mut u32,
    ) -> i32;
    fn RegCloseKey(hkey: isize) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: isize,
        lp_operation: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show_cmd: i32,
    ) -> isize;
}

pub fn to_utf16z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn default_lang_is_ru() -> bool {
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    (lang_id & 0x03FF) == 0x0019
}

pub fn ensure_single_instance() -> Option<isize> {
    let name = to_utf16z("Local\\PulseHUD_SingleInstance_v1");
    let handle = unsafe { CreateMutexW(ptr::null(), 1, name.as_ptr()) };
    let err = unsafe { GetLastError() };
    if handle != 0 && err == ERROR_ALREADY_EXISTS {
        None
    } else {
        Some(handle)
    }
}

pub fn wake_existing_instance() {
    let title = to_utf16z("PulseHUD");
    let hwnd = unsafe { FindWindowW(ptr::null(), title.as_ptr()) };
    if hwnd != 0 {
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
            PostMessageW(hwnd, WM_USER_WAKE, 0, 0);
        }
    }
}

extern "system" fn enum_monitor_cb(
    hmon: isize,
    _hdc: isize,
    _rect: *mut RECT,
    lparam: isize,
) -> i32 {
    let list = unsafe { &mut *(lparam as *mut Vec<(bool, String, RECT, RECT)>) };
    let mut info = MONITORINFOEXW {
        cb_size: mem::size_of::<MONITORINFOEXW>() as u32,
        rc_monitor: RECT::default(),
        rc_work: RECT::default(),
        dw_flags: 0,
        sz_device: [0u16; 32],
    };
    if unsafe { GetMonitorInfoW(hmon, &mut info as *mut _ as *mut _) } != 0 {
        let primary = (info.dw_flags & 1) != 0;
        let len = info
            .sz_device
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(info.sz_device.len());
        let name = String::from_utf16_lossy(&info.sz_device[..len]);
        list.push((primary, name, info.rc_work, info.rc_monitor));
    }
    1
}

pub fn list_monitors() -> Vec<MonitorInfoDto> {
    let mut raw: Vec<(bool, String, RECT, RECT)> = Vec::new();
    unsafe {
        EnumDisplayMonitors(0, ptr::null(), enum_monitor_cb, &mut raw as *mut _ as isize);
    }
    raw.into_iter()
        .enumerate()
        .map(|(idx, (primary, name, work, mon))| MonitorInfoDto {
            id: idx,
            name,
            x: work.left,
            y: work.top,
            width: (work.right - work.left).max(640),
            height: (work.bottom - work.top).max(480),
            mon_x: mon.left,
            mon_y: mon.top,
            mon_width: (mon.right - mon.left).max(640),
            mon_height: (mon.bottom - mon.top).max(480),
            primary,
        })
        .collect()
}

pub fn get_window_rect(hwnd: isize) -> Option<RECT> {
    let mut r = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut r) } != 0 {
        Some(r)
    } else {
        None
    }
}

pub fn current_monitor_rects(hwnd: isize) -> Option<(RECT, RECT)> {
    let hmon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if hmon == 0 {
        return None;
    }
    let mut info = MONITORINFOEXW {
        cb_size: mem::size_of::<MONITORINFOEXW>() as u32,
        rc_monitor: RECT::default(),
        rc_work: RECT::default(),
        dw_flags: 0,
        sz_device: [0u16; 32],
    };
    if unsafe { GetMonitorInfoW(hmon, &mut info as *mut _ as *mut _) } != 0 {
        Some((info.rc_work, info.rc_monitor))
    } else {
        None
    }
}

/// Applies Win10/Win11 Acrylic blur-behind cleanly without triggering native DWM caption buttons.
pub fn apply_frosted_acrylic(hwnd: isize, rounded: bool) {
    unsafe {
        let dark: u32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const c_void,
            mem::size_of::<u32>() as u32,
        );

        let corner_pref: u32 = if rounded { 2 } else { 1 }; // DWMWCP_ROUND : DWMWCP_DONOTROUND
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner_pref as *const _ as *const c_void,
            mem::size_of::<u32>() as u32,
        );

        let user32_name = to_utf16z("user32.dll");
        let hmod = GetModuleHandleW(user32_name.as_ptr());
        if hmod != 0 {
            let proc = GetProcAddress(hmod, b"SetWindowCompositionAttribute\0".as_ptr());
            if !proc.is_null() {
                let func: extern "system" fn(isize, *mut WINDOWCOMPOSITIONATTRIBDATA) -> i32 =
                    mem::transmute(proc);

                // Reset first so DWM drops cached pre-resize / pre-snap Acrylic surfaces cleanly
                let mut disabled = ACCENT_POLICY {
                    accent_state: 0, // ACCENT_DISABLED
                    accent_flags: 0,
                    gradient_color: 0,
                    animation_id: 0,
                };
                let mut reset_data = WINDOWCOMPOSITIONATTRIBDATA {
                    attrib: 19,
                    pv_data: &mut disabled as *mut _ as *mut c_void,
                    cb_data: mem::size_of::<ACCENT_POLICY>(),
                };
                let _ = func(hwnd, &mut reset_data);

                let mut accent = ACCENT_POLICY {
                    accent_state: 4, // ACCENT_ENABLE_ACRYLICBLURBEHIND
                    accent_flags: 2,
                    gradient_color: 0x7A18_100B, // ABGR: ~48% dark smoked navy #0B1018
                    animation_id: 0,
                };
                let mut data = WINDOWCOMPOSITIONATTRIBDATA {
                    attrib: 19, // WCA_ACCENT_POLICY
                    pv_data: &mut accent as *mut _ as *mut c_void,
                    cb_data: mem::size_of::<ACCENT_POLICY>(),
                };
                let _ = func(hwnd, &mut data);
            }
        }
    }
}

pub fn set_always_on_top(hwnd: isize, enabled: bool) {
    let insert_after = if enabled { HWND_TOPMOST } else { HWND_NOTOPMOST };
    unsafe {
        SetWindowPos(
            hwnd,
            insert_after,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
        );
    }
}

pub fn move_window_to_rect(hwnd: isize, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        SetWindowPos(hwnd, 0, x, y, w, h, SWP_NOZORDER | SWP_SHOWWINDOW);
    }
}

pub fn open_shell_target(target: &str) {
    let op = to_utf16z("open");
    let file = to_utf16z(target);
    unsafe {
        ShellExecuteW(0, op.as_ptr(), file.as_ptr(), ptr::null(), ptr::null(), SW_SHOW);
    }
}

pub fn is_autostart_enabled() -> bool {
    let sub = to_utf16z("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let name = to_utf16z("PulseHUD");
    let mut hkey = 0isize;
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_QUERY_VALUE, &mut hkey) } != 0
    {
        return false;
    }
    let mut size: u32 = 0;
    let res = unsafe {
        RegQueryValueExW(
            hkey,
            name.as_ptr(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            &mut size,
        )
    };
    unsafe { RegCloseKey(hkey) };
    res == 0 && size > 0
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let sub = to_utf16z("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let name = to_utf16z("PulseHUD");
    let mut hkey = 0isize;
    let rc = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_SET_VALUE, &mut hkey) };
    if rc != 0 {
        return Err(format!("RegOpenKeyExW failed: {rc}"));
    }

    let result = if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let val = format!("\"{}\" --minimized", exe.display());
        let w = to_utf16z(&val);
        let bytes = unsafe {
            std::slice::from_raw_parts(w.as_ptr() as *const u8, w.len() * mem::size_of::<u16>())
        };
        let r = unsafe {
            RegSetValueExW(hkey, name.as_ptr(), 0, REG_SZ, bytes.as_ptr(), bytes.len() as u32)
        };
        if r == 0 {
            Ok(())
        } else {
            Err(format!("RegSetValueExW failed: {r}"))
        }
    } else {
        let r = unsafe { RegDeleteValueW(hkey, name.as_ptr()) };
        if r == 0 || r == 2 {
            Ok(())
        } else {
            Err(format!("RegDeleteValueW failed: {r}"))
        }
    };

    unsafe { RegCloseKey(hkey) };
    result
}
