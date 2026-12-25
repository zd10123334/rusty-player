#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{
    self, Color32, ColorImage, FontId, Key, Pos2, Rect, RichText, Rounding, Sense, Stroke,
    TextureHandle, TextureOptions, Vec2, ViewportCommand, WindowLevel,
};
use rust_media::dsp::VisualizerSnapshot;
use rust_media::engine::MediaEngine;
use rust_media::tools::{
    capture_screenshot, convert_or_trim_media, format_duration, inspect_media,
};
use std::env;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SideTab {
    Playlist,
    BoosterEq,
    Inspector,
    StudioTools,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VisualizerMode {
    SpectrumBars,
    OscilloscopeWave,
    DualNeon,
}

struct PlaylistEntry {
    path: PathBuf,
    title: String,
    duration_label: String,
}

struct RustyPlayerApp {
    engine: MediaEngine,
    video_texture: Option<TextureHandle>,
    last_uploaded_ts: f64,

    playlist: Vec<PlaylistEntry>,
    current_index: Option<usize>,

    active_tab: SideTab,
    show_sidebar: bool,
    pip_mode: bool,
    is_fullscreen: bool,
    vis_mode: VisualizerMode,
    show_visualizer_overlay: bool,

    // Seek scrubbing state
    scrub_value: f64,
    is_scrubbing: bool,

    // Studio Clipper / Converter state
    trim_start_str: String,
    trim_duration_str: String,
    export_audio_only: bool,
    export_apply_boost: bool,
    export_format: String,

    status_toast: Option<(String, Instant)>,
}

impl RustyPlayerApp {
    fn new(cc: &eframe::CreationContext<'_>, initial_files: Vec<PathBuf>) -> Self {
        configure_modern_theme(&cc.egui_ctx);

        let mut app = Self {
            engine: MediaEngine::new(),
            video_texture: None,
            last_uploaded_ts: -1.0,
            playlist: Vec::new(),
            current_index: None,
            active_tab: SideTab::BoosterEq,
            show_sidebar: true,
            pip_mode: false,
            is_fullscreen: false,
            vis_mode: VisualizerMode::DualNeon,
            show_visualizer_overlay: false,
            scrub_value: 0.0,
            is_scrubbing: false,
            trim_start_str: "0.0".to_string(),
            trim_duration_str: "15.0".to_string(),
            export_audio_only: false,
            export_apply_boost: true,
            export_format: "mp4".to_string(),
            status_toast: Some((
                "Welcome to Rusty Player! Open or drag & drop any video/audio file.".to_string(),
                Instant::now(),
            )),
        };

        if !initial_files.is_empty() {
            app.add_files_to_playlist(initial_files, true);
        }

        app
    }

    fn toast(&mut self, msg: impl Into<String>) {
        self.status_toast = Some((msg.into(), Instant::now()));
    }

    fn add_files_to_playlist(&mut self, paths: Vec<PathBuf>, play_first_added: bool) {
        let first_new_idx = self.playlist.len();
        for path in paths {
            if path.is_dir() {
                if let Ok(entries) = std::fs::read_dir(&path) {
                    let sub_files: Vec<PathBuf> = entries
                        .filter_map(|e| e.ok().map(|x| x.path()))
                        .filter(|p| is_supported_media_file(p))
                        .collect();
                    for sf in sub_files {
                        self.push_single_file(sf);
                    }
                }
            } else if path.is_file() {
                self.push_single_file(path);
            }
        }

        if play_first_added && first_new_idx < self.playlist.len() {
            self.play_index(first_new_idx);
        }
    }

    fn push_single_file(&mut self, path: PathBuf) {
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

    fn play_index(&mut self, index: usize) {
        if let Some(entry) = self.playlist.get(index) {
            let path = entry.path.clone();
            let title = entry.title.clone();
            match self.engine.load(&path) {
                Ok(()) => {
                    self.current_index = Some(index);
                    self.video_texture = None;
                    self.last_uploaded_ts = -1.0;
                    self.toast(format!("Now Playing: {}", title));
                }
                Err(e) => {
                    self.toast(format!("Error loading {}: {}", title, e));
                }
            }
        }
    }

    fn play_next(&mut self) {
        if self.playlist.is_empty() {
            return;
        }
        let next = match self.current_index {
            Some(idx) if idx + 1 < self.playlist.len() => idx + 1,
            _ => 0,
        };
        self.play_index(next);
    }

    fn play_prev(&mut self) {
        if self.playlist.is_empty() {
            return;
        }
        let prev = match self.current_index {
            Some(idx) if idx > 0 => idx - 1,
            _ => self.playlist.len() - 1,
        };
        self.play_index(prev);
    }

    fn toggle_pip(&mut self, ctx: &egui::Context) {
        self.pip_mode = !self.pip_mode;
        if self.pip_mode {
            if self.is_fullscreen {
                self.is_fullscreen = false;
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            }
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(460.0, 285.0)));
            ctx.send_viewport_cmd(ViewportCommand::Decorations(true));
            self.toast("Picture-in-Picture (Always on Top) enabled");
        } else {
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(1240.0, 760.0)));
            self.toast("Restored standard desktop mode");
        }
    }

    fn toggle_fullscreen(&mut self, ctx: &egui::Context) {
        self.is_fullscreen = !self.is_fullscreen;
        if self.is_fullscreen && self.pip_mode {
            self.pip_mode = false;
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
        }
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.is_fullscreen));
    }

    fn open_files_dialog(&mut self) {
        if let Some(files) = rfd::FileDialog::new()
            .set_title("Open Media Files — Rusty Player")
            .add_filter(
                "All Supported Media",
                &[
                    "mp4", "mkv", "webm", "avi", "mov", "wmv", "flv", "ts", "m4v", "mpg", "mpeg",
                    "gif", "mp3", "wav", "flac", "ogg", "opus", "m4a", "aac", "aiff",
                ],
            )
            .add_filter(
                "Video Files",
                &[
                    "mp4", "mkv", "webm", "avi", "mov", "wmv", "flv", "ts", "m4v", "gif",
                ],
            )
            .add_filter(
                "Audio Files",
                &["mp3", "wav", "flac", "ogg", "opus", "m4a", "aac", "aiff"],
            )
            .pick_files()
        {
            self.add_files_to_playlist(files, true);
        }
    }

    fn save_current_screenshot(&mut self) {
        let Some(ref path) = self.engine.current_path else {
            self.toast("No media loaded to screenshot");
            return;
        };
        let pos = self.engine.position_secs();
        let default_name = format!(
            "rusty_frame_{:.0}s.png",
            pos.max(0.0)
        );
        if let Some(out_path) = rfd::FileDialog::new()
            .set_title("Save Frame Screenshot")
            .set_file_name(&default_name)
            .add_filter("PNG Image", &["png"])
            .add_filter("JPEG Image", &["jpg", "jpeg"])
            .save_file()
        {
            if let Some(ref frame) = self.engine.current_frame {
                match image::save_buffer(
                    &out_path,
                    &frame.rgba,
                    frame.width,
                    frame.height,
                    image::ColorType::Rgba8,
                ) {
                    Ok(()) => {
                        self.toast(format!("Saved screenshot to {}", out_path.display()));
                        return;
                    }
                    Err(_) => {}
                }
            }
            match capture_screenshot(path, pos, &out_path) {
                Ok(()) => self.toast(format!("Saved screenshot to {}", out_path.display())),
                Err(e) => self.toast(format!("Screenshot error: {}", e)),
            }
        }
    }

    fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        ctx.input(|i| {
            if i.key_pressed(Key::Space) {
                self.engine.toggle_play_pause();
            }
            if i.key_pressed(Key::ArrowRight) {
                let target = (self.engine.position_secs() + 5.0).min(self.engine.duration_secs());
                self.engine.seek(target);
            }
            if i.key_pressed(Key::ArrowLeft) {
                let target = (self.engine.position_secs() - 5.0).max(0.0);
                self.engine.seek(target);
            }
            if i.key_pressed(Key::ArrowUp) {
                let mut cfg = self.engine.booster_config.lock();
                cfg.gain = (cfg.gain + 0.10).min(4.0);
                let pct = (cfg.gain * 100.0).round() as i32;
                drop(cfg);
                self.toast(format!("Volume / Audio Boost: {}%", pct));
            }
            if i.key_pressed(Key::ArrowDown) {
                let mut cfg = self.engine.booster_config.lock();
                cfg.gain = (cfg.gain - 0.10).max(0.0);
                let pct = (cfg.gain * 100.0).round() as i32;
                drop(cfg);
                self.toast(format!("Volume / Audio Boost: {}%", pct));
            }
            if i.key_pressed(Key::M) {
                let mut cfg = self.engine.booster_config.lock();
                cfg.muted = !cfg.muted;
                let muted = cfg.muted;
                drop(cfg);
                self.toast(if muted { "Muted" } else { "Unmuted" });
            }
            if i.key_pressed(Key::P) {
                self.toggle_pip(ctx);
            }
            if i.key_pressed(Key::F) || i.key_pressed(Key::F11) {
                self.toggle_fullscreen(ctx);
            }
            if i.key_pressed(Key::Escape) && self.is_fullscreen {
                self.toggle_fullscreen(ctx);
            }
        });
    }

    fn handle_drag_and_drop(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            self.add_files_to_playlist(dropped, true);
        }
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

    fn draw_visualizer(&self, ui: &mut egui::Ui, rect: Rect, snap: &VisualizerSnapshot) {
        let painter = ui.painter_at(rect);

        // Subtle glowing backdrop grid
        let grid_color = Color32::from_rgba_unmultiplied(255, 255, 255, 10);
        for i in 1..4 {
            let y = rect.top() + rect.height() * (i as f32 / 4.0);
            painter.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(1.0_f32, grid_color));
        }

        let draw_bars = matches!(
            self.vis_mode,
            VisualizerMode::SpectrumBars | VisualizerMode::DualNeon
        );
        let draw_wave = matches!(
            self.vis_mode,
            VisualizerMode::OscilloscopeWave | VisualizerMode::DualNeon
        );

        if draw_bars {
            let n = snap.spectrum_bars.len();
            let usable_w = (rect.width() - 24.0).max(64.0);
            let start_x = rect.left() + (rect.width() - usable_w) * 0.5;
            let slot_w = usable_w / n as f32;
            let bar_w = (slot_w * 0.72).max(2.0);
            let max_h = rect.height() * 0.72;
            let base_y = rect.bottom() - 12.0;

            for (i, &val) in snap.spectrum_bars.iter().enumerate() {
                let h = (val * max_h).max(3.0);
                let x = start_x + i as f32 * slot_w;
                let bar_rect = Rect::from_min_max(
                    Pos2::new(x, base_y - h),
                    Pos2::new(x + bar_w, base_y),
                );

                // Gradient from Ember Orange -> Coral -> Cyan/Violet across frequency spectrum
                let t = i as f32 / (n - 1) as f32;
                let r = (255.0 * (1.0 - t * 0.65)) as u8;
                let g = (95.0 + 130.0 * (1.0 - (t - 0.5).abs() * 1.6).clamp(0.0, 1.0)) as u8;
                let b = (60.0 + 195.0 * t) as u8;
                let fill = Color32::from_rgba_unmultiplied(r, g, b, 215);

                painter.rect_filled(bar_rect, Rounding::same(3.0), fill);
            }
        }

        if draw_wave && snap.waveform.len() >= 2 {
            let mid_y = if draw_bars {
                rect.top() + rect.height() * 0.34
            } else {
                rect.center().y
            };
            let amp = if draw_bars {
                rect.height() * 0.22
            } else {
                rect.height() * 0.38
            };

            let len = snap.waveform.len();
            let points: Vec<Pos2> = snap
                .waveform
                .iter()
                .enumerate()
                .map(|(idx, &s)| {
                    let x = rect.left() + 12.0 + (rect.width() - 24.0) * (idx as f32 / (len - 1) as f32);
                    let y = mid_y - s * amp;
                    Pos2::new(x, y.clamp(rect.top() + 4.0, rect.bottom() - 4.0))
                })
                .collect();

            // Outer glow + crisp core line
            painter.add(egui::Shape::line(
                points.clone(),
                Stroke::new(4.0_f32, Color32::from_rgba_unmultiplied(255, 120, 50, 55)),
            ));
            painter.add(egui::Shape::line(
                points,
                Stroke::new(2.0_f32, Color32::from_rgb(255, 165, 85)),
            ));
        }
    }

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        if self.pip_mode || self.is_fullscreen {
            return;
        }
        egui::TopBottomPanel::top("top_header")
            .exact_height(46.0)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(16, 18, 24))
                    .inner_margin(egui::Margin::symmetric(14.0, 6.0))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(32, 36, 48))),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // Brand Logo Pill
                    egui::Frame::none()
                        .fill(Color32::from_rgb(235, 94, 40))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(egui::Margin::symmetric(8.0, 3.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("▶ RUSTY PLAYER")
                                    .strong()
                                    .size(13.0)
                                    .color(Color32::WHITE),
                            );
                        });

                    ui.add_space(10.0);

                    if ui
                        .add(
                            egui::Button::new(RichText::new("📂 Open Media").size(13.0))
                                .rounding(Rounding::same(6.0)),
                        )
                        .clicked()
                    {
                        self.open_files_dialog();
                    }

                    if ui
                        .add(
                            egui::Button::new(RichText::new("📸 Screenshot").size(13.0))
                                .rounding(Rounding::same(6.0)),
                        )
                        .on_hover_text("Save current video frame as PNG/JPG")
                        .clicked()
                    {
                        self.save_current_screenshot();
                    }

                    let boost_pct = (self.engine.booster_config.lock().gain * 100.0).round() as i32;
                    let boost_color = if boost_pct > 100 {
                        Color32::from_rgb(255, 130, 60)
                    } else {
                        Color32::from_rgb(130, 210, 160)
                    };
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(format!("⚡ Boost: {}%", boost_pct))
                                    .color(boost_color)
                                    .strong()
                                    .size(13.0),
                            )
                            .rounding(Rounding::same(6.0)),
                        )
                        .on_hover_text("Open Audio Booster & 3-Band Equalizer")
                        .clicked()
                    {
                        self.show_sidebar = true;
                        self.active_tab = SideTab::BoosterEq;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let sidebar_label = if self.show_sidebar {
                            "◫ Hide Studio"
                        } else {
                            "◫ Show Studio"
                        };
                        if ui
                            .add(
                                egui::Button::new(RichText::new(sidebar_label).size(12.5))
                                    .rounding(Rounding::same(6.0)),
                            )
                            .clicked()
                        {
                            self.show_sidebar = !self.show_sidebar;
                        }

                        if ui
                            .add(
                                egui::Button::new(RichText::new("⛶ Fullscreen").size(12.5))
                                    .rounding(Rounding::same(6.0)),
                            )
                            .on_hover_text("Fullscreen (F / F11)")
                            .clicked()
                        {
                            self.toggle_fullscreen(ctx);
                        }

                        if ui
                            .add(
                                egui::Button::new(RichText::new("⧉ PiP Mode").size(12.5))
                                    .rounding(Rounding::same(6.0)),
                            )
                            .on_hover_text("Compact Always-on-Top Picture-in-Picture window (P)")
                            .clicked()
                        {
                            self.toggle_pip(ctx);
                        }

                        let vis_btn_text = match self.vis_mode {
                            VisualizerMode::SpectrumBars => "📊 Bars",
                            VisualizerMode::OscilloscopeWave => "〰 Wave",
                            VisualizerMode::DualNeon => "✨ Dual Vis",
                        };
                        if ui
                            .add(
                                egui::Button::new(RichText::new(vis_btn_text).size(12.5))
                                    .rounding(Rounding::same(6.0)),
                            )
                            .on_hover_text("Cycle Audio Visualizer style")
                            .clicked()
                        {
                            self.vis_mode = match self.vis_mode {
                                VisualizerMode::SpectrumBars => VisualizerMode::OscilloscopeWave,
                                VisualizerMode::OscilloscopeWave => VisualizerMode::DualNeon,
                                VisualizerMode::DualNeon => VisualizerMode::SpectrumBars,
                            };
                        }
                    });
                });
            });
    }

    fn render_bottom_transport(&mut self, ctx: &egui::Context) {
        let panel_height = if self.pip_mode { 56.0 } else { 84.0 };
        egui::TopBottomPanel::bottom("transport_bar")
            .exact_height(panel_height)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(16, 18, 24))
                    .inner_margin(egui::Margin::symmetric(
                        16.0,
                        if self.pip_mode { 6.0 } else { 10.0 },
                    ))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(32, 36, 48))),
            )
            .show(ctx, |ui| {
                let dur = self.engine.duration_secs();
                let pos = self.engine.position_secs();
                if !self.is_scrubbing {
                    self.scrub_value = pos;
                }

                // Row 1: Timeline Seek Bar
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format_duration(self.scrub_value))
                            .monospace()
                            .size(12.0)
                            .color(Color32::from_rgb(200, 205, 220)),
                    );

                    let max_dur = dur.max(0.1);
                    let avail_slider_w = (ui.available_width() - 62.0).max(80.0);
                    ui.spacing_mut().slider_width = avail_slider_w;
                    let slider = egui::Slider::new(&mut self.scrub_value, 0.0..=max_dur)
                        .show_value(false)
                        .trailing_fill(true);
                    let resp = ui.add(slider);
                    if resp.drag_started() {
                        self.is_scrubbing = true;
                    }
                    if resp.drag_stopped() || (resp.changed() && !resp.dragged()) {
                        self.is_scrubbing = false;
                        self.engine.seek(self.scrub_value);
                    }

                    ui.label(
                        RichText::new(format_duration(dur))
                            .monospace()
                            .size(12.0)
                            .color(Color32::from_rgb(145, 152, 170)),
                    );
                });

                ui.add_space(if self.pip_mode { 2.0 } else { 6.0 });

                // Row 2: Transport Buttons + Audio Booster Quick Slider + PiP / Speed
                ui.horizontal(|ui| {
                    if !self.pip_mode {
                        if ui
                            .add(egui::Button::new("⏮").min_size(Vec2::new(30.0, 28.0)))
                            .on_hover_text("Previous Track")
                            .clicked()
                        {
                            self.play_prev();
                        }
                    }

                    if ui
                        .add(egui::Button::new("⏪ 5s").min_size(Vec2::new(40.0, 28.0)))
                        .clicked()
                    {
                        self.engine.seek((pos - 5.0).max(0.0));
                    }

                    let play_icon = if self.engine.is_playing() {
                        "⏸ Pause"
                    } else {
                        "▶ Play"
                    };
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(play_icon).strong().color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(235, 94, 40))
                            .min_size(Vec2::new(78.0, 30.0))
                            .rounding(Rounding::same(7.0)),
                        )
                        .clicked()
                    {
                        self.engine.toggle_play_pause();
                    }

                    if ui
                        .add(egui::Button::new("5s ⏩").min_size(Vec2::new(40.0, 28.0)))
                        .clicked()
                    {
                        self.engine.seek((pos + 5.0).min(dur.max(pos + 5.0)));
                    }

                    if !self.pip_mode {
                        if ui
                            .add(egui::Button::new("⏭").min_size(Vec2::new(30.0, 28.0)))
                            .on_hover_text("Next Track")
                            .clicked()
                        {
                            self.play_next();
                        }

                        let loop_color = if self.engine.loop_playback {
                            Color32::from_rgb(235, 94, 40)
                        } else {
                            Color32::from_rgb(160, 165, 180)
                        };
                        if ui
                            .add(
                                egui::Button::new(RichText::new("🔁").color(loop_color))
                                    .min_size(Vec2::new(30.0, 28.0)),
                            )
                            .on_hover_text("Toggle Repeat Track")
                            .clicked()
                        {
                            self.engine.loop_playback = !self.engine.loop_playback;
                        }
                    }

                    ui.separator();

                    // Volume & 400% Audio Booster inline control
                    {
                        let mut cfg = self.engine.booster_config.lock();
                        let mute_icon = if cfg.muted || cfg.gain <= 0.001 {
                            "🔇"
                        } else if cfg.gain > 1.05 {
                            "🔊⚡"
                        } else {
                            "🔊"
                        };
                        if ui.button(mute_icon).on_hover_text("Mute / Unmute (M)").clicked() {
                            cfg.muted = !cfg.muted;
                        }

                        let mut pct = cfg.gain * 100.0;
                        ui.spacing_mut().slider_width = if self.pip_mode { 80.0 } else { 135.0 };
                        let resp = ui.add(
                            egui::Slider::new(&mut pct, 0.0..=400.0)
                                .suffix("%")
                                .step_by(5.0),
                        );
                        if resp.changed() {
                            cfg.gain = pct / 100.0;
                            if cfg.gain > 0.0 {
                                cfg.muted = false;
                            }
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.pip_mode {
                            if ui
                                .button("⤢ Exit PiP")
                                .on_hover_text("Return to full window (P)")
                                .clicked()
                            {
                                self.toggle_pip(ctx);
                            }
                        } else {
                            if self.is_fullscreen && ui.button("⤡ Exit Fullscreen").clicked() {
                                self.toggle_fullscreen(ctx);
                            }

                            // Playback speed selector
                            let mut spd = self.engine.playback_speed();
                            egui::ComboBox::from_id_salt("speed_combo")
                                .selected_text(format!("{:.2}x", spd))
                                .width(68.0)
                                .show_ui(ui, |ui| {
                                    for &preset in &[0.5_f32, 0.75, 1.0, 1.25, 1.5, 2.0, 2.5, 3.0] {
                                        if ui
                                            .selectable_value(
                                                &mut spd,
                                                preset,
                                                format!("{:.2}x", preset),
                                            )
                                            .changed()
                                        {
                                            self.engine.set_playback_speed(spd);
                                        }
                                    }
                                });
                            ui.label(
                                RichText::new("Speed")
                                    .size(12.0)
                                    .color(Color32::from_rgb(150, 155, 170)),
                            );

                            let has_video = self
                                .engine
                                .metadata
                                .as_ref()
                                .map(|m| m.has_video)
                                .unwrap_or(false);
                            if has_video {
                                ui.checkbox(&mut self.show_visualizer_overlay, "Vis Overlay");
                            }
                        }
                    });
                });
            });
    }

    fn render_sidebar(&mut self, ctx: &egui::Context, snap: &VisualizerSnapshot) {
        if !self.show_sidebar || self.pip_mode || self.is_fullscreen {
            return;
        }

        egui::SidePanel::right("studio_sidebar")
            .resizable(true)
            .default_width(335.0)
            .min_width(290.0)
            .max_width(450.0)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(19, 22, 30))
                    .inner_margin(egui::Margin::same(12.0))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(32, 36, 48))),
            )
            .show(ctx, |ui| {
                // Tab Switcher
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.active_tab, SideTab::BoosterEq, "⚡ Booster & EQ");
                    ui.selectable_value(&mut self.active_tab, SideTab::Playlist, "🎵 Queue");
                    ui.selectable_value(&mut self.active_tab, SideTab::Inspector, "🔍 Info");
                    ui.selectable_value(&mut self.active_tab, SideTab::StudioTools, "✂ Tools");
                });
                ui.separator();
                ui.add_space(4.0);

                egui::ScrollArea::vertical().show(ui, |ui| match self.active_tab {
                    SideTab::BoosterEq => self.render_tab_booster_eq(ui, snap),
                    SideTab::Playlist => self.render_tab_playlist(ui),
                    SideTab::Inspector => self.render_tab_inspector(ui),
                    SideTab::StudioTools => self.render_tab_studio_tools(ui),
                });
            });
    }

    fn render_tab_booster_eq(&mut self, ui: &mut egui::Ui, snap: &VisualizerSnapshot) {
        ui.label(
            RichText::new("Turbo Audio Booster (Up to 400%)")
                .strong()
                .size(14.5)
                .color(Color32::WHITE),
        );
        ui.label(
            RichText::new("Amplify quiet movies, lectures, and music with zero crackling via Soft-Clip Limiter.")
                .size(11.5)
                .color(Color32::from_rgb(155, 162, 180)),
        );
        ui.add_space(8.0);

        {
            let mut cfg = self.engine.booster_config.lock();
            let mut pct = cfg.gain * 100.0;

            ui.horizontal(|ui| {
                ui.label(RichText::new("Gain:").strong());
                let badge_color = if pct > 200.0 {
                    Color32::from_rgb(255, 95, 65)
                } else if pct > 100.0 {
                    Color32::from_rgb(255, 175, 65)
                } else {
                    Color32::from_rgb(110, 220, 150)
                };
                ui.label(
                    RichText::new(format!("{:.0}%", pct))
                        .strong()
                        .size(15.0)
                        .color(badge_color),
                );
            });

            ui.spacing_mut().slider_width = (ui.available_width() - 20.0).max(160.0);
            if ui
                .add(egui::Slider::new(&mut pct, 0.0..=400.0).suffix("%"))
                .changed()
            {
                cfg.gain = pct / 100.0;
                if cfg.gain > 0.0 {
                    cfg.muted = false;
                }
            }

            // Quick Boost Preset Pills
            ui.horizontal_wrapped(|ui| {
                for &(label, g) in &[
                    ("100% Normal", 1.0_f32),
                    ("150% Clear", 1.5),
                    ("200% Loud", 2.0),
                    ("300% Cinema", 3.0),
                    ("400% MAX", 4.0),
                ] {
                    let active = (cfg.gain - g).abs() < 0.03;
                    let btn = egui::Button::new(RichText::new(label).size(11.5)).fill(if active {
                        Color32::from_rgb(235, 94, 40)
                    } else {
                        Color32::from_rgb(32, 36, 48)
                    });
                    if ui.add(btn).clicked() {
                        cfg.gain = g;
                        cfg.muted = false;
                    }
                }
            });

            ui.add_space(8.0);
            ui.checkbox(
                &mut cfg.soft_limiter,
                "Anti-Distortion Soft Limiter (Recommended)",
            );
            ui.checkbox(
                &mut cfg.loudness_punch,
                "Extra Loudness Punch (+35% Dynamic Presence)",
            );

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            // Live Peak / RMS VU Meter
            ui.label(RichText::new("Live Output Meter").strong().size(13.0));
            let meter_h = 12.0;
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), meter_h), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(28, 32, 42));
            let level_norm = (snap.peak_level / 1.05).clamp(0.0, 1.0);
            let fill_w = rect.width() * level_norm;
            let bar_color = if level_norm > 0.88 {
                Color32::from_rgb(255, 90, 65)
            } else if level_norm > 0.65 {
                Color32::from_rgb(255, 185, 65)
            } else {
                Color32::from_rgb(80, 215, 145)
            };
            painter.rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(fill_w, meter_h)),
                Rounding::same(4.0),
                bar_color,
            );

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(6.0);

            // 3-Band Equalizer
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("3-Band Studio Equalizer")
                        .strong()
                        .size(14.0)
                        .color(Color32::WHITE),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Reset Flat").clicked() {
                        cfg.bass_db = 0.0;
                        cfg.mid_db = 0.0;
                        cfg.treble_db = 0.0;
                    }
                });
            });

            ui.add_space(6.0);
            ui.label("Bass (110 Hz)");
            ui.add(egui::Slider::new(&mut cfg.bass_db, -12.0..=12.0).suffix(" dB"));

            ui.label("Mid / Vocals (1.1 kHz)");
            ui.add(egui::Slider::new(&mut cfg.mid_db, -12.0..=12.0).suffix(" dB"));

            ui.label("Treble / Air (7.5 kHz)");
            ui.add(egui::Slider::new(&mut cfg.treble_db, -12.0..=12.0).suffix(" dB"));

            ui.add_space(6.0);
            ui.label(RichText::new("EQ Presets:").size(12.0));
            ui.horizontal_wrapped(|ui| {
                if ui.small_button("Bass Boost").clicked() {
                    cfg.bass_db = 7.5;
                    cfg.mid_db = -1.0;
                    cfg.treble_db = 2.0;
                }
                if ui.small_button("Vocal Clarity").clicked() {
                    cfg.bass_db = -2.5;
                    cfg.mid_db = 6.5;
                    cfg.treble_db = 3.0;
                }
                if ui.small_button("Cinema V-Shape").clicked() {
                    cfg.bass_db = 6.0;
                    cfg.mid_db = -1.5;
                    cfg.treble_db = 5.5;
                }
                if ui.small_button("Night Mode").clicked() {
                    cfg.bass_db = -4.0;
                    cfg.mid_db = 4.0;
                    cfg.treble_db = -1.0;
                    cfg.soft_limiter = true;
                }
            });
        }
    }

    fn render_tab_playlist(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Playlist ({})", self.playlist.len()))
                    .strong()
                    .size(14.0)
                    .color(Color32::WHITE),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("🗑 Clear").clicked() {
                    self.playlist.clear();
                    self.current_index = None;
                }
                if ui.small_button("➕ Add Files").clicked() {
                    self.open_files_dialog();
                }
            });
        });
        ui.add_space(6.0);

        if self.playlist.is_empty() {
            ui.label(
                RichText::new("Drag & drop videos or audio tracks anywhere into the window, or click 'Add Files'.")
                    .color(Color32::from_rgb(145, 152, 170)),
            );
            return;
        }

        let mut clicked_idx = None;
        let mut remove_idx = None;

        for (idx, item) in self.playlist.iter().enumerate() {
            let is_current = self.current_index == Some(idx);
            let bg = if is_current {
                Color32::from_rgb(48, 34, 28)
            } else {
                Color32::from_rgb(26, 30, 40)
            };
            egui::Frame::none()
                .fill(bg)
                .rounding(Rounding::same(6.0))
                .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let prefix = if is_current { "▶ " } else { "" };
                        let text_col = if is_current {
                            Color32::from_rgb(255, 150, 90)
                        } else {
                            Color32::from_rgb(220, 225, 235)
                        };
                        if ui
                            .add(
                                egui::Label::new(
                                    RichText::new(format!("{}{}", prefix, item.title))
                                        .color(text_col)
                                        .size(12.5),
                                )
                                .truncate()
                                .sense(Sense::click()),
                            )
                            .clicked()
                        {
                            clicked_idx = Some(idx);
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("✕").clicked() {
                                remove_idx = Some(idx);
                            }
                            ui.label(
                                RichText::new(&item.duration_label)
                                    .monospace()
                                    .size(11.0)
                                    .color(Color32::from_rgb(145, 152, 170)),
                            );
                        });
                    });
                });
            ui.add_space(4.0);
        }

        if let Some(idx) = clicked_idx {
            self.play_index(idx);
        }
        if let Some(idx) = remove_idx {
            self.playlist.remove(idx);
            if self.current_index == Some(idx) {
                self.current_index = None;
            }
        }
    }

    fn render_tab_inspector(&self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("Media Stream Inspector")
                .strong()
                .size(14.5)
                .color(Color32::WHITE),
        );
        ui.add_space(6.0);

        let Some(ref meta) = self.engine.metadata else {
            ui.label(
                RichText::new("Load a media file to inspect container, codecs, resolution, bitrate, and streams.")
                    .color(Color32::from_rgb(145, 152, 170)),
            );
            return;
        };

        egui::Grid::new("inspector_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                ui.label(RichText::new("File:").strong());
                ui.label(&meta.file_name);
                ui.end_row();

                ui.label(RichText::new("Format:").strong());
                ui.label(&meta.format_name);
                ui.end_row();

                ui.label(RichText::new("Duration:").strong());
                ui.label(format!(
                    "{} ({:.2}s)",
                    format_duration(meta.duration_secs),
                    meta.duration_secs
                ));
                ui.end_row();

                ui.label(RichText::new("Size:").strong());
                ui.label(format!(
                    "{:.2} MB",
                    meta.file_size_bytes as f64 / (1024.0 * 1024.0)
                ));
                ui.end_row();

                if let Some(br) = meta.bit_rate {
                    ui.label(RichText::new("Bitrate:").strong());
                    ui.label(format!("{} kbps", br / 1000));
                    ui.end_row();
                }

                if meta.has_video {
                    ui.label(RichText::new("Resolution:").strong());
                    ui.label(format!("{} × {} @ {:.2} fps", meta.width, meta.height, meta.fps));
                    ui.end_row();
                }

                if meta.has_audio {
                    ui.label(RichText::new("Audio:").strong());
                    ui.label(format!("{} Hz, {} ch", meta.sample_rate, meta.channels));
                    ui.end_row();
                }
            });

        ui.add_space(10.0);
        ui.label(RichText::new("Elementary Streams").strong().size(13.0));
        ui.add_space(4.0);

        for s in &meta.streams {
            egui::Frame::none()
                .fill(Color32::from_rgb(26, 30, 40))
                .rounding(Rounding::same(6.0))
                .inner_margin(egui::Margin::same(8.0))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!(
                            "Stream #{} — {} ({})",
                            s.index,
                            s.codec_type.to_uppercase(),
                            s.codec_name
                        ))
                        .strong()
                        .color(Color32::from_rgb(255, 165, 100)),
                    );
                    if let (Some(w), Some(h)) = (s.width, s.height) {
                        ui.label(format!(
                            "Video: {}×{} ({:.2} fps)",
                            w,
                            h,
                            s.fps.unwrap_or(0.0)
                        ));
                    }
                    if let Some(sr) = s.sample_rate {
                        ui.label(format!(
                            "Audio: {} Hz, {} ch",
                            sr,
                            s.channels.unwrap_or(2)
                        ));
                    }
                });
            ui.add_space(4.0);
        }
    }

    fn render_tab_studio_tools(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("Converter, Clipper & Audio Extractor")
                .strong()
                .size(14.5)
                .color(Color32::WHITE),
        );
        ui.label(
            RichText::new("Trim clips, convert formats, extract audio, or permanently bake Audio Boost into a file.")
                .size(11.5)
                .color(Color32::from_rgb(155, 162, 180)),
        );
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            ui.label("Start (sec):");
            ui.text_edit_singleline(&mut self.trim_start_str);
            if ui.small_button("Use Current").clicked() {
                self.trim_start_str = format!("{:.2}", self.engine.position_secs());
            }
        });

        ui.horizontal(|ui| {
            ui.label("Duration (sec, 0 = full):");
            ui.text_edit_singleline(&mut self.trim_duration_str);
        });

        ui.add_space(6.0);
        ui.checkbox(&mut self.export_audio_only, "Extract Audio Only");
        ui.checkbox(
            &mut self.export_apply_boost,
            "Bake Current Audio Boost Gain into Output",
        );

        ui.horizontal(|ui| {
            ui.label("Target Format:");
            let formats: &[&str] = if self.export_audio_only {
                &["mp3", "wav", "flac", "ogg", "m4a"]
            } else {
                &["mp4", "mkv", "webm", "gif", "mp3", "wav"]
            };
            if !formats.contains(&self.export_format.as_str()) {
                self.export_format = formats[0].to_string();
            }
            egui::ComboBox::from_id_salt("export_fmt")
                .selected_text(self.export_format.to_uppercase())
                .show_ui(ui, |ui| {
                    for &fmt in formats {
                        ui.selectable_value(&mut self.export_format, fmt.to_string(), fmt.to_uppercase());
                    }
                });
        });

        ui.add_space(10.0);
        if ui
            .add(
                egui::Button::new(
                    RichText::new("🚀 Export / Convert Media")
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(Color32::from_rgb(235, 94, 40))
                .min_size(Vec2::new(ui.available_width(), 34.0))
                .rounding(Rounding::same(7.0)),
            )
            .clicked()
        {
            if let Some(ref input_path) = self.engine.current_path.clone() {
                let ext = self.export_format.clone();
                let stem = input_path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("output");
                let default_out = format!("{}_rusty.{}", stem, ext);

                if let Some(out_path) = rfd::FileDialog::new()
                    .set_title("Export Converted / Trimmed Media")
                    .set_file_name(&default_out)
                    .save_file()
                {
                    let start = self.trim_start_str.trim().parse::<f64>().ok().filter(|&v| v > 0.0);
                    let dur = self
                        .trim_duration_str
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .filter(|&v| v > 0.0);
                    let boost = if self.export_apply_boost {
                        Some(self.engine.booster_config.lock().gain * 100.0)
                    } else {
                        None
                    };

                    match convert_or_trim_media(
                        input_path,
                        &out_path,
                        start,
                        dur,
                        self.export_audio_only,
                        boost,
                    ) {
                        Ok(()) => {
                            self.toast(format!("Exported successfully: {}", out_path.display()))
                        }
                        Err(e) => self.toast(format!("Export failed: {}", e)),
                    }
                }
            } else {
                self.toast("Load a media file first before exporting");
            }
        }
    }

    fn render_central_canvas(&mut self, ctx: &egui::Context, snap: &VisualizerSnapshot) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::from_rgb(10, 12, 16)))
            .show(ctx, |ui| {
                let rect = ui.available_rect_before_wrap();
                let resp = ui.allocate_rect(rect, Sense::click());

                // Double-click canvas toggles Fullscreen (or click in PiP toggles Play/Pause)
                if resp.double_clicked() {
                    self.toggle_fullscreen(ctx);
                } else if resp.clicked() {
                    self.engine.toggle_play_pause();
                }

                let has_video = self
                    .engine
                    .metadata
                    .as_ref()
                    .map(|m| m.has_video)
                    .unwrap_or(false);

                if self.engine.current_path.is_none() {
                    // Empty State Hero Card
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, Rounding::ZERO, Color32::from_rgb(11, 13, 18));

                    let card_w = 460.0_f32.min(rect.width() - 32.0);
                    let card_h = 250.0_f32.min(rect.height() - 32.0);
                    let card_rect = Rect::from_center_size(rect.center(), Vec2::new(card_w, card_h));
                    painter.rect_filled(
                        card_rect,
                        Rounding::same(14.0),
                        Color32::from_rgb(18, 22, 30),
                    );
                    painter.rect_stroke(
                        card_rect,
                        Rounding::same(14.0),
                        Stroke::new(1.0_f32, Color32::from_rgb(45, 52, 68)),
                    );

                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(card_rect), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(34.0);
                            ui.label(
                                RichText::new("🎬  RUSTY PLAYER")
                                    .strong()
                                    .size(24.0)
                                    .color(Color32::WHITE),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    "400% Audio Booster  •  Picture-in-Picture  •  Live Visualizer  •  All Formats",
                                )
                                .size(12.5)
                                .color(Color32::from_rgb(255, 145, 85)),
                            );
                            ui.add_space(16.0);
                            ui.label(
                                RichText::new("Drop MP4, MKV, WebM, AVI, MOV, GIF, MP3, FLAC, WAV, or Ogg files here")
                                    .size(12.0)
                                    .color(Color32::from_rgb(150, 158, 178)),
                            );
                            ui.add_space(20.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("📂 Browse & Play Media")
                                            .strong()
                                            .size(14.0)
                                            .color(Color32::WHITE),
                                    )
                                    .fill(Color32::from_rgb(235, 94, 40))
                                    .min_size(Vec2::new(200.0, 38.0))
                                    .rounding(Rounding::same(8.0)),
                                )
                                .clicked()
                            {
                                self.open_files_dialog();
                            }
                        });
                    });
                } else if has_video {
                    if let Some(ref tex) = self.video_texture {
                        let tex_size = tex.size_vec2();
                        let scale =
                            (rect.width() / tex_size.x).min(rect.height() / tex_size.y);
                        let draw_size = tex_size * scale;
                        let img_rect = Rect::from_center_size(rect.center(), draw_size);
                        ui.painter_at(rect).image(
                            tex.id(),
                            img_rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }

                    if self.show_visualizer_overlay {
                        let overlay_h = (rect.height() * 0.26).clamp(60.0, 160.0);
                        let overlay_rect = Rect::from_min_max(
                            Pos2::new(rect.left(), rect.bottom() - overlay_h),
                            rect.max,
                        );
                        ui.painter_at(overlay_rect).rect_filled(
                            overlay_rect,
                            Rounding::ZERO,
                            Color32::from_rgba_unmultiplied(8, 10, 15, 130),
                        );
                        self.draw_visualizer(ui, overlay_rect, snap);
                    }
                } else {
                    // Audio Track Mode -> Full Neon Spectrum & Waveform Stage
                    if let Some(ref meta) = self.engine.metadata {
                        let header_rect = Rect::from_min_max(
                            Pos2::new(rect.left() + 24.0, rect.top() + 20.0),
                            Pos2::new(rect.right() - 24.0, rect.top() + 86.0),
                        );
                        let painter = ui.painter_at(rect);
                        let title = meta.title.as_deref().unwrap_or(&meta.file_name);
                        painter.text(
                            header_rect.left_top(),
                            egui::Align2::LEFT_TOP,
                            title,
                            FontId::proportional(20.0),
                            Color32::WHITE,
                        );
                        let sub = format!(
                            "{}  •  {} Hz  •  {} Channels",
                            meta.format_name.to_uppercase(),
                            meta.sample_rate,
                            meta.channels
                        );
                        painter.text(
                            Pos2::new(header_rect.left(), header_rect.top() + 28.0),
                            egui::Align2::LEFT_TOP,
                            sub,
                            FontId::proportional(13.0),
                            Color32::from_rgb(160, 170, 190),
                        );
                    }

                    let vis_rect = Rect::from_min_max(
                        Pos2::new(rect.left() + 16.0, rect.top() + 84.0),
                        Pos2::new(rect.right() - 16.0, rect.bottom() - 12.0),
                    );
                    self.draw_visualizer(ui, vis_rect, snap);
                }

                // Floating Toast Banner
                if let Some((ref msg, ts)) = self.status_toast {
                    if ts.elapsed() < Duration::from_secs(4) {
                        let painter = ui.painter_at(rect);
                        let toast_pos = Pos2::new(rect.left() + 16.0, rect.top() + 14.0);
                        let galley = painter.layout_no_wrap(
                            msg.clone(),
                            FontId::proportional(12.5),
                            Color32::WHITE,
                        );
                        let bg_rect = Rect::from_min_size(
                            toast_pos,
                            galley.size() + Vec2::new(20.0, 12.0),
                        );
                        painter.rect_filled(
                            bg_rect,
                            Rounding::same(7.0),
                            Color32::from_rgba_unmultiplied(20, 24, 34, 225),
                        );
                        painter.rect_stroke(
                            bg_rect,
                            Rounding::same(7.0),
                            Stroke::new(1.0_f32, Color32::from_rgb(235, 94, 40)),
                        );
                        painter.galley(
                            toast_pos + Vec2::new(10.0, 6.0),
                            galley,
                            Color32::WHITE,
                        );
                    }
                }
            });
    }
}

impl eframe::App for RustyPlayerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_drag_and_drop(ctx);
        self.handle_keyboard_shortcuts(ctx);

        let track_ended = self.engine.tick();
        if track_ended && self.playlist.len() > 1 {
            self.play_next();
        }

        self.upload_video_frame_if_needed(ctx);
        let snap = self.engine.visualizer_snapshot();

        self.render_top_bar(ctx);
        self.render_bottom_transport(ctx);
        self.render_sidebar(ctx, &snap);
        self.render_central_canvas(ctx, &snap);

        if self.engine.is_playing() {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

fn configure_modern_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = Color32::from_rgb(16, 18, 24);
    visuals.panel_fill = Color32::from_rgb(16, 18, 24);
    visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(24, 28, 38);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(30, 35, 48);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(46, 53, 72);
    visuals.widgets.active.bg_fill = Color32::from_rgb(235, 94, 40);
    visuals.selection.bg_fill = Color32::from_rgb(235, 94, 40);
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
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    let center = (size as f32 - 1.0) / 2.0;
    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= 29.0 {
                // Rounded dark slate disc with glowing Rust-orange play triangle
                let in_triangle = x >= 24
                    && x <= 46
                    && (y as f32 - center).abs() <= (46.0 - x as f32) * 0.68;
                if in_triangle {
                    rgba[idx] = 255;
                    rgba[idx + 1] = 115;
                    rgba[idx + 2] = 45;
                    rgba[idx + 3] = 255;
                } else if dist >= 26.5 {
                    rgba[idx] = 235;
                    rgba[idx + 1] = 94;
                    rgba[idx + 2] = 40;
                    rgba[idx + 3] = 255;
                } else {
                    rgba[idx] = 20;
                    rgba[idx + 1] = 24;
                    rgba[idx + 2] = 34;
                    rgba[idx + 3] = 255;
                }
            }
        }
    }
    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

fn main() -> eframe::Result<()> {
    let _ = env_logger::try_init();
    let initial_files: Vec<PathBuf> = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .collect();

    let viewport = egui::ViewportBuilder::default()
        .with_title("Rusty Player — Media Player & 400% Audio Booster")
        .with_inner_size([1240.0, 760.0])
        .with_min_inner_size([360.0, 220.0])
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
