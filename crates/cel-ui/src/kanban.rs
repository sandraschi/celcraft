//! Production Shot Kanban board for CelCraft (persisted to `demo-output/kanban.json`).
#![forbid(unsafe_code)]

use crate::skins::AppSkin;
use eframe::egui::{self, Color32, RichText, ScrollArea, Ui};
use serde::{Deserialize, Serialize};

const KANBAN_PATH: &str = "demo-output/kanban.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KanbanCol {
    Backlog,
    LayoutRough,
    InkAndPaint,
    CompositingFx,
    Done,
}

impl KanbanCol {
    pub const ALL: [KanbanCol; 5] = [
        KanbanCol::Backlog,
        KanbanCol::LayoutRough,
        KanbanCol::InkAndPaint,
        KanbanCol::CompositingFx,
        KanbanCol::Done,
    ];

    pub fn title(self) -> &'static str {
        match self {
            KanbanCol::Backlog => "Backlog",
            KanbanCol::LayoutRough => "Layout / Rough",
            KanbanCol::InkAndPaint => "Ink & Paint",
            KanbanCol::CompositingFx => "Compositing / FX",
            KanbanCol::Done => "Done",
        }
    }

    pub fn prev(self) -> Option<Self> {
        match self {
            KanbanCol::Backlog => None,
            KanbanCol::LayoutRough => Some(KanbanCol::Backlog),
            KanbanCol::InkAndPaint => Some(KanbanCol::LayoutRough),
            KanbanCol::CompositingFx => Some(KanbanCol::InkAndPaint),
            KanbanCol::Done => Some(KanbanCol::CompositingFx),
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            KanbanCol::Backlog => Some(KanbanCol::LayoutRough),
            KanbanCol::LayoutRough => Some(KanbanCol::InkAndPaint),
            KanbanCol::InkAndPaint => Some(KanbanCol::CompositingFx),
            KanbanCol::CompositingFx => Some(KanbanCol::Done),
            KanbanCol::Done => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KanbanCard {
    pub id: u32,
    pub title: String,
    pub shot: String,
    pub priority: String,
    pub notes: String,
    pub column: KanbanCol,
}

pub struct KanbanState {
    pub cards: Vec<KanbanCard>,
    pub next_id: u32,
    pub new_title: String,
    pub new_shot: String,
    pub new_priority: String,
    pub new_notes: String,
    pub filter: String,
}

impl Default for KanbanState {
    fn default() -> Self {
        if let Ok(text) = std::fs::read_to_string(KANBAN_PATH) {
            if let Ok(cards) = serde_json::from_str::<Vec<KanbanCard>>(&text) {
                let next_id = cards
                    .iter()
                    .map(|c| c.id)
                    .max()
                    .unwrap_or(0)
                    .saturating_add(1);
                return Self {
                    cards,
                    next_id,
                    new_title: String::new(),
                    new_shot: "Shot 01".into(),
                    new_priority: "High".into(),
                    new_notes: String::new(),
                    filter: String::new(),
                };
            }
        }
        Self::seeded()
    }
}

impl KanbanState {
    pub fn seeded() -> Self {
        Self {
            cards: vec![
                KanbanCard {
                    id: 1,
                    title: "Hero rooftop silhouette keyframe".into(),
                    shot: "Shot 01".into(),
                    priority: "High".into(),
                    notes: "Tapered Bezier hair lines + wind sway".into(),
                    column: KanbanCol::InkAndPaint,
                },
                KanbanCard {
                    id: 2,
                    title: "Golden hour sun shafts & sakura pass".into(),
                    shot: "Shot 01".into(),
                    priority: "High".into(),
                    notes: "Bloom 0.65, Sun Shafts 0.7, CherryBlossoms".into(),
                    column: KanbanCol::CompositingFx,
                },
                KanbanCard {
                    id: 3,
                    title: "Train crossing multiplane parallax".into(),
                    shot: "Shot 02".into(),
                    priority: "Medium".into(),
                    notes: "Sky Z=2000, Train Z=900, Rail Z=300".into(),
                    column: KanbanCol::LayoutRough,
                },
                KanbanCard {
                    id: 4,
                    title: "Dialogue WAV lip-sync A/I/U/E/O pass".into(),
                    shot: "Shot 02".into(),
                    priority: "Medium".into(),
                    notes: "Run LPC lip-sync and verify timing on X-sheet".into(),
                    column: KanbanCol::Backlog,
                },
                KanbanCard {
                    id: 5,
                    title: "Opening meadow palette & ProRes test".into(),
                    shot: "Shot 01".into(),
                    priority: "Low".into(),
                    notes: "Exported 1080p ProRes 4444 master".into(),
                    column: KanbanCol::Done,
                },
            ],
            next_id: 6,
            new_title: String::new(),
            new_shot: "Shot 01".into(),
            new_priority: "High".into(),
            new_notes: String::new(),
            filter: String::new(),
        }
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all("demo-output");
        if let Ok(json) = serde_json::to_string_pretty(&self.cards) {
            let _ = std::fs::write(KANBAN_PATH, json);
        }
    }

    pub fn add_card(&mut self, title: String, shot: String, priority: String, notes: String) {
        if title.trim().is_empty() {
            return;
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.cards.push(KanbanCard {
            id,
            title: title.trim().to_string(),
            shot: if shot.trim().is_empty() {
                "Shot 01".into()
            } else {
                shot.trim().to_string()
            },
            priority,
            notes: notes.trim().to_string(),
            column: KanbanCol::Backlog,
        });
        self.save();
    }

    pub fn ui(&mut self, ui: &mut Ui, skin: AppSkin) {
        ui.horizontal(|ui| {
            ui.heading(RichText::new("Production Shot Kanban").color(skin.accent()));
            ui.separator();
            ui.label("Filter:");
            ui.add(egui::TextEdit::singleline(&mut self.filter).desired_width(160.0));
            ui.label(RichText::new(format!("{} cards", self.cards.len())).color(skin.muted_text()));
        });
        ui.add_space(6.0);

        // Quick-add bar
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("New Task:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_title)
                        .hint_text("e.g. Clean up hair inbetweens")
                        .desired_width(220.0),
                );
                ui.label("Shot:");
                ui.add(egui::TextEdit::singleline(&mut self.new_shot).desired_width(80.0));
                egui::ComboBox::from_id_salt("kanban_priority")
                    .selected_text(&self.new_priority)
                    .show_ui(ui, |ui| {
                        for p in &["High", "Medium", "Low"] {
                            ui.selectable_value(&mut self.new_priority, (*p).into(), *p);
                        }
                    });
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_notes)
                        .hint_text("Notes...")
                        .desired_width(180.0),
                );
                if ui.button("+ Add Card").clicked() {
                    let t = std::mem::take(&mut self.new_title);
                    let s = self.new_shot.clone();
                    let p = self.new_priority.clone();
                    let n = std::mem::take(&mut self.new_notes);
                    self.add_card(t, s, p, n);
                }
            });
        });

        ui.add_space(8.0);
        let filter_lc = self.filter.trim().to_ascii_lowercase();
        let mut move_req: Option<(u32, KanbanCol)> = None;
        let mut delete_req: Option<u32> = None;

        ui.columns(5, |cols| {
            for (i, col_kind) in KanbanCol::ALL.iter().enumerate() {
                let col_ui = &mut cols[i];
                let count = self.cards.iter().filter(|c| c.column == *col_kind).count();
                col_ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(col_kind.title())
                                .strong()
                                .color(skin.accent()),
                        );
                        ui.label(RichText::new(format!("({count})")).color(skin.muted_text()));
                    });
                    ui.separator();
                    ScrollArea::vertical()
                        .id_salt(format!("kanban_col_{i}"))
                        .max_height(460.0)
                        .show(ui, |ui| {
                            for card in self.cards.iter().filter(|c| c.column == *col_kind) {
                                if !filter_lc.is_empty()
                                    && !card.title.to_ascii_lowercase().contains(&filter_lc)
                                    && !card.shot.to_ascii_lowercase().contains(&filter_lc)
                                {
                                    continue;
                                }
                                ui.group(|ui| {
                                    ui.label(RichText::new(&card.title).strong());
                                    let pri_color = match card.priority.as_str() {
                                        "High" => Color32::from_rgb(215, 70, 70),
                                        "Medium" => Color32::from_rgb(210, 145, 35),
                                        _ => Color32::from_rgb(65, 155, 95),
                                    };
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!("[{}]", card.shot))
                                                .small()
                                                .color(skin.muted_text()),
                                        );
                                        ui.label(
                                            RichText::new(&card.priority).small().color(pri_color),
                                        );
                                    });
                                    if !card.notes.is_empty() {
                                        ui.label(
                                            RichText::new(&card.notes)
                                                .small()
                                                .color(skin.muted_text()),
                                        );
                                    }
                                    ui.horizontal(|ui| {
                                        if let Some(prev) = card.column.prev() {
                                            if ui.small_button("<-").clicked() {
                                                move_req = Some((card.id, prev));
                                            }
                                        }
                                        if let Some(next) = card.column.next() {
                                            if ui.small_button("->").clicked() {
                                                move_req = Some((card.id, next));
                                            }
                                        }
                                        if ui.small_button("Del").clicked() {
                                            delete_req = Some(card.id);
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                            }
                        });
                });
            }
        });

        let mut dirty = false;
        if let Some((id, target)) = move_req {
            if let Some(card) = self.cards.iter_mut().find(|c| c.id == id) {
                card.column = target;
                dirty = true;
            }
        }
        if let Some(id) = delete_req {
            self.cards.retain(|c| c.id != id);
            dirty = true;
        }
        if dirty {
            self.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kanban_add_move_and_delete_card() {
        let mut kb = KanbanState::seeded();
        let before = kb.cards.len();
        kb.add_card(
            "Test Shot".into(),
            "Shot 03".into(),
            "High".into(),
            "Notes".into(),
        );
        assert_eq!(kb.cards.len(), before + 1);
        let id = kb.cards.last().map(|c| c.id).unwrap_or(0);
        if let Some(c) = kb.cards.iter_mut().find(|c| c.id == id) {
            c.column = c.column.next().unwrap_or(KanbanCol::Done);
            assert_eq!(c.column, KanbanCol::LayoutRough);
        }
        kb.cards.retain(|c| c.id != id);
        assert_eq!(kb.cards.len(), before);
    }
}
