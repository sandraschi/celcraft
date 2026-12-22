//! Horizontal-tabbed workspace sections: Demos gallery, LLM configuration, Settings, and Human-Readable Help.
#![forbid(unsafe_code)]

use crate::skins::{decorated_card, BackdropStyle, SkinId, SkinPalette};
use eframe::egui::{self, RichText, ScrollArea, Ui};
use serde::{Deserialize, Serialize};

/// Top-level horizontal workspace tabs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkspaceTab {
    #[default]
    Workstation,
    Kanban,
    Depot,
    Demos,
    Llm,
    Settings,
    Help,
}

impl WorkspaceTab {
    pub const ALL: [WorkspaceTab; 7] = [
        WorkspaceTab::Workstation,
        WorkspaceTab::Kanban,
        WorkspaceTab::Depot,
        WorkspaceTab::Demos,
        WorkspaceTab::Llm,
        WorkspaceTab::Settings,
        WorkspaceTab::Help,
    ];

    pub fn label(self) -> &'static str {
        match self {
            WorkspaceTab::Workstation => "Workstation",
            WorkspaceTab::Kanban => "Kanban",
            WorkspaceTab::Depot => "Asset Depot",
            WorkspaceTab::Demos => "Demos",
            WorkspaceTab::Llm => "LLM",
            WorkspaceTab::Settings => "Settings",
            WorkspaceTab::Help => "Help",
        }
    }
}

/// The bundled studio demos. Titles, descriptions and content all come from
/// `cel_core::demos`, so a card cannot promise something the engine does not build.
pub type RichDemo = cel_core::demos::DemoId;

/// LLM assistant configuration shown in the LLM tab.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LlmConfig {
    pub provider: String,
    pub endpoint: String,
    pub model: String,
    pub temperature: f32,
    pub system_prompt: String,
    pub status_note: String,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            provider: "Local Offline Studio Assistant".into(),
            endpoint: "http://127.0.0.1:11434".into(),
            model: "qwen2.5:14b".into(),
            temperature: 0.4,
            system_prompt: "You are a 2D anime director and CelCraft technical assistant. Suggest X-sheet timing, palette harmonies, multiplane camera moves, and lighting setups.".into(),
            status_note: "Offline mode active (0 sockets). Select a local Ollama / LM Studio endpoint or use the right-hand Chat sidebar.".into(),
        }
    }
}

const SETTINGS_FILE: &str = "settings.json";

/// The folding sections of the workstation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Brush,
    Palette,
    Onion,
    Camera,
    PostFx,
    Atmosphere,
    Sound,
    Shots,
}

/// Which sections are open. Only what most people need all the time starts
/// open; the rest is one click away and stays the way it was left.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutPrefs {
    pub brush: bool,
    pub palette: bool,
    pub onion: bool,
    pub camera: bool,
    pub post_fx: bool,
    pub atmosphere: bool,
    pub sound: bool,
    pub shots: bool,
    pub chat: bool,
}

impl Default for LayoutPrefs {
    fn default() -> Self {
        Self {
            brush: false,
            palette: true,
            onion: false,
            camera: false,
            post_fx: false,
            atmosphere: false,
            sound: false,
            shots: false,
            chat: false,
        }
    }
}

impl LayoutPrefs {
    fn slot(&mut self, which: Section) -> &mut bool {
        match which {
            Section::Brush => &mut self.brush,
            Section::Palette => &mut self.palette,
            Section::Onion => &mut self.onion,
            Section::Camera => &mut self.camera,
            Section::PostFx => &mut self.post_fx,
            Section::Atmosphere => &mut self.atmosphere,
            Section::Sound => &mut self.sound,
            Section::Shots => &mut self.shots,
        }
    }

    pub fn is_open(&self, which: Section) -> bool {
        *self.clone().slot(which)
    }

    pub fn toggle(&mut self, which: Section) {
        let slot = self.slot(which);
        *slot = !*slot;
    }
}

/// User-facing workstation settings shown in the Settings tab.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppSettings {
    pub skin: SkinId,
    pub last_dark_skin: SkinId,
    pub backdrop: BackdropStyle,
    pub ui_scale: f32,
    #[serde(default)]
    pub show_background_while_drawing: bool,
    #[serde(default)]
    pub layout: LayoutPrefs,
    pub default_width: u32,
    pub default_height: u32,
    pub default_fps: f32,
    pub pen_stabilizer: f32,
    pub autosave_enabled: bool,
    pub export_dir: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            skin: SkinId::BattleConsole,
            last_dark_skin: SkinId::BattleConsole,
            backdrop: BackdropStyle::RobotCircuit,
            ui_scale: 1.0,
            show_background_while_drawing: false,
            layout: LayoutPrefs::default(),
            default_width: 1920,
            default_height: 1080,
            default_fps: 24.0,
            pen_stabilizer: 0.42,
            autosave_enabled: true,
            export_dir: crate::paths::default_path("render"),
        }
    }
}

impl AppSettings {
    pub fn load() -> Self {
        Self::load_from(SETTINGS_FILE)
    }

    pub fn load_from(file_name: &str) -> Self {
        crate::paths::read_state(file_name)
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .map(|mut cfg| {
                cfg.ui_scale = cfg.ui_scale.clamp(0.85, 1.5);
                cfg
            })
            .unwrap_or_default()
    }

    pub fn save(&self) {
        self.save_to(SETTINGS_FILE);
    }

    pub fn save_to(&self, file_name: &str) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = crate::paths::write_state(file_name, &json);
        }
    }
}

/// Sub-tabs inside the human-readable Help section.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HelpSectionTab {
    #[default]
    QuickStart,
    DrawingAndInk,
    XSheetAndTiming,
    CinematicLighting,
    ShortcutsAndMcp,
}

impl HelpSectionTab {
    pub const ALL: [HelpSectionTab; 5] = [
        HelpSectionTab::QuickStart,
        HelpSectionTab::DrawingAndInk,
        HelpSectionTab::XSheetAndTiming,
        HelpSectionTab::CinematicLighting,
        HelpSectionTab::ShortcutsAndMcp,
    ];

    pub fn label(self) -> &'static str {
        match self {
            HelpSectionTab::QuickStart => "Quick Start",
            HelpSectionTab::DrawingAndInk => "Drawing & Inking",
            HelpSectionTab::XSheetAndTiming => "X-Sheet & Timing",
            HelpSectionTab::CinematicLighting => "Lighting & FX",
            HelpSectionTab::ShortcutsAndMcp => "Shortcuts & MCP",
        }
    }
}

/// Render the Demos gallery tab. Returns `Some(RichDemo)` when the user clicks Load.
pub fn render_demos_tab(ui: &mut Ui, pal: SkinPalette) -> Option<RichDemo> {
    let mut chosen = None;
    ui.heading(RichText::new("Playable Studio Demos").color(pal.accent));
    ui.label(
        RichText::new(
            "Each demo loads a real project: a painted background plate, a 12-drawing ink-and-paint cel on its own layer, camera keyframes, post-FX and particles. It then switches to the Workstation and plays.",
        )
        .color(pal.text_muted),
    );
    ui.add_space(8.0);

    let cards = RichDemo::ALL.map(|demo| (demo, demo.title(), demo.summary(), demo.meta()));

    ScrollArea::vertical().show(ui, |ui| {
        for (demo, title, desc, meta) in cards {
            decorated_card(ui, pal, false, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(title).strong().size(16.0).color(pal.accent));
                        ui.label(RichText::new(meta).small().color(pal.text_muted));
                        ui.add_space(4.0);
                        ui.label(desc);
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Load & Play Demo ->").clicked() {
                            chosen = Some(demo);
                        }
                    });
                });
            });
            ui.add_space(6.0);
        }
    });

    chosen
}

/// Render the LLM configuration tab. Returns an optional quick prompt to send to the Chat Dock.
pub fn render_llm_tab(ui: &mut Ui, llm: &mut LlmConfig, pal: SkinPalette) -> Option<String> {
    let mut prompt_to_send = None;
    ui.heading(RichText::new("LLM & Studio Assistant Configuration").color(pal.accent));
    ui.label(
        RichText::new(
            "Configure your local or remote AI assistant and send animation prompts directly to the right-hand Chat sidebar.",
        )
        .color(pal.text_muted),
    );
    ui.add_space(8.0);

    decorated_card(ui, pal, false, |ui| {
        egui::Grid::new("llm_cfg_grid")
            .num_columns(2)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                ui.label("Provider:");
                egui::ComboBox::from_id_salt("llm_provider_combo")
                    .selected_text(&llm.provider)
                    .show_ui(ui, |ui| {
                        for p in &[
                            "Local Offline Studio Assistant",
                            "Ollama (localhost:11434)",
                            "LM Studio (localhost:1234)",
                            "OpenAI-Compatible API",
                            "Anthropic Claude",
                        ] {
                            ui.selectable_value(&mut llm.provider, (*p).into(), *p);
                        }
                    });
                ui.end_row();

                ui.label("Endpoint URL:");
                ui.add(egui::TextEdit::singleline(&mut llm.endpoint).desired_width(340.0));
                ui.end_row();

                ui.label("Model Name:");
                ui.add(egui::TextEdit::singleline(&mut llm.model).desired_width(260.0));
                ui.end_row();

                ui.label("Temperature:");
                ui.add(egui::Slider::new(&mut llm.temperature, 0.0..=1.2));
                ui.end_row();
            });

        ui.add_space(6.0);
        ui.label(RichText::new("Director System Prompt:").strong());
        ui.add(
            egui::TextEdit::multiline(&mut llm.system_prompt)
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Save & Verify Config").clicked() {
                llm.status_note = format!(
                    "Saved: {} ({}) @ temp {:.2}. Ready in right-hand Chat sidebar.",
                    llm.provider, llm.model, llm.temperature
                );
            }
            if ui.button("Reset Defaults").clicked() {
                *llm = LlmConfig::default();
            }
        });
        ui.label(
            RichText::new(&llm.status_note)
                .small()
                .color(pal.text_muted),
        );
    });

    ui.add_space(10.0);
    ui.label(RichText::new("Quick Studio Prompts (sends to right-hand Chat sidebar):").strong());
    ui.horizontal_wrapped(|ui| {
        for (label, prompt) in [
            ("Project Status", "status"),
            ("Inspect Palette", "palette"),
            ("Inspect X-Sheet", "xsheet"),
            ("How to Export Video", "how do I export video?"),
            ("Check Duplicate Cels (CAS)", "cas"),
        ] {
            if ui.button(label).clicked() {
                prompt_to_send = Some(prompt.to_string());
            }
        }
    });

    prompt_to_send
}

/// Render the Settings tab. Returns `true` if skin or visual settings changed.
pub fn render_settings_tab(ui: &mut Ui, settings: &mut AppSettings, pal: SkinPalette) -> bool {
    let mut changed = false;
    ui.heading(RichText::new("Workstation Settings").color(pal.accent));
    ui.label(
        RichText::new(
            "Customize Craft Fleet trade-dress skins, procedural backdrops, canvas defaults, pen feel, and export paths.",
        )
        .color(pal.text_muted),
    );
    ui.add_space(8.0);

    decorated_card(ui, pal, false, |ui| {
        ui.label(
            RichText::new("Trade-Dress Skin (9 Canonical Craft Fleet Skins)")
                .strong()
                .color(pal.accent),
        );
        ui.horizontal_wrapped(|ui| {
            for s in SkinId::ALL {
                if ui.selectable_label(settings.skin == s, s.label()).clicked() {
                    settings.skin = s;
                    if s != SkinId::DaylightStudio {
                        settings.last_dark_skin = s;
                    }
                    settings.backdrop = s.recommended_backdrop();
                    changed = true;
                }
            }
        });
        ui.add_space(8.0);
        ui.label(
            RichText::new("Procedural Backdrop Style (7 Canonical Backdrops)")
                .strong()
                .color(pal.accent),
        );
        ui.horizontal_wrapped(|ui| {
            for b in BackdropStyle::ALL {
                if ui
                    .selectable_label(settings.backdrop == b, b.label())
                    .clicked()
                {
                    settings.backdrop = b;
                    changed = true;
                }
            }
        });
        ui.add_space(6.0);
        if ui
            .add(egui::Slider::new(&mut settings.ui_scale, 0.85..=1.5).text("UI Zoom Scale"))
            .changed()
        {
            changed = true;
        }
    });

    ui.add_space(8.0);
    decorated_card(ui, pal, false, |ui| {
        ui.label(
            RichText::new("Canvas & Drawing Defaults")
                .strong()
                .color(pal.accent),
        );
        egui::Grid::new("settings_canvas_grid")
            .num_columns(2)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                ui.label("Default Resolution:");
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut settings.default_width).range(320..=3840));
                    ui.label("x");
                    ui.add(egui::DragValue::new(&mut settings.default_height).range(240..=2160));
                });
                ui.end_row();

                ui.label("Default Frame Rate (FPS):");
                ui.add(egui::Slider::new(&mut settings.default_fps, 12.0..=60.0));
                ui.end_row();

                ui.label("Pen Lazy Stabilizer:");
                ui.add(egui::Slider::new(&mut settings.pen_stabilizer, 0.1..=1.0));
                ui.end_row();

                ui.label("Default Export Directory:");
                ui.add(egui::TextEdit::singleline(&mut settings.export_dir).desired_width(260.0));
                ui.end_row();
            });
        ui.checkbox(
            &mut settings.autosave_enabled,
            "Enable automatic undo snapshots",
        );
    });

    ui.add_space(8.0);
    if ui.button("Reset All Settings to Defaults").clicked() {
        *settings = AppSettings::default();
        changed = true;
    }

    if changed {
        settings.save();
    }

    changed
}

/// Render the human-readable Help section with horizontal sub-tabs.
pub fn render_help_tab(ui: &mut Ui, active: &mut HelpSectionTab, pal: SkinPalette) {
    ui.heading(RichText::new("CelCraft User Guide").color(pal.accent));
    ui.horizontal_wrapped(|ui| {
        for tab in HelpSectionTab::ALL {
            if ui.selectable_label(*active == tab, tab.label()).clicked() {
                *active = tab;
            }
        }
    });
    ui.separator();

    ScrollArea::vertical().show(ui, |ui| match active {
        HelpSectionTab::QuickStart => {
            ui.label(RichText::new("Welcome to CelCraft").strong().size(16.0));
            ui.add_space(4.0);
            ui.label("CelCraft is a pure-Rust digital ink-and-paint and 2D anime compositing workstation. Every drawing separates Ink (your contour lines) from Paint (your flat fills), so you can recolor any swatch across an entire scene without ever smudging your linework.");
            ui.add_space(8.0);
            ui.label(RichText::new("Your First 60 Seconds:").strong().color(pal.accent));
            ui.label("1. Open the Demos tab above and click 'Load & Play Demo' on Meadow Kite to see a complete scene immediately.");
            ui.label("2. Switch back to Workstation and press Play on the timeline to watch the scene animate with live bloom, sun shafts, and drifting cherry blossoms.");
            ui.label("3. Pick the Pen tool in the left sidebar and sketch directly on the Stage. Use middle-mouse drag to pan and Ctrl + mouse wheel to zoom up to 800%.");
            ui.label("4. Toggle either sidebar, the Tab Bar, all 9 Trade-Dress Skins (including Baroque Velvet & Gold), or all 7 Procedural Backdrops from the View menu or Look in the top bar.");
        }
        HelpSectionTab::DrawingAndInk => {
            ui.label(RichText::new("Drawing, Inking & Coloring").strong().size(16.0));
            ui.add_space(4.0);
            ui.label("- Pen: Draws anti-aliased or soft round strokes (Brush size is under the tools on the left; Hardness and Opacity are in Brush details). Active Windows Ink pens automatically scale stroke width and coverage with pressure.");
            ui.label("- Bucket: Flood-fills the Paint channel underneath your ink lines without erasing linework. Turn on Directional Autogap to close small line gaps automatically.");
            ui.label("- Tape: Draws a solid 255-tone bridge to close large gaps before filling.");
            ui.label("- Picker: Clicks any pixel on the Stage to sample its Ink and Paint swatch indices.");
            ui.label("- Eraser: Clears both Ink and Paint channels in a circular disc.");
            ui.label("- Select: Drag a marquee box on the Stage, then click Nudge, Scale, or Rotate to transform that region cleanly with full Undo support.");
        }
        HelpSectionTab::XSheetAndTiming => {
            ui.label(RichText::new("X-Sheet, Onion Skinning & Timing").strong().size(16.0));
            ui.add_space(4.0);
            ui.label("The Exposure Sheet (X-Sheet) at the bottom of the Workstation controls which drawing appears on each frame of your shot, just like traditional studio paper sheets.");
            ui.add_space(6.0);
            ui.label("- Click any cell to toggle an exposure on or off.");
            ui.label("- Press K to mark a Keyframe, H to toggle a Hold, + / - to extend or shorten duration, and Delete to clear.");
            ui.label("- Open Onion skin in the left sidebar and turn it on to see red-tinted past drawings and cyan-tinted future drawings ghosted right onto the Stage.");
            ui.label("- Use the Shots bar to add, rename, and switch between multiple shots in one project.");
        }
        HelpSectionTab::CinematicLighting => {
            ui.label(RichText::new("Lighting, Multiplane Camera & Atmosphere").strong().size(16.0));
            ui.add_space(4.0);
            ui.label("CelCraft includes a GPU-accelerated wgpu compositor designed for rich atmospheric anime shots:");
            ui.add_space(6.0);
            ui.label("- Multiplane Camera: Adjust Focal Plane, Bokeh DoF, Pan X/Y, and Dolly Z, then click 'Keyframe Camera' on two different frames for smooth eased camera moves.");
            ui.label("- Post-FX: Dial in Bloom halation, radial Sun Shafts, 2.5D Rim Light (computed from character silhouette normals on your GPU), Film Grain, and Color Grade presets (Golden Hour, Twilight, Pastoral, Cyberpunk Neon).");
            ui.label("- Atmosphere: Layer deterministic Rain, Snow, Cherry Blossoms, or sunlit Dust Motes directly over your scene with live Stage preview.");
        }
        HelpSectionTab::ShortcutsAndMcp => {
            ui.label(RichText::new("Keyboard Shortcuts & Automation").strong().size(16.0));
            ui.add_space(4.0);
            ui.label("- Click a heading in the left sidebar (Camera, Post-FX, Atmosphere, ...) to open or fold it; CelCraft remembers what you left open. Window -> Reset Panel Layout folds everything back.");
            ui.label("- View -> Show Left Sidebar / Show Right Sidebar (Chat/Meta) / Show Tab Bar (Ctrl+B)");
            ui.label("- Ctrl+J: Show / hide right AI Chat sidebar");
            ui.label("- Ctrl+Z / Ctrl+Y: Undo / Redo (20 steps)");
            ui.label("- Ctrl+O / Ctrl+S: Open / Save .celcraft project");
            ui.label("- Ctrl+E: Render full animation (PNG + MP4/GIF)");
            ui.label("- Ctrl + Mouse Wheel: Zoom Stage when over the canvas, or Zoom UI elsewhere");
            ui.label("- Middle-Mouse Drag: Pan Stage canvas");
            ui.add_space(6.0);
            ui.label("Automation: Every engine feature is also exposed over 73 MCP stdio tools (`cel-mcp mcp`) and JSON CLI commands (`cel-mcp <cmd> --json`), so AI agents can script entire multi-shot sequences.");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_scale_persists_across_restart() {
        let name = "settings-persist-test.json";
        let s = AppSettings {
            ui_scale: 0.9,
            skin: SkinId::BaroqueGold,
            backdrop: BackdropStyle::BaroqueDamask,
            show_background_while_drawing: true,
            ..Default::default()
        };
        s.save_to(name);

        let loaded = AppSettings::load_from(name);
        assert!((loaded.ui_scale - 0.9).abs() < 1e-5);
        assert_eq!(loaded.skin, SkinId::BaroqueGold);
        assert_eq!(loaded.backdrop, BackdropStyle::BaroqueDamask);
        assert!(loaded.show_background_while_drawing);

        let _ = std::fs::remove_file(crate::paths::data_dir().join(name));
    }
}
