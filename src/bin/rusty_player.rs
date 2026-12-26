#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rust_media::installer::{
    install_windows_app, is_installed_in_windows, open_windows_default_apps_settings,
    uninstall_windows_app,
};
use rust_media::media_server::{MediaServer, RegisteredMedia};
use rust_media::updater::{check_for_update, download_and_apply_update, UpdateInfo};
use serde::Deserialize;
use std::env;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant};
use tao::dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Fullscreen, Icon, ResizeDirection, Window, WindowBuilder};
use wry::{DragDropEvent, Rect as WryRect, WebContext, WebViewBuilder};

#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
#[cfg(windows)]
use tao::platform::windows::WindowExtWindows;
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;

const EMBEDDED_ICO: &[u8] = include_bytes!("../../assets/rusty-player.ico");
const EMBEDDED_ICON_64: &[u8] = include_bytes!("../../assets/icon_64.png");

const NORMAL_DEFAULT_W: f64 = 1080.0;
const NORMAL_DEFAULT_H: f64 = 660.0;
const PIP_WIDTH: f64 = 320.0;
const PIP_HEIGHT: f64 = 180.0;

#[cfg(windows)]
mod win32_native {
    use std::ffi::c_void;
    use std::ptr;

    type HWND = *mut c_void;
    type BOOL = i32;
    type HRESULT = i32;

    const GWL_STYLE: i32 = -16;
    const WS_MAXIMIZEBOX: isize = 0x0001_0000;
    const WS_THICKFRAME: isize = 0x0004_0000;
    const SW_RESTORE: i32 = 9;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_FRAMECHANGED: u32 = 0x0020;

    // Windows 11 DWM rounded corners + borderless frame integration
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_DONOTROUND: u32 = 1;
    const DWMWCP_ROUND: u32 = 2;
    const DWMWA_BORDER_COLOR: u32 = 34;
    const DWMWA_COLOR_NONE: u32 = 0xFFFFFFFE;
    const SWP_SHOWWINDOW: u32 = 0x0040;
    const HWND_TOP: HWND = ptr::null_mut();
    const HWND_TOPMOST: HWND = -1isize as HWND;
    const HWND_NOTOPMOST: HWND = -2isize as HWND;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn IsIconic(hwnd: HWND) -> BOOL;
        fn IsZoomed(hwnd: HWND) -> BOOL;
        fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
        fn ShowWindowAsync(hwnd: HWND, cmd: i32) -> BOOL;
        fn SetForegroundWindow(hwnd: HWND) -> BOOL;
        fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: HWND, index: i32, new_long: isize) -> isize;
        fn SetWindowPos(
            hwnd: HWND,
            insert_after: HWND,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> BOOL;
    }

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: HWND,
            attr: u32,
            pv_attr: *const c_void,
            cb_attr: u32,
        ) -> HRESULT;
    }

    pub fn apply_borderless_rounded_window(hwnd_raw: isize) {
        let hwnd = hwnd_raw as HWND;
        unsafe {
            let pref = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&pref as *const u32) as *const c_void,
                std::mem::size_of::<u32>() as u32,
            );
            // Hide the default grey OS hairline border so the Liquid Glass UI merges cleanly
            let no_border = DWMWA_COLOR_NONE;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                (&no_border as *const u32) as *const c_void,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }

    pub fn set_rounded_corners(hwnd_raw: isize, rounded: bool) {
        let hwnd = hwnd_raw as HWND;
        unsafe {
            let pref = if rounded {
                DWMWCP_ROUND
            } else {
                DWMWCP_DONOTROUND
            };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&pref as *const u32) as *const c_void,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }

    /// Synchronously sizes the frameless HWND to cover the exact monitor bounds so Windows
    /// never leaves an unexpanded/transparent area when entering fullscreen.
    pub fn force_fullscreen_rect(hwnd_raw: isize, x: i32, y: i32, w: i32, h: i32) {
        let hwnd = hwnd_raw as HWND;
        unsafe {
            set_rounded_corners(hwnd_raw, false);
            SetWindowPos(
                hwnd,
                HWND_TOP,
                x,
                y,
                w,
                h,
                SWP_FRAMECHANGED | SWP_SHOWWINDOW,
            );
        }
    }

    pub fn is_minimized(hwnd_raw: isize) -> bool {
        unsafe { IsIconic(hwnd_raw as HWND) != 0 }
    }

    pub fn is_maximized(hwnd_raw: isize) -> bool {
        unsafe { IsZoomed(hwnd_raw as HWND) != 0 }
    }

    pub fn restore_window(hwnd_raw: isize) {
        unsafe {
            ShowWindow(hwnd_raw as HWND, SW_RESTORE);
        }
    }

    /// Thread-safe window restore for waking from taskbar minimize on the background watchdog.
    pub fn restore_window_async(hwnd_raw: isize) {
        unsafe {
            ShowWindowAsync(hwnd_raw as HWND, SW_RESTORE);
        }
    }

    /// Synchronously forces the PiP window into a compact Always-on-Top rectangle and strips
    /// maximize/thickframe styles so it always opens small and can never Aero-Snap maximize.
    pub fn force_pip_rect(hwnd_raw: isize, x: i32, y: i32, w: i32, h: i32) {
        let hwnd = hwnd_raw as HWND;
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
            set_rounded_corners(hwnd_raw, true);
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let new_style = style & !(WS_MAXIMIZEBOX | WS_THICKFRAME);
            if new_style != style {
                SetWindowLongPtrW(hwnd, GWL_STYLE, new_style);
            }
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                x,
                y,
                w,
                h,
                SWP_FRAMECHANGED | SWP_SHOWWINDOW,
            );
            SetForegroundWindow(hwnd);
        }
    }

    pub fn clear_topmost(hwnd_raw: isize) {
        let hwnd = hwnd_raw as HWND;
        unsafe {
            SetWindowPos(
                hwnd,
                HWND_NOTOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED,
            );
        }
    }

    /// Strips WS_MAXIMIZEBOX & WS_THICKFRAME in PiP mode so dragging PiP to the top
    /// screen edge in Windows can never trigger Aero Snap maximize.
    pub fn set_snap_maximize_allowed(hwnd_raw: isize, allowed: bool) {
        let hwnd = hwnd_raw as HWND;
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let new_style = if allowed {
                style | WS_MAXIMIZEBOX | WS_THICKFRAME
            } else {
                style & !(WS_MAXIMIZEBOX | WS_THICKFRAME)
            };
            if new_style != style {
                SetWindowLongPtrW(hwnd, GWL_STYLE, new_style);
                SetWindowPos(
                    hwnd,
                    ptr::null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED,
                );
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct IpcMessage {
    cmd: String,
    #[serde(default)]
    dir: Option<String>,
    #[serde(default)]
    is_video_playing: Option<bool>,
}

enum UserEvent {
    Ipc(String),
    DroppedFiles(Vec<PathBuf>),
    AutoPipFromMinimize,
    SettlePipRect,
    UpdateAvailable(UpdateInfo),
    UpdateFinished(Result<bool, String>),
}

struct WindowState {
    pip_mode: bool,
    is_fullscreen: bool,
    was_maximized_before_fs: bool,
    was_maximized_before_pip: bool,
    is_windows_installed: bool,
    is_video_playing: bool,
    last_normal_size: PhysicalSize<u32>,
    last_normal_pos: Option<PhysicalPosition<i32>>,
    pip_cooldown: Option<Instant>,
    available_update: Option<UpdateInfo>,
    update_in_progress: bool,
}

fn sync_webview_bounds(webview: &wry::WebView, width: u32, height: u32) {
    if width == 0 || height == 0 {
        return;
    }
    let _ = webview.set_bounds(WryRect {
        position: wry::dpi::PhysicalPosition::new(0, 0).into(),
        size: wry::dpi::PhysicalSize::new(width, height).into(),
    });
}

fn load_window_icon() -> Option<Icon> {
    let img = image::load_from_memory(EMBEDDED_ICON_64).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

fn is_supported_media_file(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some(
            "mp4"
                | "mkv"
                | "webm"
                | "avi"
                | "mov"
                | "wmv"
                | "flv"
                | "ts"
                | "m4v"
                | "mpg"
                | "mpeg"
                | "ogv"
                | "gif"
                | "mp3"
                | "wav"
                | "flac"
                | "ogg"
                | "opus"
                | "m4a"
                | "aac"
                | "aiff"
        )
    )
}

fn collect_media_paths(inputs: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for path in inputs {
        if path.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&path) {
                for p in entries
                    .filter_map(|e| e.ok().map(|x| x.path()))
                    .filter(|p| is_supported_media_file(p))
                {
                    out.push(p);
                }
            }
        } else if path.is_file() {
            out.push(path);
        }
    }
    out
}

fn eval_load_media(webview: &wry::WebView, items: &[RegisteredMedia], play_first: bool) {
    if items.is_empty() {
        return;
    }
    if let Ok(json) = serde_json::to_string(items) {
        let script = format!("window.__rustyLoadMedia({}, {});", json, play_first);
        let _ = webview.evaluate_script(&script);
    }
}

fn eval_toast(webview: &wry::WebView, msg: &str) {
    if let Ok(json) = serde_json::to_string(msg) {
        let _ = webview.evaluate_script(&format!("window.__rustyToast({});", json));
    }
}

fn compute_pip_physical_rect(window: &Window) -> (i32, i32, u32, u32) {
    let mon = window
        .current_monitor()
        .or_else(|| window.primary_monitor());
    let sf = mon
        .as_ref()
        .map(|m| m.scale_factor())
        .unwrap_or_else(|| window.scale_factor());
    let phys_w = (PIP_WIDTH * sf).round() as u32;
    let phys_h = (PIP_HEIGHT * sf).round() as u32;

    if let Some(m) = mon {
        let mpos = m.position();
        let msz = m.size();
        let pad_x = (20.0 * sf).round() as i32;
        let pad_y = (64.0 * sf).round() as i32;
        let x = (mpos.x + msz.width as i32 - phys_w as i32 - pad_x).max(mpos.x + 16);
        let y = (mpos.y + msz.height as i32 - phys_h as i32 - pad_y).max(mpos.y + 16);
        (x, y, phys_w, phys_h)
    } else {
        (80, 80, phys_w, phys_h)
    }
}

fn enter_pip(
    window: &Window,
    webview: &wry::WebView,
    st: &mut WindowState,
    pip_flag: &AtomicBool,
    proxy: &tao::event_loop::EventLoopProxy<UserEvent>,
) {
    if st.pip_mode {
        return;
    }
    let was_max = window.is_maximized();
    st.was_maximized_before_pip = was_max;
    if !window.is_minimized() && !was_max && !st.is_fullscreen {
        let sz = window.inner_size();
        if sz.width > 540 && sz.height > 360 {
            st.last_normal_size = sz;
        }
        if let Ok(pos) = window.outer_position() {
            if pos.x > -4000 && pos.y > -4000 {
                st.last_normal_pos = Some(pos);
            }
        }
    }

    st.pip_mode = true;
    st.is_fullscreen = false;
    st.pip_cooldown = Some(Instant::now());
    pip_flag.store(true, Ordering::SeqCst);

    // Always reset PiP to the exact compact small rectangle (320x180 logical)
    window.set_fullscreen(None);
    window.set_minimized(false);
    window.set_maximized(false);
    window.set_minimizable(false);
    window.set_maximizable(false);
    window.set_resizable(false);

    let pip_logical = LogicalSize::new(PIP_WIDTH, PIP_HEIGHT);
    window.set_min_inner_size(Some(pip_logical));
    window.set_max_inner_size(Some(pip_logical));
    window.set_inner_size(pip_logical);
    window.set_always_on_top(true);

    let (phys_x, phys_y, phys_w, phys_h) = compute_pip_physical_rect(window);
    window.set_outer_position(PhysicalPosition::new(phys_x, phys_y));

    #[cfg(windows)]
    win32_native::force_pip_rect(
        window.hwnd() as isize,
        phys_x,
        phys_y,
        phys_w as i32,
        phys_h as i32,
    );

    sync_webview_bounds(webview, phys_w, phys_h);
    window.set_focus();
    let _ = webview.evaluate_script("window.__rustySetPip(true);window.__rustySetFullscreen(false);");
    eval_toast(webview, "Picture-in-Picture");

    // Post-animation settle: re-enforce compact PiP rect after Windows finishes any
    // minimize/restore transition so the window never snaps back to a big size.
    let settle_proxy = proxy.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(80));
        let _ = settle_proxy.send_event(UserEvent::SettlePipRect);
    });
}

fn exit_pip(window: &Window, webview: &wry::WebView, st: &mut WindowState, pip_flag: &AtomicBool) {
    if !st.pip_mode {
        return;
    }
    st.pip_mode = false;
    st.pip_cooldown = Some(Instant::now());
    pip_flag.store(false, Ordering::SeqCst);

    // Reset all PiP constraints cleanly so the next time PiP opens it always starts fresh & small
    window.set_always_on_top(false);
    window.set_max_inner_size::<LogicalSize<f64>>(None);
    window.set_min_inner_size(Some(LogicalSize::new(420.0, 260.0)));
    window.set_resizable(true);
    window.set_minimizable(true);
    window.set_maximizable(true);

    #[cfg(windows)]
    {
        let h = window.hwnd() as isize;
        win32_native::clear_topmost(h);
        win32_native::set_snap_maximize_allowed(h, true);
    }

    if st.was_maximized_before_pip {
        window.set_maximized(true);
    } else {
        window.set_inner_size(st.last_normal_size);
        if let Some(pos) = st.last_normal_pos {
            window.set_outer_position(pos);
        }
    }
    let sz = window.inner_size();
    sync_webview_bounds(webview, sz.width, sz.height);
    window.set_focus();
    let _ = webview.evaluate_script("window.__rustySetPip(false);");
}

fn parse_resize_dir(s: &str) -> Option<ResizeDirection> {
    match s {
        "North" => Some(ResizeDirection::North),
        "South" => Some(ResizeDirection::South),
        "West" => Some(ResizeDirection::West),
        "East" => Some(ResizeDirection::East),
        "NorthWest" => Some(ResizeDirection::NorthWest),
        "NorthEast" => Some(ResizeDirection::NorthEast),
        "SouthWest" => Some(ResizeDirection::SouthWest),
        "SouthEast" => Some(ResizeDirection::SouthEast),
        _ => None,
    }
}

fn webview_data_dir() -> PathBuf {
    #[cfg(windows)]
    if let Ok(local) = env::var("LOCALAPPDATA") {
        return PathBuf::from(local).join("RustyPlayer").join("WebView2");
    }
    env::temp_dir().join("rusty-player-webview")
}

fn main() {
    let _ = env_logger::try_init();

    // Native Windows CLI self-install & self-uninstall hooks
    let raw_args: Vec<String> = env::args().skip(1).collect();
    if raw_args.iter().any(|a| a == "--install") {
        let _ = install_windows_app(None, None, EMBEDDED_ICO, true);
        return;
    }
    if raw_args.iter().any(|a| a == "--uninstall") {
        let _ = uninstall_windows_app();
        return;
    }

    let initial_files: Vec<PathBuf> = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .collect();

    let server = MediaServer::start().expect("Failed to start local media streaming server");
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title("Rusty Player")
        .with_inner_size(LogicalSize::new(NORMAL_DEFAULT_W, NORMAL_DEFAULT_H))
        .with_min_inner_size(LogicalSize::new(420.0, 260.0))
        .with_decorations(false)
        .with_resizable(true);
    if let Some(icon) = load_window_icon() {
        wb = wb.with_window_icon(Some(icon));
    }
    let window = wb.build(&event_loop).expect("Failed to create Rusty Player window");

    // Center window nicely on primary monitor
    if let Some(mon) = window.current_monitor().or_else(|| window.primary_monitor()) {
        let sf = mon.scale_factor();
        let mon_sz = mon.size().to_logical::<f64>(sf);
        let mon_pos = mon.position().to_logical::<f64>(sf);
        let x = mon_pos.x + ((mon_sz.width - NORMAL_DEFAULT_W) * 0.5).max(20.0);
        let y = mon_pos.y + ((mon_sz.height - NORMAL_DEFAULT_H) * 0.5).max(20.0);
        window.set_outer_position(LogicalPosition::new(x, y));
    }

    #[cfg(windows)]
    let main_hwnd = {
        let h = window.hwnd() as isize;
        win32_native::apply_borderless_rounded_window(h);
        h
    };

    let mut web_context = WebContext::new(Some(webview_data_dir()));
    let ipc_proxy = proxy.clone();
    let drop_proxy = proxy.clone();

    let builder = WebViewBuilder::with_web_context(&mut web_context)
        .with_url(server.base_url())
        .with_autoplay(true)
        .with_background_color((23, 39, 56, 255))
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.into_body()));
        })
        .with_drag_drop_handler(move |ev| {
            if let DragDropEvent::Drop { paths, .. } = ev {
                let _ = drop_proxy.send_event(UserEvent::DroppedFiles(paths));
            }
            true
        });

    #[cfg(not(target_os = "linux"))]
    let webview = builder
        .build(&window)
        .expect("Failed to initialize WebView2");

    #[cfg(target_os = "linux")]
    let webview = {
        let vbox = window
            .default_vbox()
            .expect("Failed to get GTK window container");
        builder
            .build_gtk(vbox)
            .expect("Failed to initialize WebKitGTK")
    };

    // Background GitHub Releases update checker
    {
        let upd_proxy = proxy.clone();
        std::thread::spawn(move || {
            if let Ok(Some(info)) = check_for_update() {
                let _ = upd_proxy.send_event(UserEvent::UpdateAvailable(info));
            }
        });
    }

    // Background Win32 IsIconic watchdog so minimizing from the Windows taskbar triggers
    // Auto-PiP reliably whenever a video is actively playing!
    let video_playing_flag = Arc::new(AtomicBool::new(false));
    let in_pip_flag = Arc::new(AtomicBool::new(false));
    #[cfg(windows)]
    {
        let play_watch = Arc::clone(&video_playing_flag);
        let pip_watch = Arc::clone(&in_pip_flag);
        let pip_proxy = proxy.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(90));
            if play_watch.load(Ordering::Relaxed)
                && !pip_watch.load(Ordering::Relaxed)
                && win32_native::is_minimized(main_hwnd)
            {
                win32_native::restore_window_async(main_hwnd);
                let _ = pip_proxy.send_event(UserEvent::AutoPipFromMinimize);
                std::thread::sleep(Duration::from_millis(350));
            }
        });
    }

    let mut st = WindowState {
        pip_mode: false,
        is_fullscreen: false,
        was_maximized_before_fs: false,
        was_maximized_before_pip: false,
        is_windows_installed: is_installed_in_windows(),
        is_video_playing: false,
        last_normal_size: window.inner_size(),
        last_normal_pos: window.outer_position().ok(),
        pip_cooldown: None,
        available_update: None,
        update_in_progress: false,
    };

    let mut pending_initial_files = Some(initial_files);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                // Instant taskbar minimize detection: Windows sends Resized(0, 0) on minimize!
                if new_size.width == 0 && new_size.height == 0 {
                    let cooled_down = st
                        .pip_cooldown
                        .map(|t| t.elapsed() >= Duration::from_millis(500))
                        .unwrap_or(true);
                    if st.is_video_playing && !st.pip_mode && cooled_down {
                        #[cfg(windows)]
                        win32_native::restore_window(main_hwnd);
                        enter_pip(&window, &webview, &mut st, &in_pip_flag, &proxy);
                    }
                    return;
                }

                // Active guard: block Windows Aero Snap & any restore glitch from expanding PiP!
                if st.pip_mode {
                    let (phys_x, phys_y, phys_w, phys_h) = compute_pip_physical_rect(&window);
                    #[cfg(windows)]
                    let zoomed = win32_native::is_maximized(main_hwnd);
                    #[cfg(not(windows))]
                    let zoomed = window.is_maximized();
                    let wrong_size = new_size.width.abs_diff(phys_w) > 6
                        || new_size.height.abs_diff(phys_h) > 6;
                    if zoomed || wrong_size {
                        let (keep_x, keep_y) = if zoomed {
                            (phys_x, phys_y)
                        } else {
                            window
                                .outer_position()
                                .map(|p| (p.x, p.y))
                                .unwrap_or((phys_x, phys_y))
                        };
                        window.set_maximized(false);
                        window.set_inner_size(LogicalSize::new(PIP_WIDTH, PIP_HEIGHT));
                        #[cfg(windows)]
                        win32_native::force_pip_rect(
                            main_hwnd,
                            keep_x,
                            keep_y,
                            phys_w as i32,
                            phys_h as i32,
                        );
                        sync_webview_bounds(&webview, phys_w, phys_h);
                    } else {
                        sync_webview_bounds(&webview, new_size.width, new_size.height);
                    }
                } else {
                    // Always keep WebView2 bounds locked to the exact HWND client dimensions
                    sync_webview_bounds(&webview, new_size.width, new_size.height);
                }
            }
            Event::UserEvent(user_ev) => match user_ev {
                UserEvent::AutoPipFromMinimize => {
                    let cooled_down = st
                        .pip_cooldown
                        .map(|t| t.elapsed() >= Duration::from_millis(500))
                        .unwrap_or(true);
                    if st.is_video_playing && !st.pip_mode && cooled_down {
                        enter_pip(&window, &webview, &mut st, &in_pip_flag, &proxy);
                    }
                }
                UserEvent::SettlePipRect => {
                    if st.pip_mode {
                        let (phys_x, phys_y, phys_w, phys_h) = compute_pip_physical_rect(&window);
                        #[cfg(windows)]
                        win32_native::force_pip_rect(
                            main_hwnd,
                            phys_x,
                            phys_y,
                            phys_w as i32,
                            phys_h as i32,
                        );
                        sync_webview_bounds(&webview, phys_w, phys_h);
                    }
                }
                UserEvent::DroppedFiles(paths) => {
                    let media_paths = collect_media_paths(paths);
                    let registered: Vec<RegisteredMedia> = media_paths
                        .iter()
                        .map(|p| server.register_file(p))
                        .collect();
                    eval_load_media(&webview, &registered, true);
                }
                UserEvent::UpdateAvailable(info) => {
                    let ver = info.latest_version.clone();
                    st.available_update = Some(info);
                    if let Ok(vjson) = serde_json::to_string(&ver) {
                        let _ = webview.evaluate_script(&format!(
                            "window.__rustyShowUpdate({});",
                            vjson
                        ));
                    }
                }
                UserEvent::UpdateFinished(res) => {
                    st.update_in_progress = false;
                    match res {
                        Ok(true) => {
                            *control_flow = ControlFlow::Exit;
                        }
                        Ok(false) => {
                            eval_toast(&webview, "Opened GitHub release page");
                        }
                        Err(e) => {
                            eval_toast(&webview, &format!("Update failed: {}", e));
                        }
                    }
                }
                UserEvent::Ipc(raw) => {
                    let Ok(msg) = serde_json::from_str::<IpcMessage>(&raw) else {
                        return;
                    };
                    match msg.cmd.as_str() {
                        "ready" => {
                            let _ = webview.evaluate_script(&format!(
                                "window.__rustySetInstalled({}, {});",
                                cfg!(windows),
                                st.is_windows_installed
                            ));
                            if let Some(ref info) = st.available_update {
                                if let Ok(vjson) = serde_json::to_string(&info.latest_version) {
                                    let _ = webview.evaluate_script(&format!(
                                        "window.__rustyShowUpdate({});",
                                        vjson
                                    ));
                                }
                            }
                            if let Some(files) = pending_initial_files.take() {
                                let media_paths = collect_media_paths(files);
                                let registered: Vec<RegisteredMedia> = media_paths
                                    .iter()
                                    .map(|p| server.register_file(p))
                                    .collect();
                                eval_load_media(&webview, &registered, true);
                            }
                        }
                        "open_files" => {
                            if let Some(files) = rfd::FileDialog::new()
                                .set_title("Open Media — Rusty Player")
                                .add_filter(
                                    "Media Files",
                                    &[
                                        "mp4", "mkv", "webm", "avi", "mov", "wmv", "flv", "ts",
                                        "m4v", "mpg", "mpeg", "ogv", "gif", "mp3", "wav", "flac",
                                        "ogg", "opus", "m4a", "aac", "aiff",
                                    ],
                                )
                                .pick_files()
                            {
                                let media_paths = collect_media_paths(files);
                                let registered: Vec<RegisteredMedia> = media_paths
                                    .iter()
                                    .map(|p| server.register_file(p))
                                    .collect();
                                eval_load_media(&webview, &registered, true);
                            }
                        }
                        "set_playing_state" => {
                            let playing = msg.is_video_playing.unwrap_or(false);
                            st.is_video_playing = playing;
                            video_playing_flag.store(playing, Ordering::Relaxed);
                        }
                        "drag_window" => {
                            let _ = window.drag_window();
                        }
                        "drag_resize" => {
                            if !st.pip_mode && !st.is_fullscreen {
                                if let Some(dir) = msg.dir.as_deref().and_then(parse_resize_dir) {
                                    let _ = window.drag_resize_window(dir);
                                }
                            }
                        }
                        "minimize" => {
                            // Auto-open PiP ONLY when a video is actively playing; otherwise minimize normally!
                            if st.is_video_playing && !st.pip_mode {
                                enter_pip(&window, &webview, &mut st, &in_pip_flag, &proxy);
                            } else {
                                window.set_minimized(true);
                            }
                        }
                        "maximize" => {
                            if !st.pip_mode {
                                window.set_maximized(!window.is_maximized());
                            }
                        }
                        "close" => {
                            *control_flow = ControlFlow::Exit;
                        }
                        "enter_pip" => {
                            enter_pip(&window, &webview, &mut st, &in_pip_flag, &proxy);
                        }
                        "exit_pip" => {
                            exit_pip(&window, &webview, &mut st, &in_pip_flag);
                        }
                        "toggle_fullscreen" => {
                            if st.pip_mode {
                                exit_pip(&window, &webview, &mut st, &in_pip_flag);
                            }
                            let entering = !st.is_fullscreen;
                            st.is_fullscreen = entering;

                            if entering {
                                st.was_maximized_before_fs = window.is_maximized();
                                if !st.was_maximized_before_fs && !window.is_minimized() {
                                    let sz = window.inner_size();
                                    if sz.width > 300 && sz.height > 200 {
                                        st.last_normal_size = sz;
                                    }
                                    if let Ok(pos) = window.outer_position() {
                                        if pos.x > -4000 && pos.y > -4000 {
                                            st.last_normal_pos = Some(pos);
                                        }
                                    }
                                }
                                if st.was_maximized_before_fs {
                                    window.set_maximized(false);
                                }

                                let mon = window
                                    .current_monitor()
                                    .or_else(|| window.primary_monitor());
                                window.set_fullscreen(Some(Fullscreen::Borderless(mon.clone())));

                                if let Some(m) = mon {
                                    let mpos = m.position();
                                    let msz = m.size();
                                    #[cfg(windows)]
                                    win32_native::force_fullscreen_rect(
                                        main_hwnd,
                                        mpos.x,
                                        mpos.y,
                                        msz.width as i32,
                                        msz.height as i32,
                                    );
                                    sync_webview_bounds(&webview, msz.width, msz.height);
                                }
                            } else {
                                window.set_fullscreen(None);
                                #[cfg(windows)]
                                win32_native::set_rounded_corners(main_hwnd, true);
                                if st.was_maximized_before_fs {
                                    window.set_maximized(true);
                                } else {
                                    window.set_inner_size(st.last_normal_size);
                                    if let Some(pos) = st.last_normal_pos {
                                        window.set_outer_position(pos);
                                    }
                                }
                                let sz = window.inner_size();
                                sync_webview_bounds(&webview, sz.width, sz.height);
                            }

                            let _ = webview.evaluate_script(&format!(
                                "window.__rustySetFullscreen({});",
                                st.is_fullscreen
                            ));
                        }
                        "install_or_default_app" => {
                            #[cfg(windows)]
                            {
                                if st.is_windows_installed {
                                    open_windows_default_apps_settings();
                                } else {
                                    match install_windows_app(None, None, EMBEDDED_ICO, true) {
                                        Ok(_) => {
                                            st.is_windows_installed = true;
                                            open_windows_default_apps_settings();
                                            let _ = webview.evaluate_script(
                                                "window.__rustySetInstalled(true, true);",
                                            );
                                            eval_toast(
                                                &webview,
                                                "Installed! Pick Rusty Player in Default Apps.",
                                            );
                                        }
                                        Err(e) => {
                                            eval_toast(&webview, &format!("Install error: {}", e));
                                        }
                                    }
                                }
                            }
                        }
                        "apply_update" => {
                            if !st.update_in_progress {
                                if let Some(info) = st.available_update.clone() {
                                    st.update_in_progress = true;
                                    eval_toast(
                                        &webview,
                                        &format!("Downloading v{}...", info.latest_version),
                                    );
                                    let done_proxy = proxy.clone();
                                    std::thread::spawn(move || {
                                        let res = download_and_apply_update(&info)
                                            .map_err(|e| e.to_string());
                                        let _ = done_proxy.send_event(UserEvent::UpdateFinished(res));
                                    });
                                }
                            }
                        }
                        "dismiss_update" => {
                            st.available_update = None;
                        }
                        _ => {}
                    }
                }
            },
            _ => {}
        }
    });
}
