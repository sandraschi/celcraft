//! Studio Asset Depot with full Create / Read / Update / Delete (CRUD) persisted to `depot.json` in the per-user data folder (see `paths`).
#![forbid(unsafe_code)]

use crate::skins::{decorated_card, SkinPalette};
use eframe::egui::{self, RichText, ScrollArea, Ui};
use serde::{Deserialize, Serialize};

const DEPOT_FILE: &str = "depot.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepotAsset {
    pub id: u32,
    pub name: String,
    pub category: String,
    pub path: String,
    pub tags: String,
    pub notes: String,
}

/// Action requested from the Depot UI so `CelApp` can load an asset straight into the Stage.
#[derive(Clone, Debug)]
pub enum DepotAction {
    None,
    LoadPlate(String),
    ImportTlv(String),
    ImportPaletteGpl(String),
}

pub struct DepotState {
    pub assets: Vec<DepotAsset>,
    pub next_id: u32,
    pub search: String,
    pub category_filter: String,
    pub editing_id: Option<u32>,
    // Form fields (Create / Update)
    pub form_name: String,
    pub form_category: String,
    pub form_path: String,
    pub form_tags: String,
    pub form_notes: String,
}

impl Default for DepotState {
    fn default() -> Self {
        if let Some(text) = crate::paths::read_state(DEPOT_FILE) {
            if let Ok(mut assets) = serde_json::from_str::<Vec<DepotAsset>>(&text) {
                // Depots saved before the bundled plates point at files that never existed.
                for asset in &mut assets {
                    let fixed = match asset.path.as_str() {
                        "assets/reference/ghibli_meadow.png" => "demo:pastoral-meadow", // legacy-alias
                        "demo:ghibli-meadow" => "demo:pastoral-meadow", // legacy-alias
                        "assets/reference/neo_tokyo_alley.png" => "demo:neotokyo-alley",
                        "assets/reference/ova_cockpit.png" => "demo:ova-cockpit",
                        _ => continue,
                    };
                    asset.path = fixed.into();
                }
                let next_id = assets
                    .iter()
                    .map(|a| a.id)
                    .max()
                    .unwrap_or(0)
                    .saturating_add(1);
                return Self {
                    assets,
                    next_id,
                    search: String::new(),
                    category_filter: "All".into(),
                    editing_id: None,
                    form_name: String::new(),
                    form_category: "Background Plate".into(),
                    form_path: String::new(),
                    form_tags: String::new(),
                    form_notes: String::new(),
                };
            }
        }
        Self::seeded()
    }
}

impl DepotState {
    pub const CATEGORIES: [&'static str; 6] = [
        "All",
        "Background Plate",
        "Character Cel (.tlv)",
        "Palette (.gpl)",
        "Dialogue Audio (.wav)",
        "FX / Prop",
    ];

    pub fn seeded() -> Self {
        Self {
            assets: vec![
                DepotAsset {
                    id: 1,
                    name: "Pastoral Meadow Reference Plate".into(),
                    category: "Background Plate".into(),
                    path: "demo:pastoral-meadow".into(),
                    tags: "pastoral, sky, clouds".into(),
                    notes: "Warm sunlit meadow background plate".into(),
                },
                DepotAsset {
                    id: 2,
                    name: "Neo-Tokyo Rainy Alley".into(),
                    category: "Background Plate".into(),
                    path: "demo:neotokyo-alley".into(),
                    tags: "cyberpunk, night, neon".into(),
                    notes: "High-contrast neon city alley plate".into(),
                },
                DepotAsset {
                    id: 3,
                    name: "OVA Mecha Cockpit".into(),
                    category: "Background Plate".into(),
                    path: "demo:ova-cockpit".into(),
                    tags: "mecha, 80s, sci-fi".into(),
                    notes: "Retro 1980s OVA mecha cockpit plate".into(),
                },
                DepotAsset {
                    id: 4,
                    name: "Sample Toonz Level".into(),
                    category: "Character Cel (.tlv)".into(),
                    path: "assets/fixtures/sample.tlv".into(),
                    tags: "fixture, cel, lineart".into(),
                    notes: "Deterministic dual-channel cel fixture".into(),
                },
            ],
            next_id: 5,
            search: String::new(),
            category_filter: "All".into(),
            editing_id: None,
            form_name: String::new(),
            form_category: "Background Plate".into(),
            form_path: String::new(),
            form_tags: String::new(),
            form_notes: String::new(),
        }
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.assets) {
            let _ = crate::paths::write_state(DEPOT_FILE, &json);
        }
    }

    pub fn create_or_update(&mut self) {
        if self.form_name.trim().is_empty() {
            return;
        }
        if let Some(eid) = self.editing_id {
            if let Some(asset) = self.assets.iter_mut().find(|a| a.id == eid) {
                asset.name = self.form_name.trim().to_string();
                asset.category = self.form_category.clone();
                asset.path = self.form_path.trim().to_string();
                asset.tags = self.form_tags.trim().to_string();
                asset.notes = self.form_notes.trim().to_string();
            }
            self.editing_id = None;
        } else {
            let id = self.next_id;
            self.next_id = self.next_id.saturating_add(1);
            self.assets.push(DepotAsset {
                id,
                name: self.form_name.trim().to_string(),
                category: self.form_category.clone(),
                path: self.form_path.trim().to_string(),
                tags: self.form_tags.trim().to_string(),
                notes: self.form_notes.trim().to_string(),
            });
        }
        self.form_name.clear();
        self.form_path.clear();
        self.form_tags.clear();
        self.form_notes.clear();
        self.save();
    }

    pub fn delete(&mut self, id: u32) {
        self.assets.retain(|a| a.id != id);
        if self.editing_id == Some(id) {
            self.editing_id = None;
        }
        self.save();
    }

    pub fn ui(&mut self, ui: &mut Ui, pal: SkinPalette) -> DepotAction {
        let mut action = DepotAction::None;

        ui.horizontal(|ui| {
            ui.heading(RichText::new("Studio Asset Depot (CRUD)").color(pal.accent));
            ui.separator();
            ui.label("Search:");
            ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(180.0));
            egui::ComboBox::from_id_salt("depot_cat_filter")
                .selected_text(&self.category_filter)
                .show_ui(ui, |ui| {
                    for cat in Self::CATEGORIES {
                        ui.selectable_value(&mut self.category_filter, cat.into(), cat);
                    }
                });
            ui.label(RichText::new(format!("{} assets", self.assets.len())).color(pal.text_muted));
        });
        ui.add_space(6.0);

        // Create / Edit form
        decorated_card(ui, pal, false, |ui| {
            let mode_title = if self.editing_id.is_some() {
                "Edit Asset"
            } else {
                "Add New Asset to Depot"
            };
            ui.label(RichText::new(mode_title).strong().color(pal.accent));
            ui.horizontal_wrapped(|ui| {
                ui.label("Name:");
                ui.add(egui::TextEdit::singleline(&mut self.form_name).desired_width(160.0));
                ui.label("Category:");
                egui::ComboBox::from_id_salt("depot_form_cat")
                    .selected_text(&self.form_category)
                    .show_ui(ui, |ui| {
                        for cat in &Self::CATEGORIES[1..] {
                            ui.selectable_value(&mut self.form_category, (*cat).into(), *cat);
                        }
                    });
                ui.label("File:");
                ui.add(egui::TextEdit::singleline(&mut self.form_path).desired_width(210.0));
                if ui.button("Browse...").clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_file() {
                        self.form_path = p.to_string_lossy().to_string();
                        if self.form_name.trim().is_empty() {
                            if let Some(stem) = p.file_stem() {
                                self.form_name = stem.to_string_lossy().to_string();
                            }
                        }
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Tags:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.form_tags)
                        .hint_text("comma, separated")
                        .desired_width(170.0),
                );
                ui.label("Notes:");
                ui.add(egui::TextEdit::singleline(&mut self.form_notes).desired_width(240.0));
                let submit_label = if self.editing_id.is_some() {
                    "Save Changes"
                } else {
                    "+ Create Asset"
                };
                if ui.button(submit_label).clicked() {
                    self.create_or_update();
                }
                if self.editing_id.is_some() && ui.button("Cancel").clicked() {
                    self.editing_id = None;
                    self.form_name.clear();
                    self.form_path.clear();
                    self.form_tags.clear();
                    self.form_notes.clear();
                }
            });
        });

        ui.add_space(8.0);
        let q = self.search.trim().to_ascii_lowercase();
        let mut edit_pick: Option<DepotAsset> = None;
        let mut delete_pick: Option<u32> = None;

        ScrollArea::vertical()
            .id_salt("depot_list_scroll")
            .max_height(430.0)
            .show(ui, |ui| {
                for asset in &self.assets {
                    if self.category_filter != "All" && asset.category != self.category_filter {
                        continue;
                    }
                    if !q.is_empty()
                        && !asset.name.to_ascii_lowercase().contains(&q)
                        && !asset.tags.to_ascii_lowercase().contains(&q)
                        && !asset.path.to_ascii_lowercase().contains(&q)
                    {
                        continue;
                    }
                    decorated_card(ui, pal, false, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&asset.name).strong());
                            ui.label(
                                RichText::new(format!("[{}]", asset.category)).color(pal.accent),
                            );
                            if !asset.tags.is_empty() {
                                ui.label(
                                    RichText::new(format!("Tags: {}", asset.tags))
                                        .small()
                                        .color(pal.text_muted),
                                );
                            }
                        });
                        ui.label(RichText::new(&asset.path).small().color(pal.text_muted));
                        if !asset.notes.is_empty() {
                            ui.label(&asset.notes);
                        }
                        ui.horizontal(|ui| {
                            if !asset.path.is_empty()
                                && ui.small_button("Load into Stage").clicked()
                            {
                                if asset.category.contains("Plate") || asset.path.ends_with(".png")
                                {
                                    action = DepotAction::LoadPlate(asset.path.clone());
                                } else if asset.path.ends_with(".tlv") {
                                    action = DepotAction::ImportTlv(asset.path.clone());
                                } else if asset.path.ends_with(".gpl") {
                                    action = DepotAction::ImportPaletteGpl(asset.path.clone());
                                }
                            }
                            if ui.small_button("Edit").clicked() {
                                edit_pick = Some(asset.clone());
                            }
                            if ui.small_button("Delete").clicked() {
                                delete_pick = Some(asset.id);
                            }
                        });
                    });
                    ui.add_space(4.0);
                }
            });

        if let Some(a) = edit_pick {
            self.editing_id = Some(a.id);
            self.form_name = a.name;
            self.form_category = a.category;
            self.form_path = a.path;
            self.form_tags = a.tags;
            self.form_notes = a.notes;
        }
        if let Some(id) = delete_pick {
            self.delete(id);
        }

        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depot_crud_create_update_delete() {
        let mut depot = DepotState::seeded();
        let before = depot.assets.len();
        depot.form_name = "Sakura Sky".into();
        depot.form_category = "Background Plate".into();
        depot.form_path = "assets/sky.png".into();
        depot.create_or_update();
        assert_eq!(depot.assets.len(), before + 1);
        let id = depot.assets.last().map(|a| a.id).unwrap_or(0);
        depot.editing_id = Some(id);
        depot.form_name = "Sakura Sky v2".into();
        depot.create_or_update();
        assert_eq!(
            depot
                .assets
                .iter()
                .find(|a| a.id == id)
                .map(|a| a.name.as_str()),
            Some("Sakura Sky v2")
        );
        depot.delete(id);
        assert_eq!(depot.assets.len(), before);
    }

    #[test]
    fn every_seeded_asset_points_at_something_that_exists() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for asset in DepotState::seeded().assets {
            if let Some(name) = asset.path.strip_prefix("demo:") {
                assert!(
                    cel_core::demos::bundled_plate(name).is_some(),
                    "{} names a plate that is not bundled: {}",
                    asset.name,
                    asset.path
                );
            } else {
                assert!(
                    root.join(&asset.path).is_file(),
                    "{} points at a missing file: {}",
                    asset.name,
                    asset.path
                );
            }
        }
    }
}
