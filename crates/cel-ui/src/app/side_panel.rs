//! The left panel: tools and brush size always in reach, everything else in
//! sections that fold. What is open is kept in the settings file.

use super::CelApp;
use crate::sections::Section;
use cel_core::Command;
use eframe::egui::{self, Color32, RichText, Sense, Stroke, Vec2};

const TOOLS: [&str; 6] = ["Pen", "Bucket", "Tape", "Picker", "Eraser", "Select"];
/// Room for the names in front of the sliders.
const LABEL_W: f32 = 84.0;

/// A full-width header row that folds the section under it. Returns true when
/// it was clicked. `summary` says what is set while the section is closed.
fn section_header(ui: &mut egui::Ui, title: &str, summary: &str, open: bool) -> bool {
    let size = Vec2::new(ui.available_width(), 30.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, title));
    let visuals = ui.style().interact(&response);
    let text = ui.visuals().text_color();
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, 6.0, visuals.weak_bg_fill);
    }
    let c = egui::pos2(rect.left() + 11.0, rect.center().y);
    let arrow = if open {
        [(-4.5, -2.5), (4.5, -2.5), (0.0, 3.5)]
    } else {
        [(-2.5, -4.5), (3.5, 0.0), (-2.5, 4.5)]
    };
    ui.painter().add(egui::Shape::convex_polygon(
        arrow.iter().map(|(x, y)| c + Vec2::new(*x, *y)).collect(),
        text,
        Stroke::NONE,
    ));
    ui.painter().text(
        egui::pos2(rect.left() + 26.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(15.5),
        text,
    );
    if !open && !summary.is_empty() {
        ui.painter().text(
            egui::pos2(rect.right() - 8.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            summary,
            egui::FontId::proportional(13.0),
            text,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// A name, a slider that takes the rest of the row, and its value.
fn slider_row(ui: &mut egui::Ui, name: &str, slider: egui::Slider<'_>) -> bool {
    ui.horizontal(|ui| {
        let label = ui
            .allocate_ui_with_layout(
                Vec2::new(LABEL_W, ui.spacing().interact_size.y),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.set_min_width(LABEL_W);
                    ui.label(name)
                },
            )
            .inner;
        ui.spacing_mut().slider_width = (ui.available_width() - 66.0).max(60.0);
        ui.add(slider).labelled_by(label.id).changed()
    })
    .inner
}

fn combo_row(ui: &mut egui::Ui, name: &str, id: &str, value: &mut String, all: &[&str]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let label = ui
            .allocate_ui_with_layout(
                Vec2::new(LABEL_W, ui.spacing().interact_size.y),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.set_min_width(LABEL_W);
                    ui.label(name)
                },
            )
            .inner;
        egui::ComboBox::from_id_salt(id)
            .selected_text(value.replace('_', " "))
            .width((ui.available_width() - 4.0).max(80.0))
            .show_ui(ui, |ui| {
                for item in all {
                    changed |= ui
                        .selectable_value(value, (*item).into(), item.replace('_', " "))
                        .changed();
                }
            })
            .response
            .labelled_by(label.id);
    });
    changed
}

impl CelApp {
    /// A folding section: header, and the contents while it is open.
    pub(super) fn section(
        &mut self,
        ui: &mut egui::Ui,
        which: Section,
        title: &str,
        summary: &str,
        body: impl FnOnce(&mut Self, &mut egui::Ui),
    ) {
        if section_header(ui, title, summary, self.settings.layout.is_open(which)) {
            self.settings.layout.toggle(which);
            self.settings.save();
        }
        if self.settings.layout.is_open(which) {
            egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 8,
                    right: 4,
                    top: 2,
                    bottom: 12,
                })
                .show(ui, |ui| body(self, ui));
        }
    }

    pub(super) fn render_side_panel(&mut self, ui: &mut egui::Ui) {
        let frame = egui::Frame::side_top_panel(ui.style()).inner_margin(egui::Margin {
            left: 12,
            right: 6,
            top: 12,
            bottom: 6,
        });
        egui::Panel::left("palette_studio")
            .default_size(290.0)
            .size_range(250.0..=440.0)
            .frame(frame)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("side_panel_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin {
                                right: 10,
                                ..Default::default()
                            })
                            .show(ui, |ui| self.side_panel_contents(ui));
                    });
            });
    }

    fn side_panel_contents(&mut self, ui: &mut egui::Ui) {
        if self.show_toolbox {
            self.tools(ui);
            ui.add_space(10.0);
            let brush = format!(
                "{:.0}% hard, {:.0}%",
                self.brush_hardness * 100.0,
                self.brush_opacity * 100.0
            );
            self.section(ui, Section::Brush, "Brush details", &brush, |app, ui| {
                slider_row(
                    ui,
                    "Hardness",
                    egui::Slider::new(&mut app.brush_hardness, 0.0..=1.0),
                );
                slider_row(
                    ui,
                    "Opacity",
                    egui::Slider::new(&mut app.brush_opacity, 0.05..=1.0),
                );
                ui.checkbox(&mut app.autogap_enabled, "Bridge gaps when filling")
                    .on_hover_text(
                        "Directional autogap: a bucket fill first closes small gaps in the linework",
                    );
            });
        }
        if self.show_toolbox {
            let onion = if self.onion_skin_enabled { "on" } else { "off" };
            self.section(ui, Section::Onion, "Onion skin", onion, |app, ui| {
                ui.checkbox(&mut app.onion_skin_enabled, "Show onion skin");
                ui.add_enabled_ui(app.onion_skin_enabled, |ui| {
                    ui.horizontal(|ui| {
                        let back = ui.label("Backward:");
                        ui.add(egui::DragValue::new(&mut app.onion_backward_frames).range(1..=5))
                            .labelled_by(back.id);
                        ui.add_space(8.0);
                        let ahead = ui.label("Forward:");
                        ui.add(egui::DragValue::new(&mut app.onion_forward_frames).range(0..=3))
                            .labelled_by(ahead.id);
                    });
                });
            });
        }
        if self.multiplane_enabled {
            self.section(ui, Section::Camera, "Camera", "", Self::camera_controls);
            let grade = if self.fx_grade == "none" {
                String::new()
            } else {
                self.fx_grade.replace('_', " ")
            };
            self.section(ui, Section::PostFx, "Post-FX", &grade, Self::fx_controls);
            let kind = if self.particle_kind == "none" {
                String::new()
            } else {
                self.particle_kind.replace('_', " ")
            };
            self.section(
                ui,
                Section::Atmosphere,
                "Atmosphere",
                &kind,
                Self::atmosphere_controls,
            );
        }
        if self.show_toolbox {
            self.section(ui, Section::Sound, "Dialogue", "", |app, ui| {
                if ui
                    .button("Lip-sync from WAV...")
                    .on_hover_text("Writes mouth shapes onto the Dialogue column of the X-sheet")
                    .clicked()
                {
                    app.cmd_lip_sync();
                }
            });
        }
        // Last, because it is as long as the project has colours: above the
        // others it would push their headers out of sight.
        if self.show_palette {
            let count = self.swatches.len().to_string();
            self.section(ui, Section::Palette, "Palette", &count, Self::palette_rows);
        }
    }

    /// Tool buttons in two even rows, brush size, and the two active colours.
    fn tools(&mut self, ui: &mut egui::Ui) {
        let gap = 8.0;
        let w = ((ui.available_width() - 2.0 * gap) / 3.0).max(60.0);
        for row in TOOLS.chunks(3) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for tool in row {
                    let button =
                        egui::Button::selectable(self.selected_tool == *tool, *tool).frame(true);
                    if ui.add_sized([w, 32.0], button).clicked() {
                        self.selected_tool = (*tool).into();
                        self.status_text = format!("Selected Tool: {tool}");
                    }
                }
            });
        }
        ui.add_space(6.0);
        slider_row(
            ui,
            "Brush size",
            egui::Slider::new(&mut self.brush_radius, 0..=12),
        );
        ui.horizontal(|ui| {
            for (name, style) in [("Ink", self.ink_style), ("Paint", self.paint_style)] {
                let swatch = self.swatches.iter().find(|s| s.index == style);
                let (rect, chip) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::hover());
                let outline = ui.visuals().text_color();
                ui.painter().rect(
                    rect,
                    5.0,
                    swatch.map_or(Color32::TRANSPARENT, |s| s.color),
                    Stroke::new(1.0, outline),
                    egui::StrokeKind::Inside,
                );
                chip.on_hover_text(swatch.map_or_else(
                    || format!("{name} #{style}"),
                    |s| format!("{name} #{style}: {}", s.name),
                ));
                ui.label(format!("{name} #{style}"));
                ui.add_space(12.0);
            }
        });
    }

    fn palette_rows(&mut self, ui: &mut egui::Ui) {
        if self.isolated_swatch.is_some() && ui.button("Clear Isolate").clicked() {
            self.isolated_swatch = None;
            self.status_text = "Cleared swatch isolation mode".into();
        }
        let mut recolor: Option<(u16, [u8; 3])> = None;
        let mut isolate: Option<Option<u16>> = None;
        for s in &mut self.swatches {
            let isolated = self.isolated_swatch == Some(s.index);
            let row = egui::Rect::from_min_size(
                ui.cursor().min,
                Vec2::new(ui.available_width(), ui.spacing().interact_size.y),
            );
            let hovered = ui.rect_contains_pointer(row);
            ui.horizontal(|ui| {
                let mut rgb = [s.color.r(), s.color.g(), s.color.b()];
                if ui.color_edit_button_srgb(&mut rgb).changed() {
                    s.color = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                    recolor = Some((s.index, rgb));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Only the row under the pointer shows its button.
                    if hovered || isolated {
                        let text = if isolated { "Un-Isolate" } else { "Isolate" };
                        if ui
                            .small_button(text)
                            .on_hover_text("Show only this colour, to find pinholes and strays")
                            .clicked()
                        {
                            isolate = Some((!isolated).then_some(s.index));
                        }
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        let name = RichText::new(format!("{}  {}", s.index, s.name));
                        ui.add(egui::Label::new(name).truncate());
                    });
                });
            });
        }
        if let Some((index, rgb)) = recolor {
            self.set_swatch_color(index, rgb);
        }
        if let Some(next) = isolate {
            self.isolated_swatch = next;
            self.status_text = match next {
                Some(index) => format!("Isolated Swatch #{index}"),
                None => "Cleared isolate mode".into(),
            };
        }
    }

    fn camera_controls(&mut self, ui: &mut egui::Ui) {
        let mut moved = false;
        for (name, value, range) in [
            ("Pan X", &mut self.camera_pan_x, -500.0..=500.0),
            ("Pan Y", &mut self.camera_pan_y, -500.0..=500.0),
            ("Dolly", &mut self.camera_dolly_z, -1000.0..=1000.0),
            ("Focal", &mut self.camera_focal_distance, 200.0..=3000.0),
            ("Bokeh", &mut self.camera_aperture, 0.0..=32.0),
        ] {
            moved |= slider_row(ui, name, egui::Slider::new(value, range));
        }
        if moved {
            self.push_camera();
        }
        if ui.button("Keyframe Camera").clicked() {
            let _ = self.engine(Command::SetCameraKeyframe {
                frame: self.current_frame,
                pos_x: self.camera_pan_x,
                pos_y: self.camera_pan_y,
                pos_z: self.camera_dolly_z,
                focal_distance: self.camera_focal_distance,
                aperture: self.camera_aperture,
                easing: "ease_in_out".into(),
            });
        }
    }

    fn fx_controls(&mut self, ui: &mut egui::Ui) {
        let mut changed = combo_row(
            ui,
            "Grade",
            "fx_grade_combo",
            &mut self.fx_grade,
            &[
                "none",
                "golden_hour",
                "twilight",
                "pastoral",
                "cyberpunk_neon",
            ],
        );
        for (name, value, max) in [
            ("Bloom", &mut self.fx_bloom, 1.5),
            ("Sun shafts", &mut self.fx_sun_shafts, 1.0),
            ("Rim light", &mut self.fx_rim_light, 1.0),
            ("Grain", &mut self.fx_grain, 0.15),
        ] {
            changed |= slider_row(ui, name, egui::Slider::new(value, 0.0..=max));
        }
        if changed {
            self.push_post_fx();
        }
        ui.checkbox(&mut self.normal_map_enabled, "Normal-map lighting");
    }

    fn atmosphere_controls(&mut self, ui: &mut egui::Ui) {
        let mut changed = combo_row(
            ui,
            "Particles",
            "particle_kind_combo",
            &mut self.particle_kind,
            &["none", "rain", "snow", "cherry_blossoms", "dust_motes"],
        );
        changed |= slider_row(
            ui,
            "Density",
            egui::Slider::new(&mut self.particle_density, 0..=300),
        );
        if changed {
            self.paint_rev = self.paint_rev.wrapping_add(1);
            let _ = self.engine(Command::ConfigureParticles {
                kind: self.particle_kind.clone(),
                density: self.particle_density,
                wind_x: 0.18,
                fall_speed: 0.55,
                size: 1.0,
                opacity: 0.75,
            });
        }
        if ui.button("Add Plate Layer...").clicked() {
            self.pick_plate_layer();
        }
    }

    fn pick_plate_layer(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("PNG Image", &["png"])
            .pick_file()
        else {
            return;
        };
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Layer".into());
        let _ = self.engine(Command::AddLayer {
            name,
            plate_path: Some(path.to_string_lossy().to_string()),
            column: None,
            z_depth: 1200.0,
            opacity: 1.0,
            blend: "normal".into(),
        });
    }
}
