//! Under the stage: the transport row, the shots row (folded unless there is
//! more than one shot) and the X-sheet.

use super::CelApp;
use crate::sections::Section;
use cel_core::Command;
use eframe::egui::{self, Color32, Pos2, RichText, Stroke, Vec2};

const XSHEET_KEYS: &str = "Up/Down  frame\nK  keyframe\nH  hold\n+  extend\n-  reduce\nDel  clear";
const CELL: Vec2 = Vec2::new(68.0, 26.0);

impl CelApp {
    pub(super) fn render_transport(&mut self, ui: &mut egui::Ui) {
        self.advance_playback(ui);
        self.waveform_strip(ui);
        ui.horizontal(|ui| {
            let play = if self.playing { "Pause" } else { "Play" };
            if ui
                .add_sized([64.0, 28.0], egui::Button::new(play))
                .clicked()
            {
                self.playing = !self.playing;
                self.play_accum = 0.0;
                if self.playing {
                    self.seek_audio(false);
                } else {
                    let _ = self.engine(Command::StopAudio);
                }
            }
            ui.add_space(4.0);
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if ui.button("|<").on_hover_text("First frame").clicked() {
                    self.current_frame = 1;
                }
                if ui.button("<").on_hover_text("Previous frame").clicked() {
                    self.current_frame = self.current_frame.saturating_sub(1).max(1);
                }
                if ui.button(">").on_hover_text("Next frame").clicked() {
                    self.current_frame = (self.current_frame + 1).min(self.total_frames);
                }
                if ui.button(">|").on_hover_text("Last frame").clicked() {
                    self.current_frame = self.total_frames;
                }
            });
            ui.add_space(4.0);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.toggle_value(&mut self.show_xsheet, "X-Sheet");
                let mut shots = self.settings.layout.is_open(Section::Shots);
                if ui.toggle_value(&mut shots, "Shots").clicked() {
                    self.settings.layout.toggle(Section::Shots);
                    self.settings.save();
                }
                ui.add_space(8.0);
                let secs = self.current_frame.saturating_sub(1) as f32 / self.fps.max(1.0);
                ui.label(format!("{secs:.2} s at {:.0} fps", self.fps));
                ui.add_space(4.0);
                // The scrubber takes whatever is left of the row.
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.spacing_mut().slider_width = (ui.available_width() - 66.0).max(60.0);
                    let mut frame = self.current_frame;
                    let slider = ui
                        .add(egui::Slider::new(&mut frame, 1..=self.total_frames))
                        .on_hover_text("Frame");
                    if slider.dragged() {
                        self.current_frame = frame;
                        self.seek_audio(true);
                    } else if slider.changed() {
                        self.current_frame = frame;
                    }
                });
            });
        });

        if !self.shots_loaded {
            self.reload_shots();
        }
        if self.settings.layout.is_open(Section::Shots) || self.shot_names.len() > 1 {
            self.shots_row(ui);
        }
    }

    fn advance_playback(&mut self, ui: &egui::Ui) {
        if !self.playing {
            return;
        }
        self.play_accum += ui.ctx().input(|i| i.stable_dt).min(0.25);
        let step = 1.0 / self.fps.max(1.0);
        while self.play_accum >= step {
            self.play_accum -= step;
            self.current_frame = if self.current_frame >= self.total_frames {
                1
            } else {
                self.current_frame + 1
            };
        }
        ui.ctx().request_repaint();
    }

    /// Dialogue waveform, only when a WAV is loaded.
    fn waveform_strip(&self, ui: &mut egui::Ui) {
        if self.waveform.is_empty() {
            return;
        }
        let (resp, painter) =
            ui.allocate_painter(Vec2::new(ui.available_width(), 36.0), egui::Sense::hover());
        let r = resp.rect;
        painter.rect_filled(r, 4.0, Color32::from_rgb(24, 26, 32));
        let n = self.waveform.len().max(1);
        let mid = r.center().y;
        for (i, peak) in self.waveform.iter().enumerate() {
            let x = r.left() + r.width() * (i as f32 + 0.5) / n as f32;
            let half = peak.clamp(0.0, 1.0) * (36.0 * 0.45);
            painter.line_segment(
                [Pos2::new(x, mid - half), Pos2::new(x, mid + half)],
                Stroke::new(1.0, Color32::from_rgb(0, 215, 235)),
            );
        }
    }

    fn shots_row(&mut self, ui: &mut egui::Ui) {
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            let names = self.shot_names.clone();
            for (index, name) in names.iter().enumerate() {
                if ui
                    .selectable_label(index == self.active_shot, name)
                    .clicked()
                {
                    let _ = self.engine(Command::SelectShot {
                        index: index as u32,
                    });
                    self.active_shot = index;
                    self.shot_rename = name.clone();
                    self.preview_loaded_frame = 0;
                }
            }
            if ui.button("Add Shot").clicked() {
                let start = self.total_frames.saturating_add(1);
                let _ = self.engine(Command::AddShot {
                    name: String::new(),
                    start_frame: start,
                    end_frame: start.saturating_add(23),
                });
                self.shots_loaded = false;
            }
            ui.add_space(12.0);
            let label = ui.label("Name");
            ui.add(egui::TextEdit::singleline(&mut self.shot_rename).desired_width(120.0))
                .labelled_by(label.id);
            if ui.button("Rename").clicked() {
                let _ = self.engine(Command::RenameShot {
                    index: self.active_shot as u32,
                    name: self.shot_rename.clone(),
                });
                self.shots_loaded = false;
            }
        });
    }

    pub(super) fn render_xsheet(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("X-Sheet");
            ui.label(RichText::new("Shortcuts").underline())
                .on_hover_text(XSHEET_KEYS);
        });
        ui.add_space(2.0);
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new("spreadsheet_xsheet")
                    .striped(true)
                    .spacing([14.0, 4.0])
                    .show(ui, |ui| self.xsheet_grid(ui));
            });
    }

    fn xsheet_grid(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Frame").strong());
        ui.label(RichText::new("Timecode").strong());
        for (index, name) in self.columns.iter().enumerate() {
            let active = index == self.selected_column;
            let button = egui::Button::selectable(active, RichText::new(name).strong());
            if ui.add(button.min_size(CELL)).clicked() {
                self.selected_column = index;
            }
        }
        ui.end_row();

        let per_second = (self.fps.round() as u32).max(1);
        for f in 1..=self.total_frames {
            let here = f == self.current_frame;
            if ui.selectable_label(here, format!("{f:03}")).clicked() {
                self.current_frame = f;
                self.status_text = format!("Active Frame: {f}");
            }
            ui.label(format!(
                "00:{:02}:{:02}",
                (f - 1) / per_second,
                (f - 1) % per_second
            ));
            for column in 0..self.columns.len() {
                self.xsheet_cell(ui, f, column);
            }
            ui.end_row();
        }
    }

    /// A key shows its drawing, a hold shows a bar, an empty cell nothing.
    fn xsheet_cell(&mut self, ui: &mut egui::Ui, frame: u32, column: usize) {
        let cell = self.exposures.get(&(frame, column)).copied();
        let name = self
            .columns
            .get(column)
            .cloned()
            .unwrap_or_else(|| "Col_A".to_string());
        let (text, hint) = match cell {
            Some((drawing, false)) => (
                drawing.to_string(),
                format!("{name}: drawing {drawing}. Click to clear."),
            ),
            Some((drawing, true)) => (
                "|".to_string(),
                format!("{name}: holds drawing {drawing}. Click to clear."),
            ),
            None => (String::new(), format!("{name}: empty. Click to add a key.")),
        };
        let key = matches!(cell, Some((_, false)));
        let mut label = RichText::new(text);
        if key {
            label = label.strong();
        }
        // Only keys are drawn as buttons, so the timing reads at a glance.
        let button = egui::Button::new(label)
            .min_size(CELL)
            .frame_when_inactive(key);
        if !ui.add(button).on_hover_text(hint).clicked() {
            return;
        }
        self.current_frame = frame;
        self.selected_column = column;
        self.select_all_scope = false;
        if cell.is_some() {
            self.exposures.remove(&(frame, column));
            let _ = self.engine(Command::XSheetClearCell {
                column: name,
                frame,
            });
        } else {
            self.exposures.insert((frame, column), (frame, false));
            let _ = self.engine(Command::XSheetSetCell {
                column: name,
                frame,
                level_frame: frame,
                is_hold: false,
            });
        }
    }
}
