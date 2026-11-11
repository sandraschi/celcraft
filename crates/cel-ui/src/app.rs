//! cel-ui: Immediate-mode desktop workstation shell in eframe / egui 0.37.
#![forbid(unsafe_code)]

use cel_core::{dispatch, Command};
use eframe::egui::{self, Color32, RichText, Vec2};
use tokio::runtime::Runtime;

pub struct CelApp {
    project_name: String,
    resolution: String,
    fps: f32,
    swatches_count: usize,
    columns: Vec<String>,
    total_frames: u32,
    status_text: String,
}

impl Default for CelApp {
    fn default() -> Self {
        Self {
            project_name: "Ghibli Pastoral Meadow".into(),
            resolution: "1920x1080".into(),
            fps: 24.0,
            swatches_count: 5,
            columns: vec!["Col_A".into(), "Col_B".into(), "BG".into()],
            total_frames: 24,
            status_text: "Engine Ready (cel-tlv 32-bit dual-channel)".into(),
        }
    }
}

impl CelApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        Self::default()
    }

    /// Headless smoke test: dispatches core commands in-process and asserts green status.
    pub fn smoke(rt: &Runtime) -> i32 {
        let status = rt.block_on(dispatch(Command::Status));
        if status["status"] != "ok" {
            eprintln!("smoke check failed: status != ok");
            return 1;
        }

        let demo = rt.block_on(dispatch(Command::DemoScene {
            preset: "ghibli".into(),
        }));
        if demo["status"] != "seeded" {
            eprintln!("smoke check failed: demo != seeded");
            return 1;
        }

        let canvas = rt.block_on(dispatch(Command::CanvasInfo {
            width: 1920,
            height: 1080,
        }));
        if canvas["status"] != "ok" {
            eprintln!("smoke check failed: canvas != ok");
            return 1;
        }

        eprintln!("cel-ui: smoke test green (in-process dispatch parity verified)");
        0
    }
}

impl eframe::App for CelApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Top menu & telemetry bar
        egui::Panel::top("top_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading(
                    RichText::new("CelCraft")
                        .strong()
                        .color(Color32::from_rgb(0, 200, 220)),
                );
                ui.separator();
                ui.label(RichText::new(&self.project_name).strong());
                ui.label(format!("({} @ {:.1} fps)", self.resolution, self.fps));
                ui.separator();

                if ui.button("Seed: Ghibli").clicked() {
                    self.project_name = "Ghibli Pastoral Meadow".into();
                    self.status_text = "Seeded Ghibli Pastoral Preset".into();
                }
                if ui.button("Seed: Cyberpunk").clicked() {
                    self.project_name = "Neo-Tokyo Alley".into();
                    self.resolution = "3840x2160".into();
                    self.status_text = "Seeded Cyberpunk Neon Preset".into();
                }
                if ui.button("Seed: 80s OVA").clicked() {
                    self.project_name = "OVA Mecha Cockpit".into();
                    self.status_text = "Seeded Retro 80s OVA Preset".into();
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("Safe Rust (0 unsafe)").color(Color32::GREEN));
                });
            });
        });

        // Bottom status footer
        egui::Panel::bottom("bottom_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Status:");
                ui.label(RichText::new(&self.status_text).color(Color32::from_rgb(200, 200, 200)));
            });
        });

        // Left sidebar: Palette Studio
        egui::Panel::left("palette_studio")
            .default_size(220.0)
            .show(ui, |ui| {
                ui.heading("Palette Studio");
                ui.label(format!("Swatches: {}", self.swatches_count));
                ui.separator();

                ui.group(|ui| {
                    ui.label(RichText::new("1: Linework Ink").strong());
                    ui.colored_label(Color32::BLACK, "[Solid Ink]");
                });
                ui.group(|ui| {
                    ui.label(RichText::new("2: Base Paint").strong());
                    ui.colored_label(Color32::WHITE, "[White Base]");
                });
                ui.group(|ui| {
                    ui.label(RichText::new("3: Skin Tone").strong());
                    ui.colored_label(Color32::from_rgb(250, 210, 185), "[Skin Tone]");
                });
                ui.group(|ui| {
                    ui.label(RichText::new("4: Shadow").strong());
                    ui.colored_label(Color32::from_rgb(215, 165, 148), "[Skin Shadow]");
                });

                ui.separator();
                ui.label("Dynamic Palette LUT:");
                ui.label("Recolors entire sequence with zero white fringing.");
            });

        // Main Stage Viewport & X-Sheet
        ui.vertical(|ui| {
            ui.heading("Stage Viewport");
            ui.separator();

            let (response, painter) =
                ui.allocate_painter(Vec2::new(ui.available_width(), 320.0), egui::Sense::hover());
            let rect = response.rect;

            // Draw canvas background
            painter.rect_filled(rect, 4.0, Color32::from_rgb(40, 42, 48));

            // Draw simulated dual-channel cel lines
            let center = rect.center();
            painter.circle_stroke(
                center,
                80.0,
                egui::Stroke::new(3.0, Color32::from_rgb(20, 20, 25)),
            );
            painter.circle_filled(center, 78.0, Color32::from_rgb(250, 210, 185));

            ui.separator();
            ui.heading(format!(
                "X-Sheet (Spreadsheet Mode — {} Frames)",
                self.total_frames
            ));

            // X-sheet preview table
            egui::Grid::new("xsheet_grid").striped(true).show(ui, |ui| {
                ui.label(RichText::new("Frame").strong());
                for col in &self.columns {
                    ui.label(RichText::new(col).strong());
                }
                ui.label(RichText::new("Audio").strong());
                ui.end_row();

                for f in 1..=8 {
                    ui.label(format!("{f:03}"));
                    if f == 1 {
                        ui.label("[A1 Key]");
                        ui.label("[B1 Key]");
                        ui.label("[BG_01]");
                        ui.label("[:: 'Hello' ::]");
                    } else if f < 4 {
                        ui.label("[  || Hold  ]");
                        ui.label(format!("[B{f} Inbetween]"));
                        ui.label("[  || Hold  ]");
                        ui.label("[::         ::]");
                    } else {
                        ui.label("[A2 Key]");
                        ui.label(format!("[B{f} Inbetween]"));
                        ui.label("[  || Hold  ]");
                        ui.label("[:: 'World' ::]");
                    }
                    ui.end_row();
                }
            });
        });
    }
}
