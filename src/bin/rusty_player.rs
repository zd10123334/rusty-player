#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{
    self, Align2, Color32, ColorImage, FontId, Key, Mesh, Pos2, Rect, RichText, Rounding, Sense,
    Shape, Stroke, TextureHandle, TextureOptions, Vec2, ViewportCommand, WindowLevel,
};
use rust_media::dsp::VisualizerSnapshot;
use rust_media::engine::MediaEngine;
use rust_media::tools::{format_duration, inspect_media};
use std::env;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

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

    // Window & PiP state
    pip_mode: bool,
    is_fullscreen: bool,
    show_queue_popup: bool,
    last_normal_size: Vec2,
    last_normal_pos: Option<Pos2>,
    pip_transition_cooldown: Option<Instant>,

    // Floating controls auto-hide state
    last_pointer_activity: Instant,
    last_pointer_pos: Option<Pos2>,

    // Timeline scrubbing state
    scrub_value: f64,
    is_scrubbing: bool,

    // Brief status feedback
    toast: Option<(String, Instant)>,
}

impl RustyPlayerApp {
    fn new(cc: &eframe::CreationContext<'_>, initial_files: Vec<PathBuf>) -> Self {
        configure_windows11_theme(&cc.egui_ctx);

        let mut app = Self {
            engine: MediaEngine::new(),
            video_texture: None,
            last_uploaded_ts: -1.0,
            playlist: Vec::new(),
            current_index: None,
            pip_mode: false,
            is_fullscreen: false,
            show_queue_popup: false,
            last_normal_size: Vec2::new(1080.0, 660.0),
            last_normal_pos: None,
            pip_transition_cooldown: None,
            last_pointer_activity: Instant::now(),
            last_pointer_pos: None,
            scrub_value: 0.0,
            is_scrubbing: false,
            toast: None,
        };

        // Ensure soft-clipping limiter stays silently active so boosting past 100% never crackles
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
        // Save current normal window geometry so we can cleanly restore it later
        ctx.input(|i| {
            let vp = i.viewport();
            if let Some(rect) = vp.inner_rect {
                if rect.width() > 520.0 && rect.height() > 340.0 {
                    self.last_normal_size = rect.size();
                }
            }
            if let Some(outer) = vp.outer_rect {
                if outer.min.x > -10000.0 && outer.min.y > -10000.0 {
                    self.last_normal_pos = Some(outer.min);
                }
            }
        });

        self.pip_mode = true;
        self.is_fullscreen = false;
        self.show_queue_popup = false;
        self.pip_transition_cooldown = Some(Instant::now());

        let pip_size = Vec2::new(420.0, 236.0);
        // Position PiP neatly at the bottom-right of the primary monitor if monitor size is known
        let monitor_size = ctx.input(|i| i.viewport().monitor_size);

        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
        ctx.send_viewport_cmd(ViewportCommand::Decorations(false));
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(pip_size));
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

        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::Normal));
        ctx.send_viewport_cmd(ViewportCommand::Decorations(true));
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(self.last_normal_size));
        if let Some(pos) = self.last_normal_pos {
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
        }
        ctx.send_viewport_cmd(ViewportCommand::Focus);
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

    /// Detects when the user minimizes the main window while media is loaded/playing,
    /// and automatically morphs the window into a borderless Always-on-Top PiP mini-player.
    fn check_auto_pip_on_minimize(&mut self, ctx: &egui::Context) {
        if self.pip_mode || self.engine.current_path.is_none() {
            return;
        }
        if let Some(ts) = self.pip_transition_cooldown {
            if ts.elapsed() < Duration::from_millis(600) {
                return;
            }
        }
        let is_minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if is_minimized {
            self.enter_pip(ctx);
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        // Drag & drop media files anywhere onto the window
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

        // Track pointer movement to reveal floating controls smoothly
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
                self.engine.toggle_play_pause();
                self.last_pointer_activity = Instant::now();
            }
            if i.key_pressed(Key::ArrowRight) {
                let target = (self.engine.position_secs() + 5.0).min(self.engine.duration_secs());
                self.engine.seek(target);
                self.last_pointer_activity = Instant::now();
            }
            if i.key_pressed(Key::ArrowLeft) {
                let target = (self.engine.position_secs() - 5.0).max(0.0);
                self.engine.seek(target);
                self.last_pointer_activity = Instant::now();
            }
            if i.key_pressed(Key::ArrowUp) {
                let mut cfg = self.engine.booster_config.lock();
                cfg.gain = (cfg.gain + 0.10).min(4.0);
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
            if i.key_pressed(Key::Escape) {
                if self.is_fullscreen {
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
        // Rich, smooth Windows-11 / Fluent midnight-indigo to deep-ember gradient mesh
        let top_left = Color32::from_rgb(12, 16, 28);
        let top_right = Color32::from_rgb(24, 18, 38);
        let bottom_left = Color32::from_rgb(16, 12, 24);
        let bottom_right = Color32::from_rgb(38, 20, 26);

        let mut mesh = Mesh::default();
        mesh.colored_vertex(rect.left_top(), top_left);
        mesh.colored_vertex(rect.right_top(), top_right);
        mesh.colored_vertex(rect.right_bottom(), bottom_right);
        mesh.colored_vertex(rect.left_bottom(), bottom_left);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(Shape::mesh(mesh));
    }

    fn draw_audio_stage(&self, ui: &mut egui::Ui, rect: Rect, snap: &VisualizerSnapshot) {
        let painter = ui.painter_at(rect);

        // Minimal centered title + gentle ambient spectrum bars behind floating controls
        let n = snap.spectrum_bars.len();
        let vis_w = (rect.width() * 0.65).clamp(180.0, 620.0);
        let start_x = rect.center().x - vis_w * 0.5;
        let slot_w = vis_w / n as f32;
        let bar_w = (slot_w * 0.62).max(2.0);
        let base_y = rect.center().y + 72.0;
        let max_h = (rect.height() * 0.28).clamp(36.0, 140.0);

        for (i, &val) in snap.spectrum_bars.iter().enumerate() {
            let h = (val * max_h).max(3.0);
            let x = start_x + i as f32 * slot_w;
            let t = i as f32 / (n - 1) as f32;
            let color = Color32::from_rgba_unmultiplied(
                (255.0 - 90.0 * t) as u8,
                (115.0 + 75.0 * t) as u8,
                (75.0 + 170.0 * t) as u8,
                200,
            );
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(x, base_y - h), Pos2::new(x + bar_w, base_y)),
                Rounding::same(3.0),
                color,
            );
        }

        if let Some(ref meta) = self.engine.metadata {
            let title = meta.title.as_deref().unwrap_or(&meta.file_name);
            painter.text(
                Pos2::new(rect.center().x, rect.center().y - 64.0),
                Align2::CENTER_CENTER,
                title,
                FontId::proportional(if self.pip_mode { 14.0 } else { 22.0 }),
                Color32::WHITE,
            );
            if !self.pip_mode {
                let sub = format!(
                    "{}  •  {} Hz  •  {} ch",
                    meta.format_name.to_uppercase(),
                    meta.sample_rate,
                    meta.channels
                );
                painter.text(
                    Pos2::new(rect.center().x, rect.center().y - 36.0),
                    Align2::CENTER_CENTER,
                    sub,
                    FontId::proportional(12.5),
                    Color32::from_rgba_unmultiplied(210, 218, 235, 175),
                );
            }
        }
    }

    fn render_floating_top_bar(&mut self, ctx: &egui::Context, canvas_rect: Rect, visible: bool) {
        if !visible {
            return;
        }

        let top_rect = Rect::from_min_max(
            canvas_rect.min,
            Pos2::new(canvas_rect.max.x, canvas_rect.min.y + 46.0),
        );

        egui::Area::new(egui::Id::new("floating_top_bar"))
            .fixed_pos(top_rect.min)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_min_size(top_rect.size());
                ui.set_max_size(top_rect.size());

                // Soft top vignette fade for legibility over bright video frames
                let mut mesh = Mesh::default();
                let top_c = Color32::from_rgba_unmultiplied(8, 10, 18, 195);
                let bot_c = Color32::from_rgba_unmultiplied(8, 10, 18, 0);
                mesh.colored_vertex(top_rect.left_top(), top_c);
                mesh.colored_vertex(top_rect.right_top(), top_c);
                mesh.colored_vertex(top_rect.right_bottom(), bot_c);
                mesh.colored_vertex(top_rect.left_bottom(), bot_c);
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                ui.painter().add(Shape::mesh(mesh));

                egui::Frame::none()
                    .inner_margin(egui::Margin::symmetric(14.0, 8.0))
                    .show(ui, |ui| {
                        ui.horizontal_centered(|ui| {
                            if self.pip_mode {
                                // Drag handle area in borderless PiP mode
                                let title = self
                                    .engine
                                    .metadata
                                    .as_ref()
                                    .map(|m| m.file_name.as_str())
                                    .unwrap_or("Rusty Player");
                                let drag_resp = ui.add(
                                    egui::Label::new(
                                        RichText::new(title)
                                            .size(12.0)
                                            .strong()
                                            .color(Color32::from_rgba_unmultiplied(240, 244, 255, 230)),
                                    )
                                    .truncate()
                                    .sense(Sense::drag()),
                                );
                                if drag_resp.drag_started() {
                                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                                }

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add(glass_icon_button("✕", 24.0))
                                            .on_hover_text("Close")
                                            .clicked()
                                        {
                                            ctx.send_viewport_cmd(ViewportCommand::Close);
                                        }
                                        if ui
                                            .add(glass_icon_button("⤢", 24.0))
                                            .on_hover_text("Return to Full Window (P)")
                                            .clicked()
                                        {
                                            self.exit_pip(ctx);
                                        }
                                    },
                                );
                            } else {
                                if ui
                                    .add(glass_pill_button("📂 Open"))
                                    .on_hover_text("Open video or audio file")
                                    .clicked()
                                {
                                    self.open_files_dialog();
                                }

                                if let Some(ref meta) = self.engine.metadata {
                                    ui.add_space(6.0);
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
                                }

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add(glass_pill_button("⧉ PiP"))
                                            .on_hover_text(
                                                "Picture-in-Picture (also opens automatically when minimized)",
                                            )
                                            .clicked()
                                        {
                                            self.enter_pip(ctx);
                                        }

                                        if !self.playlist.is_empty() {
                                            let q_label = format!("☰ {}", self.playlist.len());
                                            if ui
                                                .add(glass_pill_button(&q_label))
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
        visible: bool,
    ) {
        if !visible || self.engine.current_path.is_none() {
            return;
        }

        let bar_h = if self.pip_mode { 62.0 } else { 82.0 };
        let margin_x = if self.pip_mode { 10.0 } else { 22.0 };
        let margin_bottom = if self.pip_mode { 10.0 } else { 18.0 };
        let bar_w = (canvas_rect.width() - margin_x * 2.0).clamp(240.0, 960.0);
        let bar_x = canvas_rect.center().x - bar_w * 0.5;
        let bar_y = canvas_rect.bottom() - bar_h - margin_bottom;

        // Subtle gradient shadow behind floating dock so controls stay crisp over any video scene
        let fade_rect = Rect::from_min_max(
            Pos2::new(canvas_rect.left(), canvas_rect.bottom() - bar_h - 48.0),
            canvas_rect.max,
        );
        egui::Area::new(egui::Id::new("bottom_vignette"))
            .fixed_pos(fade_rect.min)
            .order(egui::Order::Middle)
            .interactable(false)
            .show(ctx, |ui| {
                let mut mesh = Mesh::default();
                let top_c = Color32::from_rgba_unmultiplied(8, 10, 18, 0);
                let bot_c = Color32::from_rgba_unmultiplied(8, 10, 18, 185);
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
                    .fill(Color32::from_rgba_unmultiplied(18, 22, 34, 212))
                    .stroke(Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                    ))
                    .rounding(Rounding::same(14.0))
                    .inner_margin(egui::Margin::symmetric(
                        if self.pip_mode { 10.0 } else { 16.0 },
                        if self.pip_mode { 6.0 } else { 9.0 },
                    ));

                dock_frame.show(ui, |ui| {
                    let dur = self.engine.duration_secs();
                    let pos = self.engine.position_secs();
                    if !self.is_scrubbing {
                        self.scrub_value = pos;
                    }

                    // Row 1: Smooth Seek Timeline
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format_duration(self.scrub_value))
                                .monospace()
                                .size(11.0)
                                .color(Color32::from_rgb(225, 230, 242)),
                        );

                        let slider_w = (ui.available_width() - 52.0).max(60.0);
                        ui.spacing_mut().slider_width = slider_w;
                        let resp = ui.add(
                            egui::Slider::new(&mut self.scrub_value, 0.0..=dur.max(0.1))
                                .show_value(false)
                                .trailing_fill(true),
                        );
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
                                .size(11.0)
                                .color(Color32::from_rgb(165, 174, 195)),
                        );
                    });

                    ui.add_space(if self.pip_mode { 2.0 } else { 5.0 });

                    // Row 2: Clean Windows-Player Controls + Simple Boostable Volume Slider (0% - 300%)
                    ui.horizontal(|ui| {
                        if !self.pip_mode && self.playlist.len() > 1 {
                            if ui
                                .add(glass_icon_button("⏮", 28.0))
                                .on_hover_text("Previous")
                                .clicked()
                            {
                                self.play_prev();
                            }
                        }

                        if !self.pip_mode {
                            if ui
                                .add(glass_icon_button("↺", 28.0))
                                .on_hover_text("Back 5s (←)")
                                .clicked()
                            {
                                self.engine.seek((pos - 5.0).max(0.0));
                            }
                        }

                        let play_symbol = if self.engine.is_playing() { "⏸" } else { "▶" };
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(play_symbol)
                                        .size(14.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(Color32::from_rgb(238, 100, 48))
                                .min_size(Vec2::new(36.0, 28.0))
                                .rounding(Rounding::same(14.0)),
                            )
                            .on_hover_text("Play / Pause (Space)")
                            .clicked()
                        {
                            self.engine.toggle_play_pause();
                        }

                        if !self.pip_mode {
                            if ui
                                .add(glass_icon_button("↻", 28.0))
                                .on_hover_text("Forward 5s (→)")
                                .clicked()
                            {
                                self.engine.seek((pos + 5.0).min(dur.max(pos + 5.0)));
                            }
                        }

                        if !self.pip_mode && self.playlist.len() > 1 {
                            if ui
                                .add(glass_icon_button("⏭", 28.0))
                                .on_hover_text("Next")
                                .clicked()
                            {
                                self.play_next();
                            }
                        }

                        ui.add_space(6.0);

                        // Simple Volume Slider that smoothly boosts past 100% up to 300%
                        {
                            let mut cfg = self.engine.booster_config.lock();
                            let pct_i = (cfg.gain * 100.0).round() as i32;
                            let is_boosted = !cfg.muted && pct_i > 100;

                            let vol_icon = if cfg.muted || pct_i == 0 {
                                "🔇"
                            } else if is_boosted {
                                "🔊"
                            } else if pct_i < 50 {
                                "🔉"
                            } else {
                                "🔊"
                            };

                            if ui
                                .add(glass_icon_button(vol_icon, 26.0))
                                .on_hover_text("Mute / Unmute (M)")
                                .clicked()
                            {
                                cfg.muted = !cfg.muted;
                            }

                            let mut pct = cfg.gain * 100.0;
                            let prev_accent = ui.visuals().selection.bg_fill;
                            if is_boosted {
                                // Shift slider accent to warm ember orange when boosted > 100%
                                ui.visuals_mut().selection.bg_fill = Color32::from_rgb(255, 115, 50);
                            }

                            ui.spacing_mut().slider_width =
                                if self.pip_mode { 76.0 } else { 130.0 };
                            let resp = ui.add(
                                egui::Slider::new(&mut pct, 0.0..=300.0)
                                    .show_value(false)
                                    .trailing_fill(true)
                                    .step_by(5.0),
                            );
                            if resp.changed() {
                                cfg.gain = pct / 100.0;
                                if cfg.gain > 0.0 {
                                    cfg.muted = false;
                                }
                            }
                            ui.visuals_mut().selection.bg_fill = prev_accent;

                            let pct_color = if cfg.muted {
                                Color32::from_rgb(130, 138, 155)
                            } else if is_boosted {
                                Color32::from_rgb(255, 145, 70)
                            } else {
                                Color32::from_rgb(215, 222, 238)
                            };
                            ui.label(
                                RichText::new(format!("{}%", pct.round() as i32))
                                    .monospace()
                                    .size(11.5)
                                    .strong()
                                    .color(pct_color),
                            );
                        }

                        // Right-aligned Speed, Loop, PiP & Fullscreen controls
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if self.pip_mode {
                                if ui
                                    .add(glass_icon_button("⤢", 26.0))
                                    .on_hover_text("Expand to Full Window")
                                    .clicked()
                                {
                                    self.exit_pip(ctx);
                                }
                            } else {
                                let fs_icon = if self.is_fullscreen { "⤡" } else { "⛶" };
                                if ui
                                    .add(glass_icon_button(fs_icon, 28.0))
                                    .on_hover_text("Fullscreen (F)")
                                    .clicked()
                                {
                                    self.toggle_fullscreen(ctx);
                                }

                                if ui
                                    .add(glass_icon_button("⧉", 28.0))
                                    .on_hover_text("Picture-in-Picture (P)")
                                    .clicked()
                                {
                                    self.enter_pip(ctx);
                                }

                                let loop_col = if self.engine.loop_playback {
                                    Color32::from_rgb(255, 135, 70)
                                } else {
                                    Color32::from_rgb(185, 192, 210)
                                };
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("🔁").color(loop_col))
                                            .fill(Color32::from_rgba_unmultiplied(
                                                255, 255, 255, 14,
                                            ))
                                            .min_size(Vec2::new(28.0, 26.0))
                                            .rounding(Rounding::same(8.0)),
                                    )
                                    .on_hover_text("Repeat Track")
                                    .clicked()
                                {
                                    self.engine.loop_playback = !self.engine.loop_playback;
                                }

                                // Compact Speed button that cycles clean presets (1x -> 1.25x -> 1.5x -> 2x -> 0.5x -> 0.75x)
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
                                    .add(glass_pill_button(&spd_label))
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
                    .fill(Color32::from_rgba_unmultiplied(18, 22, 34, 232))
                    .stroke(Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                    ))
                    .rounding(Rounding::same(12.0))
                    .inner_margin(egui::Margin::same(10.0))
                    .show(ui, |ui| {
                        ui.set_width(w);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Play Queue").strong().color(Color32::WHITE));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("✕").clicked() {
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
                                        format!("▶ {}", entry.title)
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

        // Show floating controls when hovering, paused, scrubbing, audio-only, or queue open;
        // auto-hide smoothly after 2.2 seconds of mouse inactivity during video playback.
        let controls_visible = !has_video
            || !self.engine.is_playing()
            || self.is_scrubbing
            || self.show_queue_popup
            || self.last_pointer_activity.elapsed() < Duration::from_millis(2200);

        let mut canvas_rect = Rect::NOTHING;

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                canvas_rect = ui.available_rect_before_wrap();
                let painter = ui.painter_at(canvas_rect);

                // Smooth gradient background
                Self::draw_gradient_background(&painter, canvas_rect);

                let sense = if self.pip_mode {
                    Sense::click_and_drag()
                } else {
                    Sense::click()
                };
                let resp = ui.allocate_rect(canvas_rect, sense);

                if self.pip_mode && resp.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                } else if resp.double_clicked() {
                    if self.pip_mode {
                        self.exit_pip(ctx);
                    } else {
                        self.toggle_fullscreen(ctx);
                    }
                } else if resp.clicked() && self.engine.current_path.is_some() {
                    self.engine.toggle_play_pause();
                    self.last_pointer_activity = Instant::now();
                }

                if self.engine.current_path.is_none() {
                    // Clean, minimal empty state directly over the gradient
                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(canvas_rect), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space((canvas_rect.height() * 0.34).max(40.0));
                            ui.label(
                                RichText::new("▶  Rusty Player")
                                    .size(28.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(
                                    "Drop any video or audio file here — fast, lightweight, built in Rust",
                                )
                                .size(13.0)
                                .color(Color32::from_rgba_unmultiplied(210, 218, 236, 185)),
                            );
                            ui.add_space(22.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Open File")
                                            .size(14.0)
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .fill(Color32::from_rgb(238, 100, 48))
                                    .min_size(Vec2::new(148.0, 38.0))
                                    .rounding(Rounding::same(10.0)),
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
                        let scale = (canvas_rect.width() / tex_size.x)
                            .min(canvas_rect.height() / tex_size.y);
                        let draw_size = tex_size * scale;
                        let img_rect = Rect::from_center_size(canvas_rect.center(), draw_size);
                        painter.image(
                            tex.id(),
                            img_rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                } else {
                    self.draw_audio_stage(ui, canvas_rect, &snap);
                }

                // Subtle PiP border stroke so the floating borderless window looks crisp
                if self.pip_mode {
                    painter.rect_stroke(
                        canvas_rect,
                        Rounding::ZERO,
                        Stroke::new(
                            1.5_f32,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 45),
                        ),
                    );
                }

                // Minimal floating toast pill (top-center)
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

        // Floating overlays rendered directly over the video/gradient canvas
        self.render_floating_top_bar(ctx, canvas_rect, controls_visible);
        self.render_floating_bottom_controls(ctx, canvas_rect, controls_visible);
        self.render_queue_popup(ctx, canvas_rect);

        if self.engine.is_playing() {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
    }
}

fn glass_icon_button(symbol: &str, size: f32) -> egui::Button<'_> {
    egui::Button::new(RichText::new(symbol).size(13.0).color(Color32::WHITE))
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 16))
        .min_size(Vec2::new(size, size.min(28.0)))
        .rounding(Rounding::same(8.0))
}

fn glass_pill_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).size(12.0).color(Color32::WHITE))
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 20))
        .rounding(Rounding::same(8.0))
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
                let in_triangle = x >= 24
                    && x <= 46
                    && (y as f32 - center).abs() <= (46.0 - x as f32) * 0.68;
                if in_triangle {
                    rgba[idx] = 255;
                    rgba[idx + 1] = 115;
                    rgba[idx + 2] = 50;
                    rgba[idx + 3] = 255;
                } else if dist >= 26.5 {
                    rgba[idx] = 238;
                    rgba[idx + 1] = 100;
                    rgba[idx + 2] = 48;
                    rgba[idx + 3] = 255;
                } else {
                    rgba[idx] = 18;
                    rgba[idx + 1] = 22;
                    rgba[idx + 2] = 36;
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
