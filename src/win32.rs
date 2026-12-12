#![allow(non_snake_case, non_camel_case_types)]

use serde::Serialize;
use std::ffi::c_void;
use std::mem;
use std::ptr;
use std::sync::atomic::{AtomicIsize, Ordering};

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
pub const WAKE_ACK_MAGIC: usize = 0x5055_4C53;

const SMTO_BLOCK: u32 = 0x0001;
const SMTO_ABORTIFHUNG: u32 = 0x0002;
const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
const PROCESS_TERMINATE: u32 = 0x0001;
const SYNCHRONIZE: u32 = 0x0010_0000;

const MONITOR_DEFAULTTONEAREST: u32 = 2;
const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const HKEY_CURRENT_USER: isize = -2147483647i32 as isize;
const KEY_SET_VALUE: u32 = 0x0002;
const KEY_QUERY_VALUE: u32 = 0x0001;
const REG_SZ: u32 = 1;
const ERROR_ALREADY_EXISTS: u32 = 183;
const UOI_NAME: i32 = 2;
const ASFW_ANY: u32 = 0xFFFF_FFFF;
const CF_DIB: u32 = 8;
const GMEM_MOVEABLE: u32 = 0x0002;
const BI_RGB: u32 = 0;

#[repr(C)]
struct BITMAPINFOHEADER {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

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
    pub fn AllowSetForegroundWindow(dw_process_id: u32) -> i32;
    pub fn GetWindowThreadProcessId(hwnd: isize, lpdw_process_id: *mut u32) -> u32;
    pub fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> isize;
    pub fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
    pub fn GetThreadDesktop(dw_thread_id: u32) -> isize;
    pub fn GetUserObjectInformationW(
        h_obj: isize,
        n_index: i32,
        pv_info: *mut c_void,
        n_length: u32,
        lpn_length_needed: *mut u32,
    ) -> i32;
    pub fn IsIconic(hwnd: isize) -> i32;
    pub fn BringWindowToTop(hwnd: isize) -> i32;
    pub fn SendMessageTimeoutW(
        hwnd: isize,
        msg: u32,
        wparam: usize,
        lparam: isize,
        fu_flags: u32,
        u_timeout: u32,
        lpdw_result: *mut usize,
    ) -> isize;
    fn OpenClipboard(hwnd_new_owner: isize) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(u_format: u32, h_mem: isize) -> isize;
    fn RegisterClipboardFormatW(lpsz_format: *const u16) -> u32;
    fn GetDC(hwnd: isize) -> isize;
    fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
    fn IsWindowVisible(hwnd: isize) -> i32;
}

#[repr(C)]
struct BITMAPINFO {
    bmi_header: BITMAPINFOHEADER,
    bmi_colors: [u32; 1],
}

const SRCCOPY: u32 = 0x00CC_0020;
const DIB_RGB_COLORS: u32 = 0;
const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: isize) -> isize;
    fn DeleteDC(hdc: isize) -> i32;
    fn CreateDIBSection(
        hdc: isize,
        pbmi: *const BITMAPINFO,
        usage: u32,
        ppv_bits: *mut *mut c_void,
        h_section: isize,
        offset: u32,
    ) -> isize;
    fn SelectObject(hdc: isize, h: isize) -> isize;
    fn BitBlt(
        hdc: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdc_src: isize,
        x1: i32,
        y1: i32,
        rop: u32,
    ) -> i32;
    fn DeleteObject(ho: isize) -> i32;
}

#[repr(C)]
struct PROCESSENTRY32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
    fn CreateMutexW(
        lp_mutex_attributes: *const c_void,
        b_initial_owner: i32,
        lp_name: *const u16,
    ) -> isize;
    fn CloseHandle(h_object: isize) -> i32;
    fn GetCurrentProcessId() -> u32;
    fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> isize;
    fn Process32FirstW(h_snapshot: isize, lppe: *mut PROCESSENTRY32W) -> i32;
    fn Process32NextW(h_snapshot: isize, lppe: *mut PROCESSENTRY32W) -> i32;
    fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32) -> isize;
    fn TerminateProcess(h_process: isize, u_exit_code: u32) -> i32;
    fn WaitForSingleObject(h_handle: isize, dw_milliseconds: u32) -> u32;
    fn GetLastError() -> u32;
    fn GetCurrentThreadId() -> u32;
    fn GetModuleHandleW(lp_module_name: *const u16) -> isize;
    fn GetProcAddress(hmodule: isize, lp_proc_name: *const u8) -> *const c_void;
    fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> isize;
    fn GlobalLock(h_mem: isize) -> *mut u8;
    fn GlobalUnlock(h_mem: isize) -> i32;
    fn GlobalFree(h_mem: isize) -> isize;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: isize,
        dw_attribute: u32,
        pv_attribute: *const c_void,
        cb_attribute: u32,
    ) -> i32;
    fn DwmGetWindowAttribute(
        hwnd: isize,
        dw_attribute: u32,
        pv_attribute: *mut c_void,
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

pub fn current_desktop_name() -> String {
    let tid = unsafe { GetCurrentThreadId() };
    let hdesk = unsafe { GetThreadDesktop(tid) };
    if hdesk == 0 {
        return "default".to_string();
    }
    let mut buf = [0u16; 256];
    let mut needed: u32 = 0;
    let ok = unsafe {
        GetUserObjectInformationW(
            hdesk,
            UOI_NAME,
            buf.as_mut_ptr() as *mut c_void,
            (buf.len() * mem::size_of::<u16>()) as u32,
            &mut needed,
        )
    };
    if ok == 0 {
        return "default".to_string();
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let s = String::from_utf16_lossy(&buf[..len]).trim().to_ascii_lowercase();
    if s.is_empty() {
        "default".to_string()
    } else {
        s
    }
}

pub struct SingleInstanceGuard(isize);

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

pub fn ensure_single_instance() -> Option<SingleInstanceGuard> {
    let name = to_utf16z("Local\\PulseHUD_SingleInstance_v1");
    let handle = unsafe { CreateMutexW(ptr::null(), 1, name.as_ptr()) };
    let err = unsafe { GetLastError() };
    if handle != 0 && err == ERROR_ALREADY_EXISTS {
        unsafe {
            CloseHandle(handle);
        }
        None
    } else if handle != 0 {
        Some(SingleInstanceGuard(handle))
    } else {
        Some(SingleInstanceGuard(0))
    }
}

/// Pings the running PulseHUD instance via its dedicated tray window and waits for UI acknowledgment.
/// Returns `true` only if the main UI thread actively processed the wake request.
pub fn wake_existing_instance() -> bool {
    let tray_class = to_utf16z("PulseHUD_TrayClass");
    let tray_title = to_utf16z("PulseHUD_Tray");
    let tray_hwnd = unsafe { FindWindowW(tray_class.as_ptr(), tray_title.as_ptr()) };
    if tray_hwnd == 0 {
        return false;
    }

    let mut pid: u32 = 0;
    unsafe {
        GetWindowThreadProcessId(tray_hwnd, &mut pid);
        if pid != 0 {
            AllowSetForegroundWindow(pid);
        }
    }

    let mut result: usize = 0;
    let ok = unsafe {
        SendMessageTimeoutW(
            tray_hwnd,
            WM_USER_WAKE,
            0,
            0,
            SMTO_BLOCK | SMTO_ABORTIFHUNG,
            2500,
            &mut result,
        )
    };
    ok != 0 && result == WAKE_ACK_MAGIC
}

/// Terminates any stale/hung processes with the same executable filename so relaunch succeeds cleanly.
pub fn terminate_stale_instances() -> usize {
    let target_name = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()))
        .unwrap_or_else(|| "pulse-hud.exe".to_string());
    let self_pid = unsafe { GetCurrentProcessId() };

    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snap == -1 || snap == 0 {
        return 0;
    }

    let mut entry: PROCESSENTRY32W = unsafe { mem::zeroed() };
    entry.dw_size = mem::size_of::<PROCESSENTRY32W>() as u32;
    let mut killed = 0usize;

    let mut has_item = unsafe { Process32FirstW(snap, &mut entry) } != 0;
    while has_item {
        let len = entry
            .sz_exe_file
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(entry.sz_exe_file.len());
        let proc_name = String::from_utf16_lossy(&entry.sz_exe_file[..len]).to_ascii_lowercase();
        if entry.th32_process_id != self_pid && proc_name == target_name {
            let h = unsafe { OpenProcess(PROCESS_TERMINATE | SYNCHRONIZE, 0, entry.th32_process_id) };
            if h != 0 {
                unsafe {
                    TerminateProcess(h, 1);
                    WaitForSingleObject(h, 3000);
                    CloseHandle(h);
                }
                killed += 1;
            }
        }
        has_item = unsafe { Process32NextW(snap, &mut entry) } != 0;
    }

    unsafe {
        CloseHandle(snap);
    }
    killed
}

pub fn bring_window_to_front(hwnd: isize, keep_topmost: bool, preserve_maximized: bool) {
    unsafe {
        AllowSetForegroundWindow(ASFW_ANY);
        if IsIconic(hwnd) != 0 || !preserve_maximized {
            ShowWindow(hwnd, SW_RESTORE);
        } else {
            ShowWindow(hwnd, SW_SHOW);
        }
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
        );
        if !keep_topmost {
            SetWindowPos(
                hwnd,
                HWND_NOTOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
        }
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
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

pub fn build_cf_dib_from_rgba(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let hdr_size = mem::size_of::<BITMAPINFOHEADER>();
    let img_bytes = (width as usize) * (height as usize) * 4;
    let mut dib = Vec::with_capacity(hdr_size + img_bytes);

    let hdr = BITMAPINFOHEADER {
        bi_size: hdr_size as u32,
        bi_width: width as i32,
        bi_height: height as i32, // positive = bottom-up DIB
        bi_planes: 1,
        bi_bit_count: 32,
        bi_compression: BI_RGB,
        bi_size_image: img_bytes as u32,
        bi_x_pels_per_meter: 0,
        bi_y_pels_per_meter: 0,
        bi_clr_used: 0,
        bi_clr_important: 0,
    };
    let hdr_slice = unsafe { std::slice::from_raw_parts(&hdr as *const _ as *const u8, hdr_size) };
    dib.extend_from_slice(hdr_slice);

    let row_bytes = (width as usize) * 4;
    for dst_y in 0..(height as usize) {
        let src_y = (height as usize) - 1 - dst_y;
        let row_start = src_y * row_bytes;
        for x in 0..(width as usize) {
            let p = row_start + x * 4;
            if p + 3 < rgba.len() {
                dib.push(rgba[p + 2]); // B
                dib.push(rgba[p + 1]); // G
                dib.push(rgba[p]);     // R
                dib.push(rgba[p + 3]); // A
            } else {
                dib.extend_from_slice(&[0, 0, 0, 255]);
            }
        }
    }
    dib
}

unsafe fn alloc_hglobal(bytes: &[u8]) -> Option<isize> {
    if bytes.is_empty() {
        return None;
    }
    let h = GlobalAlloc(GMEM_MOVEABLE, bytes.len());
    if h == 0 {
        return None;
    }
    let p = GlobalLock(h);
    if p.is_null() {
        GlobalFree(h);
        return None;
    }
    ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
    GlobalUnlock(h);
    Some(h)
}

pub fn copy_png_to_clipboard(png_bytes: &[u8]) -> Result<(), String> {
    let img = image::load_from_memory_with_format(png_bytes, image::ImageFormat::Png)
        .map_err(|e| format!("PNG decode failed: {e}"))?
        .to_rgba8();
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return Err("Empty PNG image".to_string());
    }
    let dib = build_cf_dib_from_rgba(w, h, img.as_raw());

    unsafe {
        let h_dib = alloc_hglobal(&dib).ok_or_else(|| "GlobalAlloc CF_DIB failed".to_string())?;
        let h_png = alloc_hglobal(png_bytes);

        let mut opened = false;
        for attempt in 0..4 {
            if OpenClipboard(0) != 0 {
                opened = true;
                break;
            }
            if attempt < 3 {
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
        }
        if !opened {
            GlobalFree(h_dib);
            if let Some(hp) = h_png {
                GlobalFree(hp);
            }
            return Err("OpenClipboard failed".to_string());
        }

        EmptyClipboard();
        let res_dib = SetClipboardData(CF_DIB, h_dib);
        if res_dib == 0 {
            GlobalFree(h_dib);
        }
        if let Some(hp) = h_png {
            let cf_png = RegisterClipboardFormatW(to_utf16z("PNG").as_ptr());
            if cf_png != 0 {
                if SetClipboardData(cf_png, hp) == 0 {
                    GlobalFree(hp);
                }
            } else {
                GlobalFree(hp);
            }
        }
        CloseClipboard();

        if res_dib == 0 {
            Err("SetClipboardData(CF_DIB) failed".to_string())
        } else {
            Ok(())
        }
    }
}

static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);

pub fn set_main_hwnd(hwnd: isize) {
    MAIN_HWND.store(hwnd, Ordering::Release);
}

pub fn get_main_hwnd() -> isize {
    MAIN_HWND.load(Ordering::Acquire)
}

pub fn bgra_to_opaque_rgba(bgra: &[u8]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(bgra.len());
    for chunk in bgra.chunks_exact(4) {
        rgba.push(chunk[2]); // R
        rgba.push(chunk[1]); // G
        rgba.push(chunk[0]); // B
        rgba.push(255);      // A opaque
    }
    rgba
}

pub fn encode_rgba_to_png(width: u32, height: u32, rgba: Vec<u8>) -> Result<Vec<u8>, String> {
    let img = image::RgbaImage::from_raw(width, height, rgba)
        .ok_or_else(|| "Invalid RGBA buffer dimensions".to_string())?;
    let mut out = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut out);
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| format!("PNG encode failed: {e}"))?;
    Ok(out)
}

pub fn capture_window_png(hwnd: isize) -> Result<Vec<u8>, String> {
    if hwnd == 0 {
        return Err("Main window handle not initialized".to_string());
    }
    unsafe {
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return Err("Main window is hidden or minimized".to_string());
        }

        let mut rect = RECT::default();
        let dwm_ok = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut rect as *mut _ as *mut c_void,
            mem::size_of::<RECT>() as u32,
        ) == 0;
        if !dwm_ok && GetWindowRect(hwnd, &mut rect) == 0 {
            return Err("Failed to query window bounds".to_string());
        }

        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        if width <= 0 || height <= 0 {
            return Err("Window has empty dimensions".to_string());
        }

        let hdc_screen = GetDC(0);
        if hdc_screen == 0 {
            return Err("GetDC(0) failed".to_string());
        }
        let hdc_mem = CreateCompatibleDC(hdc_screen);
        if hdc_mem == 0 {
            ReleaseDC(0, hdc_screen);
            return Err("CreateCompatibleDC failed".to_string());
        }

        let bmi = BITMAPINFO {
            bmi_header: BITMAPINFOHEADER {
                bi_size: mem::size_of::<BITMAPINFOHEADER>() as u32,
                bi_width: width,
                bi_height: -height, // top-down DIB
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: BI_RGB,
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            bmi_colors: [0],
        };

        let mut bits_ptr: *mut c_void = ptr::null_mut();
        let hbm = CreateDIBSection(hdc_mem, &bmi, DIB_RGB_COLORS, &mut bits_ptr, 0, 0);
        if hbm == 0 || bits_ptr.is_null() {
            if hbm != 0 {
                DeleteObject(hbm);
            }
            DeleteDC(hdc_mem);
            ReleaseDC(0, hdc_screen);
            return Err("CreateDIBSection failed".to_string());
        }

        let old_obj = SelectObject(hdc_mem, hbm);
        let blt_ok = BitBlt(
            hdc_mem,
            0,
            0,
            width,
            height,
            hdc_screen,
            rect.left,
            rect.top,
            SRCCOPY,
        ) != 0;

        let total_bytes = (width as usize) * (height as usize) * 4;
        let bgra = if blt_ok {
            std::slice::from_raw_parts(bits_ptr as *const u8, total_bytes).to_vec()
        } else {
            Vec::new()
        };

        SelectObject(hdc_mem, old_obj);
        DeleteObject(hbm);
        DeleteDC(hdc_mem);
        ReleaseDC(0, hdc_screen);

        if !blt_ok {
            return Err("BitBlt screen capture failed".to_string());
        }

        let rgba = bgra_to_opaque_rgba(&bgra);
        encode_rgba_to_png(width as u32, height as u32, rgba)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        bgra_to_opaque_rgba, build_cf_dib_from_rgba, current_desktop_name, encode_rgba_to_png,
    };

    #[test]
    fn current_desktop_name_is_non_empty_lowercase() {
        let name = current_desktop_name();
        assert!(!name.is_empty());
        assert_eq!(name, name.to_ascii_lowercase());
    }

    #[test]
    fn build_cf_dib_packs_header_and_bottom_up_bgra() {
        // 1x2 RGBA: top row red (255,0,0,255), bottom row blue (0,0,255,255)
        let rgba = [255, 0, 0, 255, 0, 0, 255, 255];
        let dib = build_cf_dib_from_rgba(1, 2, &rgba);
        assert_eq!(dib.len(), 40 + 8);
        assert_eq!(u32::from_le_bytes(dib[0..4].try_into().unwrap()), 40);
        assert_eq!(i32::from_le_bytes(dib[4..8].try_into().unwrap()), 1);
        assert_eq!(i32::from_le_bytes(dib[8..12].try_into().unwrap()), 2);
        // First DIB row must be bottom row (blue RGBA -> BGRA = [255,0,0,255])
        assert_eq!(&dib[40..44], &[255, 0, 0, 255]);
        // Second DIB row must be top row (red RGBA -> BGRA = [0,0,255,255])
        assert_eq!(&dib[44..48], &[0, 0, 255, 255]);
    }

    #[test]
    fn bgra_to_opaque_rgba_and_png_roundtrip() {
        // BGRA pixel with alpha=0 (typical screen BitBlt artifact)
        let bgra = [0x11u8, 0x22, 0x33, 0x00, 0xAA, 0xBB, 0xCC, 0x80];
        let rgba = bgra_to_opaque_rgba(&bgra);
        assert_eq!(rgba, vec![0x33, 0x22, 0x11, 255, 0xCC, 0xBB, 0xAA, 255]);

        let png = encode_rgba_to_png(2, 1, rgba).unwrap();
        assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        let decoded = image::load_from_memory_with_format(&png, image::ImageFormat::Png)
            .unwrap()
            .to_rgba8();
        assert_eq!(decoded.dimensions(), (2, 1));
        assert_eq!(decoded.get_pixel(0, 0).0, [0x33, 0x22, 0x11, 255]);
        assert_eq!(decoded.get_pixel(1, 0).0, [0xCC, 0xBB, 0xAA, 255]);
    }
}
