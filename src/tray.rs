#![allow(non_snake_case, non_camel_case_types)]

use crate::win32::{list_monitors, to_utf16z, PostMessageW, WAKE_ACK_MAGIC, WM_USER_WAKE};
use std::mem;
use std::ptr;
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tao::event_loop::EventLoopProxy;

#[derive(Debug, Clone)]
pub enum AppEvent {
    ShowWindow(u64),
    ToggleShowHide,
    HideWindow,
    MoveToMonitor(usize),
    ToggleFullscreen(Option<bool>),
    ToggleAlwaysOnTop(Option<bool>),
    DragWindow,
    RefreshNow,
    OpenInBrowser,
    OpenUrl(String),
    OpenExtensionDir,
    MinimizeWindow,
    ToggleMaximize,
    QuitApp,
}

static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
static WAKE_SEQ: AtomicU64 = AtomicU64::new(0);
static WAKE_ACK: AtomicU64 = AtomicU64::new(0);

pub fn ack_wake(token: u64) {
    WAKE_ACK.fetch_max(token, Ordering::Release);
}

pub fn trigger_ui_wake(proxy: &EventLoopProxy<AppEvent>, timeout_ms: u64) -> bool {
    let token = WAKE_SEQ.fetch_add(1, Ordering::AcqRel) + 1;
    if proxy.send_event(AppEvent::ShowWindow(token)).is_err() {
        return false;
    }
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    while Instant::now() < deadline {
        if WAKE_ACK.load(Ordering::Acquire) >= token {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

pub fn shutdown_tray() {
    let hwnd = TRAY_HWND.swap(0, Ordering::AcqRel);
    if hwnd != 0 {
        let mut nid: NOTIFYICONDATAW = unsafe { mem::zeroed() };
        nid.cb_size = mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hwnd = hwnd;
        nid.u_id = 1;
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &mut nid);
            PostMessageW(hwnd, WM_DESTROY, 0, 0);
        }
    }
}

const WM_APP_TRAY: u32 = 0x8000 + 1;
const WM_DESTROY: u32 = 0x0002;
const WM_COMMAND: u32 = 0x0111;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const IDC_ARROW: usize = 32512;
const NIM_ADD: u32 = 0;
const NIM_MODIFY: u32 = 1;
const NIM_DELETE: u32 = 2;
const NIF_MESSAGE: u32 = 0x01;
const NIF_ICON: u32 = 0x02;
const NIF_TIP: u32 = 0x04;
const NIF_INFO: u32 = 0x10;
const TPM_RIGHTALIGN: u32 = 0x0008;
const TPM_BOTTOMALIGN: u32 = 0x0020;
const TPM_RETURNCMD: u32 = 0x0100;
const MF_STRING: u32 = 0x0000;
const MF_SEPARATOR: u32 = 0x0800;

const CMD_SHOW_HIDE: usize = 1001;
const CMD_FULLSCREEN: usize = 1002;
const CMD_REFRESH: usize = 1003;
const CMD_OPEN_BROWSER: usize = 1004;
const CMD_QUIT: usize = 1005;
const CMD_MON_BASE: usize = 2000;

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: extern "system" fn(isize, u32, usize, isize) -> isize,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: isize,
    h_icon: isize,
    h_cursor: isize,
    hbr_background: isize,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: isize,
}

#[repr(C)]
struct MSG {
    hwnd: isize,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt_x: i32,
    pt_y: i32,
}

#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct NOTIFYICONDATAW {
    cb_size: u32,
    hwnd: isize,
    u_id: u32,
    u_flags: u32,
    u_callback_message: u32,
    h_icon: isize,
    sz_tip: [u16; 128],
    dw_state: u32,
    dw_state_mask: u32,
    sz_info: [u16; 256],
    u_timeout_or_version: u32,
    sz_info_title: [u16; 64],
    dw_info_flags: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> isize;
}

#[link(name = "user32")]
extern "system" {
    fn LoadCursorW(hinstance: isize, lp_cursor_name: usize) -> isize;
    fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: isize,
        menu: isize,
        instance: isize,
        param: isize,
    ) -> isize;
    fn DefWindowProcW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn GetMessageW(lp_msg: *mut MSG, hwnd: isize, min: u32, max: u32) -> i32;
    fn TranslateMessage(lp_msg: *const MSG) -> i32;
    fn DispatchMessageW(lp_msg: *const MSG) -> isize;
    fn RegisterWindowMessageW(lp_string: *const u16) -> u32;
    fn CreateIconFromResourceEx(
        presbits: *const u8,
        dw_res_size: u32,
        f_icon: i32,
        dw_ver: u32,
        cx_desired: i32,
        cy_desired: i32,
        flags: u32,
    ) -> isize;
    fn CreatePopupMenu() -> isize;
    fn AppendMenuW(hmenu: isize, uflags: u32, uid_new_item: usize, lp_new_item: *const u16) -> i32;
    fn TrackPopupMenu(
        hmenu: isize,
        uflags: u32,
        x: i32,
        y: i32,
        nreserved: i32,
        hwnd: isize,
        prc_rect: *const u8,
    ) -> i32;
    fn DestroyMenu(hmenu: isize) -> i32;
    fn GetCursorPos(lp_point: *mut POINT) -> i32;
    fn SetForegroundWindow(hwnd: isize) -> i32;
    fn GetWindowLongPtrW(hwnd: isize, n_index: i32) -> isize;
    fn SetWindowLongPtrW(hwnd: isize, n_index: i32, dw_new_long: isize) -> isize;
    fn PostQuitMessage(exit_code: i32);
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(dw_message: u32, lp_data: *mut NOTIFYICONDATAW) -> i32;
}

const GWLP_USERDATA: i32 = -21;

struct TrayCtx {
    proxy: EventLoopProxy<AppEvent>,
    is_ru: bool,
    taskbar_created_msg: u32,
    hicon: isize,
}

fn create_transparent_tray_icon(size: usize) -> isize {
    let mut bgra = vec![0u8; size * size * 4];
    let scale = 32.0 / size as f32;
    let pts = [
        (2.5f32, 18.0f32),
        (8.0, 18.0),
        (11.8, 7.5),
        (16.6, 25.0),
        (20.6, 13.5),
        (23.5, 18.0),
        (29.5, 18.0),
    ];

    for y in 0..size {
        for x in 0..size {
            let px = (x as f32 + 0.5) * scale;
            let py = (y as f32 + 0.5) * scale;
            let mut min_d = 99.0f32;
            for seg in pts.windows(2) {
                let pax = px - seg[0].0;
                let pay = py - seg[0].1;
                let bax = seg[1].0 - seg[0].0;
                let bay = seg[1].1 - seg[0].1;
                let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay)).clamp(0.0, 1.0);
                let d = (pax - bax * h).hypot(pay - bay * h) - 1.75;
                if d < min_d {
                    min_d = d;
                }
            }
            let d_dot = (px - 26.0).hypot(py - 8.0) - 2.9;

            let dst_y = size - 1 - y;
            let idx = (dst_y * size + x) * 4;
            if d_dot < 0.7 {
                let a = ((0.7 - d_dot) / 1.4).clamp(0.0, 1.0);
                bgra[idx] = 250;
                bgra[idx + 1] = 139;
                bgra[idx + 2] = 167;
                bgra[idx + 3] = (a * 255.0) as u8;
            } else if min_d < 0.7 {
                let a = ((0.7 - min_d) / 1.4).clamp(0.0, 1.0);
                bgra[idx] = 212;
                bgra[idx + 1] = 234;
                bgra[idx + 2] = 94;
                bgra[idx + 3] = (a * 255.0) as u8;
            }
        }
    }

    let and_row = (size.div_ceil(32)) * 4;
    let mut dib = Vec::with_capacity(40 + bgra.len() + and_row * size);
    dib.extend_from_slice(&40u32.to_le_bytes());
    dib.extend_from_slice(&(size as i32).to_le_bytes());
    dib.extend_from_slice(&((size * 2) as i32).to_le_bytes());
    dib.extend_from_slice(&1u16.to_le_bytes());
    dib.extend_from_slice(&32u16.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&((bgra.len() + and_row * size) as u32).to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&bgra);
    dib.resize(dib.len() + and_row * size, 0);

    unsafe {
        CreateIconFromResourceEx(
            dib.as_ptr(),
            dib.len() as u32,
            1,
            0x00030000,
            size as i32,
            size as i32,
            0,
        )
    }
}

fn fill_utf16_fixed<const N: usize>(buf: &mut [u16; N], text: &str) {
    buf.fill(0);
    for (i, u) in text.encode_utf16().take(N - 1).enumerate() {
        buf[i] = u;
    }
}

fn add_tray_icon(hwnd: isize, hicon: isize) {
    let mut nid: NOTIFYICONDATAW = unsafe { mem::zeroed() };
    nid.cb_size = mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hwnd = hwnd;
    nid.u_id = 1;
    nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.u_callback_message = WM_APP_TRAY;
    nid.h_icon = hicon;
    fill_utf16_fixed(&mut nid.sz_tip, "PulseHUD");
    unsafe {
        Shell_NotifyIconW(NIM_ADD, &mut nid);
    }
}

pub fn show_tray_balloon(title: &str, body: &str) {
    let hwnd = TRAY_HWND.load(Ordering::Relaxed);
    if hwnd == 0 {
        return;
    }
    let mut nid: NOTIFYICONDATAW = unsafe { mem::zeroed() };
    nid.cb_size = mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hwnd = hwnd;
    nid.u_id = 1;
    nid.u_flags = NIF_INFO;
    nid.dw_info_flags = 1; // NIIF_INFO
    fill_utf16_fixed(&mut nid.sz_info_title, title);
    fill_utf16_fixed(&mut nid.sz_info, body);
    unsafe {
        Shell_NotifyIconW(NIM_MODIFY, &mut nid);
    }
}

fn show_context_menu(hwnd: isize, ctx: &TrayCtx) {
    let hmenu = unsafe { CreatePopupMenu() };
    if hmenu == 0 {
        return;
    }
    let show_lbl = to_utf16z(if ctx.is_ru { "Показать / Скрыть" } else { "Show / Hide" });
    let fs_lbl = to_utf16z(if ctx.is_ru { "Полноэкранный HUD (F11)" } else { "Fullscreen HUD (F11)" });
    let ref_lbl = to_utf16z(if ctx.is_ru { "Обновить данные" } else { "Refresh Now" });
    let web_lbl = to_utf16z(if ctx.is_ru { "Открыть в браузере" } else { "Open in Browser" });
    let quit_lbl = to_utf16z(if ctx.is_ru { "Выход" } else { "Quit" });

    unsafe {
        AppendMenuW(hmenu, MF_STRING, CMD_SHOW_HIDE, show_lbl.as_ptr());
        AppendMenuW(hmenu, MF_STRING, CMD_FULLSCREEN, fs_lbl.as_ptr());
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        for m in list_monitors() {
            let lbl = if ctx.is_ru {
                format!("Экран #{} ({}×{})", m.id + 1, m.width, m.height)
            } else {
                format!("Display #{} ({}×{})", m.id + 1, m.width, m.height)
            };
            let w = to_utf16z(&lbl);
            AppendMenuW(hmenu, MF_STRING, CMD_MON_BASE + m.id, w.as_ptr());
        }
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(hmenu, MF_STRING, CMD_REFRESH, ref_lbl.as_ptr());
        AppendMenuW(hmenu, MF_STRING, CMD_OPEN_BROWSER, web_lbl.as_ptr());
        AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(hmenu, MF_STRING, CMD_QUIT, quit_lbl.as_ptr());

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            hmenu,
            TPM_RIGHTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
            pt.x,
            pt.y,
            0,
            hwnd,
            ptr::null(),
        ) as usize;
        DestroyMenu(hmenu);

        if cmd == CMD_SHOW_HIDE {
            let _ = ctx.proxy.send_event(AppEvent::ToggleShowHide);
        } else if cmd == CMD_FULLSCREEN {
            let _ = ctx.proxy.send_event(AppEvent::ToggleFullscreen(None));
        } else if cmd == CMD_REFRESH {
            let _ = ctx.proxy.send_event(AppEvent::RefreshNow);
        } else if cmd == CMD_OPEN_BROWSER {
            let _ = ctx.proxy.send_event(AppEvent::OpenInBrowser);
        } else if cmd == CMD_QUIT {
            let _ = ctx.proxy.send_event(AppEvent::QuitApp);
        } else if cmd >= CMD_MON_BASE && cmd < CMD_MON_BASE + 32 {
            let _ = ctx.proxy.send_event(AppEvent::MoveToMonitor(cmd - CMD_MON_BASE));
        }
    }
}

extern "system" fn tray_wnd_proc(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
    if ptr != 0 {
        let ctx = unsafe { &*(ptr as *const TrayCtx) };
        if msg == ctx.taskbar_created_msg {
            add_tray_icon(hwnd, ctx.hicon);
            return 0;
        }
        if msg == WM_USER_WAKE {
            add_tray_icon(hwnd, ctx.hicon);
            if trigger_ui_wake(&ctx.proxy, 1500) {
                return WAKE_ACK_MAGIC as isize;
            }
            return 0;
        }
        if msg == WM_APP_TRAY {
            let mouse_msg = lparam as u32;
            if mouse_msg == WM_LBUTTONUP {
                let _ = ctx.proxy.send_event(AppEvent::ToggleShowHide);
                return 0;
            } else if mouse_msg == WM_RBUTTONUP {
                show_context_menu(hwnd, ctx);
                return 0;
            }
        }
        if msg == WM_DESTROY {
            let mut nid: NOTIFYICONDATAW = unsafe { mem::zeroed() };
            nid.cb_size = mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hwnd = hwnd;
            nid.u_id = 1;
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &mut nid);
                PostQuitMessage(0);
            }
            return 0;
        }
        let _ = (wparam, WM_COMMAND);
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

pub fn spawn_tray(proxy: EventLoopProxy<AppEvent>, is_ru: bool) {
    std::thread::spawn(move || {
        let class_name = to_utf16z("PulseHUD_TrayClass");
        let hinst = unsafe { GetModuleHandleW(ptr::null()) };
        let hcursor = unsafe { LoadCursorW(0, IDC_ARROW) };

        let wc = WNDCLASSEXW {
            cb_size: mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfn_wnd_proc: tray_wnd_proc,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: hcursor,
            hbr_background: 0,
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
            h_icon_sm: 0,
        };
        unsafe { RegisterClassExW(&wc) };

        let win_name = to_utf16z("PulseHUD_Tray");
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class_name.as_ptr(),
                win_name.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                hinst,
                0,
            )
        };
        if hwnd == 0 {
            return;
        }

        TRAY_HWND.store(hwnd, Ordering::Relaxed);
        let hicon = create_transparent_tray_icon(32);
        let tc = unsafe { RegisterWindowMessageW(to_utf16z("TaskbarCreated").as_ptr()) };

        let ctx = Box::new(TrayCtx {
            proxy,
            is_ru,
            taskbar_created_msg: tc,
            hicon,
        });
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(ctx) as isize);
        }
        add_tray_icon(hwnd, hicon);

        let mut msg: MSG = unsafe { mem::zeroed() };
        unsafe {
            while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    });
}
