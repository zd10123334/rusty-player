#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{
    self, Color32, ColorImage, Mesh, RichText, Rounding, Shape, Stroke, TextureHandle,
    TextureOptions, Vec2, ViewportCommand,
};
use rust_media::installer::{
    install_dir, install_windows_app, open_windows_default_apps_settings, uninstall_windows_app,
    APP_VERSION,
};
use std::path::PathBuf;
use std::process::Command;

const EMBEDDED_PLAYER_EXE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/embedded_rusty_player.bin"));
const EMBEDDED_ICO: &[u8] = include_bytes!("../../assets/rusty-player.ico");
const EMBEDDED_ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");
const EMBEDDED_ICON_64: &[u8] = include_bytes!("../../assets/icon_64.png");

#[derive(PartialEq, Eq)]
enum SetupStage {
    Ready,
    Installed(PathBuf),
    Uninstalled,
    Error(String),
}

struct RustySetupApp {
    stage: SetupStage,
    create_desktop_shortcut: bool,
    open_default_apps_after: bool,
    launch_after_install: bool,
    logo_texture: Option<TextureHandle>,
}

impl RustySetupApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = Color32::from_rgb(14, 17, 26);
        visuals.panel_fill = Color32::TRANSPARENT;
        visuals.selection.bg_fill = Color32::from_rgb(238, 100, 48);
        cc.egui_ctx.set_visuals(visuals);

        let logo_texture = image::load_from_memory(EMBEDDED_ICON_PNG)
            .ok()
            .map(|img| {
                let rgba = img.resize(128, 128, image::imageops::FilterType::Lanczos3).to_rgba8();
                let (w, h) = rgba.dimensions();
                cc.egui_ctx.load_texture(
                    "setup_logo",
                    ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba.into_raw()),
                    TextureOptions::LINEAR,
                )
            });

        Self {
            stage: SetupStage::Ready,
            create_desktop_shortcut: true,
            open_default_apps_after: true,
            launch_after_install: true,
            logo_texture,
        }
    }

    fn run_install(&mut self) {
        // Stop any running rusty-player.exe so replacing it succeeds cleanly
        #[cfg(windows)]
        {
            let mut kill = Command::new("taskkill.exe");
            rust_media::tools::configure_background_cmd(&mut kill);
            let _ = kill.args(["/F", "/IM", "rusty-player.exe"]).output();
        }

        let payload = if EMBEDDED_PLAYER_EXE.len() > 1024 {
            Some(EMBEDDED_PLAYER_EXE)
        } else {
            None
        };

        // Fallback to sibling rusty-player.exe if Setup wasn't built with embedded payload
        let sibling_exe = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("rusty-player.exe")))
            .filter(|p| p.exists());

        match install_windows_app(
            sibling_exe.as_deref(),
            payload,
            EMBEDDED_ICO,
            self.create_desktop_shortcut,
        ) {
            Ok(installed_exe) => {
                if self.open_default_apps_after {
                    open_windows_default_apps_settings();
                }
                self.stage = SetupStage::Installed(installed_exe);
            }
            Err(e) => {
                self.stage = SetupStage::Error(e.to_string());
            }
        }
    }
}

impl eframe::App for RustySetupApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let rect = ui.available_rect_before_wrap();
                let painter = ui.painter_at(rect);

                // Matching midnight-indigo -> deep-ember gradient background
                let mut mesh = Mesh::default();
                mesh.colored_vertex(rect.left_top(), Color32::from_rgb(12, 16, 28));
                mesh.colored_vertex(rect.right_top(), Color32::from_rgb(24, 18, 38));
                mesh.colored_vertex(rect.right_bottom(), Color32::from_rgb(38, 20, 26));
                mesh.colored_vertex(rect.left_bottom(), Color32::from_rgb(16, 12, 24));
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                painter.add(Shape::mesh(mesh));

                egui::Frame::none()
                    .inner_margin(egui::Margin::same(26.0))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            if let Some(ref tex) = self.logo_texture {
                                ui.image((tex.id(), Vec2::new(76.0, 76.0)));
                                ui.add_space(10.0);
                            }

                            ui.label(
                                RichText::new(format!("Rusty Player v{}", APP_VERSION))
                                    .size(22.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            ui.label(
                                RichText::new("Windows Setup — Fast Rust Media Player")
                                    .size(12.5)
                                    .color(Color32::from_rgb(185, 194, 214)),
                            );
                        });

                        ui.add_space(18.0);

                        egui::Frame::none()
                            .fill(Color32::from_rgba_unmultiplied(18, 22, 34, 210))
                            .stroke(Stroke::new(
                                1.0_f32,
                                Color32::from_rgba_unmultiplied(255, 255, 255, 24),
                            ))
                            .rounding(Rounding::same(12.0))
                            .inner_margin(egui::Margin::same(16.0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());

                                match &self.stage {
                                    SetupStage::Ready => {
                                        let dest = install_dir()
                                            .map(|p| p.display().to_string())
                                            .unwrap_or_else(|_| {
                                                r"%LOCALAPPDATA%\Programs\RustyPlayer".to_string()
                                            });
                                        ui.label(
                                            RichText::new("Install Location:")
                                                .size(11.5)
                                                .color(Color32::from_rgb(160, 168, 190)),
                                        );
                                        ui.label(
                                            RichText::new(dest)
                                                .monospace()
                                                .size(11.5)
                                                .color(Color32::from_rgb(230, 236, 248)),
                                        );
                                        ui.add_space(10.0);

                                        ui.checkbox(
                                            &mut self.create_desktop_shortcut,
                                            "Create Desktop & Start Menu shortcuts",
                                        );
                                        ui.checkbox(
                                            &mut self.open_default_apps_after,
                                            "Open Windows Default Apps settings after install",
                                        );
                                        ui.checkbox(
                                            &mut self.launch_after_install,
                                            "Launch Rusty Player when finished",
                                        );

                                        ui.add_space(14.0);
                                        ui.horizontal(|ui| {
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new("Install Rusty Player")
                                                            .size(14.0)
                                                            .strong()
                                                            .color(Color32::WHITE),
                                                    )
                                                    .fill(Color32::from_rgb(238, 100, 48))
                                                    .min_size(Vec2::new(200.0, 38.0))
                                                    .rounding(Rounding::same(9.0)),
                                                )
                                                .clicked()
                                            {
                                                self.run_install();
                                            }

                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui
                                                        .add(
                                                            egui::Button::new("Uninstall")
                                                                .min_size(Vec2::new(84.0, 34.0))
                                                                .rounding(Rounding::same(8.0)),
                                                        )
                                                        .clicked()
                                                    {
                                                        if uninstall_windows_app().is_ok() {
                                                            self.stage = SetupStage::Uninstalled;
                                                        }
                                                    }
                                                },
                                            );
                                        });
                                    }
                                    SetupStage::Installed(exe_path) => {
                                        let exe_clone = exe_path.clone();
                                        ui.label(
                                            RichText::new("✔ Rusty Player is installed!")
                                                .size(15.0)
                                                .strong()
                                                .color(Color32::from_rgb(100, 230, 155)),
                                        );
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new(
                                                "Registered in Windows Default Apps, Open With, Start Menu, and Installed Apps.",
                                            )
                                            .size(12.0)
                                            .color(Color32::from_rgb(215, 222, 238)),
                                        );
                                        ui.add_space(14.0);
                                        ui.horizontal(|ui| {
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new("Launch Rusty Player")
                                                            .strong()
                                                            .color(Color32::WHITE),
                                                    )
                                                    .fill(Color32::from_rgb(238, 100, 48))
                                                    .min_size(Vec2::new(165.0, 36.0))
                                                    .rounding(Rounding::same(9.0)),
                                                )
                                                .clicked()
                                            {
                                                let _ = Command::new(&exe_clone).spawn();
                                                ctx.send_viewport_cmd(ViewportCommand::Close);
                                            }

                                            if ui
                                                .add(
                                                    egui::Button::new("Set as Default App")
                                                        .min_size(Vec2::new(130.0, 36.0))
                                                        .rounding(Rounding::same(9.0)),
                                                )
                                                .clicked()
                                            {
                                                open_windows_default_apps_settings();
                                            }
                                        });
                                    }
                                    SetupStage::Uninstalled => {
                                        ui.label(
                                            RichText::new("Rusty Player has been uninstalled.")
                                                .size(14.0)
                                                .strong()
                                                .color(Color32::WHITE),
                                        );
                                        ui.add_space(12.0);
                                        if ui.button("Close").clicked() {
                                            ctx.send_viewport_cmd(ViewportCommand::Close);
                                        }
                                    }
                                    SetupStage::Error(err) => {
                                        ui.label(
                                            RichText::new(format!("Installation error: {}", err))
                                                .color(Color32::from_rgb(255, 110, 95)),
                                        );
                                        ui.add_space(10.0);
                                        if ui.button("Try Again").clicked() {
                                            self.stage = SetupStage::Ready;
                                        }
                                    }
                                }
                            });
                    });
            });
    }
}

fn load_setup_icon() -> egui::IconData {
    let img = image::load_from_memory(EMBEDDED_ICON_64)
        .expect("Failed to decode icon")
        .to_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result<()> {
    // Support silent CLI install: `RustyPlayer-Setup.exe --silent`
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--silent" || a == "/S") {
        let payload = if EMBEDDED_PLAYER_EXE.len() > 1024 {
            Some(EMBEDDED_PLAYER_EXE)
        } else {
            None
        };
        let sibling_exe = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("rusty-player.exe")))
            .filter(|p| p.exists());
        let _ = install_windows_app(sibling_exe.as_deref(), payload, EMBEDDED_ICO, true);
        return Ok(());
    }

    let viewport = egui::ViewportBuilder::default()
        .with_title("Rusty Player Setup")
        .with_inner_size([460.0, 380.0])
        .with_resizable(false)
        .with_icon(load_setup_icon());

    eframe::run_native(
        "Rusty Player Setup",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(RustySetupApp::new(cc)))),
    )
}
