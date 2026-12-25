#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{
    self, Align2, Color32, ColorImage, FontId, Key, Mesh, Pos2, Rect, Response, RichText,
    Rounding, Sense, Shape, Stroke, TextureHandle, TextureOptions, Ui, Vec2, ViewportCommand,
    WindowLevel,
};
use rust_media::dsp::VisualizerSnapshot;
use rust_media::engine::MediaEngine;
use rust_media::installer::{
    install_windows_app, is_installed_in_windows, open_windows_default_apps_settings,
    uninstall_windows_app,
};
use rust_media::tools::{format_duration, inspect_media};
use rust_media::updater::{check_for_update, download_and_apply_update, UpdateInfo};
use std::env;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant};

const EMBEDDED_ICO: &[u8] = include_bytes!("../../assets/rusty-player.ico");
const EMBEDDED_LOGO_PNG: &[u8] = include_bytes!("../../assets/icon.png");
const PIP_WIDTH: f32 = 430.0;
const PIP_HEIGHT: f32 = 242.0;

/// Semantic design tokens synthesized via `ui-ux-pro-max` (OLED Dark + Fluent Acrylic Glass).
/// All foreground/surface pairs meet >= 4.5:1 text contrast and >= 3:1 non-text icon contrast.
mod theme {
    use eframe::egui::Color32;

    pub const BG_TL: Color32 = Color32::from_rgb(10, 12, 22);
    pub const BG_TR: Color32 = Color32::from_rgb(20, 15, 36);
    pub const BG_BL: Color32 = Color32::from_rgb(11, 10, 20);
    pub const BG_BR: Color32 = Color32::from_rgb(32, 16, 24);

    pub const ACCENT: Color32 = Color32::from_rgb(242, 104, 48);
    pub const ACCENT_HOVER: Color32 = Color32::from_rgb(255, 124, 68);
    pub const BOOST_AMBER: Color32 = Color32::from_rgb(255, 160, 72);

    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(248, 250, 252);   // #F8FAFC
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(186, 198, 218); // >= 7:1 on dark glass
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);     // #94A3B8

    pub fn with_alpha(c: Color32, a_mul: f32) -> Color32 {
        let a = ((c.a() as f32) * a_mul.clamp(0.0, 1.0)).round() as u8;
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
    }

    pub fn glass_dock(opacity: f32) -> Color32 {
        with_alpha(Color32::from_rgba_unmultiplied(15, 18, 30, 222), opacity)
    }

    pub fn glass_flyout() -> Color32 {
        Color32::from_rgba_unmultiplied(16, 20, 34, 244)
    }

    pub fn glass_border(opacity: f32) -> Color32 {
        with_alpha(Color32::from_rgba_unmultiplied(255, 255, 255, 34), opacity)
    }
}

#[cfg(windows)]
mod win32_pip {
    use std::ffi::c_void;
    use std::ptr;

    type HWND = *mut c_void;
    type BOOL = i32;
    type LPARAM = isize;

    const GWL_STYLE: i32 = -16;
    const WS_MAXIMIZEBOX: isize = 0x0001_0000;
    const WS_THICKFRAME: isize = 0x0004_0000;
    const SW_RESTORE: i32 = 9;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_FRAMECHANGED: u32 = 0x0020;

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(cb: extern "system" fn(HWND, LPARAM) -> BOOL, lparam: LPARAM) -> BOOL;
        fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
        fn IsWindowVisible(hwnd: HWND) -> BOOL;
        fn IsIconic(hwnd: HWND) -> BOOL;
        fn IsZoomed(hwnd: HWND) -> BOOL;
        fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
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

    struct FindData {
        pid: u32,
        found: HWND,
    }

    extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe {
            let data = &mut *(lparam as *mut FindData);
            let mut win_pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut win_pid);
            if win_pid == data.pid && IsWindowVisible(hwnd) != 0 {
                data.found = hwnd;
                return 0;
            }
            1
        }
    }

    pub fn find_main_hwnd() -> Option<HWND> {
        let mut data = FindData {
            pid: std::process::id(),
            found: ptr::null_mut(),
        };
        unsafe {
            EnumWindows(enum_cb, (&mut data as *mut FindData) as LPARAM);
        }
        if data.found.is_null() {
            None
        } else {
            Some(data.found)
        }
    }

    pub fn is_minimized() -> bool {
        let Some(hwnd) = find_main_hwnd() else {
            return false;
        };
        unsafe { IsIconic(hwnd) != 0 }
    }

    pub fn is_maximized() -> bool {
        let Some(hwnd) = find_main_hwnd() else {
            return false;
        };
        unsafe { IsZoomed(hwnd) != 0 }
    }

    pub fn restore_window() {
        if let Some(hwnd) = find_main_hwnd() {
            unsafe {
                ShowWindow(hwnd, SW_RESTORE);
            }
        }
    }

    /// Removes WS_MAXIMIZEBOX & WS_THICKFRAME in PiP mode so Windows Aero Snap (dragging
    /// the PiP window to the top edge of the screen) can NEVER maximize/fill the screen!
    pub fn set_snap_maximize_allowed(allowed: bool) {
        if let Some(hwnd) = find_main_hwnd() {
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
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VectorIcon {
    PipEnter,
    PipExit,
    FullscreenEnter,
    FullscreenExit,
    Close,
    Play,
    Pause,
    Back10,
    Forward10,
    Prev,
    Next,
    VolumeHigh,
    VolumeBoost,
    VolumeMute,
    Repeat,
    Queue,
    FolderOpen,
    AspectMode,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum VideoScaleMode {
    Fit,
    CropFill,
    Stretch,
    Ratio16x9,
    Ratio4x3,
    Ratio21x9,
    Original,
}

impl VideoScaleMode {
    const ALL: [VideoScaleMode; 7] = [
        VideoScaleMode::Fit,
        VideoScaleMode::CropFill,
        VideoScaleMode::Stretch,
        VideoScaleMode::Ratio16x9,
        VideoScaleMode::Ratio4x3,
        VideoScaleMode::Ratio21x9,
        VideoScaleMode::Original,
    ];

    fn short_label(self) -> &'static str {
        match self {
            VideoScaleMode::Fit => "Fit",
            VideoScaleMode::CropFill => "Crop",
            VideoScaleMode::Stretch => "Stretch",
            VideoScaleMode::Ratio16x9 => "16:9",
            VideoScaleMode::Ratio4x3 => "4:3",
            VideoScaleMode::Ratio21x9 => "21:9",
            VideoScaleMode::Original => "1:1",
        }
    }

    fn display_name(self) -> &'static str {
        match self {
            VideoScaleMode::Fit => "Fit Screen (Default)",
            VideoScaleMode::CropFill => "Fill / Crop Screen",
            VideoScaleMode::Stretch => "Stretch to Fill",
            VideoScaleMode::Ratio16x9 => "16:9 Widescreen",
            VideoScaleMode::Ratio4x3 => "4:3 Classic",
            VideoScaleMode::Ratio21x9 => "21:9 Cinema",
            VideoScaleMode::Original => "Original Size (1:1)",
        }
    }

    fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    /// Computes `(destination_rect, uv_rect)` for rendering the video texture inside `canvas_rect`.
    fn compute_layout(self, canvas_rect: Rect, tex_size: Vec2) -> (Rect, Rect) {
        let cw = canvas_rect.width().max(1.0);
        let ch = canvas_rect.height().max(1.0);
        let tw = tex_size.x.max(1.0);
        let th = tex_size.y.max(1.0);
        let full_uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

        match self {
            VideoScaleMode::Fit => {
                let scale = (cw / tw).min(ch / th);
                let draw_size = Vec2::new(tw * scale, th * scale);
                (Rect::from_center_size(canvas_rect.center(), draw_size), full_uv)
            }
            VideoScaleMode::CropFill => {
                // Fill the entire canvas cleanly by center-cropping the overflowing UV axis
                let canvas_aspect = cw / ch;
                let tex_aspect = tw / th;
                let uv = if tex_aspect > canvas_aspect {
                    let visible_w = (canvas_aspect / tex_aspect).clamp(0.01, 1.0);
                    let margin = (1.0 - visible_w) * 0.5;
                    Rect::from_min_max(Pos2::new(margin, 0.0), Pos2::new(1.0 - margin, 1.0))
                } else {
                    let visible_h = (tex_aspect / canvas_aspect).clamp(0.01, 1.0);
                    let margin = (1.0 - visible_h) * 0.5;
                    Rect::from_min_max(Pos2::new(0.0, margin), Pos2::new(1.0, 1.0 - margin))
                };
                (canvas_rect, uv)
            }
            VideoScaleMode::Stretch => (canvas_rect, full_uv),
            VideoScaleMode::Ratio16x9 | VideoScaleMode::Ratio4x3 | VideoScaleMode::Ratio21x9 => {
                let target_aspect = match self {
                    VideoScaleMode::Ratio16x9 => 16.0 / 9.0,
                    VideoScaleMode::Ratio4x3 => 4.0 / 3.0,
                    VideoScaleMode::Ratio21x9 => 21.0 / 9.0,
                    _ => tw / th,
                };
                let (w, h) = if cw / ch > target_aspect {
                    (ch * target_aspect, ch)
                } else {
                    (cw, cw / target_aspect)
                };
                (
                    Rect::from_center_size(canvas_rect.center(), Vec2::new(w, h)),
                    full_uv,
                )
            }
            VideoScaleMode::Original => {
                // True 1:1 pixel size centered (clipped cleanly if larger than window)
                let draw_w = tw.min(cw);
                let draw_h = th.min(ch);
                let uv_w = (draw_w / tw).clamp(0.01, 1.0);
                let uv_h = (draw_h / th).clamp(0.01, 1.0);
                let mx = (1.0 - uv_w) * 0.5;
                let my = (1.0 - uv_h) * 0.5;
                (
                    Rect::from_center_size(canvas_rect.center(), Vec2::new(draw_w, draw_h)),
                    Rect::from_min_max(Pos2::new(mx, my), Pos2::new(1.0 - mx, 1.0 - my)),
                )
            }
        }
    }
}

struct PlaylistEntry {
    path: PathBuf,
    title: String,
    duration_label: String,
}

struct RustyPlayerApp {
    engine: MediaEngine,
    video_texture: Option<TextureHandle>,
    logo_texture: Option<TextureHandle>,
    last_uploaded_ts: f64,

    playlist: Vec<PlaylistEntry>,
    current_index: Option<usize>,

    // Window & PiP state
    pip_mode: bool,
    is_fullscreen: bool,
    show_queue_popup: bool,
    show_scale_popup: bool,
    video_scale_mode: VideoScaleMode,
    last_normal_size: Vec2,
    last_normal_pos: Option<Pos2>,
    pip_transition_cooldown: Option<Instant>,
    pending_pip_restore_frames: u8,

    // Floating controls auto-hide & smooth opacity state
    last_pointer_activity: Instant,
    last_pointer_pos: Option<Pos2>,
    controls_opacity: f32,
    center_pulse: Option<(VectorIcon, Instant)>,

    // Timeline scrubbing state
    scrub_value: f64,
    is_scrubbing: bool,

    // Whether the exe is already registered as a Windows App
    is_windows_installed: bool,

    // Background GitHub Releases auto-updater state
    available_update: Option<UpdateInfo>,
    update_rx: Option<crossbeam_channel::Receiver<Option<UpdateInfo>>>,
    update_status_rx: Option<crossbeam_channel::Receiver<Result<bool, String>>>,
    update_in_progress: bool,
    update_dismissed: bool,
    minimize_watchdog_flag: Arc<AtomicBool>,
    has_media_loaded_flag: Arc<AtomicBool>,

    // Brief status feedback
    toast: Option<(String, Instant)>,
}

impl RustyPlayerApp {
    fn new(cc: &eframe::CreationContext<'_>, initial_files: Vec<PathBuf>) -> Self {
        configure_windows11_theme(&cc.egui_ctx);

        // Background non-blocking check for newer GitHub releases
        let (upd_tx, upd_rx) = crossbeam_channel::bounded(1);
        std::thread::spawn(move || {
            let res = check_for_update().ok().flatten();
            let _ = upd_tx.send(res);
        });

        // Background minimize watchdog: on Windows, winit stops pumping repaint frames while
        // the window is minimized (IsIconic), so this lightweight 120ms thread watches IsIconic
        // and immediately restores + wakes egui to trigger Auto-PiP!
        let minimize_flag = Arc::new(AtomicBool::new(false));
        let has_media_flag = Arc::new(AtomicBool::new(false));
        #[cfg(windows)]
        {
            let flag_clone = Arc::clone(&minimize_flag);
            let media_clone = Arc::clone(&has_media_flag);
            let ctx_clone = cc.egui_ctx.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_millis(120));
                if media_clone.load(Ordering::Relaxed) && win32_pip::is_minimized() {
                    flag_clone.store(true, Ordering::SeqCst);
                    win32_pip::restore_window();
                    ctx_clone.request_repaint();
                }
            });
        }

        let logo_texture = image::load_from_memory(EMBEDDED_LOGO_PNG)
            .ok()
            .map(|img| {
                let rgba = img
                    .resize(160, 160, image::imageops::FilterType::Lanczos3)
                    .to_rgba8();
                let (w, h) = rgba.dimensions();
                cc.egui_ctx.load_texture(
                    "home_brand_logo",
                    ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba.into_raw()),
                    TextureOptions::LINEAR,
                )
            });

        let mut app = Self {
            engine: MediaEngine::new(),
            video_texture: None,
            logo_texture,
            last_uploaded_ts: -1.0,
            playlist: Vec::new(),
            current_index: None,
            pip_mode: false,
            is_fullscreen: false,
            show_queue_popup: false,
            show_scale_popup: false,
            video_scale_mode: VideoScaleMode::Fit,
            last_normal_size: Vec2::new(1080.0, 660.0),
            last_normal_pos: None,
            pip_transition_cooldown: None,
            pending_pip_restore_frames: 0,
            last_pointer_activity: Instant::now(),
            last_pointer_pos: None,
            controls_opacity: 1.0,
            center_pulse: None,
            scrub_value: 0.0,
            is_scrubbing: false,
            is_windows_installed: is_installed_in_windows(),
            available_update: None,
            update_rx: Some(upd_rx),
            update_status_rx: None,
            update_in_progress: false,
            update_dismissed: false,
            minimize_watchdog_flag: minimize_flag,
            has_media_loaded_flag: has_media_flag,
            toast: None,
        };

        // Keep anti-distortion soft limiter active silently whenever boosting > 100%
        {
            let mut cfg = app.engine.booster_config.lock();
            cfg.soft_limiter = true;
            cfg.gain = 1.0;
        }

        if !initial_files.is_empty() {
            app.add_files(initial_files, true);
        }

        app
    }

    fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    fn toggle_play_with_pulse(&mut self) {
        self.engine.toggle_play_pause();
        let icon = if self.engine.is_playing() {
            VectorIcon::Play
        } else {
            VectorIcon::Pause
        };
        self.center_pulse = Some((icon, Instant::now()));
        self.last_pointer_activity = Instant::now();
    }

    fn add_files(&mut self, paths: Vec<PathBuf>, play_first: bool) {
        let first_idx = self.playlist.len();
        for path in paths {
            if path.is_dir() {
                if let Ok(entries) = std::fs::read_dir(&path) {
                    for p in entries
                        .filter_map(|e| e.ok().map(|x| x.path()))
                        .filter(|p| is_supported_media_file(p))
                    {
                        self.push_entry(p);
                    }
                }
            } else if path.is_file() {
                self.push_entry(path);
            }
        }
        if play_first && first_idx < self.playlist.len() {
            self.play_index(first_idx);
        }
    }

    fn push_entry(&mut self, path: PathBuf) {
        let title = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Media")
            .to_string();
        let duration_label = inspect_media(&path)
            .ok()
            .map(|m| format_duration(m.duration_secs))
            .unwrap_or_else(|| "--:--".to_string());
        self.playlist.push(PlaylistEntry {
            path,
            title,
            duration_label,
        });
    }

    fn play_index(&mut self, idx: usize) {
        if let Some(entry) = self.playlist.get(idx) {
            let path = entry.path.clone();
            let title = entry.title.clone();
            match self.engine.load(&path) {
                Ok(()) => {
                    self.current_index = Some(idx);
                    self.video_texture = None;
                    self.last_uploaded_ts = -1.0;
                    self.last_pointer_activity = Instant::now();
                    self.show_toast(title);
                }
                Err(e) => self.show_toast(format!("Failed to play: {}", e)),
            }
        }
    }

    fn play_next(&mut self) {
        if self.playlist.is_empty() {
            return;
        }
        let next = match self.current_index {
            Some(i) if i + 1 < self.playlist.len() => i + 1,
            _ => 0,
        };
        self.play_index(next);
    }

    fn play_prev(&mut self) {
        if self.playlist.is_empty() {
            return;
        }
        let prev = match self.current_index {
            Some(i) if i > 0 => i - 1,
            _ => self.playlist.len() - 1,
        };
        self.play_index(prev);
    }

    fn open_files_dialog(&mut self) {
        if let Some(files) = rfd::FileDialog::new()
            .set_title("Open Media — Rusty Player")
            .add_filter(
                "Media Files",
                &[
                    "mp4", "mkv", "webm", "avi", "mov", "wmv", "flv", "ts", "m4v", "mpg", "mpeg",
                    "gif", "mp3", "wav", "flac", "ogg", "opus", "m4a", "aac", "aiff",
                ],
            )
            .pick_files()
        {
            self.add_files(files, true);
        }
    }

    fn enter_pip(&mut self, ctx: &egui::Context) {
        if self.pip_mode {
            return;
        }
        ctx.input(|i| {
            let vp = i.viewport();
            if let Some(rect) = vp.inner_rect {
                if rect.width() > 540.0 && rect.height() > 360.0 {
                    self.last_normal_size = rect.size();
                }
            }
            if let Some(outer) = vp.outer_rect {
                if outer.min.x > -4000.0 && outer.min.y > -4000.0 && outer.min.x < 8000.0 {
                    self.last_normal_pos = Some(outer.min);
                }
            }
        });

        self.pip_mode = true;
        self.is_fullscreen = false;
        self.show_queue_popup = false;
        self.show_scale_popup = false;
        self.pip_transition_cooldown = Some(Instant::now());
        self.pending_pip_restore_frames = 0;

        let pip_size = Vec2::new(PIP_WIDTH, PIP_HEIGHT);
        let monitor_size = ctx.input(|i| i.viewport().monitor_size);

        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
        ctx.send_viewport_cmd(ViewportCommand::EnableButtons {
            close: true,
            minimized: false,
            maximize: false,
        });
        ctx.send_viewport_cmd(ViewportCommand::Resizable(false));
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(pip_size));
        ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(pip_size));
        ctx.send_viewport_cmd(ViewportCommand::Decorations(false));
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(pip_size));
        #[cfg(windows)]
        win32_pip::set_snap_maximize_allowed(false);
        if let Some(mon) = monitor_size {
            let x = (mon.x - pip_size.x - 24.0).max(20.0);
            let y = (mon.y - pip_size.y - 72.0).max(20.0);
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(x, y)));
        }
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        self.show_toast("Picture-in-Picture");
    }

    fn exit_pip(&mut self, ctx: &egui::Context) {
        if !self.pip_mode {
            return;
        }
        self.pip_mode = false;
        self.pip_transition_cooldown = Some(Instant::now());
        // Apply size/position across frames because Windows DWM recalculates frame bounds
        // after Decorations(true) is restored on the first frame.
        self.pending_pip_restore_frames = 3;

        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
        ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(Vec2::new(16000.0, 16000.0)));
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(Vec2::new(320.0, 180.0)));
        ctx.send_viewport_cmd(ViewportCommand::Resizable(true));
        ctx.send_viewport_cmd(ViewportCommand::EnableButtons {
            close: true,
            minimized: true,
            maximize: true,
        });
        ctx.send_viewport_cmd(ViewportCommand::Decorations(true));
        #[cfg(windows)]
        win32_pip::set_snap_maximize_allowed(true);
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(self.last_normal_size));
        if let Some(pos) = self.last_normal_pos {
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
        } else if let Some(mon) = ctx.input(|i| i.viewport().monitor_size) {
            let x = ((mon.x - self.last_normal_size.x) * 0.5).max(40.0);
            let y = ((mon.y - self.last_normal_size.y) * 0.5).max(40.0);
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(x, y)));
        }
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        self.last_pointer_activity = Instant::now();
    }

    fn toggle_pip(&mut self, ctx: &egui::Context) {
        if self.pip_mode {
            self.exit_pip(ctx);
        } else {
            self.enter_pip(ctx);
        }
    }

    fn toggle_fullscreen(&mut self, ctx: &egui::Context) {
        if self.pip_mode {
            self.exit_pip(ctx);
        }
        self.is_fullscreen = !self.is_fullscreen;
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.is_fullscreen));
    }

    /// 1) Detects when the user minimizes the main window and opens borderless Always-on-Top PiP.
    /// 2) Actively guards PiP mode against Windows Aero Snap / maximizing when dragged to screen top.
    fn check_auto_pip_on_minimize(&mut self, ctx: &egui::Context) {
        if self.pending_pip_restore_frames > 0 && !self.pip_mode {
            self.pending_pip_restore_frames -= 1;
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
            ctx.send_viewport_cmd(ViewportCommand::Resizable(true));
            ctx.send_viewport_cmd(ViewportCommand::Decorations(true));
            #[cfg(windows)]
            win32_pip::set_snap_maximize_allowed(true);
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(self.last_normal_size));
            if let Some(pos) = self.last_normal_pos {
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
            }
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            return;
        }

        // Guard PiP mode: ensure Windows Aero Snap can never maximize or resize PiP to fill the screen
        if self.pip_mode {
            #[cfg(windows)]
            {
                win32_pip::set_snap_maximize_allowed(false);
                if win32_pip::is_maximized() {
                    win32_pip::restore_window();
                }
            }
            let (is_max, cur_size) = ctx.input(|i| {
                let vp = i.viewport();
                (
                    vp.maximized.unwrap_or(false),
                    vp.inner_rect.map(|r| r.size()).unwrap_or(Vec2::new(PIP_WIDTH, PIP_HEIGHT)),
                )
            });
            if is_max || cur_size.x > PIP_WIDTH + 40.0 || cur_size.y > PIP_HEIGHT + 40.0 {
                ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(PIP_WIDTH, PIP_HEIGHT)));
            }
            // Clear any stray minimize flag triggered while already in PiP
            self.minimize_watchdog_flag.store(false, Ordering::SeqCst);
            return;
        }

        let watchdog_triggered = self.minimize_watchdog_flag.swap(false, Ordering::SeqCst);
        let egui_minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if !watchdog_triggered && !egui_minimized {
            return;
        }

        if let Some(ts) = self.pip_transition_cooldown {
            if ts.elapsed() < Duration::from_millis(800) {
                return;
            }
        }

        // Enter PiP automatically whenever media is loaded (playing or paused)
        if self.engine.current_path.is_some() {
            self.enter_pip(ctx);
        }
    }

    fn poll_updater(&mut self, ctx: &egui::Context) {
        if let Some(ref rx) = self.update_rx {
            if let Ok(maybe_info) = rx.try_recv() {
                if let Some(info) = maybe_info {
                    self.show_toast(format!("Update available: v{}", info.latest_version));
                    self.available_update = Some(info);
                }
                self.update_rx = None;
            }
        }

        if let Some(ref rx) = self.update_status_rx {
            if let Ok(result) = rx.try_recv() {
                self.update_in_progress = false;
                self.update_status_rx = None;
                match result {
                    Ok(true) => {
                        // Installer is launched in background; close so it can swap the exe & relaunch
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                    Ok(false) => {
                        self.show_toast("Opened GitHub release page");
                    }
                    Err(err) => {
                        self.show_toast(format!("Update failed: {}", err));
                    }
                }
            }
        }
    }

    fn start_self_update(&mut self) {
        if self.update_in_progress {
            return;
        }
        if let Some(info) = self.available_update.clone() {
            self.update_in_progress = true;
            self.show_toast(format!("Downloading v{}...", info.latest_version));
            let (tx, rx) = crossbeam_channel::bounded(1);
            self.update_status_rx = Some(rx);
            std::thread::spawn(move || {
                let res = download_and_apply_update(&info).map_err(|e| e.to_string());
                let _ = tx.send(res);
            });
        }
    }

    fn render_update_banner(&mut self, ctx: &egui::Context, canvas_rect: Rect) {
        if self.pip_mode || self.update_dismissed {
            return;
        }
        let Some(ref info) = self.available_update else {
            return;
        };
        let ver = info.latest_version.clone();
        let banner_w = 340.0_f32.min(canvas_rect.width() - 32.0);
        let pos = Pos2::new(canvas_rect.center().x - banner_w * 0.5, canvas_rect.top() + 52.0);

        egui::Area::new(egui::Id::new("update_available_banner"))
            .fixed_pos(pos)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(Color32::from_rgba_unmultiplied(20, 26, 40, 238))
                    .stroke(Stroke::new(1.2_f32, Color32::from_rgb(238, 100, 48)))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                    .show(ui, |ui| {
                        ui.set_width(banner_w);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("New version v{} available", ver))
                                    .size(12.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if !self.update_in_progress
                                        && ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new("Later")
                                                        .size(11.0)
                                                        .color(Color32::from_rgb(180, 188, 210)),
                                                )
                                                .fill(Color32::TRANSPARENT),
                                            )
                                            .clicked()
                                    {
                                        self.update_dismissed = true;
                                    }

                                    let btn_lbl = if self.update_in_progress {
                                        "Updating..."
                                    } else {
                                        "Update Now"
                                    };
                                    if ui
                                        .add_enabled(
                                            !self.update_in_progress,
                                            egui::Button::new(
                                                RichText::new(btn_lbl)
                                                    .size(11.5)
                                                    .strong()
                                                    .color(Color32::WHITE),
                                            )
                                            .fill(Color32::from_rgb(238, 100, 48))
                                            .rounding(Rounding::same(6.0)),
                                        )
                                        .clicked()
                                    {
                                        self.start_self_update();
                                    }
                                },
                            );
                        });
                    });
            });
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            self.add_files(dropped, true);
        }

        let pointer_pos = ctx.input(|i| i.pointer.hover_pos());
        let any_click = ctx.input(|i| i.pointer.any_down());
        if pointer_pos != self.last_pointer_pos || any_click {
            self.last_pointer_pos = pointer_pos;
            self.last_pointer_activity = Instant::now();
        }

        if ctx.wants_keyboard_input() {
            return;
        }

        ctx.input(|i| {
            if i.key_pressed(Key::Space) {
                self.toggle_play_with_pulse();
            }
            if i.key_pressed(Key::ArrowRight) {
                let target = (self.engine.position_secs() + 10.0).min(self.engine.duration_secs());
                self.engine.seek(target);
                self.center_pulse = Some((VectorIcon::Forward10, Instant::now()));
                self.show_toast("+10s");
                self.last_pointer_activity = Instant::now();
            }
            if i.key_pressed(Key::ArrowLeft) {
                let target = (self.engine.position_secs() - 10.0).max(0.0);
                self.engine.seek(target);
                self.center_pulse = Some((VectorIcon::Back10, Instant::now()));
                self.show_toast("-10s");
                self.last_pointer_activity = Instant::now();
            }
            if i.key_pressed(Key::ArrowUp) {
                let mut cfg = self.engine.booster_config.lock();
                cfg.gain = (cfg.gain + 0.10).min(3.0);
                cfg.muted = false;
                let pct = (cfg.gain * 100.0).round() as i32;
                drop(cfg);
                self.show_toast(if pct > 100 {
                    format!("Boost {}%", pct)
                } else {
                    format!("Volume {}%", pct)
                });
                self.last_pointer_activity = Instant::now();
            }
            if i.key_pressed(Key::ArrowDown) {
                let mut cfg = self.engine.booster_config.lock();
                cfg.gain = (cfg.gain - 0.10).max(0.0);
                let pct = (cfg.gain * 100.0).round() as i32;
                drop(cfg);
                self.show_toast(format!("Volume {}%", pct));
                self.last_pointer_activity = Instant::now();
            }
            if i.key_pressed(Key::M) {
                let mut cfg = self.engine.booster_config.lock();
                cfg.muted = !cfg.muted;
                let muted = cfg.muted;
                drop(cfg);
                self.show_toast(if muted { "Muted" } else { "Unmuted" });
                self.last_pointer_activity = Instant::now();
            }
            if i.key_pressed(Key::P) {
                self.toggle_pip(ctx);
            }
            if i.key_pressed(Key::F) || i.key_pressed(Key::F11) {
                self.toggle_fullscreen(ctx);
            }
            if i.key_pressed(Key::A) {
                self.video_scale_mode = self.video_scale_mode.next();
                self.show_toast(format!("Video: {}", self.video_scale_mode.display_name()));
                self.last_pointer_activity = Instant::now();
            }
            if i.key_pressed(Key::Escape) {
                if self.show_scale_popup || self.show_queue_popup {
                    self.show_scale_popup = false;
                    self.show_queue_popup = false;
                } else if self.is_fullscreen {
                    self.toggle_fullscreen(ctx);
                } else if self.pip_mode {
                    self.exit_pip(ctx);
                }
            }
        });
    }

    fn upload_video_frame_if_needed(&mut self, ctx: &egui::Context) {
        if let Some(ref frame) = self.engine.current_frame {
            if (frame.timestamp_secs - self.last_uploaded_ts).abs() > 0.0001
                || self.video_texture.is_none()
            {
                let size = [frame.width as usize, frame.height as usize];
                if frame.rgba.len() == size[0] * size[1] * 4 {
                    let image = ColorImage::from_rgba_unmultiplied(size, &frame.rgba);
                    match self.video_texture {
                        Some(ref mut tex) => tex.set(image, TextureOptions::LINEAR),
                        None => {
                            self.video_texture = Some(ctx.load_texture(
                                "video_frame",
                                image,
                                TextureOptions::LINEAR,
                            ));
                        }
                    }
                    self.last_uploaded_ts = frame.timestamp_secs;
                }
            }
        }
    }

    fn draw_gradient_background(painter: &egui::Painter, rect: Rect) {
        let mut mesh = Mesh::default();
        mesh.colored_vertex(rect.left_top(), theme::BG_TL);
        mesh.colored_vertex(rect.right_top(), theme::BG_TR);
        mesh.colored_vertex(rect.right_bottom(), theme::BG_BR);
        mesh.colored_vertex(rect.left_bottom(), theme::BG_BL);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(Shape::mesh(mesh));
    }

    fn draw_audio_stage(&self, ui: &mut egui::Ui, rect: Rect, snap: &VisualizerSnapshot) {
        let painter = ui.painter_at(rect);

        // Smooth radial bloom mesh (transparent outer ring — zero hard circle edge!)
        let energy = (snap.rms_level * 2.0).clamp(0.0, 1.0);
        let glow_r = (rect.height() * 0.28 + energy * 34.0).clamp(90.0, 260.0);
        paint_radial_glow(
            &painter,
            Pos2::new(rect.center().x, rect.center().y + 18.0),
            glow_r,
            Color32::from_rgba_unmultiplied(242, 104, 48, (34.0 + energy * 36.0) as u8),
        );

        // Mirrored ambient 32-band FFT spectrum with smooth reflection
        let n = snap.spectrum_bars.len();
        let vis_w = (rect.width() * 0.64).clamp(180.0, 640.0);
        let start_x = rect.center().x - vis_w * 0.5;
        let slot_w = vis_w / n as f32;
        let bar_w = (slot_w * 0.60).max(2.5);
        let base_y = rect.center().y + 112.0;
        let max_h = (rect.height() * 0.24).clamp(36.0, 132.0);

        for (i, &val) in snap.spectrum_bars.iter().enumerate() {
            let h = (val * max_h).max(3.5);
            let x = start_x + i as f32 * slot_w;
            let t = i as f32 / (n - 1) as f32;
            let r = (252.0 - 110.0 * t) as u8;
            let g = (118.0 + 78.0 * (1.0 - (t - 0.35).abs()).clamp(0.0, 1.0)) as u8;
            let b = (62.0 + 188.0 * t) as u8;

            painter.rect_filled(
                Rect::from_min_max(Pos2::new(x, base_y - h), Pos2::new(x + bar_w, base_y)),
                Rounding::same(bar_w * 0.45),
                Color32::from_rgba_unmultiplied(r, g, b, 232),
            );
            let ref_h = (h * 0.24).clamp(2.0, 30.0);
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(x, base_y + 3.0),
                    Pos2::new(x + bar_w, base_y + 3.0 + ref_h),
                ),
                Rounding::same(bar_w * 0.45),
                Color32::from_rgba_unmultiplied(r, g, b, 45),
            );
        }

        if let Some(ref meta) = self.engine.metadata {
            let title = meta.title.as_deref().unwrap_or(&meta.file_name);
            painter.text(
                Pos2::new(rect.center().x, rect.center().y - 104.0),
                Align2::CENTER_CENTER,
                title,
                FontId::proportional(if self.pip_mode { 14.0 } else { 24.0 }),
                theme::TEXT_PRIMARY,
            );
            if !self.pip_mode {
                let sub = format!(
                    "{}  ·  {} Hz  ·  {} ch",
                    meta.format_name.to_uppercase(),
                    meta.sample_rate,
                    meta.channels
                );
                let sub_galley = painter.layout_no_wrap(
                    sub,
                    FontId::proportional(12.0),
                    theme::TEXT_SECONDARY,
                );
                let pill_rect = Rect::from_center_size(
                    Pos2::new(rect.center().x, rect.center().y - 70.0),
                    sub_galley.size() + Vec2::new(20.0, 8.0),
                );
                painter.rect_filled(
                    pill_rect,
                    Rounding::same(10.0),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                );
                painter.galley(
                    pill_rect.min + Vec2::new(10.0, 4.0),
                    sub_galley,
                    theme::TEXT_SECONDARY,
                );
            }
        }
    }

    fn render_floating_top_bar(&mut self, ctx: &egui::Context, canvas_rect: Rect, opacity: f32) {
        if opacity <= 0.02 {
            return;
        }

        let top_rect = Rect::from_min_max(
            canvas_rect.min,
            Pos2::new(canvas_rect.max.x, canvas_rect.min.y + 48.0),
        );

        egui::Area::new(egui::Id::new("floating_top_bar"))
            .fixed_pos(top_rect.min)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_min_size(top_rect.size());
                ui.set_max_size(top_rect.size());

                // Smooth cinema top scrim fade for >= 7:1 title contrast over bright video scenes
                let mut mesh = Mesh::default();
                let top_c = theme::with_alpha(Color32::from_rgba_unmultiplied(8, 10, 18, 215), opacity);
                let bot_c = Color32::from_rgba_unmultiplied(8, 10, 18, 0);
                mesh.colored_vertex(top_rect.left_top(), top_c);
                mesh.colored_vertex(top_rect.right_top(), top_c);
                mesh.colored_vertex(top_rect.right_bottom(), bot_c);
                mesh.colored_vertex(top_rect.left_bottom(), bot_c);
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                ui.painter().add(Shape::mesh(mesh));

                egui::Frame::none()
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                    .show(ui, |ui| {
                        ui.horizontal_centered(|ui| {
                            if self.pip_mode {
                                // Left: PiP badge + draggable title bar (reserve right space for buttons!)
                                let title = self
                                    .engine
                                    .metadata
                                    .as_ref()
                                    .map(|m| m.file_name.clone())
                                    .unwrap_or_else(|| "Rusty Player".to_string());

                                let right_buttons_w = 108.0;
                                let drag_w = (ui.available_width() - right_buttons_w).max(60.0);
                                let (drag_rect, drag_resp) = ui.allocate_exact_size(
                                    Vec2::new(drag_w, 28.0),
                                    Sense::click_and_drag(),
                                );
                                if drag_resp.drag_started() {
                                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                                }
                                if drag_resp.double_clicked() {
                                    self.exit_pip(ctx);
                                }

                                // Draw crisp small PiP glyph + title inside drag strip
                                let p = ui.painter_at(drag_rect);
                                let icon_r = Rect::from_min_size(
                                    Pos2::new(drag_rect.left() + 2.0, drag_rect.center().y - 7.0),
                                    Vec2::new(16.0, 14.0),
                                );
                                paint_vector_icon(
                                    &p,
                                    icon_r,
                                    VectorIcon::PipEnter,
                                    Color32::from_rgb(255, 130, 65),
                                );
                                let text_pos = Pos2::new(icon_r.right() + 7.0, drag_rect.center().y);
                                p.text(
                                    text_pos,
                                    Align2::LEFT_CENTER,
                                    title,
                                    FontId::proportional(12.0),
                                    Color32::from_rgba_unmultiplied(242, 246, 255, 235),
                                );

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if icon_button(
                                            ui,
                                            VectorIcon::Close,
                                            Vec2::new(28.0, 26.0),
                                            false,
                                            Color32::WHITE,
                                        )
                                        .on_hover_text("Close Rusty Player")
                                        .clicked()
                                        {
                                            ctx.send_viewport_cmd(ViewportCommand::Close);
                                        }

                                        if icon_pill_button(
                                            ui,
                                            VectorIcon::PipExit,
                                            "Back",
                                            Color32::WHITE,
                                            true,
                                        )
                                        .on_hover_text("Back to Regular Window (P / Esc)")
                                        .clicked()
                                        {
                                            self.exit_pip(ctx);
                                        }
                                    },
                                );
                            } else {
                                if icon_pill_button(
                                    ui,
                                    VectorIcon::FolderOpen,
                                    "Open",
                                    Color32::WHITE,
                                    false,
                                )
                                .on_hover_text("Open video or audio file")
                                .clicked()
                                {
                                    self.open_files_dialog();
                                }

                                if let Some(ref meta) = self.engine.metadata {
                                    ui.add_space(6.0);
                                    let max_title_w = (ui.available_width() - 150.0).max(80.0);
                                    ui.allocate_ui(Vec2::new(max_title_w, 26.0), |ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&meta.file_name)
                                                    .size(13.0)
                                                    .color(Color32::from_rgba_unmultiplied(
                                                        235, 240, 250, 220,
                                                    )),
                                            )
                                            .truncate(),
                                        );
                                    });
                                }

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if icon_pill_button(
                                            ui,
                                            VectorIcon::PipEnter,
                                            "PiP",
                                            Color32::WHITE,
                                            false,
                                        )
                                        .on_hover_text(
                                            "Picture-in-Picture (also opens automatically when minimized)",
                                        )
                                        .clicked()
                                        {
                                            self.enter_pip(ctx);
                                        }

                                        if !self.playlist.is_empty() {
                                            let q_label = format!("{}", self.playlist.len());
                                            if icon_pill_button(
                                                ui,
                                                VectorIcon::Queue,
                                                &q_label,
                                                Color32::WHITE,
                                                self.show_queue_popup,
                                            )
                                            .on_hover_text("Toggle Play Queue")
                                            .clicked()
                                            {
                                                self.show_queue_popup = !self.show_queue_popup;
                                            }
                                        }
                                    },
                                );
                            }
                        });
                    });
            });
    }

    fn render_floating_bottom_controls(
        &mut self,
        ctx: &egui::Context,
        canvas_rect: Rect,
        opacity: f32,
    ) {
        if opacity <= 0.02 || self.engine.current_path.is_none() {
            return;
        }

        let bar_h = if self.pip_mode { 62.0 } else { 86.0 };
        let margin_x = if self.pip_mode { 10.0 } else { 24.0 };
        let margin_bottom = if self.pip_mode { 10.0 } else { 18.0 };
        let bar_w = (canvas_rect.width() - margin_x * 2.0).clamp(240.0, 980.0);
        let bar_x = canvas_rect.center().x - bar_w * 0.5;
        let bar_y = canvas_rect.bottom() - bar_h - margin_bottom;

        // Soft bottom scrim fade behind the floating glass dock
        let fade_rect = Rect::from_min_max(
            Pos2::new(canvas_rect.left(), canvas_rect.bottom() - bar_h - 54.0),
            canvas_rect.max,
        );
        egui::Area::new(egui::Id::new("bottom_vignette"))
            .fixed_pos(fade_rect.min)
            .order(egui::Order::Middle)
            .interactable(false)
            .show(ctx, |ui| {
                let mut mesh = Mesh::default();
                let top_c = Color32::from_rgba_unmultiplied(6, 8, 16, 0);
                let bot_c = theme::with_alpha(Color32::from_rgba_unmultiplied(6, 8, 16, 200), opacity);
                mesh.colored_vertex(fade_rect.left_top(), top_c);
                mesh.colored_vertex(fade_rect.right_top(), top_c);
                mesh.colored_vertex(fade_rect.right_bottom(), bot_c);
                mesh.colored_vertex(fade_rect.left_bottom(), bot_c);
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                ui.painter().add(Shape::mesh(mesh));
            });

        egui::Area::new(egui::Id::new("floating_controls_dock"))
            .fixed_pos(Pos2::new(bar_x, bar_y))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_width(bar_w);

                let dock_frame = egui::Frame::none()
                    .fill(theme::glass_dock(opacity))
                    .stroke(Stroke::new(1.0_f32, theme::glass_border(opacity)))
                    .rounding(Rounding::same(16.0))
                    .inner_margin(egui::Margin::symmetric(
                        if self.pip_mode { 10.0 } else { 18.0 },
                        if self.pip_mode { 6.0 } else { 10.0 },
                    ));

                dock_frame.show(ui, |ui| {
                    let dur = self.engine.duration_secs();
                    let pos = self.engine.position_secs();
                    if !self.is_scrubbing {
                        self.scrub_value = pos;
                    }

                    // Row 1: Custom Cinema Timeline Scrubber with hover time tooltip & smooth glow
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format_duration(self.scrub_value))
                                .monospace()
                                .size(11.5)
                                .color(theme::with_alpha(theme::TEXT_PRIMARY, opacity)),
                        );

                        let slider_w = (ui.available_width() - 54.0).max(60.0);
                        let (changed, dragging, released) = custom_timeline_scrubber(
                            ui,
                            &mut self.scrub_value,
                            dur.max(0.1),
                            slider_w,
                            opacity,
                        );
                        if dragging {
                            self.is_scrubbing = true;
                        }
                        if released || (changed && !dragging) {
                            self.is_scrubbing = false;
                            self.engine.seek(self.scrub_value);
                        }

                        ui.label(
                            RichText::new(format_duration(dur))
                                .monospace()
                                .size(11.5)
                                .color(theme::with_alpha(theme::TEXT_SECONDARY, opacity)),
                        );
                    });

                    ui.add_space(if self.pip_mode { 2.0 } else { 6.0 });

                    // Row 2: Crisp Vector Transport Controls + Boostable Volume Slider (0% - 300%)
                    ui.horizontal(|ui| {
                        if !self.pip_mode && self.playlist.len() > 1 {
                            if icon_button(
                                ui,
                                VectorIcon::Prev,
                                Vec2::new(28.0, 28.0),
                                false,
                                Color32::WHITE,
                            )
                            .on_hover_text("Previous")
                            .clicked()
                            {
                                self.play_prev();
                            }
                        }

                        if !self.pip_mode {
                            if icon_button(
                                ui,
                                VectorIcon::Back10,
                                Vec2::new(32.0, 28.0),
                                false,
                                Color32::WHITE,
                            )
                            .on_hover_text("Back 10s (←)")
                            .clicked()
                            {
                                self.engine.seek((pos - 10.0).max(0.0));
                                self.show_toast("-10s");
                            }
                        }

                        let play_icon = if self.engine.is_playing() {
                            VectorIcon::Pause
                        } else {
                            VectorIcon::Play
                        };
                        if icon_button(
                            ui,
                            play_icon,
                            Vec2::new(36.0, 28.0),
                            true,
                            Color32::WHITE,
                        )
                        .on_hover_text("Play / Pause (Space)")
                        .clicked()
                        {
                            self.toggle_play_with_pulse();
                        }

                        if !self.pip_mode {
                            if icon_button(
                                ui,
                                VectorIcon::Forward10,
                                Vec2::new(32.0, 28.0),
                                false,
                                Color32::WHITE,
                            )
                            .on_hover_text("Forward 10s (→)")
                            .clicked()
                            {
                                self.engine.seek((pos + 10.0).min(dur.max(pos + 10.0)));
                                self.show_toast("+10s");
                            }
                        }

                        if !self.pip_mode && self.playlist.len() > 1 {
                            if icon_button(
                                ui,
                                VectorIcon::Next,
                                Vec2::new(28.0, 28.0),
                                false,
                                Color32::WHITE,
                            )
                            .on_hover_text("Next")
                            .clicked()
                            {
                                self.play_next();
                            }
                        }

                        ui.add_space(6.0);

                        // Volume Slider going smoothly past 100% up to 300%
                        {
                            let mut cfg = self.engine.booster_config.lock();
                            let pct_i = (cfg.gain * 100.0).round() as i32;
                            let is_boosted = !cfg.muted && pct_i > 100;

                            let vol_icon = if cfg.muted || pct_i == 0 {
                                VectorIcon::VolumeMute
                            } else if is_boosted {
                                VectorIcon::VolumeBoost
                            } else {
                                VectorIcon::VolumeHigh
                            };
                            let vol_color = if is_boosted {
                                Color32::from_rgb(255, 145, 70)
                            } else {
                                Color32::WHITE
                            };

                            if icon_button(ui, vol_icon, Vec2::new(28.0, 26.0), false, vol_color)
                                .on_hover_text("Mute / Unmute (M)")
                                .clicked()
                            {
                                cfg.muted = !cfg.muted;
                            }

                            let mut pct = cfg.gain * 100.0;
                            let vol_w = if self.pip_mode { 76.0 } else { 134.0 };
                            if custom_volume_boost_slider(ui, &mut pct, vol_w, cfg.muted, opacity) {
                                cfg.gain = pct / 100.0;
                                if cfg.gain > 0.0 {
                                    cfg.muted = false;
                                }
                            }

                            let pct_color = if cfg.muted {
                                theme::TEXT_MUTED
                            } else if is_boosted {
                                theme::BOOST_AMBER
                            } else {
                                theme::TEXT_PRIMARY
                            };
                            ui.label(
                                RichText::new(format!("{}%", pct.round() as i32))
                                    .monospace()
                                    .size(11.5)
                                    .strong()
                                    .color(theme::with_alpha(pct_color, opacity)),
                            );
                        }

                        // Right-aligned controls
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if self.pip_mode {
                                if icon_button(
                                    ui,
                                    VectorIcon::PipExit,
                                    Vec2::new(28.0, 26.0),
                                    true,
                                    Color32::WHITE,
                                )
                                .on_hover_text("Back to Regular Window (P / Esc)")
                                .clicked()
                                {
                                    self.exit_pip(ctx);
                                }
                            } else {
                                let fs_icon = if self.is_fullscreen {
                                    VectorIcon::FullscreenExit
                                } else {
                                    VectorIcon::FullscreenEnter
                                };
                                if icon_button(
                                    ui,
                                    fs_icon,
                                    Vec2::new(28.0, 28.0),
                                    false,
                                    Color32::WHITE,
                                )
                                .on_hover_text("Fullscreen (F)")
                                .clicked()
                                {
                                    self.toggle_fullscreen(ctx);
                                }

                                if icon_button(
                                    ui,
                                    VectorIcon::PipEnter,
                                    Vec2::new(28.0, 28.0),
                                    false,
                                    Color32::WHITE,
                                )
                                .on_hover_text("Picture-in-Picture (P)")
                                .clicked()
                                {
                                    self.enter_pip(ctx);
                                }

                                // Video Aspect / Fit / Crop / Stretch selector button (when playing video)
                                if self
                                    .engine
                                    .metadata
                                    .as_ref()
                                    .map(|m| m.has_video)
                                    .unwrap_or(false)
                                {
                                    let is_custom = self.video_scale_mode != VideoScaleMode::Fit;
                                    let btn_resp = icon_pill_button(
                                        ui,
                                        VectorIcon::AspectMode,
                                        self.video_scale_mode.short_label(),
                                        if is_custom {
                                            Color32::from_rgb(255, 165, 95)
                                        } else {
                                            Color32::WHITE
                                        },
                                        self.show_scale_popup,
                                    )
                                    .on_hover_text(
                                        "Video Fit / Crop / Stretch / Aspect Ratio (A to cycle)",
                                    );
                                    if btn_resp.clicked() {
                                        self.show_scale_popup = !self.show_scale_popup;
                                        if self.show_scale_popup {
                                            self.show_queue_popup = false;
                                        }
                                    }
                                }

                                let loop_col = if self.engine.loop_playback {
                                    Color32::from_rgb(255, 135, 70)
                                } else {
                                    Color32::from_rgb(200, 206, 222)
                                };
                                if icon_button(
                                    ui,
                                    VectorIcon::Repeat,
                                    Vec2::new(28.0, 28.0),
                                    false,
                                    loop_col,
                                )
                                .on_hover_text("Repeat Track")
                                .clicked()
                                {
                                    self.engine.loop_playback = !self.engine.loop_playback;
                                }

                                let spd = self.engine.playback_speed();
                                let spd_label = if (spd - 1.0).abs() < 0.01 {
                                    "1x".to_string()
                                } else {
                                    format!("{:.2}x", spd)
                                        .trim_end_matches('0')
                                        .trim_end_matches('.')
                                        .to_string()
                                };
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(spd_label)
                                                .size(11.5)
                                                .strong()
                                                .color(Color32::WHITE),
                                        )
                                        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 18))
                                        .min_size(Vec2::new(34.0, 26.0))
                                        .rounding(Rounding::same(8.0)),
                                    )
                                    .on_hover_text("Click to change playback speed")
                                    .clicked()
                                {
                                    let presets = [0.5_f32, 0.75, 1.0, 1.25, 1.5, 2.0];
                                    let next_idx = presets
                                        .iter()
                                        .position(|&p| (p - spd).abs() < 0.05)
                                        .map(|i| (i + 1) % presets.len())
                                        .unwrap_or(2);
                                    self.engine.set_playback_speed(presets[next_idx]);
                                }
                            }
                        });
                    });
                });
            });
    }

    fn render_scale_popup(&mut self, ctx: &egui::Context, canvas_rect: Rect) {
        if !self.show_scale_popup || self.pip_mode {
            return;
        }
        let w = 210.0;
        let bar_w = (canvas_rect.width() - 44.0).clamp(240.0, 960.0);
        let right_edge = canvas_rect.center().x + bar_w * 0.5;
        let popup_h = 225.0;
        let pos = Pos2::new(
            (right_edge - w - 54.0).max(canvas_rect.left() + 12.0),
            (canvas_rect.bottom() - 82.0 - 18.0 - popup_h - 10.0).max(canvas_rect.top() + 52.0),
        );

        egui::Area::new(egui::Id::new("scale_mode_popup"))
            .fixed_pos(pos)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(theme::glass_flyout())
                    .stroke(Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_unmultiplied(255, 255, 255, 34),
                    ))
                    .rounding(Rounding::same(14.0))
                    .inner_margin(egui::Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.set_width(w);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Video Fit & Aspect")
                                    .size(12.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new("Key: A")
                                            .monospace()
                                            .size(10.5)
                                            .color(Color32::from_rgb(150, 160, 185)),
                                    );
                                },
                            );
                        });
                        ui.add_space(4.0);
                        ui.separator();
                        ui.add_space(4.0);

                        for mode in VideoScaleMode::ALL {
                            let active = self.video_scale_mode == mode;
                            let fill = if active {
                                Color32::from_rgb(238, 100, 48)
                            } else {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 10)
                            };
                            let text_col = if active {
                                Color32::WHITE
                            } else {
                                Color32::from_rgb(220, 226, 242)
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(mode.display_name())
                                            .size(12.0)
                                            .color(text_col),
                                    )
                                    .fill(fill)
                                    .min_size(Vec2::new(w, 26.0))
                                    .rounding(Rounding::same(7.0)),
                                )
                                .clicked()
                            {
                                self.video_scale_mode = mode;
                                self.show_scale_popup = false;
                                self.show_toast(format!("Video: {}", mode.display_name()));
                            }
                            ui.add_space(3.0);
                        }
                    });
            });
    }

    fn render_queue_popup(&mut self, ctx: &egui::Context, canvas_rect: Rect) {
        if !self.show_queue_popup || self.pip_mode {
            return;
        }
        let w = 280.0;
        let pos = Pos2::new(canvas_rect.right() - w - 16.0, canvas_rect.top() + 52.0);
        egui::Area::new(egui::Id::new("queue_popup"))
            .fixed_pos(pos)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(theme::glass_flyout())
                    .stroke(Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_unmultiplied(255, 255, 255, 34),
                    ))
                    .rounding(Rounding::same(14.0))
                    .inner_margin(egui::Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.set_width(w);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Play Queue").strong().color(Color32::WHITE));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if icon_button(
                                        ui,
                                        VectorIcon::Close,
                                        Vec2::new(22.0, 22.0),
                                        false,
                                        Color32::WHITE,
                                    )
                                    .clicked()
                                    {
                                        self.show_queue_popup = false;
                                    }
                                    if ui.small_button("+ Add").clicked() {
                                        self.open_files_dialog();
                                    }
                                },
                            );
                        });
                        ui.separator();
                        let mut pick = None;
                        egui::ScrollArea::vertical()
                            .max_height(260.0)
                            .show(ui, |ui| {
                                for (i, entry) in self.playlist.iter().enumerate() {
                                    let active = self.current_index == Some(i);
                                    let label = if active {
                                        format!("> {}", entry.title)
                                    } else {
                                        entry.title.clone()
                                    };
                                    let col = if active {
                                        Color32::from_rgb(255, 145, 80)
                                    } else {
                                        Color32::from_rgb(220, 226, 240)
                                    };
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add(
                                                egui::Label::new(
                                                    RichText::new(label).size(12.0).color(col),
                                                )
                                                .truncate()
                                                .sense(Sense::click()),
                                            )
                                            .clicked()
                                        {
                                            pick = Some(i);
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(&entry.duration_label)
                                                        .monospace()
                                                        .size(10.5)
                                                        .color(Color32::from_rgb(145, 155, 175)),
                                                );
                                            },
                                        );
                                    });
                                    ui.add_space(4.0);
                                }
                            });
                        if let Some(i) = pick {
                            self.play_index(i);
                            self.show_queue_popup = false;
                        }
                    });
            });
    }
}

impl eframe::App for RustyPlayerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.has_media_loaded_flag
            .store(self.engine.current_path.is_some() && !self.pip_mode, Ordering::Relaxed);
        self.poll_updater(ctx);
        self.check_auto_pip_on_minimize(ctx);
        self.handle_input(ctx);

        let ended = self.engine.tick();
        if ended && self.playlist.len() > 1 {
            self.play_next();
        }

        self.upload_video_frame_if_needed(ctx);
        let snap = self.engine.visualizer_snapshot();

        let has_video = self
            .engine
            .metadata
            .as_ref()
            .map(|m| m.has_video)
            .unwrap_or(false);

        let pointer_in_window = ctx.input(|i| i.pointer.hover_pos().is_some());
        let controls_visible = if self.pip_mode {
            // In PiP, show controls cleanly whenever hovered or paused so Back/Play are always easy to hit
            pointer_in_window || !self.engine.is_playing() || self.is_scrubbing
        } else {
            !has_video
                || !self.engine.is_playing()
                || self.is_scrubbing
                || self.show_queue_popup
                || self.show_scale_popup
                || self.last_pointer_activity.elapsed() < Duration::from_millis(2200)
        };

        // Smooth fade-in (150ms) and gentle fade-out (280ms) per ui-ux-pro-max motion guidelines
        let dt = ctx.input(|i| i.unstable_dt).clamp(0.001, 0.1);
        let target_op = if controls_visible { 1.0_f32 } else { 0.0_f32 };
        let speed = if target_op > self.controls_opacity { 8.5 } else { 4.2 };
        self.controls_opacity += (target_op - self.controls_opacity) * (speed * dt).min(1.0);
        if (target_op - self.controls_opacity).abs() < 0.01 {
            self.controls_opacity = target_op;
        }
        let controls_opacity = self.controls_opacity;

        let mut canvas_rect = Rect::NOTHING;

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                canvas_rect = ui.available_rect_before_wrap();
                let painter = ui.painter_at(canvas_rect);

                if has_video {
                    // Pure OLED cinema black letterbox/pillarbox whenever playing video
                    painter.rect_filled(canvas_rect, Rounding::ZERO, Color32::BLACK);
                } else {
                    Self::draw_gradient_background(&painter, canvas_rect);
                }

                // In PiP mode, only allow dragging/clicking on the middle video area so it NEVER
                // intercepts clicks on the floating top bar or bottom controls!
                let interact_rect = if self.pip_mode && controls_visible {
                    Rect::from_min_max(
                        Pos2::new(canvas_rect.left(), (canvas_rect.top() + 46.0).min(canvas_rect.bottom())),
                        Pos2::new(canvas_rect.right(), (canvas_rect.bottom() - 74.0).max(canvas_rect.top() + 46.0)),
                    )
                } else {
                    canvas_rect
                };

                let sense = if self.pip_mode {
                    Sense::click_and_drag()
                } else {
                    Sense::click()
                };
                let resp = ui.interact(interact_rect, egui::Id::new("video_canvas"), sense);

                if self.pip_mode && resp.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                } else if resp.double_clicked() {
                    if self.pip_mode {
                        self.exit_pip(ctx);
                    } else {
                        self.toggle_fullscreen(ctx);
                    }
                } else if resp.clicked() && self.engine.current_path.is_some() {
                    self.toggle_play_with_pulse();
                }

                if self.engine.current_path.is_none() {
                    // Centered Fluent Glassmorphic Hero Drop-Zone Card (ui-ux-pro-max OLED + Glassmorphism)
                    let is_hovering_files = ctx.input(|i| !i.raw.hovered_files.is_empty());
                    let card_w = (canvas_rect.width() - 48.0).clamp(320.0, 520.0);
                    let card_h = 330.0_f32.min(canvas_rect.height() - 96.0).max(240.0);
                    let card_rect = Rect::from_center_size(canvas_rect.center(), Vec2::new(card_w, card_h));

                    // Smooth radial bloom glow behind hero card (fades seamlessly to transparent)
                    paint_radial_glow(
                        &painter,
                        card_rect.center(),
                        card_w * 0.56,
                        Color32::from_rgba_unmultiplied(242, 104, 48, if is_hovering_files { 58 } else { 32 }),
                    );
                    painter.rect_filled(
                        card_rect,
                        Rounding::same(20.0),
                        Color32::from_rgba_unmultiplied(16, 20, 34, 198),
                    );
                    painter.rect_stroke(
                        card_rect,
                        Rounding::same(20.0),
                        Stroke::new(
                            if is_hovering_files { 2.0_f32 } else { 1.0_f32 },
                            if is_hovering_files {
                                theme::ACCENT
                            } else {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 30)
                            },
                        ),
                    );

                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(card_rect), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(26.0);
                            if let Some(ref logo) = self.logo_texture {
                                ui.image((logo.id(), Vec2::new(72.0, 72.0)));
                                ui.add_space(12.0);
                            }
                            ui.label(
                                RichText::new("Rusty Player")
                                    .size(26.0)
                                    .strong()
                                    .color(theme::TEXT_PRIMARY),
                            );
                            ui.add_space(6.0);
                            let subtitle = if is_hovering_files {
                                "Release to play immediately"
                            } else {
                                "Drop any video or audio file here — fast, native Rust"
                            };
                            ui.label(
                                RichText::new(subtitle)
                                    .size(13.0)
                                    .color(if is_hovering_files {
                                        theme::BOOST_AMBER
                                    } else {
                                        theme::TEXT_SECONDARY
                                    }),
                            );
                            ui.add_space(22.0);
                            ui.horizontal(|ui| {
                                let total_btn_w = if cfg!(windows) { 318.0 } else { 152.0 };
                                let pad = ((ui.available_width() - total_btn_w) * 0.5).max(0.0);
                                ui.add_space(pad);

                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("Open File")
                                                .size(14.0)
                                                .strong()
                                                .color(Color32::WHITE),
                                        )
                                        .fill(theme::ACCENT)
                                        .min_size(Vec2::new(152.0, 40.0))
                                        .rounding(Rounding::same(11.0)),
                                    )
                                    .clicked()
                                {
                                    self.open_files_dialog();
                                }

                                #[cfg(windows)]
                                {
                                    ui.add_space(10.0);
                                    let btn_label = if self.is_windows_installed {
                                        "Set Default App"
                                    } else {
                                        "Install to Windows"
                                    };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(btn_label)
                                                    .size(13.5)
                                                    .strong()
                                                    .color(theme::TEXT_PRIMARY),
                                            )
                                            .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 22))
                                            .stroke(Stroke::new(
                                                1.0_f32,
                                                Color32::from_rgba_unmultiplied(255, 255, 255, 34),
                                            ))
                                            .min_size(Vec2::new(156.0, 40.0))
                                            .rounding(Rounding::same(11.0)),
                                        )
                                        .on_hover_text(
                                            "Install Rusty Player as a Windows app & open Default Apps",
                                        )
                                        .clicked()
                                    {
                                        if self.is_windows_installed {
                                            open_windows_default_apps_settings();
                                        } else {
                                            match install_windows_app(None, None, EMBEDDED_ICO, true) {
                                                Ok(_) => {
                                                    self.is_windows_installed = true;
                                                    open_windows_default_apps_settings();
                                                    self.show_toast("Installed to Windows! Select Rusty Player in Default Apps.");
                                                }
                                                Err(e) => {
                                                    self.show_toast(format!("Install error: {}", e));
                                                }
                                            }
                                        }
                                    }
                                }
                            });

                            ui.add_space(20.0);
                            // Crisp ASCII keyboard shortcut hint strip (zero missing arrow glyphs)
                            ui.label(
                                RichText::new("Space Play  ·  Left/Right 10s  ·  A Fit/Crop  ·  P PiP  ·  F Fullscreen")
                                    .size(11.0)
                                    .color(theme::TEXT_MUTED),
                            );
                        });
                    });
                } else if has_video {
                    if let Some(ref tex) = self.video_texture {
                        let tex_size = tex.size_vec2();
                        let mode = if self.pip_mode {
                            VideoScaleMode::Fit
                        } else {
                            self.video_scale_mode
                        };
                        let (img_rect, uv_rect) = mode.compute_layout(canvas_rect, tex_size);
                        painter.image(tex.id(), img_rect, uv_rect, Color32::WHITE);
                    }
                } else {
                    self.draw_audio_stage(ui, canvas_rect, &snap);
                }

                if self.pip_mode {
                    painter.rect_stroke(
                        canvas_rect,
                        Rounding::ZERO,
                        Stroke::new(
                            1.5_f32,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 50),
                        ),
                    );
                }

                // Brief center micro-interaction icon pulse on Play/Pause or 10s skip (380ms fade-scale)
                if let Some((pulse_icon, ts)) = self.center_pulse {
                    let elapsed = ts.elapsed().as_secs_f32();
                    if elapsed < 0.38 {
                        let t = elapsed / 0.38;
                        let alpha = (1.0 - t).powf(1.4);
                        let radius = 26.0 + t * 14.0;
                        painter.circle_filled(
                            canvas_rect.center(),
                            radius,
                            Color32::from_rgba_unmultiplied(12, 16, 28, (185.0 * alpha) as u8),
                        );
                        painter.circle_stroke(
                            canvas_rect.center(),
                            radius,
                            Stroke::new(
                                1.2_f32,
                                Color32::from_rgba_unmultiplied(255, 255, 255, (60.0 * alpha) as u8),
                            ),
                        );
                        let icon_r = Rect::from_center_size(
                            canvas_rect.center(),
                            Vec2::new(22.0, 20.0),
                        );
                        paint_vector_icon(
                            &painter,
                            icon_r,
                            pulse_icon,
                            Color32::from_rgba_unmultiplied(255, 255, 255, (245.0 * alpha) as u8),
                        );
                    } else {
                        self.center_pulse = None;
                    }
                }

                if let Some((ref msg, ts)) = self.toast {
                    if ts.elapsed() < Duration::from_secs(2) {
                        let galley = painter.layout_no_wrap(
                            msg.clone(),
                            FontId::proportional(12.5),
                            Color32::WHITE,
                        );
                        let pill_size = galley.size() + Vec2::new(22.0, 10.0);
                        let pill_rect = Rect::from_center_size(
                            Pos2::new(canvas_rect.center().x, canvas_rect.top() + 56.0),
                            pill_size,
                        );
                        painter.rect_filled(
                            pill_rect,
                            Rounding::same(12.0),
                            Color32::from_rgba_unmultiplied(16, 20, 30, 215),
                        );
                        painter.galley(
                            pill_rect.min + Vec2::new(11.0, 5.0),
                            galley,
                            Color32::WHITE,
                        );
                    }
                }
            });

        self.render_floating_top_bar(ctx, canvas_rect, controls_opacity);
        self.render_floating_bottom_controls(ctx, canvas_rect, controls_opacity);
        self.render_queue_popup(ctx, canvas_rect);
        self.render_scale_popup(ctx, canvas_rect);
        self.render_update_banner(ctx, canvas_rect);

        let animating = (controls_opacity > 0.0 && controls_opacity < 1.0)
            || self.center_pulse.is_some();
        if self.engine.is_playing() || animating {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
    }
}

/// Paints a soft radial gradient bloom using a triangle fan mesh (opaque-ish center -> 0 alpha edge).
fn paint_radial_glow(painter: &egui::Painter, center: Pos2, radius: f32, center_color: Color32) {
    let segs = 36usize;
    let edge_color = Color32::from_rgba_unmultiplied(center_color.r(), center_color.g(), center_color.b(), 0);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, center_color);
    for i in 0..=segs {
        let ang = (i as f32 / segs as f32) * std::f32::consts::TAU;
        let pt = Pos2::new(center.x + radius * ang.cos(), center.y + radius * ang.sin());
        mesh.colored_vertex(pt, edge_color);
    }
    for i in 1..=segs as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    painter.add(Shape::mesh(mesh));
}

/// Custom sleek cinema timeline scrubber with hover preview timestamp & smooth track expansion.
/// Returns `(changed, is_dragging, released)`.
fn custom_timeline_scrubber(
    ui: &mut Ui,
    value: &mut f64,
    max_val: f64,
    width: f32,
    opacity: f32,
) -> (bool, bool, bool) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width.max(40.0), 20.0), Sense::click_and_drag());
    let hovered = resp.hovered();
    let dragging = resp.dragged();
    let active = hovered || dragging;

    let mut changed = false;
    if (resp.clicked() || dragging) && resp.interact_pointer_pos().is_some() {
        let px = resp.interact_pointer_pos().unwrap().x;
        let t = ((px - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0) as f64;
        *value = t * max_val;
        changed = true;
    }

    let p = ui.painter();
    let cy = rect.center().y;
    let track_h = if active { 6.0 } else { 4.0 };
    let track_rect = Rect::from_min_max(
        Pos2::new(rect.left(), cy - track_h * 0.5),
        Pos2::new(rect.right(), cy + track_h * 0.5),
    );
    p.rect_filled(
        track_rect,
        Rounding::same(track_h * 0.5),
        theme::with_alpha(Color32::from_rgba_unmultiplied(255, 255, 255, 42), opacity),
    );

    let frac = ((*value / max_val.max(0.001)).clamp(0.0, 1.0)) as f32;
    let fill_x = rect.left() + rect.width() * frac;
    let fill_rect = Rect::from_min_max(
        Pos2::new(rect.left(), cy - track_h * 0.5),
        Pos2::new(fill_x.max(rect.left() + track_h), cy + track_h * 0.5),
    );
    p.rect_filled(
        fill_rect,
        Rounding::same(track_h * 0.5),
        theme::with_alpha(theme::ACCENT, opacity),
    );

    // Thumb knob with soft halo when hovered/dragged
    let knob_r = if dragging {
        7.5
    } else if hovered {
        6.5
    } else {
        4.5
    };
    if active {
        p.circle_filled(
            Pos2::new(fill_x, cy),
            knob_r + 3.5,
            theme::with_alpha(Color32::from_rgba_unmultiplied(242, 104, 48, 85), opacity),
        );
    }
    p.circle_filled(
        Pos2::new(fill_x, cy),
        knob_r,
        theme::with_alpha(Color32::WHITE, opacity),
    );

    // Hover preview timestamp bubble floating cleanly above the cursor
    if hovered && !dragging {
        if let Some(hpos) = resp.hover_pos() {
            let ht = ((hpos.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0) as f64;
            let preview_txt = format_duration(ht * max_val);
            let galley = p.layout_no_wrap(
                preview_txt,
                FontId::monospace(10.5),
                theme::TEXT_PRIMARY,
            );
            let tip_size = galley.size() + Vec2::new(12.0, 6.0);
            let tip_x = hpos.x.clamp(rect.left() + tip_size.x * 0.5, rect.right() - tip_size.x * 0.5);
            let tip_rect = Rect::from_center_size(Pos2::new(tip_x, rect.top() - 12.0), tip_size);
            p.rect_filled(tip_rect, Rounding::same(6.0), theme::glass_flyout());
            p.rect_stroke(
                tip_rect,
                Rounding::same(6.0),
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 34)),
            );
            p.galley(tip_rect.min + Vec2::new(6.0, 3.0), galley, theme::TEXT_PRIMARY);
        }
    }

    (changed, dragging, resp.drag_stopped())
}

/// Custom 0%–300% Volume + Audio Booster slider with subtle 100% unity notch & warm amber boost segment.
fn custom_volume_boost_slider(
    ui: &mut Ui,
    pct: &mut f32,
    width: f32,
    muted: bool,
    opacity: f32,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width.max(48.0), 20.0), Sense::click_and_drag());
    let hovered = resp.hovered();
    let dragging = resp.dragged();

    let mut changed = false;
    if (resp.clicked() || dragging) && resp.interact_pointer_pos().is_some() {
        let px = resp.interact_pointer_pos().unwrap().x;
        let t = ((px - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
        // Snap gently to 5% increments (and magnetic snap right at 100%)
        let raw = (t * 300.0 / 5.0).round() * 5.0;
        *pct = if (raw - 100.0).abs() <= 4.0 { 100.0 } else { raw };
        changed = true;
    }

    let p = ui.painter();
    let cy = rect.center().y;
    let track_h = if hovered || dragging { 5.5 } else { 4.0 };
    let track_rect = Rect::from_min_max(
        Pos2::new(rect.left(), cy - track_h * 0.5),
        Pos2::new(rect.right(), cy + track_h * 0.5),
    );
    p.rect_filled(
        track_rect,
        Rounding::same(track_h * 0.5),
        theme::with_alpha(Color32::from_rgba_unmultiplied(255, 255, 255, 38), opacity),
    );

    // Subtle unity tick mark at 100% (1/3 along the 0..300% track)
    let notch_x = rect.left() + rect.width() * (100.0 / 300.0);
    p.line_segment(
        [Pos2::new(notch_x, cy - 5.5), Pos2::new(notch_x, cy + 5.5)],
        Stroke::new(
            1.2_f32,
            theme::with_alpha(Color32::from_rgba_unmultiplied(255, 255, 255, 95), opacity),
        ),
    );

    let effective_pct = if muted { 0.0 } else { (*pct).clamp(0.0, 300.0) };
    let frac = effective_pct / 300.0;
    let fill_x = rect.left() + rect.width() * frac;

    if effective_pct > 0.0 {
        let normal_end = fill_x.min(notch_x);
        // 0%..100% segment in clean crisp white/orange accent
        p.rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.left(), cy - track_h * 0.5),
                Pos2::new(normal_end.max(rect.left() + track_h), cy + track_h * 0.5),
            ),
            Rounding::same(track_h * 0.5),
            theme::with_alpha(theme::ACCENT, opacity),
        );
        // 100%..300% boost segment in glowing amber-gold so boosted state is unmistakable
        if effective_pct > 100.0 {
            p.rect_filled(
                Rect::from_min_max(
                    Pos2::new(notch_x, cy - track_h * 0.5),
                    Pos2::new(fill_x, cy + track_h * 0.5),
                ),
                Rounding::same(track_h * 0.5),
                theme::with_alpha(theme::BOOST_AMBER, opacity),
            );
        }
    }

    let knob_r = if dragging { 6.5 } else if hovered { 5.8 } else { 4.5 };
    p.circle_filled(
        Pos2::new(fill_x, cy),
        knob_r,
        theme::with_alpha(
            if effective_pct > 100.0 {
                theme::BOOST_AMBER
            } else {
                Color32::WHITE
            },
            opacity,
        ),
    );

    changed
}

/// Custom vector icon button (never shows missing Unicode boxes!) with crisp press & hover states.
fn icon_button(
    ui: &mut Ui,
    icon: VectorIcon,
    size: Vec2,
    accent: bool,
    fg: Color32,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if accent {
        if resp.is_pointer_button_down_on() {
            Color32::from_rgb(212, 82, 32)
        } else if resp.hovered() {
            theme::ACCENT_HOVER
        } else {
            theme::ACCENT
        }
    } else if resp.is_pointer_button_down_on() {
        Color32::from_rgba_unmultiplied(255, 255, 255, 58)
    } else if resp.hovered() {
        Color32::from_rgba_unmultiplied(255, 255, 255, 38)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 16)
    };

    let rounding = if accent && size.x > size.y {
        Rounding::same(size.y * 0.5)
    } else {
        Rounding::same(9.0)
    };
    ui.painter().rect_filled(rect, rounding, bg);
    if resp.hovered() && !accent {
        ui.painter().rect_stroke(
            rect,
            rounding,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 42)),
        );
    }

    let icon_rect = if matches!(icon, VectorIcon::Back10 | VectorIcon::Forward10) {
        Rect::from_center_size(rect.center(), Vec2::new(22.0, 20.0))
    } else {
        Rect::from_center_size(rect.center(), Vec2::new(15.0, 14.0))
    };
    paint_vector_icon(ui.painter(), icon_rect, icon, fg);
    resp
}

/// Custom vector icon + crisp text pill button.
fn icon_pill_button(
    ui: &mut Ui,
    icon: VectorIcon,
    label: &str,
    fg: Color32,
    accent: bool,
) -> Response {
    let font = FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let total_w = 10.0 + 16.0 + 6.0 + galley.size().x + 10.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, 26.0), Sense::click());

    let bg = if accent {
        if resp.hovered() {
            Color32::from_rgb(252, 118, 62)
        } else {
            Color32::from_rgb(238, 100, 48)
        }
    } else if resp.hovered() {
        Color32::from_rgba_unmultiplied(255, 255, 255, 46)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 22)
    };
    ui.painter().rect_filled(rect, Rounding::same(8.0), bg);

    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 9.0, rect.center().y - 6.5),
        Vec2::new(15.0, 13.0),
    );
    paint_vector_icon(ui.painter(), icon_rect, icon, fg);
    ui.painter().galley(
        Pos2::new(icon_rect.right() + 6.0, rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );
    resp
}

/// Draws crisp vector UI icons using egui's Painter (zero font-glyph dependency).
fn paint_vector_icon(p: &egui::Painter, r: Rect, icon: VectorIcon, color: Color32) {
    let stroke = Stroke::new(1.6_f32, color);
    let thin = Stroke::new(1.3_f32, color);

    match icon {
        VectorIcon::PipEnter => {
            // Outer monitor/screen rectangle + filled inset mini PiP screen in bottom-right
            p.rect_stroke(r, Rounding::same(2.0), thin);
            let pip_box = Rect::from_min_max(
                Pos2::new(r.left() + r.width() * 0.44, r.top() + r.height() * 0.44),
                Pos2::new(r.right() - 2.0, r.bottom() - 2.0),
            );
            p.rect_filled(pip_box, Rounding::same(1.5), color);
        }
        VectorIcon::PipExit => {
            // Outer frame + arrow pointing back up-left out of the corner PiP box
            p.rect_stroke(r, Rounding::same(2.0), thin);
            let tip = Pos2::new(r.left() + 3.5, r.top() + 3.5);
            let tail = Pos2::new(r.right() - 3.5, r.bottom() - 3.5);
            p.line_segment([tail, tip], stroke);
            p.line_segment([tip, Pos2::new(tip.x + 4.5, tip.y)], stroke);
            p.line_segment([tip, Pos2::new(tip.x, tip.y + 4.5)], stroke);
        }
        VectorIcon::FullscreenEnter => {
            let l = r.left() + 1.5;
            let t = r.top() + 1.5;
            let ri = r.right() - 1.5;
            let b = r.bottom() - 1.5;
            let arm = 4.0;
            // Four outward corners
            p.line_segment([Pos2::new(l, t + arm), Pos2::new(l, t)], stroke);
            p.line_segment([Pos2::new(l, t), Pos2::new(l + arm, t)], stroke);

            p.line_segment([Pos2::new(ri - arm, t), Pos2::new(ri, t)], stroke);
            p.line_segment([Pos2::new(ri, t), Pos2::new(ri, t + arm)], stroke);

            p.line_segment([Pos2::new(l, b - arm), Pos2::new(l, b)], stroke);
            p.line_segment([Pos2::new(l, b), Pos2::new(l + arm, b)], stroke);

            p.line_segment([Pos2::new(ri - arm, b), Pos2::new(ri, b)], stroke);
            p.line_segment([Pos2::new(ri, b), Pos2::new(ri, b - arm)], stroke);
        }
        VectorIcon::FullscreenExit => {
            let c = r.center();
            let d = 2.0;
            let arm = 3.5;
            // Four inward corners
            p.line_segment([Pos2::new(c.x - d - arm, c.y - d), Pos2::new(c.x - d, c.y - d)], stroke);
            p.line_segment([Pos2::new(c.x - d, c.y - d - arm), Pos2::new(c.x - d, c.y - d)], stroke);

            p.line_segment([Pos2::new(c.x + d + arm, c.y - d), Pos2::new(c.x + d, c.y - d)], stroke);
            p.line_segment([Pos2::new(c.x + d, c.y - d - arm), Pos2::new(c.x + d, c.y - d)], stroke);

            p.line_segment([Pos2::new(c.x - d - arm, c.y + d), Pos2::new(c.x - d, c.y + d)], stroke);
            p.line_segment([Pos2::new(c.x - d, c.y + d + arm), Pos2::new(c.x - d, c.y + d)], stroke);

            p.line_segment([Pos2::new(c.x + d + arm, c.y + d), Pos2::new(c.x + d, c.y + d)], stroke);
            p.line_segment([Pos2::new(c.x + d, c.y + d + arm), Pos2::new(c.x + d, c.y + d)], stroke);
        }
        VectorIcon::Close => {
            let inset = 3.0;
            p.line_segment(
                [
                    Pos2::new(r.left() + inset, r.top() + inset),
                    Pos2::new(r.right() - inset, r.bottom() - inset),
                ],
                stroke,
            );
            p.line_segment(
                [
                    Pos2::new(r.right() - inset, r.top() + inset),
                    Pos2::new(r.left() + inset, r.bottom() - inset),
                ],
                stroke,
            );
        }
        VectorIcon::Play => {
            let pts = vec![
                Pos2::new(r.left() + 4.0, r.top() + 1.5),
                Pos2::new(r.right() - 2.5, r.center().y),
                Pos2::new(r.left() + 4.0, r.bottom() - 1.5),
            ];
            p.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VectorIcon::Pause => {
            let bar_w = 3.2;
            let h = r.height() - 3.0;
            let top = r.top() + 1.5;
            p.rect_filled(
                Rect::from_min_size(Pos2::new(r.center().x - 4.5, top), Vec2::new(bar_w, h)),
                Rounding::same(1.0),
                color,
            );
            p.rect_filled(
                Rect::from_min_size(Pos2::new(r.center().x + 1.3, top), Vec2::new(bar_w, h)),
                Rounding::same(1.0),
                color,
            );
        }
        VectorIcon::Back10 => {
            // Circular counter-clockwise skip-back arrow arc with crisp "10" in the center
            let c = Pos2::new(r.center().x, r.center().y + 1.0);
            let rad = 8.2_f32;
            let start_deg = -90.0_f32;
            let end_deg = 175.0_f32;
            let segs = 18;
            let mut pts = Vec::with_capacity(segs + 1);
            for i in 0..=segs {
                let deg = start_deg + (end_deg - start_deg) * (i as f32 / segs as f32);
                let a = deg.to_radians();
                pts.push(Pos2::new(c.x + rad * a.cos(), c.y + rad * a.sin()));
            }
            p.add(Shape::line(pts, Stroke::new(1.4_f32, color)));
            // Left-pointing arrowhead at top of arc
            let tip = Pos2::new(c.x - 1.5, c.y - rad);
            p.line_segment([tip, Pos2::new(tip.x + 3.4, tip.y - 2.3)], Stroke::new(1.5_f32, color));
            p.line_segment([tip, Pos2::new(tip.x + 3.2, tip.y + 2.5)], Stroke::new(1.5_f32, color));
            p.text(
                Pos2::new(c.x, c.y + 0.8),
                Align2::CENTER_CENTER,
                "10",
                FontId::proportional(8.8),
                color,
            );
        }
        VectorIcon::Forward10 => {
            // Circular clockwise skip-forward arrow arc with crisp "10" in the center
            let c = Pos2::new(r.center().x, r.center().y + 1.0);
            let rad = 8.2_f32;
            let start_deg = -90.0_f32;
            let end_deg = -355.0_f32;
            let segs = 18;
            let mut pts = Vec::with_capacity(segs + 1);
            for i in 0..=segs {
                let deg = start_deg + (end_deg - start_deg) * (i as f32 / segs as f32);
                let a = deg.to_radians();
                pts.push(Pos2::new(c.x + rad * a.cos(), c.y + rad * a.sin()));
            }
            p.add(Shape::line(pts, Stroke::new(1.4_f32, color)));
            // Right-pointing arrowhead at top of arc
            let tip = Pos2::new(c.x + 1.5, c.y - rad);
            p.line_segment([tip, Pos2::new(tip.x - 3.4, tip.y - 2.3)], Stroke::new(1.5_f32, color));
            p.line_segment([tip, Pos2::new(tip.x - 3.2, tip.y + 2.5)], Stroke::new(1.5_f32, color));
            p.text(
                Pos2::new(c.x, c.y + 0.8),
                Align2::CENTER_CENTER,
                "10",
                FontId::proportional(8.8),
                color,
            );
        }
        VectorIcon::Prev => {
            p.rect_filled(
                Rect::from_min_max(
                    Pos2::new(r.left() + 2.5, r.top() + 2.0),
                    Pos2::new(r.left() + 4.5, r.bottom() - 2.0),
                ),
                Rounding::ZERO,
                color,
            );
            let pts = vec![
                Pos2::new(r.right() - 2.5, r.top() + 2.0),
                Pos2::new(r.left() + 5.5, r.center().y),
                Pos2::new(r.right() - 2.5, r.bottom() - 2.0),
            ];
            p.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VectorIcon::Next => {
            p.rect_filled(
                Rect::from_min_max(
                    Pos2::new(r.right() - 4.5, r.top() + 2.0),
                    Pos2::new(r.right() - 2.5, r.bottom() - 2.0),
                ),
                Rounding::ZERO,
                color,
            );
            let pts = vec![
                Pos2::new(r.left() + 2.5, r.top() + 2.0),
                Pos2::new(r.right() - 5.5, r.center().y),
                Pos2::new(r.left() + 2.5, r.bottom() - 2.0),
            ];
            p.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VectorIcon::VolumeHigh | VectorIcon::VolumeBoost | VectorIcon::VolumeMute => {
            // Speaker cone
            let cy = r.center().y;
            let cone = vec![
                Pos2::new(r.left() + 1.5, cy - 2.5),
                Pos2::new(r.left() + 4.5, cy - 2.5),
                Pos2::new(r.left() + 8.0, cy - 5.2),
                Pos2::new(r.left() + 8.0, cy + 5.2),
                Pos2::new(r.left() + 4.5, cy + 2.5),
                Pos2::new(r.left() + 1.5, cy + 2.5),
            ];
            p.add(Shape::convex_polygon(cone, color, Stroke::NONE));

            match icon {
                VectorIcon::VolumeMute => {
                    p.line_segment(
                        [Pos2::new(r.left() + 10.0, cy - 3.0), Pos2::new(r.right() - 1.0, cy + 3.0)],
                        thin,
                    );
                    p.line_segment(
                        [Pos2::new(r.right() - 1.0, cy - 3.0), Pos2::new(r.left() + 10.0, cy + 3.0)],
                        thin,
                    );
                }
                VectorIcon::VolumeHigh => {
                    p.line_segment(
                        [Pos2::new(r.left() + 10.5, cy - 3.0), Pos2::new(r.left() + 10.5, cy + 3.0)],
                        thin,
                    );
                    p.line_segment(
                        [Pos2::new(r.left() + 13.0, cy - 4.8), Pos2::new(r.left() + 13.0, cy + 4.8)],
                        thin,
                    );
                }
                VectorIcon::VolumeBoost => {
                    // Sound waves + '+' boost indicator
                    p.line_segment(
                        [Pos2::new(r.left() + 10.0, cy), Pos2::new(r.right() - 0.5, cy)],
                        stroke,
                    );
                    p.line_segment(
                        [
                            Pos2::new(r.left() + 12.2, cy - 2.6),
                            Pos2::new(r.left() + 12.2, cy + 2.6),
                        ],
                        stroke,
                    );
                }
                _ => {}
            }
        }
        VectorIcon::Repeat => {
            let inset_r = r.shrink2(Vec2::new(1.5, 2.0));
            p.rect_stroke(inset_r, Rounding::same(3.0), thin);
            let tip = Pos2::new(inset_r.right() - 1.0, inset_r.top());
            p.line_segment([tip, Pos2::new(tip.x - 3.0, tip.y - 2.2)], thin);
            p.line_segment([tip, Pos2::new(tip.x - 3.0, tip.y + 2.2)], thin);
        }
        VectorIcon::Queue => {
            for idx in 0..3 {
                let y = r.top() + 2.5 + idx as f32 * 4.0;
                p.line_segment([Pos2::new(r.left() + 1.5, y), Pos2::new(r.right() - 1.5, y)], stroke);
            }
        }
        VectorIcon::FolderOpen => {
            let body = Rect::from_min_max(
                Pos2::new(r.left() + 1.0, r.top() + 3.5),
                Pos2::new(r.right() - 1.0, r.bottom() - 1.0),
            );
            p.rect_stroke(body, Rounding::same(2.0), thin);
            p.line_segment(
                [
                    Pos2::new(r.left() + 1.5, r.top() + 3.5),
                    Pos2::new(r.left() + 3.5, r.top() + 1.5),
                ],
                thin,
            );
            p.line_segment(
                [
                    Pos2::new(r.left() + 3.5, r.top() + 1.5),
                    Pos2::new(r.left() + 7.5, r.top() + 1.5),
                ],
                thin,
            );
            p.line_segment(
                [
                    Pos2::new(r.left() + 7.5, r.top() + 1.5),
                    Pos2::new(r.left() + 9.0, r.top() + 3.5),
                ],
                thin,
            );
        }
        VectorIcon::AspectMode => {
            // Outer screen frame + diagonal expand arrows representing Fit/Crop/Stretch aspect control
            p.rect_stroke(r, Rounding::same(2.0), thin);
            let tl = Pos2::new(r.left() + 3.0, r.top() + 3.0);
            let br = Pos2::new(r.right() - 3.0, r.bottom() - 3.0);
            p.line_segment([tl, Pos2::new(tl.x + 3.5, tl.y)], thin);
            p.line_segment([tl, Pos2::new(tl.x, tl.y + 3.5)], thin);
            p.line_segment([br, Pos2::new(br.x - 3.5, br.y)], thin);
            p.line_segment([br, Pos2::new(br.x, br.y - 3.5)], thin);
        }
    }
}

fn configure_windows11_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = Color32::from_rgb(14, 17, 26);
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 28);
    visuals.widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 48);
    visuals.widgets.active.bg_fill = Color32::from_rgb(238, 100, 48);
    visuals.selection.bg_fill = Color32::from_rgb(238, 100, 48);
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    ctx.set_visuals(visuals);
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

fn build_app_icon() -> egui::IconData {
    let png_bytes = include_bytes!("../../assets/icon_64.png");
    let img = image::load_from_memory(png_bytes)
        .expect("Failed to decode embedded app icon")
        .to_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result<()> {
    let _ = env_logger::try_init();

    // Handle native Windows self-install & self-uninstall flags right inside rusty-player.exe
    let raw_args: Vec<String> = env::args().skip(1).collect();
    if raw_args.iter().any(|a| a == "--install") {
        let _ = install_windows_app(None, None, EMBEDDED_ICO, true);
        return Ok(());
    }
    if raw_args.iter().any(|a| a == "--uninstall") {
        let _ = uninstall_windows_app();
        return Ok(());
    }

    let initial_files: Vec<PathBuf> = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .collect();

    let viewport = egui::ViewportBuilder::default()
        .with_title("Rusty Player")
        .with_inner_size([1080.0, 660.0])
        .with_min_inner_size([320.0, 180.0])
        .with_drag_and_drop(true)
        .with_icon(build_app_icon());

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Rusty Player",
        options,
        Box::new(move |cc| Ok(Box::new(RustyPlayerApp::new(cc, initial_files)))),
    )
}
