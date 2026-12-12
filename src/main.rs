#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autoposter;
mod config;
mod github;
mod poller;
mod server;
mod store;
mod threads;
mod tray;
mod updater;
mod votby;
mod win32;
mod yoomoney;

use crate::config::{load_config, resolve_data_dir, save_config};
use crate::poller::{spawn_poller, RefreshTarget};
use crate::server::spawn_http_server;
use crate::store::load_history;
use crate::tray::{spawn_tray, AppEvent};
use std::path::PathBuf;
use std::sync::{mpsc, Arc, RwLock};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
use tao::window::WindowBuilder;
use wry::{WebContext, WebViewBuilder};

fn encode_query_component(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect()
}

fn try_http_wake(port: u16, desktop: &str) -> bool {
    let encoded = encode_query_component(desktop);
    let url = if encoded.is_empty() {
        format!("http://127.0.0.1:{port}/api/wake")
    } else {
        format!("http://127.0.0.1:{port}/api/wake?desktop={encoded}")
    };
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(2))
        .build();
    matches!(agent.post(&url).call(), Ok(resp) if resp.status() == 200)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let start_minimized = args.iter().any(|a| a == "--minimized" || a == "--tray");

    let _single_mutex = match win32::ensure_single_instance() {
        Some(m) => Some(m),
        None => {
            if win32::wake_existing_instance() {
                return;
            }
            let my_desktop = win32::current_desktop_name();
            let wake_port = load_config(&resolve_data_dir().join("config.json")).port;
            if try_http_wake(wake_port, &my_desktop) {
                return;
            }
            // Existing instance did not respond within timeout (hung/zombie process): reclaim cleanly
            win32::terminate_stale_instances();
            let mut acquired = None;
            for _ in 0..15 {
                if let Some(m) = win32::ensure_single_instance() {
                    acquired = Some(m);
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            acquired
        }
    };

    let data_dir = resolve_data_dir();
    let cfg_path = data_dir.join("config.json");
    let hist_path = data_dir.join("history.json");

    let mut cfg = load_config(&cfg_path);
    if let Some(pos) = args.iter().position(|a| a == "--port") {
        if let Some(p) = args.get(pos + 1).and_then(|s| s.parse::<u16>().ok()) {
            cfg.port = p;
        }
    }

    let is_ru = cfg.lang == "ru";
    let start_fullscreen = cfg.fullscreen_on_start;
    let start_topmost = cfg.always_on_top;
    let start_mon_idx = cfg.default_monitor;

    let cfg_lock = Arc::new(RwLock::new(cfg));
    let hist_lock = Arc::new(RwLock::new(load_history(&hist_path)));

    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let (refresh_tx, refresh_rx) = mpsc::channel::<RefreshTarget>();

    let port = spawn_http_server(
        cfg_lock.clone(),
        cfg_path.clone(),
        hist_lock.clone(),
        hist_path.clone(),
        refresh_tx.clone(),
        proxy.clone(),
    );

    spawn_poller(
        cfg_lock.clone(),
        cfg_path.clone(),
        hist_lock.clone(),
        hist_path.clone(),
        refresh_rx,
    );

    spawn_tray(proxy.clone(), is_ru);

    let monitors = win32::list_monitors();
    let target_mon = monitors
        .get(start_mon_idx)
        .or_else(|| monitors.iter().find(|m| m.primary))
        .or_else(|| monitors.first());

    let (win_x, win_y, win_w, win_h) = if let Some(m) = target_mon {
        if start_fullscreen {
            (m.mon_x, m.mon_y, m.mon_width, m.mon_height)
        } else {
            let w = (m.width - 120).clamp(960, 1440);
            let h = (m.height - 96).clamp(620, 920);
            let x = m.x + (m.width - w) / 2;
            let y = m.y + (m.height - h) / 2;
            (x, y, w, h)
        }
    } else {
        (120, 80, 1280, 800)
    };

    let window = WindowBuilder::new()
        .with_title("PulseHUD")
        .with_decorations(false)
        .with_transparent(true)
        .with_undecorated_shadow(false)
        .with_visible(!start_minimized)
        .with_always_on_top(start_topmost)
        .with_position(LogicalPosition::new(win_x, win_y))
        .with_inner_size(LogicalSize::new(win_w, win_h))
        .with_min_inner_size(LogicalSize::new(900, 560))
        .build(&event_loop)
        .expect("Failed to create PulseHUD window");

    let hwnd = window.hwnd() as isize;
    win32::set_main_hwnd(hwnd);
    win32::apply_frosted_acrylic(hwnd, !start_fullscreen);

    let wv_data_dir = {
        let local = std::env::var("LOCALAPPDATA")
            .unwrap_or_else(|_| data_dir.to_string_lossy().into_owned());
        PathBuf::from(local).join("PulseHUD").join("WebView2")
    };
    let mut web_ctx = WebContext::new(Some(wv_data_dir.clone()));
    let url = format!("http://127.0.0.1:{port}/");

    let _webview = {
        let mut built = None;
        for attempt in 0..6 {
            let drag_proxy = proxy.clone();
            match WebViewBuilder::new_with_web_context(&mut web_ctx)
                .with_url(&url)
                .with_transparent(true)
                .with_ipc_handler(move |req| {
                    if req.body() == "drag" {
                        let _ = drag_proxy.send_event(AppEvent::DragWindow);
                    }
                })
                .build(&window)
            {
                Ok(wv) => {
                    built = Some(wv);
                    break;
                }
                Err(_) if attempt < 5 => {
                    std::thread::sleep(std::time::Duration::from_millis(400));
                    web_ctx = WebContext::new(Some(wv_data_dir.clone()));
                }
                Err(e) => panic!("Failed to initialize WebView2: {e}"),
            }
        }
        built.expect("Failed to initialize WebView2")
    };

    let mut is_fullscreen = start_fullscreen;
    let mut is_maximized = false;
    let mut saved_normal_rect: Option<win32::RECT> = None;
    let mut is_topmost = start_topmost;
    let mut is_visible = !start_minimized;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                window.set_visible(false);
                is_visible = false;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                // If Windows Aero Snap triggered OS SW_MAXIMIZE, immediately convert to clean SetWindowPos bounds
                if !is_maximized && window.is_maximized() {
                    window.set_maximized(false);
                    if saved_normal_rect.is_none() {
                        saved_normal_rect = win32::get_window_rect(hwnd);
                    }
                    if let Some((work, _)) = win32::current_monitor_rects(hwnd) {
                        win32::move_window_to_rect(
                            hwnd,
                            work.left,
                            work.top,
                            work.right - work.left,
                            work.bottom - work.top,
                        );
                    }
                    is_maximized = true;
                    win32::apply_frosted_acrylic(hwnd, false);
                }
            }
            Event::UserEvent(app_ev) => match app_ev {
                AppEvent::ShowWindow(token) => {
                    is_visible = true;
                    window.set_minimized(false);
                    window.set_visible(true);
                    win32::bring_window_to_front(hwnd, is_topmost, is_fullscreen || is_maximized);
                    window.set_focus();
                    win32::apply_frosted_acrylic(hwnd, !(is_fullscreen || is_maximized));
                    tray::ack_wake(token);
                }
                AppEvent::ToggleShowHide => {
                    is_visible = !is_visible;
                    window.set_visible(is_visible);
                    if is_visible {
                        window.set_minimized(false);
                        win32::bring_window_to_front(hwnd, is_topmost, is_fullscreen || is_maximized);
                        window.set_focus();
                        win32::apply_frosted_acrylic(hwnd, !(is_fullscreen || is_maximized));
                    }
                }
                AppEvent::HideWindow => {
                    is_visible = false;
                    window.set_visible(false);
                }
                AppEvent::DragWindow => {
                    if is_maximized || is_fullscreen {
                        is_maximized = false;
                        is_fullscreen = false;
                        win32::apply_frosted_acrylic(hwnd, true);
                    }
                    let _ = window.drag_window();
                }
                AppEvent::MinimizeWindow => {
                    window.set_minimized(true);
                }
                AppEvent::ToggleMaximize => {
                    if is_fullscreen {
                        is_fullscreen = false;
                    }
                    if !is_maximized {
                        if saved_normal_rect.is_none() {
                            saved_normal_rect = win32::get_window_rect(hwnd);
                        }
                        if let Some((work, _)) = win32::current_monitor_rects(hwnd) {
                            win32::move_window_to_rect(
                                hwnd,
                                work.left,
                                work.top,
                                work.right - work.left,
                                work.bottom - work.top,
                            );
                        }
                        is_maximized = true;
                        win32::apply_frosted_acrylic(hwnd, false);
                    } else {
                        is_maximized = false;
                        if let Some(r) = saved_normal_rect.take() {
                            win32::move_window_to_rect(
                                hwnd,
                                r.left,
                                r.top,
                                (r.right - r.left).max(960),
                                (r.bottom - r.top).max(620),
                            );
                        } else if let Some((work, _)) = win32::current_monitor_rects(hwnd) {
                            let mw = work.right - work.left;
                            let mh = work.bottom - work.top;
                            let w = (mw - 120).clamp(960, 1440);
                            let h = (mh - 96).clamp(620, 920);
                            win32::move_window_to_rect(
                                hwnd,
                                work.left + (mw - w) / 2,
                                work.top + (mh - h) / 2,
                                w,
                                h,
                            );
                        }
                        win32::apply_frosted_acrylic(hwnd, true);
                    }
                }
                AppEvent::ToggleFullscreen(val) => {
                    let next = val.unwrap_or(!is_fullscreen);
                    if next {
                        if !is_maximized && saved_normal_rect.is_none() {
                            saved_normal_rect = win32::get_window_rect(hwnd);
                        }
                        if let Some((_, mon)) = win32::current_monitor_rects(hwnd) {
                            win32::move_window_to_rect(
                                hwnd,
                                mon.left,
                                mon.top,
                                mon.right - mon.left,
                                mon.bottom - mon.top,
                            );
                        }
                        is_fullscreen = true;
                        is_maximized = false;
                        win32::apply_frosted_acrylic(hwnd, false);
                    } else {
                        is_fullscreen = false;
                        is_maximized = false;
                        if let Some(r) = saved_normal_rect.take() {
                            win32::move_window_to_rect(
                                hwnd,
                                r.left,
                                r.top,
                                (r.right - r.left).max(960),
                                (r.bottom - r.top).max(620),
                            );
                        } else if let Some((work, _)) = win32::current_monitor_rects(hwnd) {
                            let mw = work.right - work.left;
                            let mh = work.bottom - work.top;
                            let w = (mw - 120).clamp(960, 1440);
                            let h = (mh - 96).clamp(620, 920);
                            win32::move_window_to_rect(
                                hwnd,
                                work.left + (mw - w) / 2,
                                work.top + (mh - h) / 2,
                                w,
                                h,
                            );
                        }
                        win32::apply_frosted_acrylic(hwnd, true);
                    }
                }
                AppEvent::ToggleAlwaysOnTop(val) => {
                    let next = val.unwrap_or(!is_topmost);
                    is_topmost = next;
                    window.set_always_on_top(next);
                    win32::set_always_on_top(hwnd, next);
                }
                AppEvent::MoveToMonitor(mon_idx) => {
                    let mons = win32::list_monitors();
                    if let Some(m) = mons.get(mon_idx) {
                        if is_fullscreen {
                            win32::move_window_to_rect(hwnd, m.mon_x, m.mon_y, m.mon_width, m.mon_height);
                            win32::apply_frosted_acrylic(hwnd, false);
                        } else if is_maximized {
                            win32::move_window_to_rect(hwnd, m.x, m.y, m.width, m.height);
                            win32::apply_frosted_acrylic(hwnd, false);
                        } else {
                            let w = (m.width - 100).clamp(860, m.width);
                            let h = (m.height - 80).clamp(560, m.height);
                            let x = m.x + (m.width - w) / 2;
                            let y = m.y + (m.height - h) / 2;
                            win32::move_window_to_rect(hwnd, x, y, w, h);
                            win32::apply_frosted_acrylic(hwnd, true);
                        }
                        if let Ok(mut c) = cfg_lock.write() {
                            c.default_monitor = mon_idx;
                            let _ = save_config(&cfg_path, &c);
                        }
                    }
                    is_visible = true;
                    window.set_visible(true);
                    window.set_focus();
                }
                AppEvent::RefreshNow => {
                    let _ = refresh_tx.send(RefreshTarget::All);
                }
                AppEvent::OpenInBrowser => {
                    win32::open_shell_target(&url);
                }
                AppEvent::OpenUrl(target) => {
                    if target.starts_with("https://") || target.starts_with("http://") {
                        win32::open_shell_target(&target);
                    }
                }
                AppEvent::OpenExtensionDir => {
                    let mut opened = false;
                    if let Ok(exe) = std::env::current_exe() {
                        for ancestor in exe.ancestors().skip(1).take(4) {
                            let ext_dir = ancestor.join("extension");
                            if ext_dir.exists() {
                                win32::open_shell_target(&ext_dir.to_string_lossy());
                                opened = true;
                                break;
                            }
                        }
                    }
                    if !opened {
                        if let Ok(cwd) = std::env::current_dir() {
                            let ext_dir = cwd.join("extension");
                            if ext_dir.exists() {
                                win32::open_shell_target(&ext_dir.to_string_lossy());
                            }
                        }
                    }
                }
                AppEvent::QuitApp => {
                    tray::shutdown_tray();
                    *control_flow = ControlFlow::Exit;
                    std::process::exit(0);
                }
            },
            _ => {}
        }
    });
}
