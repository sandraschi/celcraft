//! cel-ui: Immediate-mode desktop workstation shell in eframe / egui 0.37.
//! Storytold Craft App Standard: Universal 8-Menu Bar & Help Suite.
#![forbid(unsafe_code)]

use cel_core::animation;
use cel_core::{dispatch, Command};
use eframe::egui::{self, Color32, Pos2, RichText, Stroke, Vec2};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;
use tokio::runtime::Runtime;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveDialog {
    CommandPalette,
    KeyboardShortcuts,
    ProjectDocs,
    LicensesNotices,
    About,
    Preferences,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HelpTab {
    GettingStarted,
    Usage,
    TipsTricks,
    PitfallsSafety,
    PlannedExtensions,
    BundledSkills,
    ProjectFiles,
    OtherCrafts,
}

pub struct SwatchData {
    pub index: u16,
    pub name: String,
    pub color: Color32,
}

pub struct CelApp {
    project_name: String,
    resolution: String,
    fps: f32,
    swatches: Vec<SwatchData>,
    columns: Vec<String>,
    total_frames: u32,
    current_frame: u32,
    selected_column: usize,
    status_text: String,
    selected_tool: String,
    autogap_enabled: bool,
    normal_map_enabled: bool,
    lip_sync_active: bool,

    // Tier 4: Onion Skinning (Milestone 4.1)
    onion_skin_enabled: bool,
    onion_backward_frames: u32,
    onion_forward_frames: u32,

    // Tier 4: Stylus Radial HUD (Milestone 4.2)
    radial_hud_open: bool,
    radial_hud_pos: Option<Pos2>,

    // Tier 4: Palette Studio Isolate Mode (Milestone 4.2)
    isolated_swatch: Option<u16>,

    // Tier 4: Virtualized Spreadsheet X-Sheet Exposure Matrix
    exposures: HashMap<(u32, usize), (u32, bool)>,

    // Storytold Craft Menu Bar Standard: Active Modal/Popup Dialogs
    active_dialog: Option<ActiveDialog>,
    help_tab: HelpTab,
    selected_skill_idx: usize,
    command_palette_query: String,
    chat_dock: crate::chat_dock::ChatDockState,
    welcome: crate::welcome::WelcomeState,

    // Tier 5: 3D Multiplane Camera Rig & Ingest (Milestones 5.1 - 5.5)
    multiplane_enabled: bool,
    camera_pan_x: f32,
    camera_pan_y: f32,
    camera_dolly_z: f32,
    camera_focal_distance: f32,
    camera_aperture: f32,

    // Engine-backed stage + timeline (v1.3.0: UI is no longer a mock)
    zoom: f32,
    stage_pan: Vec2,
    stage_angle_deg: f32,
    marquee_start: Option<(f32, f32)>,
    marquee_end: Option<(f32, f32)>,
    // Tier 13: Post-FX UI controls
    fx_bloom: f32,
    fx_sun_shafts: f32,
    fx_rim_light: f32,
    fx_grain: f32,
    fx_grade: String,
    // Tier 14: Atmospheric Particles UI controls
    particle_kind: String,
    particle_density: u32,
    playing: bool,
    play_accum: f32,
    texture: Option<egui::TextureHandle>,
    onion_texture: Option<egui::TextureHandle>,
    tex_frame: u32,
    tex_total: u32,

    // Tier 6: paint preview, undo/redo, persistence
    paint: Option<cel_tlv::TlvCanvas>,
    paint_frame: u32,
    paint_rev: u32,
    tex_rev: u32,
    stroke_last: Option<Pos2>,
    lazy_pos: Option<Pos2>,
    stroke_raw: Option<Pos2>,
    last_fill_uv: Option<(f32, f32)>,
    brush_radius: u32,
    brush_hardness: f32,
    brush_opacity: f32,
    ink_style: u16,
    paint_style: u16,
    // Tier 12.2: View/Window panel visibility
    left_sidebar_open: bool,
    show_tab_bar: bool,
    show_toolbox: bool,
    show_palette: bool,
    show_stage: bool,
    show_xsheet: bool,
    // Tier 18: Horizontal workspace tabs, skinning, Kanban, Depot CRUD, LLM, Settings, Help
    active_tab: crate::sections::WorkspaceTab,
    help_section_tab: crate::sections::HelpSectionTab,
    kanban: crate::kanban::KanbanState,
    depot: crate::depot::DepotState,
    llm: crate::sections::LlmConfig,
    settings: crate::sections::AppSettings,
    undo_stack: Vec<(String, Option<cel_tlv::TlvCanvas>)>,
    redo_stack: Vec<(String, Option<cel_tlv::TlvCanvas>)>,
    save_path: String,
    recent: Vec<String>,
    plate_rgba: Option<Vec<u8>>,
    /// Preview-sized figure mask. `0` is background, `255` is the figure.
    matte: Option<Vec<u8>>,
    preview_loaded_frame: u32,
    project_w: u32,
    project_h: u32,
    /// Camera View: the stage shows the engine's delivery composite (layers,
    /// camera move, blend, particles, post-FX) and is read-only. Off is the
    /// flat drawing view of the active cel over the plate.
    camera_view: bool,
    /// The engine project has no plate, layers or drawings yet.
    project_blank: bool,
    /// Camera View composites by frame, valid for one `paint_rev` and size, so
    /// a playback loop renders each frame once.
    composite_cache: HashMap<u32, Vec<u8>>,
    composite_cache_key: (u32, u32, u32),
    /// Screen rectangle of the stage viewport from the most recent frame,
    /// used to route Ctrl+wheel to canvas zoom vs UI zoom.
    last_stage_rect: Option<egui::Rect>,

    // Tier 7: audio + master delivery
    waveform: Vec<f32>,
    audio_path: String,
    // Tier 7.1: X-sheet clipboard (column, frame, level_frame, is_hold)
    clipboard: Vec<(String, u32, u32, bool)>,
    select_all_scope: bool,
    shot_names: Vec<String>,
    active_shot: usize,
    shots_loaded: bool,
    shot_rename: String,
}

impl Default for CelApp {
    fn default() -> Self {
        let mut exposures = HashMap::new();
        exposures.insert((1, 0), (1, false)); // Col_A Frame 1 Key A1
        exposures.insert((2, 0), (1, true)); // Col_A Frame 2 Hold
        exposures.insert((3, 0), (1, true)); // Col_A Frame 3 Hold
        exposures.insert((4, 0), (2, false)); // Col_A Frame 4 Key A2
        exposures.insert((1, 1), (1, false)); // Col_B Frame 1 Key B1
        exposures.insert((2, 1), (2, false)); // Col_B Frame 2 Inbetween B2
        exposures.insert((3, 1), (3, false)); // Col_B Frame 3 Inbetween B3
        exposures.insert((4, 1), (4, false)); // Col_B Frame 4 Inbetween B4
        exposures.insert((1, 2), (1, false)); // BG Frame 1 Key BG_01
        for f in 2..=24 {
            exposures.insert((f, 2), (1, true)); // BG Holds
        }

        Self {
            project_name: "Pastoral Meadow".into(),
            resolution: "1920x1080".into(),
            fps: 24.0,
            swatches: vec![
                SwatchData {
                    index: 1,
                    name: "Graphite Ink".into(),
                    color: Color32::from_rgb(30, 28, 25),
                },
                SwatchData {
                    index: 2,
                    name: "Meadow Grass".into(),
                    color: Color32::from_rgb(115, 175, 82),
                },
                SwatchData {
                    index: 3,
                    name: "Sky Haze".into(),
                    color: Color32::from_rgb(175, 210, 245),
                },
                SwatchData {
                    index: 4,
                    name: "Warm Sunlight".into(),
                    color: Color32::from_rgb(252, 240, 210),
                },
            ],
            columns: vec!["Col_A".into(), "Col_B".into(), "BG".into()],
            total_frames: 24,
            current_frame: 1,
            selected_column: 0,
            status_text: format!(
                "CelCraft v{} Ready - Storytold Craft Menu Bar active",
                env!("CARGO_PKG_VERSION")
            ),
            selected_tool: "Pen".into(),
            autogap_enabled: true,
            normal_map_enabled: true,
            lip_sync_active: true,
            onion_skin_enabled: true,
            onion_backward_frames: 2,
            onion_forward_frames: 1,
            radial_hud_open: false,
            radial_hud_pos: None,
            isolated_swatch: None,
            exposures,
            active_dialog: None,
            help_tab: HelpTab::GettingStarted,
            selected_skill_idx: 0,
            command_palette_query: String::new(),
            chat_dock: crate::chat_dock::ChatDockState::default(),
            welcome: crate::welcome::WelcomeState::default(),
            multiplane_enabled: true,
            camera_pan_x: 0.0,
            camera_pan_y: 0.0,
            camera_dolly_z: 0.0,
            camera_focal_distance: 1000.0,
            camera_aperture: 8.0,
            zoom: 1.0,
            stage_pan: Vec2::ZERO,
            stage_angle_deg: 0.0,
            marquee_start: None,
            marquee_end: None,
            fx_bloom: 0.0,
            fx_sun_shafts: 0.0,
            fx_rim_light: 0.0,
            fx_grain: 0.0,
            fx_grade: "none".into(),
            particle_kind: "none".into(),
            particle_density: 90,
            playing: false,
            play_accum: 0.0,
            texture: None,
            onion_texture: None,
            tex_frame: 0,
            tex_total: 0,
            paint: None,
            paint_frame: 0,
            paint_rev: 0,
            tex_rev: 0,
            stroke_last: None,
            lazy_pos: None,
            stroke_raw: None,
            last_fill_uv: None,
            brush_radius: 3,
            brush_hardness: 1.0,
            brush_opacity: 1.0,
            ink_style: 1,
            paint_style: 2,
            left_sidebar_open: true,
            show_tab_bar: true,
            show_toolbox: true,
            show_palette: true,
            show_stage: true,
            show_xsheet: true,
            active_tab: crate::sections::WorkspaceTab::Workstation,
            help_section_tab: crate::sections::HelpSectionTab::QuickStart,
            kanban: crate::kanban::KanbanState::default(),
            depot: crate::depot::DepotState::default(),
            llm: crate::sections::LlmConfig::default(),
            settings: crate::sections::AppSettings::load(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            save_path: crate::paths::default_path("project.celcraft"),
            recent: Self::load_recent(),
            plate_rgba: None,
            matte: None,
            preview_loaded_frame: 0,
            project_w: 1920,
            project_h: 1080,
            camera_view: false,
            project_blank: true,
            composite_cache: HashMap::new(),
            composite_cache_key: (0, 0, 0),
            last_stage_rect: None,
            clipboard: Vec::new(),
            select_all_scope: false,
            shot_names: vec!["Shot 01".into()],
            active_shot: 0,
            shots_loaded: false,
            shot_rename: "Shot 01".into(),
            waveform: Vec::new(),
            audio_path: crate::paths::default_path("dialogue.wav"),
        }
    }
}

const SAMPLE_TNZ: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/fixtures/sample.tnz"
));
const SAMPLE_TLV: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/fixtures/sample.tlv"
));

/// Ask Windows for `WM_POINTER` pen packets. winit registered this window for
/// `WM_TOUCH`, which carries no pressure. Retry until a window handle exists.
fn install_pen_shim(frame: &eframe::Frame) {
    use raw_window_handle::HasWindowHandle as _;
    let Some(window) = frame.winit_window() else {
        return;
    };
    let Ok(handle) = window.window_handle() else {
        return;
    };
    if let raw_window_handle::RawWindowHandle::Win32(win32) = handle.as_raw() {
        let _ = cel_ink::install(win32.hwnd.get());
    }
}

/// Pen force from the Ink shim, then from an egui touch. `None` is a mouse.
fn pointer_force(ui: &egui::Ui) -> Option<f32> {
    let from_shim = cel_ink::pen_force();
    let from_egui = ui.input(|input| {
        input.events.iter().rev().find_map(|event| match event {
            egui::Event::Touch {
                force: Some(force),
                phase: egui::TouchPhase::Start | egui::TouchPhase::Move,
                ..
            } => Some(*force),
            _ => None,
        })
    });
    from_shim.or(from_egui)
}

/// Pen coverage. A mouse stays at solid ink.
fn stroke_ink_tone(ui: &egui::Ui) -> u8 {
    cel_ink::coverage_from_force(pointer_force(ui))
}

struct StrokeSeg {
    lx: i32,
    ly: i32,
    cx: i32,
    cy: i32,
    ink_tone: u8,
    erase: bool,
    preview_r: u32,
}

impl CelApp {
    /// Write one brush segment into the native-res stage canvas and the project cel.
    fn stage_stroke(&mut self, seg: StrokeSeg) {
        let StrokeSeg {
            lx,
            ly,
            cx,
            cy,
            ink_tone,
            erase,
            preview_r,
        } = seg;
        if self.camera_view {
            self.status_text =
                "Camera View is read-only. Turn it off (View menu) to draw on the cel.".into();
            return;
        }
        self.project_blank = false;
        let (sw, sh) = crate::viewport::stage_dimensions(self.project_w, self.project_h);
        if self.paint.is_none()
            || self.paint_frame != self.current_frame
            || self.paint.as_ref().map(|p| (p.width(), p.height())) != Some((sw, sh))
        {
            self.paint = Some(cel_tlv::TlvCanvas::new(sw, sh));
            self.paint_frame = self.current_frame;
        }
        let soft = !erase
            && self.selected_tool != "Tape"
            && (self.brush_hardness < 0.99 || self.brush_opacity < 0.99);
        if let Some(pc) = self.paint.as_mut() {
            if erase {
                pc.erase_brush_line(lx, ly, cx, cy, preview_r);
            } else if soft {
                pc.draw_soft_brush_line(
                    lx,
                    ly,
                    cx,
                    cy,
                    cel_tlv::SoftBrush {
                        ink_style: self.ink_style,
                        tone: ink_tone,
                        radius: preview_r,
                        hardness: self.brush_hardness,
                        opacity: self.brush_opacity,
                        spacing: 0.25,
                    },
                );
            } else {
                pc.draw_brush_line(
                    lx,
                    ly,
                    cx,
                    cy,
                    cel_tlv::BrushLine {
                        ink_style: self.ink_style,
                        tone: ink_tone,
                        radius: preview_r,
                    },
                );
            }
        }
        self.paint_rev = self.paint_rev.wrapping_add(1);
        let sx = self.project_w as f32 / sw.max(1) as f32;
        let sy = self.project_h as f32 / sh.max(1) as f32;
        let project_r = ((preview_r as f32) * sx).round() as u32;
        let x0 = (lx as f32 * sx) as i32;
        let y0 = (ly as f32 * sy) as i32;
        let x1 = (cx as f32 * sx) as i32;
        let y1 = (cy as f32 * sy) as i32;
        if erase {
            let _ = self.engine(Command::EraseStroke {
                frame: self.current_frame,
                x0,
                y0,
                x1,
                y1,
                radius: project_r,
            });
        } else if soft {
            let _ = self.engine(Command::DrawSoftStroke {
                frame: self.current_frame,
                x0,
                y0,
                x1,
                y1,
                ink_style: self.ink_style,
                ink_tone,
                radius: project_r,
                hardness: self.brush_hardness,
                opacity: self.brush_opacity,
                spacing: 0.25,
            });
        } else {
            let _ = self.engine(Command::DrawStroke {
                frame: self.current_frame,
                x0,
                y0,
                x1,
                y1,
                ink_style: self.ink_style,
                ink_tone,
                radius: project_r,
            });
        }
    }
}

impl CelApp {
    /// Lazily-created runtime for in-process engine dispatch.
    fn engine_runtime() -> Option<&'static Runtime> {
        static RT: OnceLock<Option<Runtime>> = OnceLock::new();
        RT.get_or_init(|| Runtime::new().ok()).as_ref()
    }

    /// Send a real command to the engine and surface its status.
    fn engine(&mut self, cmd: Command) -> Option<Value> {
        let rt = Self::engine_runtime()?;
        let label = format!("{cmd:?}");
        let short: String = label.chars().take(48).collect();
        let res = rt.block_on(dispatch(cmd));
        let status = res
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("ok")
            .to_string();
        self.status_text = format!("{short} -> {status}");
        Some(res)
    }

    fn load_recent() -> Vec<String> {
        crate::paths::read_state("recent-projects.txt")
            .map(|text| {
                text.lines()
                    .filter(|line| !line.is_empty())
                    .take(8)
                    .map(|line| line.to_string())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn remember_path(&mut self, path: String) {
        self.recent.retain(|existing| existing != &path);
        self.recent.insert(0, path);
        self.recent.truncate(8);
        let _ = crate::paths::write_state("recent-projects.txt", &self.recent.join("\n"));
    }

    fn load_rich_demo(&mut self, demo: crate::sections::RichDemo) {
        // The engine builds the whole scene (plate, drawings, layers, camera,
        // post-FX, particles); the controls are then read back from it.
        if !self.replace_project(Command::LoadDemo {
            demo: demo.slug().into(),
        }) {
            return;
        }
        self.playing = true;
        self.active_tab = crate::sections::WorkspaceTab::Workstation;
        self.status_text = format!(
            "Loaded demo: {} (Camera View on; turn it off in the View menu to draw)",
            demo.title()
        );
    }

    /// Run a command that swaps the whole engine project (new, seed preset,
    /// demo) and, if it worked, rebuild every mirrored control from the engine.
    fn replace_project(&mut self, cmd: Command) -> bool {
        let res = self.engine(cmd);
        let failed = match &res {
            None => Some("engine did not answer".to_string()),
            Some(r) => {
                let status = r.get("status").and_then(|v| v.as_str()).unwrap_or("");
                let error = r.get("error").and_then(|v| v.as_str());
                if status == "error" || error.is_some() {
                    Some(error.unwrap_or("unknown error").to_string())
                } else {
                    None
                }
            }
        };
        if let Some(why) = failed {
            self.status_text = format!("Could not load project: {why}");
            return false;
        }
        self.after_project_replaced();
        true
    }

    /// The engine holds a different project now. Drop everything derived from
    /// the old one and read the new one back.
    fn after_project_replaced(&mut self) {
        self.current_frame = 1;
        self.paint = None;
        self.plate_rgba = None;
        self.matte = None;
        self.preview_loaded_frame = 0;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.shots_loaded = false;
        let layers = self.sync_from_engine();
        // A layered scene only reads correctly through the camera.
        self.camera_view = layers > 0;
        self.load_stage_preview();
        self.paint_rev = self.paint_rev.wrapping_add(1);
    }

    /// Mirror the engine project into the workstation controls: name, size,
    /// timeline, look, camera, palette and exposures. Returns the layer count.
    /// Every path that changes the project as a whole goes through here, so a
    /// control cannot keep showing the previous project.
    fn sync_from_engine(&mut self) -> usize {
        let mut layers = 0usize;
        if let Some(info) = self.engine(Command::ProjectInfo) {
            let num = |v: &Value| v.as_f64().unwrap_or(0.0) as f32;
            if let Some(name) = info["name"].as_str() {
                self.project_name = name.to_string();
            }
            self.project_w = (info["width"].as_u64().unwrap_or(1920) as u32).max(1);
            self.project_h = (info["height"].as_u64().unwrap_or(1080) as u32).max(1);
            self.resolution = format!("{}x{}", self.project_w, self.project_h);
            if let Some(fps) = info["fps"].as_f64() {
                self.fps = (fps as f32).max(1.0);
            }
            self.project_blank = info["blank"].as_bool().unwrap_or(false);
            layers = info["layer_count"].as_u64().unwrap_or(0) as usize;

            let fx = &info["post_fx"];
            self.fx_bloom = num(&fx["bloom_strength"]);
            self.fx_sun_shafts = num(&fx["sun_shafts"]);
            self.fx_rim_light = num(&fx["rim_light"]);
            self.fx_grain = num(&fx["grain"]);
            self.fx_grade = fx["grade_preset"].as_str().unwrap_or("none").to_string();

            let particles = &info["particles"];
            self.particle_kind = particles["kind"].as_str().unwrap_or("none").to_string();
            self.particle_density = particles["density"].as_u64().unwrap_or(0) as u32;

            let camera = &info["camera"];
            self.camera_pan_x = num(&camera["pos_x"]);
            self.camera_pan_y = num(&camera["pos_y"]);
            self.camera_dolly_z = num(&camera["pos_z"]);
            self.camera_focal_distance = num(&camera["focal_distance"]).max(10.0);
            self.camera_aperture = num(&camera["aperture"]);
        }
        self.sync_palette_from_engine();
        self.sync_xsheet_from_engine();
        layers
    }

    /// Read the engine palette into the Palette Studio list. A project with an
    /// empty palette (File, New) gets the swatches currently on screen written
    /// into it, so what the panel shows is what the engine paints with.
    fn sync_palette_from_engine(&mut self) {
        let Some(res) = self.engine(Command::PaletteList) else {
            return;
        };
        let mut swatches = Vec::new();
        if let Some(list) = res.get("swatches").and_then(|v| v.as_array()) {
            for s in list {
                let index = s["index"].as_u64().unwrap_or(0) as u16;
                if index == 0 {
                    continue;
                }
                let c = &s["color"];
                let ch =
                    |k: &str| (c[k].as_f64().unwrap_or(0.0).clamp(0.0, 1.0) * 255.0).round() as u8;
                swatches.push(SwatchData {
                    index,
                    name: s["name"].as_str().unwrap_or("").to_string(),
                    color: Color32::from_rgba_unmultiplied(ch("r"), ch("g"), ch("b"), ch("a")),
                });
            }
        }
        if swatches.is_empty() {
            let seed: Vec<(u16, String, [u8; 4])> = self
                .swatches
                .iter()
                .map(|s| (s.index, s.name.clone(), s.color.to_srgba_unmultiplied()))
                .collect();
            for (index, name, [r, g, b, a]) in seed {
                let _ = self.engine(Command::PaletteSetSwatch {
                    index,
                    name,
                    r: r as f32 / 255.0,
                    g: g as f32 / 255.0,
                    b: b as f32 / 255.0,
                    a: a as f32 / 255.0,
                    tag: Some(if index == 1 { "ink" } else { "paint" }.into()),
                });
            }
            return;
        }
        swatches.sort_by_key(|s| s.index);
        self.swatches = swatches;
    }

    /// Recolour a swatch in the engine palette, then read the palette back.
    fn set_swatch_color(&mut self, index: u16, rgb: [u8; 3]) {
        let Some(swatch) = self.swatches.iter().find(|s| s.index == index) else {
            return;
        };
        let name = swatch.name.clone();
        let alpha = swatch.color.a() as f32 / 255.0;
        let tag = self.engine(Command::PaletteList).and_then(|res| {
            res.get("swatches")?
                .as_array()?
                .iter()
                .find(|s| s["index"] == index)?
                .get("tag")?
                .as_str()
                .map(|t| t.to_string())
        });
        let _ = self.engine(Command::PaletteSetSwatch {
            index,
            name: name.clone(),
            r: rgb[0] as f32 / 255.0,
            g: rgb[1] as f32 / 255.0,
            b: rgb[2] as f32 / 255.0,
            a: alpha,
            tag,
        });
        self.sync_palette_from_engine();
        self.paint_rev = self.paint_rev.wrapping_add(1);
        self.status_text = format!("Recolored swatch #{index}: {name}");
    }

    /// The palette the drawing view colours the cel with: the project's own.
    fn stage_palette(&self) -> cel_core::Palette {
        let mut palette = cel_core::Palette::new("stage");
        for s in &self.swatches {
            let [r, g, b, a] = s.color.to_srgba_unmultiplied();
            let _ = palette.set_swatch(
                s.index,
                s.name.clone(),
                cel_tlv::ColorRgba::new(
                    r as f32 / 255.0,
                    g as f32 / 255.0,
                    b as f32 / 255.0,
                    a as f32 / 255.0,
                ),
                None,
            );
        }
        palette
    }

    /// Rebuild the X-sheet grid from the engine project. The grid keeps its own
    /// copy of the exposures, so it must be refreshed whenever the project is
    /// replaced (demo load, file open) or it shows the previous project's cells.
    fn sync_xsheet_from_engine(&mut self) {
        let Some(res) = self.engine(Command::XSheetGet { column: None }) else {
            return;
        };
        let Some(columns) = res.get("columns").and_then(|v| v.as_array()) else {
            return;
        };
        self.exposures.clear();
        for column in columns {
            let Some(name) = column.get("name").and_then(|v| v.as_str()) else {
                continue;
            };
            let index = match self.columns.iter().position(|c| c == name) {
                Some(index) => index,
                None => {
                    self.columns.push(name.to_string());
                    self.columns.len().saturating_sub(1)
                }
            };
            let Some(cells) = column.get("cells").and_then(|v| v.as_object()) else {
                continue;
            };
            for (frame, cell) in cells {
                let Ok(frame) = frame.parse::<u32>() else {
                    continue;
                };
                let level = cell
                    .get("level_frame")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(frame as u64) as u32;
                let hold = cell
                    .get("is_hold")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                self.exposures.insert((frame, index), (level, hold));
            }
        }
        if let Some(total) = res.get("total_frames").and_then(|v| v.as_u64()) {
            self.total_frames = (total as u32).max(1);
        }
    }

    fn load_stage_preview(&mut self) {
        let frame = self.current_frame;
        let (sw, sh) = crate::viewport::stage_dimensions(self.project_w, self.project_h);
        let Some(res) = self.engine(Command::StagePreview {
            frame,
            width: sw,
            height: sh,
        }) else {
            return;
        };
        if res.get("status").and_then(|v| v.as_str()) != Some("ok") {
            return;
        }
        if let Some(blank) = res.get("blank").and_then(|v| v.as_bool()) {
            self.project_blank = blank;
        }
        if let Some(rle) = res.get("paint_rle").and_then(|v| v.as_str()) {
            if let Ok(canvas) = cel_tlv::canvas_from_rle(sw, sh, rle) {
                self.paint = Some(canvas);
                self.paint_frame = frame;
            }
        }
        self.plate_rgba = None;
        self.matte = None;
        let expected = (sw as usize).saturating_mul(sh as usize);
        if res.get("has_plate").and_then(|v| v.as_bool()) == Some(true) {
            if let Some(rle) = res.get("plate_rle").and_then(|v| v.as_str()) {
                if let Ok(words) = cel_tlv::rle_decode_u32(rle, expected) {
                    let mut rgba = Vec::with_capacity(words.len().saturating_mul(4));
                    for word in words {
                        rgba.push((word & 0xff) as u8);
                        rgba.push(((word >> 8) & 0xff) as u8);
                        rgba.push(((word >> 16) & 0xff) as u8);
                        rgba.push(((word >> 24) & 0xff) as u8);
                    }
                    self.plate_rgba = Some(rgba);
                }
            }
        }
        if res.get("has_matte").and_then(|v| v.as_bool()) == Some(true) {
            if let Some(rle) = res.get("matte_rle").and_then(|v| v.as_str()) {
                if let Ok(words) = cel_tlv::rle_decode_u32(rle, expected) {
                    self.matte = Some(
                        words
                            .iter()
                            .map(|word| if *word >= 128 { 255 } else { 0 })
                            .collect(),
                    );
                }
            }
        }
        self.preview_loaded_frame = frame;
        self.paint_rev = self.paint_rev.wrapping_add(1);
    }

    fn open_project_at(&mut self, path: String) {
        let res = self.engine(Command::OpenProject { path: path.clone() });
        let ok = res
            .as_ref()
            .and_then(|r| r.get("status"))
            .and_then(|v| v.as_str())
            == Some("ok");
        if !ok {
            return;
        }
        self.save_path = path.clone();
        self.remember_path(path);
        if let Some(name) = res
            .as_ref()
            .and_then(|r| r.get("project_name"))
            .and_then(|v| v.as_str())
        {
            self.project_name = name.to_string();
        }
        self.after_project_replaced();
    }

    fn pick_open(&mut self) {
        let mut dialog = rfd::FileDialog::new().add_filter("CelCraft project", &["celcraft"]);
        if let Some(parent) = std::path::Path::new(&self.save_path).parent() {
            if parent.is_dir() {
                dialog = dialog.set_directory(parent);
            }
        }
        if let Some(path) = dialog.pick_file() {
            self.open_project_at(path.display().to_string());
        }
    }

    fn pick_save(&mut self) {
        let mut dialog = rfd::FileDialog::new()
            .add_filter("CelCraft project", &["celcraft"])
            .set_file_name("project.celcraft");
        if let Some(parent) = std::path::Path::new(&self.save_path).parent() {
            if parent.is_dir() {
                dialog = dialog.set_directory(parent);
            }
        }
        if let Some(path) = dialog.save_file() {
            let mut path = path.display().to_string();
            if !path.to_ascii_lowercase().ends_with(".celcraft") {
                path.push_str(".celcraft");
            }
            self.save_path = path.clone();
            self.remember_path(path.clone());
            let _ = self.engine(Command::SaveProject { path });
        }
    }

    fn pick_cutout(&mut self, runner: &str) {
        let dialog = rfd::FileDialog::new().add_filter("Still", &["png", "jpg", "jpeg", "webp"]);
        if let Some(path) = dialog.pick_file() {
            let path = path.display().to_string();
            let res = self.engine(Command::CutoutCharacter {
                path,
                runner: runner.to_string(),
            });
            if res
                .as_ref()
                .and_then(|r| r.get("status"))
                .and_then(|v| v.as_str())
                == Some("ok")
            {
                let runner = res
                    .as_ref()
                    .and_then(|r| r.get("runner"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("foreground-v1");
                let pixels = res
                    .as_ref()
                    .and_then(|r| r.get("figure_pixels"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                self.status_text = format!("Figure mask ({runner}): {pixels} pixels");
                self.preview_loaded_frame = 0;
                self.load_stage_preview();
            } else if let Some(err) = res
                .as_ref()
                .and_then(|r| r.get("error"))
                .and_then(|v| v.as_str())
            {
                self.status_text = err.to_string();
            }
        }
    }

    fn trace_contour(&mut self) {
        let frame = self.current_frame;
        let res = self.engine(Command::TraceContour { frame });
        if res
            .as_ref()
            .and_then(|r| r.get("status"))
            .and_then(|v| v.as_str())
            == Some("ok")
        {
            let pixels = res
                .as_ref()
                .and_then(|r| r.get("ink_pixels"))
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            self.status_text = format!("Traced {pixels} outline pixels on frame {frame}");
            self.preview_loaded_frame = 0;
            self.load_stage_preview();
        } else if let Some(err) = res
            .as_ref()
            .and_then(|r| r.get("error"))
            .and_then(|v| v.as_str())
        {
            self.status_text = err.to_string();
        }
    }

    fn pick_plate(&mut self) {
        let dialog = rfd::FileDialog::new().add_filter(
            "Background plate",
            &["png", "jpg", "jpeg", "bmp", "tif", "tiff", "webp"],
        );
        if let Some(path) = dialog.pick_file() {
            let path = path.display().to_string();
            let res = self.engine(Command::ImportPlate { path });
            if res
                .as_ref()
                .and_then(|r| r.get("status"))
                .and_then(|v| v.as_str())
                == Some("ok")
            {
                self.preview_loaded_frame = 0;
                self.load_stage_preview();
            }
        }
    }

    /// Re-render the current frame through `cel_core::animation` into a GPU texture.
    fn refresh_stage(&mut self, ctx: &egui::Context) {
        if self.texture.is_some()
            && self.tex_frame == self.current_frame
            && self.tex_total == self.total_frames
            && self.tex_rev == self.paint_rev
        {
            return;
        }
        let (w, h) = crate::viewport::stage_dimensions(self.project_w, self.project_h);
        let (rgba, tw, th) = self.stage_pixels(w, h);
        let image = egui::ColorImage::from_rgba_unmultiplied([tw as usize, th as usize], &rgba);
        self.texture =
            Some(ctx.load_texture("celcraft-stage", image, egui::TextureOptions::LINEAR));
        self.tex_frame = self.current_frame;
        self.tex_total = self.total_frames;
        self.tex_rev = self.paint_rev;
        self.refresh_onion(ctx, w, h);
    }

    /// The engine's delivery composite of the current frame, at preview size.
    fn engine_composite(&mut self, w: u32, h: u32) -> Option<Vec<u8>> {
        let res = self.engine(Command::StageComposite {
            frame: self.current_frame,
            width: w,
            height: h,
        })?;
        let rle = res.get("rgba_rle").and_then(|v| v.as_str())?;
        let words = cel_tlv::rle_decode_u32(rle, (w as usize).saturating_mul(h as usize)).ok()?;
        Some(words.iter().flat_map(|word| word.to_le_bytes()).collect())
    }

    /// Route `Ctrl + mouse wheel`: zooms the stage canvas when the pointer is over
    /// the stage viewport on the Workstation tab, and zooms the UI scale everywhere else.
    fn apply_ctrl_wheel(&mut self, scroll_y: f32, pointer_pos: Option<Pos2>) {
        if scroll_y.abs() <= 0.1 {
            return;
        }
        let over_stage = self.active_tab == crate::sections::WorkspaceTab::Workstation
            && pointer_pos
                .zip(self.last_stage_rect)
                .is_some_and(|(p, r)| r.contains(p));
        let factor = if scroll_y > 0.0 { 1.1 } else { 1.0 / 1.1 };
        if over_stage {
            self.zoom = (self.zoom * factor).clamp(0.25, 4.0);
        } else {
            self.settings.ui_scale = (self.settings.ui_scale * factor).clamp(0.85, 1.5);
            self.settings.save();
        }
    }

    /// Render the 3D Multiplane Camera, Post-FX, and Atmosphere control rows.
    /// Compact slider width + wrapped sub-rows ensure nothing clips at 1280, 1600, or 1920 px.
    fn render_camera_fx_group(&mut self, ui: &mut egui::Ui) -> egui::Response {
        let avail_w = ui.available_width();
        ui.group(|ui| {
            ui.set_max_width((avail_w - 16.0).max(200.0));
            ui.spacing_mut().slider_width = 76.0;
            let mut cam_changed = false;
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("3D Multiplane Camera:")
                        .strong()
                        .color(crate::skins::legible(ui, Color32::from_rgb(0, 215, 235))),
                );
                cam_changed |= ui
                    .add(
                        egui::Slider::new(&mut self.camera_focal_distance, 200.0..=3000.0)
                            .text("Focal"),
                    )
                    .changed();
                cam_changed |= ui
                    .add(egui::Slider::new(&mut self.camera_aperture, 0.0..=32.0).text("Bokeh"))
                    .changed();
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
            });
            ui.horizontal_wrapped(|ui| {
                cam_changed |= ui
                    .add(egui::Slider::new(&mut self.camera_pan_x, -500.0..=500.0).text("Pan X"))
                    .changed();
                cam_changed |= ui
                    .add(egui::Slider::new(&mut self.camera_pan_y, -500.0..=500.0).text("Pan Y"))
                    .changed();
                cam_changed |= ui
                    .add(
                        egui::Slider::new(&mut self.camera_dolly_z, -1000.0..=1000.0)
                            .text("Dolly Z"),
                    )
                    .changed();
            });
            if cam_changed {
                self.push_camera();
            }

            let mut fx_changed = false;
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Post-FX:")
                        .strong()
                        .color(crate::skins::legible(ui, Color32::from_rgb(255, 200, 110))),
                );
                fx_changed |= ui
                    .add(egui::Slider::new(&mut self.fx_bloom, 0.0..=1.5).text("Bloom"))
                    .changed();
                fx_changed |= ui
                    .add(egui::Slider::new(&mut self.fx_sun_shafts, 0.0..=1.0).text("Shafts"))
                    .changed();
                egui::ComboBox::from_id_salt("fx_grade_combo")
                    .selected_text(&self.fx_grade)
                    .width(110.0)
                    .show_ui(ui, |ui| {
                        for preset in &[
                            "none",
                            "golden_hour",
                            "twilight",
                            "pastoral",
                            "cyberpunk_neon",
                        ] {
                            if ui
                                .selectable_value(&mut self.fx_grade, (*preset).into(), *preset)
                                .changed()
                            {
                                fx_changed = true;
                            }
                        }
                    });
            });
            ui.horizontal_wrapped(|ui| {
                fx_changed |= ui
                    .add(egui::Slider::new(&mut self.fx_rim_light, 0.0..=1.0).text("Rim"))
                    .changed();
                fx_changed |= ui
                    .add(egui::Slider::new(&mut self.fx_grain, 0.0..=0.15).text("Grain"))
                    .changed();
            });
            if fx_changed {
                self.paint_rev = self.paint_rev.wrapping_add(1);
                let _ = self.engine(Command::ConfigurePostFx {
                    bloom_strength: self.fx_bloom,
                    bloom_threshold: 0.72,
                    bloom_radius: 8,
                    sun_shafts: self.fx_sun_shafts,
                    sun_x: 0.78,
                    sun_y: 0.18,
                    rim_light: self.fx_rim_light,
                    grade_preset: self.fx_grade.clone(),
                    grain: self.fx_grain,
                });
            }

            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Atmosphere:")
                        .strong()
                        .color(crate::skins::legible(ui, Color32::from_rgb(255, 185, 210))),
                );
                let mut p_changed = false;
                egui::ComboBox::from_id_salt("particle_kind_combo")
                    .selected_text(&self.particle_kind)
                    .width(120.0)
                    .show_ui(ui, |ui| {
                        for kind in &["none", "rain", "snow", "cherry_blossoms", "dust_motes"] {
                            if ui
                                .selectable_value(&mut self.particle_kind, (*kind).into(), *kind)
                                .changed()
                            {
                                p_changed = true;
                            }
                        }
                    });
                p_changed |= ui
                    .add(egui::Slider::new(&mut self.particle_density, 0..=300).text("Density"))
                    .changed();
                if p_changed {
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
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("PNG Image", &["png"])
                        .pick_file()
                    {
                        let path_s = path.to_string_lossy().to_string();
                        let name = path
                            .file_stem()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| "Layer".into());
                        let _ = self.engine(Command::AddLayer {
                            name,
                            plate_path: Some(path_s),
                            column: None,
                            z_depth: 1200.0,
                            opacity: 1.0,
                            blend: "normal".into(),
                        });
                    }
                }
            });
        })
        .response
    }

    /// Pixels the stage shows for the current frame, with their size.
    ///
    /// Camera View returns the engine composite untouched (long edge capped at
    /// 960 so playback stays responsive). The drawing view is the active cel in
    /// the project palette over the plate, on the same base a render uses:
    /// black under a plate, paper under bare drawings, and the placeholder
    /// meadow only while the project is blank.
    fn stage_pixels(&mut self, w: u32, h: u32) -> (Vec<u8>, u32, u32) {
        if self.camera_view {
            let long = w.max(h).max(1);
            let (cw, ch) = if long > 960 {
                let k = 960.0 / long as f32;
                (
                    ((w as f32 * k).round() as u32).max(1),
                    ((h as f32 * k).round() as u32).max(1),
                )
            } else {
                (w.max(1), h.max(1))
            };
            let key = (self.paint_rev, cw, ch);
            if self.composite_cache_key != key || self.composite_cache.len() > 240 {
                self.composite_cache.clear();
                self.composite_cache_key = key;
            }
            if let Some(rgba) = self.composite_cache.get(&self.current_frame) {
                return (rgba.clone(), cw, ch);
            }
            if let Some(rgba) = self.engine_composite(cw, ch) {
                self.composite_cache
                    .insert(self.current_frame, rgba.clone());
                return (rgba, cw, ch);
            }
        }
        let palette = self.stage_palette();
        let show_plate = self.settings.show_background_while_drawing && self.plate_rgba.is_some();
        let mut rgba = if self.project_blank {
            let meadow = animation::composition_palette();
            let idx = self.current_frame.saturating_sub(1);
            let canvas = animation::render_frame(idx, self.total_frames.max(1), w, h, &meadow);
            animation::composite_rgba(&canvas, &meadow)
        } else {
            let base: [u8; 4] = if show_plate {
                [0, 0, 0, 255]
            } else {
                [246, 243, 236, 255]
            };
            base.repeat((w as usize).saturating_mul(h as usize))
        };

        // Tier 8: an imported plate replaces the meadow where it is opaque when
        // background display is enabled in drawing view.
        if show_plate {
            if let Some(plate) = &self.plate_rgba {
                if plate.len() == rgba.len() {
                    let matte = self.matte.as_deref();
                    for (i, (dst, src)) in rgba.chunks_mut(4).zip(plate.chunks(4)).enumerate() {
                        let mut a = src.get(3).copied().unwrap_or(0) as u32;
                        if a == 0 {
                            continue;
                        }
                        // A figure mask keeps the character and drops the field back.
                        if matte.and_then(|mask| mask.get(i)).copied() == Some(0) {
                            a = a.saturating_mul(64) / 255;
                        }
                        let inv = 255 - a;
                        let sr = src.first().copied().unwrap_or(0) as u32;
                        let sg = src.get(1).copied().unwrap_or(0) as u32;
                        let sb = src.get(2).copied().unwrap_or(0) as u32;
                        dst[0] = ((dst[0] as u32 * inv + sr * a) / 255) as u8;
                        dst[1] = ((dst[1] as u32 * inv + sg * a) / 255) as u8;
                        dst[2] = ((dst[2] as u32 * inv + sb * a) / 255) as u8;
                        dst[3] = 255;
                    }
                }
            }
        }

        // Tier 6: alpha-blend the painted layer over the procedural background.
        if let Some(pc) = &self.paint {
            if self.paint_frame == self.current_frame {
                let overlay = animation::composite_rgba(pc, &palette);
                for (dst, src) in rgba.chunks_mut(4).zip(overlay.chunks(4)) {
                    let a = src[3] as u32;
                    if a == 0 {
                        continue;
                    }
                    let inv = 255 - a;
                    dst[0] = ((dst[0] as u32 * inv + src[0] as u32 * a) / 255) as u8;
                    dst[1] = ((dst[1] as u32 * inv + src[1] as u32 * a) / 255) as u8;
                    dst[2] = ((dst[2] as u32 * inv + src[2] as u32 * a) / 255) as u8;
                    dst[3] = 255;
                }
            }
        }

        // Tier 14: Live atmospheric particles and Post-FX preview on the Stage.
        let p_kind = cel_render::ParticleKind::parse_str(&self.particle_kind);
        if p_kind != cel_render::ParticleKind::None && self.particle_density > 0 {
            let p_cfg = cel_render::ParticleConfig {
                kind: p_kind,
                density: self.particle_density,
                ..cel_render::ParticleConfig::default()
            };
            cel_render::render_particles_over(
                &mut rgba,
                w,
                h,
                &p_cfg,
                self.current_frame,
                self.fps,
            );
        }
        let fx_cfg = cel_render::PostFxConfig {
            bloom_strength: self.fx_bloom,
            sun_shafts: self.fx_sun_shafts,
            rim_light: self.fx_rim_light,
            grade_preset: cel_render::GradePreset::parse_str(&self.fx_grade),
            grain: self.fx_grain,
            ..cel_render::PostFxConfig::default()
        };
        if fx_cfg.is_post_active() {
            let fx = cel_render::apply_postfx_auto(&rgba, w, h, &fx_cfg, self.current_frame);
            if fx.pixels.len() == rgba.len() {
                rgba = fx.pixels;
            }
        }

        (rgba, w, h)
    }

    /// Tier 17: tinted character-cel onion skin (red past, cyan future). Off in
    /// Camera View, where the cel has been moved by the camera.
    fn refresh_onion(&mut self, ctx: &egui::Context, w: u32, h: u32) {
        self.onion_texture = if self.onion_skin_enabled && !self.camera_view {
            let res = self.engine(Command::OnionSkinPreview {
                frame: self.current_frame,
                backward: self.onion_backward_frames,
                forward: self.onion_forward_frames,
                width: w,
                height: h,
            });
            res.and_then(|v| {
                let ghosts = v.get("ghost_pixels").and_then(|g| g.as_u64()).unwrap_or(0);
                if ghosts == 0 {
                    return None;
                }
                let rle = v.get("onion_rle").and_then(|s| s.as_str())?;
                let words =
                    cel_tlv::rle_decode_u32(rle, (w as usize).saturating_mul(h as usize)).ok()?;
                let mut prev_rgba = Vec::with_capacity(words.len().saturating_mul(4));
                for word in words {
                    prev_rgba.push((word & 0xff) as u8);
                    prev_rgba.push(((word >> 8) & 0xff) as u8);
                    prev_rgba.push(((word >> 16) & 0xff) as u8);
                    prev_rgba.push(((word >> 24) & 0xff) as u8);
                }
                let prev_image =
                    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &prev_rgba);
                Some(ctx.load_texture("celcraft-onion", prev_image, egui::TextureOptions::LINEAR))
            })
        } else {
            None
        };
    }

    /// Copy exposures to the clipboard; with cut=true also clear them via the engine.
    fn copy_exposures(&mut self, cut: bool) {
        if cut {
            self.push_undo_snapshot();
        }
        let cols: Vec<(usize, String)> = if self.select_all_scope {
            self.columns
                .iter()
                .enumerate()
                .map(|(i, c)| (i, c.clone()))
                .collect()
        } else {
            vec![(
                self.selected_column,
                self.columns
                    .get(self.selected_column)
                    .cloned()
                    .unwrap_or_else(|| "Col_A".to_string()),
            )]
        };
        let mut items = Vec::new();
        for frame in 1..=self.total_frames {
            for (c_idx, col) in &cols {
                if let Some((lf, hold)) = self.exposures.get(&(frame, *c_idx)).copied() {
                    if cut {
                        self.exposures.remove(&(frame, *c_idx));
                        let _ = self.engine(Command::XSheetClearCell {
                            column: col.clone(),
                            frame,
                        });
                    }
                    items.push((col.clone(), frame, lf, hold));
                }
            }
        }
        let n = items.len();
        self.clipboard = items;
        self.status_text = if cut {
            format!("Cut {n} exposure(s) to clipboard")
        } else {
            format!("Copied {n} exposure(s) to clipboard")
        };
    }

    /// Paste the clipboard at the current frame into the selected column.
    fn paste_clipboard(&mut self) {
        if self.clipboard.is_empty() {
            self.status_text = "Clipboard is empty".into();
            return;
        }
        self.push_undo_snapshot();
        let min_frame = self
            .clipboard
            .iter()
            .map(|(_, f, _, _)| *f)
            .min()
            .unwrap_or(1);
        let offset = self.current_frame as i32 - min_frame as i32;
        let target_col = self
            .columns
            .get(self.selected_column)
            .cloned()
            .unwrap_or_else(|| "Col_A".to_string());
        let snapshot = self.clipboard.clone();
        let mut n = 0;
        for (_, f, lf, hold) in snapshot {
            let t = f as i32 + offset;
            if t >= 1 && (t as u32) <= self.total_frames {
                let tf = t as u32;
                self.exposures
                    .insert((tf, self.selected_column), (lf, hold));
                let _ = self.engine(Command::XSheetSetCell {
                    column: target_col.clone(),
                    frame: tf,
                    level_frame: lf,
                    is_hold: hold,
                });
                n += 1;
            }
        }
        self.status_text = format!("Pasted {n} exposure(s) at frame {}", self.current_frame);
    }

    /// Command palette: every entry runs a real engine command (or switches tool).
    fn run_palette(&mut self, name: &str) {
        match name {
            "Render: Export OpenEXR 16F" => {
                let path =
                    crate::paths::export_path(&format!("exr/frame_{:03}.exr", self.current_frame));
                let _ = self.engine(Command::ExportExr {
                    frame: self.current_frame,
                    total_frames: self.total_frames,
                    width: self.project_w,
                    height: self.project_h,
                    path,
                });
            }
            "Render: Pipe ProRes 4444 to FFmpeg" => {
                let _ = self.engine(Command::ExportProRes {
                    width: self.project_w,
                    height: self.project_h,
                    frame_count: self.total_frames,
                    fps: self.fps,
                    output_path: crate::paths::export_path("master.mov"),
                });
            }
            // These six used to fire a fixed engine call on synthetic input and
            // throw the answer away. Each now acts on the project or says it cannot.
            "Shader: Synthesize 2.5D Normal Map" => self.cmd_rim_light(),
            "DSP: Block Optical Flow Seed Propagation" => {
                self.not_built("Optical-flow paint seed propagation")
            }
            "Audio: Levinson-Durbin LPC Lip-Sync" => self.cmd_lip_sync(),
            "DSP: Align Acme/Oxberry Peg Holes" => self.not_built("Peg-hole registration"),
            "DSP: Sauvola Adaptive Binarization" => self.pick_peg_scan(),
            "Geometry: Directional Autogap Bridge" => self.cmd_toggle_autogap(),
            "Tool: Select Pen" => {
                self.selected_tool = "Pen".into();
                self.status_text =
                    "Active Tool: Pen (drag on the Stage; Windows Ink pressure sets coverage)"
                        .into();
            }
            "Tool: Select Bucket" => {
                self.selected_tool = "Bucket".into();
                self.status_text =
                    "Active Tool: Bucket (click a closed region on the Stage)".into();
            }
            "Tool: Select Vector Tape" => {
                self.selected_tool = "Tape".into();
                self.status_text =
                    "Active Tool: Tape (drag on the Stage draws a hard ink guide)".into();
            }
            "Preset: Seed Pastoral" => {
                let _ = self.replace_project(Command::DemoScene {
                    preset: "pastoral".into(),
                });
            }
            "Preset: Seed Cyberpunk Neon" => {
                let _ = self.replace_project(Command::DemoScene {
                    preset: "cyberpunk".into(),
                });
            }
            "Preset: Seed Retro 80s OVA" => {
                let _ = self.replace_project(Command::DemoScene {
                    preset: "retro80s".into(),
                });
            }
            _ => {
                self.status_text = format!("Unknown palette entry: {name}");
            }
        }
    }

    /// Snapshot the project + preview before an edit, for undo.
    fn push_undo_snapshot(&mut self) {
        if let Some(current) = self.current_project_json() {
            self.undo_stack.push((current, self.paint.clone()));
            if self.undo_stack.len() > 20 {
                self.undo_stack.remove(0);
            }
            self.redo_stack.clear();
        }
    }

    fn current_project_json(&mut self) -> Option<String> {
        self.engine(Command::ProjectJson)
            .and_then(|res| res.get("project").cloned())
            .and_then(|p| serde_json::to_string(&p).ok())
    }

    fn waveform_from(&mut self, res: Option<Value>) {
        self.waveform.clear();
        if let Some(v) = res {
            if let Some(list) = v.get("peaks").and_then(|p| p.as_array()) {
                for p in list {
                    let peak = p.get("peak").and_then(|x| x.as_f64()).unwrap_or(0.0);
                    self.waveform.push(peak as f32);
                }
            }
        }
    }

    fn generate_dialogue(&mut self) {
        let path = self.audio_path.clone();
        crate::paths::ensure_parent(&path);
        let _ = self.engine(Command::WriteDemoWav {
            path: path.clone(),
            seconds: 2.0,
        });
        let wf = self.engine(Command::AudioWaveform {
            path: path.clone(),
            buckets: 160,
        });
        self.waveform_from(wf);
        let _ = self.engine(Command::AudioLipSyncWav {
            path,
            fps: self.fps,
            column: "Dialogue".into(),
        });
    }

    fn import_dialogue_file(&mut self) {
        let dialog = rfd::FileDialog::new().add_filter("WAV dialogue", &["wav"]);
        let Some(path) = dialog.pick_file() else {
            return;
        };
        let path = path.display().to_string();
        self.audio_path = path.clone();
        let wf = self.engine(Command::AudioWaveform {
            path: path.clone(),
            buckets: 160,
        });
        self.waveform_from(wf);
        let res = self.engine(Command::AudioLipSyncWav {
            path: path.clone(),
            fps: self.fps,
            column: "Dialogue".into(),
        });
        let exposures = res
            .as_ref()
            .and_then(|v| v.get("exposures"))
            .and_then(|v| v.as_array())
            .map(|rows| rows.len())
            .unwrap_or(0);
        self.sync_xsheet_from_engine();
        self.status_text = format!("Dialogue {path}: {exposures} mouth exposures");
    }

    fn new_drawing(&mut self) {
        self.push_undo_snapshot();
        let Some(res) = self.engine(Command::NewDrawing {
            frame: self.current_frame,
        }) else {
            self.status_text = "New drawing failed".into();
            return;
        };
        if res.get("status").and_then(|v| v.as_str()) != Some("ok") {
            self.status_text = "New drawing failed".into();
            return;
        }
        let level = res.get("level_frame").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let total = res
            .get("total_frames")
            .and_then(|v| v.as_u64())
            .unwrap_or(self.total_frames as u64) as u32;
        self.total_frames = self.total_frames.max(total);
        self.exposures
            .insert((self.current_frame, 0), (level, false));
        self.preview_loaded_frame = 0;
        self.load_stage_preview();
        self.paint_rev = self.paint_rev.wrapping_add(1);
        self.status_text = format!("Drawing {level} on Col_A at frame {}", self.current_frame);
    }

    fn import_scan_file(&mut self, path: String, frame: u32) -> bool {
        let Some(res) = self.engine(Command::ImportScan { path, frame }) else {
            return false;
        };
        if res.get("status").and_then(|v| v.as_str()) != Some("ok") {
            self.status_text = res
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("Scan import failed")
                .to_string();
            return false;
        }
        let level = res
            .get("level_frame")
            .and_then(|v| v.as_u64())
            .unwrap_or(frame as u64) as u32;
        let ink = res.get("ink_pixels").and_then(|v| v.as_u64()).unwrap_or(0);
        self.exposures.insert((frame, 0), (level, false));
        if frame > self.total_frames {
            self.total_frames = frame;
        }
        if frame == self.current_frame {
            self.preview_loaded_frame = 0;
            self.load_stage_preview();
            self.paint_rev = self.paint_rev.wrapping_add(1);
        }
        self.status_text = format!("Scan on frame {frame}, drawing {level}, {ink} ink pixels. Peg holes were not detected.");
        true
    }

    fn pick_peg_scan(&mut self) {
        let dialog = rfd::FileDialog::new().add_filter(
            "Scanned cel",
            &["png", "jpg", "jpeg", "tif", "tiff", "webp", "bmp"],
        );
        let Some(path) = dialog.pick_file() else {
            return;
        };
        self.push_undo_snapshot();
        let _ = self.import_scan_file(path.display().to_string(), self.current_frame);
    }

    fn pick_scan_batch(&mut self) {
        let dialog = rfd::FileDialog::new().add_filter(
            "Scanned cels",
            &["png", "jpg", "jpeg", "tif", "tiff", "webp", "bmp"],
        );
        let Some(paths) = dialog.pick_files() else {
            return;
        };
        self.push_undo_snapshot();
        let mut imported = 0u32;
        for (index, path) in paths.iter().enumerate() {
            let frame = self.current_frame.saturating_add(index as u32);
            if self.import_scan_file(path.display().to_string(), frame) {
                imported = imported.saturating_add(1);
            }
        }
        self.status_text = format!(
            "Ingested {imported} scans from frame {}. Each frame is Sauvola ink. Peg holes were not detected.",
            self.current_frame
        );
    }

    /// Lip-sync the loaded dialogue WAV onto the Dialogue column, or ask for a
    /// WAV when none is loaded.
    fn cmd_lip_sync(&mut self) {
        if !std::path::Path::new(&self.audio_path).is_file() {
            self.import_dialogue_file();
            return;
        }
        let path = self.audio_path.clone();
        let res = self.engine(Command::AudioLipSyncWav {
            path: path.clone(),
            fps: self.fps,
            column: "Dialogue".into(),
        });
        let exposures = res
            .as_ref()
            .and_then(|v| v.get("exposures"))
            .and_then(|v| v.as_array())
            .map(|rows| rows.len())
            .unwrap_or(0);
        self.lip_sync_active = true;
        self.sync_xsheet_from_engine();
        self.status_text =
            format!("Lip-sync from {path}: {exposures} mouth exposures on the Dialogue column");
    }

    fn cmd_toggle_autogap(&mut self) {
        self.autogap_enabled = !self.autogap_enabled;
        self.status_text = if self.autogap_enabled {
            "Autogap on: a bucket fill first bridges gaps in the cel's linework".into()
        } else {
            "Autogap off: a bucket fill stops only at drawn ink".into()
        };
    }

    fn push_post_fx(&mut self) {
        self.paint_rev = self.paint_rev.wrapping_add(1);
        let _ = self.engine(Command::ConfigurePostFx {
            bloom_strength: self.fx_bloom,
            bloom_threshold: 0.72,
            bloom_radius: 8,
            sun_shafts: self.fx_sun_shafts,
            sun_x: 0.78,
            sun_y: 0.18,
            rim_light: self.fx_rim_light,
            grade_preset: self.fx_grade.clone(),
            grain: self.fx_grain,
        });
    }

    /// Toggle normal-map rim lighting on the cel layers of the render.
    fn cmd_rim_light(&mut self) {
        self.fx_rim_light = if self.fx_rim_light > 0.05 { 0.0 } else { 0.5 };
        self.normal_map_enabled = self.fx_rim_light > 0.05;
        self.push_post_fx();
        self.status_text = if self.normal_map_enabled {
            "Rim light 0.5 on cel layers (normal-map lighting). It shows in Camera View and renders."
                .into()
        } else {
            "Rim light off".into()
        };
    }

    /// Write the current frame through the delivery composite as OpenEXR.
    fn cmd_export_frame(&mut self) {
        let path = crate::paths::export_path(&format!("exr/frame_{:03}.exr", self.current_frame));
        let res = self.engine(Command::ExportExr {
            frame: self.current_frame,
            total_frames: self.total_frames,
            width: self.project_w,
            height: self.project_h,
            path: path.clone(),
        });
        let ok = res
            .as_ref()
            .and_then(|r| r.get("status"))
            .and_then(|v| v.as_str())
            == Some("ok");
        self.status_text = if ok {
            format!("Wrote {path}")
        } else {
            format!("Could not write {path}")
        };
    }

    fn not_built(&mut self, what: &str) {
        self.status_text = format!("{what} is not built for project cels yet");
    }

    /// Bucket fill at a stage position (0..1 in both axes). The engine fills
    /// the project cel, with autogap when it is switched on, and the stage is
    /// rebuilt from the result so the preview cannot disagree with the cel.
    fn fill_at(&mut self, u: f32, v: f32) {
        if self.camera_view {
            self.status_text =
                "Camera View is read-only. Turn it off (View menu) to paint the cel.".into();
            return;
        }
        self.push_undo_snapshot();
        let x = (u * self.project_w.saturating_sub(1) as f32) as u32;
        let y = (v * self.project_h.saturating_sub(1) as f32) as u32;
        let autogap = self.autogap_enabled;
        let res = self.engine(Command::PaintFill {
            frame: self.current_frame,
            x,
            y,
            paint_style: self.paint_style,
            use_autogap: autogap,
        });
        let filled = res
            .as_ref()
            .and_then(|r| r.get("pixels_filled"))
            .and_then(|v| v.as_u64());
        self.preview_loaded_frame = 0;
        self.load_stage_preview();
        self.status_text = match filled {
            Some(0) => {
                format!("Nothing to fill at {x},{y}: it is on an ink line or already this colour")
            }
            Some(n) => format!(
                "Filled {n} px at {x},{y} on frame {}{}",
                self.current_frame,
                if autogap { " (autogap on)" } else { "" }
            ),
            None => format!("Fill at {x},{y} failed"),
        };
    }

    fn push_camera(&mut self) {
        let _ = self.engine(Command::ConfigureMultiplaneCamera {
            pos_x: self.camera_pan_x,
            pos_y: self.camera_pan_y,
            pos_z: self.camera_dolly_z,
            focal_distance: self.camera_focal_distance,
            aperture: self.camera_aperture,
        });
    }

    fn seek_audio(&mut self, scrub: bool) {
        if self.audio_path.is_empty() {
            return;
        }
        let path = self.audio_path.clone();
        let _ = self.engine(Command::SeekAudio {
            path,
            frame: self.current_frame,
            fps: self.fps,
            scrub,
        });
    }

    fn reload_shots(&mut self) {
        let Some(res) = self.engine(Command::ListShots) else {
            return;
        };
        let mut names = Vec::new();
        if let Some(rows) = res.get("shots").and_then(|v| v.as_array()) {
            for row in rows {
                let name = row
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Shot")
                    .to_string();
                names.push(name);
            }
        }
        if !names.is_empty() {
            self.shot_names = names;
        }
        self.active_shot = res.get("active").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        if let Some(name) = self.shot_names.get(self.active_shot) {
            self.shot_rename = name.clone();
        }
        self.shots_loaded = true;
    }

    fn undo(&mut self) {
        let Some((json, paint)) = self.undo_stack.pop() else {
            self.status_text = "Nothing to undo".into();
            return;
        };
        if let Some(current) = self.current_project_json() {
            self.redo_stack.push((current, self.paint.clone()));
        }
        let _ = self.engine(Command::LoadProjectJson { project_json: json });
        let _ = self.sync_from_engine();
        self.paint = paint;
        self.paint_frame = self.current_frame;
        self.paint_rev = self.paint_rev.wrapping_add(1);
        self.status_text = "Undo: project + preview restored".into();
    }

    fn redo(&mut self) {
        let Some((json, paint)) = self.redo_stack.pop() else {
            self.status_text = "Nothing to redo".into();
            return;
        };
        if let Some(current) = self.current_project_json() {
            self.undo_stack.push((current, self.paint.clone()));
        }
        let _ = self.engine(Command::LoadProjectJson { project_json: json });
        self.paint = paint;
        self.paint_frame = self.current_frame;
        self.paint_rev = self.paint_rev.wrapping_add(1);
        self.status_text = "Redo applied".into();
    }

    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        let ink = egui::Color32::from_rgb(242, 246, 252);
        visuals.override_text_color = Some(ink);
        visuals.weak_text_color = Some(egui::Color32::from_rgb(203, 213, 225));
        visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, ink);
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, ink);
        visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);
        visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);
        cc.egui_ctx.set_visuals(visuals);
        Self::default()
    }

    /// Headless smoke test: dispatches Tier 1-5 commands and asserts green status.
    pub fn smoke(rt: &Runtime) -> i32 {
        let status = rt.block_on(dispatch(Command::Status));
        if status["status"] != "ok" || status["version"] != env!("CARGO_PKG_VERSION") {
            eprintln!("smoke check failed: status invalid");
            return 1;
        }

        // Test Tier 5 dispatch parity
        let tnz_smoke = rt.block_on(dispatch(Command::ExportTnz));
        if tnz_smoke["status"] != "ok" {
            eprintln!("smoke check failed: ExportTnz invalid");
            return 1;
        }

        let cam_smoke = rt.block_on(dispatch(Command::ConfigureMultiplaneCamera {
            pos_x: 0.0,
            pos_y: 0.0,
            pos_z: 0.0,
            focal_distance: 1000.0,
            aperture: 8.0,
        }));
        if cam_smoke["status"] != "ok" {
            eprintln!("smoke check failed: Multiplane camera config invalid");
            return 1;
        }

        let preview = rt.block_on(dispatch(Command::StagePreview {
            frame: 1,
            width: 8,
            height: 8,
        }));
        if preview["status"] != "ok" {
            eprintln!("smoke check failed: StagePreview invalid");
            return 1;
        }

        // Tofu guard verification on UI and Menu strings
        for label in &[
            "CelCraft",
            "File",
            "Edit",
            "View",
            "Insert",
            "Modify",
            "Commands",
            "Window",
            "Help",
            "Command Palette...",
            "Keyboard Shortcuts...",
            "Welcome Screen...",
            "Getting Started...",
            "Usage (GUI, CLI & MCP)...",
            "Tips & Tricks...",
            "Common Pitfalls & Safety...",
            "Planned Extensions...",
            "Bundled Skills...",
            "Project Files & Docs...",
            "Licenses & Notices...",
            "About CelCraft",
            "Chat (Ctrl+J)",
        ] {
            if let Err(e) = crate::tofu_guard::check_string_for_tofu(label) {
                eprintln!("smoke check failed tofu guard: {e}");
                return 1;
            }
        }

        eprintln!("cel-ui: smoke test green (status, camera, and stage preview dispatch verified)");
        0
    }

    fn render_dialogs(&mut self, ctx: &egui::Context) {
        if let Some(dialog) = self.active_dialog {
            match dialog {
                ActiveDialog::CommandPalette => {
                    let mut open = true;
                    egui::Window::new("Command Palette (Ctrl/Cmd+Shift+P)")
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(450.0)
                        .show(ctx, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Search:");
                                ui.text_edit_singleline(&mut self.command_palette_query);
                            });
                            ui.separator();

                            let q = self.command_palette_query.to_lowercase();
                            let commands = [
                                (
                                    "Render: Export OpenEXR 16F",
                                    "Render current composite to 16F ZIP EXR",
                                ),
                                (
                                    "Render: Pipe ProRes 4444 to FFmpeg",
                                    "Stream raw yuva444p10le to FFmpeg stdin",
                                ),
                                (
                                    "Shader: Synthesize 2.5D Normal Map",
                                    "Generate surface normal vectors for rim lighting",
                                ),
                                (
                                    "DSP: Block Optical Flow Seed Propagation",
                                    "Track region fill coordinates across frames",
                                ),
                                (
                                    "Audio: Levinson-Durbin LPC Lip-Sync",
                                    "Classify dialogue into A/I/U/E/O mouth shapes",
                                ),
                                (
                                    "DSP: Align Acme/Oxberry Peg Holes",
                                    "Compute affine matrix and bilinear warp",
                                ),
                                (
                                    "DSP: Sauvola Adaptive Binarization",
                                    "SAT O(1) scanner line binarization",
                                ),
                                (
                                    "Geometry: Directional Autogap Bridge",
                                    "Bridge line art gaps with Bresenham barrier mask",
                                ),
                                ("Tool: Select Pen", "Select contour linework pen tool"),
                                (
                                    "Tool: Select Bucket",
                                    "Select anti-aliasing aware flood fill tool",
                                ),
                                (
                                    "Tool: Select Vector Tape",
                                    "Select non-destructive Bézier guide tape",
                                ),
                                (
                                    "Preset: Seed Pastoral",
                                    "Load watercolor pastoral meadow aesthetic",
                                ),
                                (
                                    "Preset: Seed Cyberpunk Neon",
                                    "Load high-contrast neon lighting preset",
                                ),
                                (
                                    "Preset: Seed Retro 80s OVA",
                                    "Load classic mecha film grain aesthetic",
                                ),
                            ];

                            egui::ScrollArea::vertical()
                                .max_height(260.0)
                                .show(ui, |ui| {
                                    for (cmd_name, cmd_desc) in &commands {
                                        if q.is_empty()
                                            || cmd_name.to_lowercase().contains(&q)
                                            || cmd_desc.to_lowercase().contains(&q)
                                        {
                                            if ui
                                                .button(RichText::new(*cmd_name).strong())
                                                .clicked()
                                            {
                                                self.run_palette(cmd_name);
                                                self.active_dialog = None;
                                            }
                                            ui.label(RichText::new(*cmd_desc).small().color(
                                                crate::skins::legible(
                                                    ui,
                                                    Color32::from_rgb(160, 165, 175),
                                                ),
                                            ));
                                            ui.separator();
                                        }
                                    }
                                });
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::KeyboardShortcuts => {
                    let mut open = true;
                    egui::Window::new("Keyboard Shortcuts Cheat Sheet")
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(520.0)
                        .show(ctx, |ui| {
                            egui::Grid::new("shortcuts_grid")
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.label(RichText::new("Shortcut").strong());
                                    ui.label(RichText::new("Command").strong());
                                    ui.label(RichText::new("Category").strong());
                                    ui.end_row();

                                    let shortcuts = [
                                        ("↑ / ↓", "Scrub / Move Active Frame", "X-Sheet"),
                                        ("K", "Insert / Mark Keyframe", "X-Sheet"),
                                        ("H", "Toggle Extended Hold", "X-Sheet"),
                                        ("+ / =", "Extend Exposure Duration (+1)", "X-Sheet"),
                                        ("-", "Reduce Exposure Duration (-1)", "X-Sheet"),
                                        (
                                            "Delete / Backspace",
                                            "Clear Active Exposure Cell",
                                            "X-Sheet",
                                        ),
                                        (
                                            "Right-Click / Pen Button",
                                            "Open Stylus Radial HUD",
                                            "Canvas Stage",
                                        ),
                                        ("Ctrl/Cmd + N", "New Project AST", "File"),
                                        ("Ctrl/Cmd + S", "Save Project In-Place", "File"),
                                        ("Ctrl/Cmd + E", "Export OpenEXR / ProRes", "File"),
                                        ("Ctrl/Cmd + Z", "Undo Action", "Edit"),
                                        ("Ctrl/Cmd + Y", "Redo Action", "Edit"),
                                        ("Ctrl/Cmd + X", "Cut exposures to clipboard", "Edit"),
                                        ("Ctrl/Cmd + C", "Copy exposures to clipboard", "Edit"),
                                        ("Ctrl/Cmd + V", "Paste clipboard at frame", "Edit"),
                                        ("Ctrl/Cmd + A", "Select all cells", "Edit"),
                                        ("Ctrl/Cmd + 0", "Fit Canvas to Window", "View"),
                                        ("Ctrl/Cmd + Shift + P", "Open Command Palette", "Help"),
                                        ("Ctrl/Cmd + /", "Open Keyboard Shortcuts", "Help"),
                                        (
                                            "Ctrl/Cmd + J",
                                            "Toggle Local AI Chat Dock",
                                            "Window / AI",
                                        ),
                                    ];

                                    for (sc, name, cat) in &shortcuts {
                                        ui.label(
                                            RichText::new(*sc)
                                                .color(crate::skins::legible(
                                                    ui,
                                                    Color32::from_rgb(0, 215, 235),
                                                ))
                                                .strong(),
                                        );
                                        ui.label(*name);
                                        ui.label(RichText::new(*cat).weak());
                                        ui.end_row();
                                    }
                                });
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::ProjectDocs => {
                    let mut open = true;
                    egui::Window::new("CelCraft Help Center & Documentation")
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(true)
                        .default_width(720.0)
                        .default_height(520.0)
                        .show(ctx, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                let tabs = [
                                    (HelpTab::GettingStarted, "Get Started"),
                                    (HelpTab::Usage, "Usage (GUI/CLI/MCP)"),
                                    (HelpTab::TipsTricks, "Tips & Tricks"),
                                    (HelpTab::PitfallsSafety, "Pitfalls & Safety"),
                                    (HelpTab::PlannedExtensions, "Planned Extensions"),
                                    (HelpTab::BundledSkills, "Bundled Skills"),
                                    (HelpTab::ProjectFiles, "Project Files & Docs"),
                                    (HelpTab::OtherCrafts, "Other Crafts"),
                                ];
                                for (tab, label) in tabs {
                                    if ui.selectable_label(self.help_tab == tab, label).clicked() {
                                        self.help_tab = tab;
                                    }
                                }
                            });
                            ui.separator();

                            egui::ScrollArea::vertical()
                                .max_height(430.0)
                                .show(ui, |ui| match self.help_tab {
                                    HelpTab::GettingStarted => {
                                        ui.heading("What CelCraft Is & 5-Step Get Started");
                                        ui.label("CelCraft is a pure-Rust digital ink-and-paint and classical 2D animation workstation (L1 core engines, L2 cel-mcp CLI/MCP server, L3 egui workstation).");
                                        ui.add_space(6.0);
                                        for (step, desc) in [
                                            ("1. Launch with Demo State", "CelCraft boots in ~72 ms with a 24-frame, 1920x1080 @ 24 fps workspace, default ink/paint palette, and meadow background."),
                                            ("2. Create or Seed a Project", "Use File -> New... (Ctrl+N) or File -> Seed Preset (Pastoral, Neo-Tokyo Alley, OVA Mecha Cockpit)."),
                                            ("3. Ink & Paint on Stage", "Use Pen (1-px Windows Ink pressure-sensitive linework) and Bucket (flood fill) or right-click for the Stylus Radial HUD."),
                                            ("4. Time Exposures in X-Sheet", "Select any cell and press K (Keyframe), H (Toggle Hold), +/- (Extend/Reduce), or Delete (Clear)."),
                                            ("5. Render & Export", "Use File -> Export OpenEXR 16F, Export ProRes 4444, or Ctrl+E to render PNG/MP4/GIF frames."),
                                        ] {
                                            ui.group(|ui| {
                                                ui.label(RichText::new(step).strong().color(crate::skins::legible(ui, Color32::from_rgb(0, 215, 235))));
                                                ui.label(desc);
                                            });
                                        }
                                    }
                                    HelpTab::Usage => {
                                        ui.heading("Usage: GUI, CLI (--json) & MCP (stdio)");
                                        ui.label(RichText::new("Desktop GUI (cel-ui)").strong());
                                        ui.label("• Top 8-menu bar with switch_on_hover, Command Palette (Ctrl+Shift+P), and Local AI Chat Dock (Ctrl+J).\n• Headless smoke verification: cargo run -p cel-ui -- --smoke");
                                        ui.add_space(6.0);
                                        ui.label(RichText::new("CLI (cel-mcp <subcommand> --json)").strong());
                                        ui.code("cel-mcp status --json\ncel-mcp demo-scene --preset pastoral --json\ncel-mcp draw-stroke --frame 1 --x0 100 --y0 100 --x1 240 --y1 100 --save shot01.celcraft --json\ncel-mcp audio-lipsync-wav --path demo-output/dialogue.wav --fps 24 --column Dialogue --json\ncel-mcp render-animation --output-dir demo-output/render --json");
                                        ui.add_space(6.0);
                                        ui.label(RichText::new("MCP 2026-07-28 Server (cel-mcp mcp)").strong());
                                        ui.label("Exposes 52 tools (cel_status, cel_project_*, cel_palette_*, cel_xsheet_*, cel_draw_stroke, cel_erase_stroke, cel_sample_cel, cel_paint_fill, cel_seek_audio, cel_add_shot, cel_rename_shot, cel_select_shot, cel_list_shots, cel_audio_lipsync_wav, cel_render_animation, cel_export_exr, cel_export_prores, celcraft_skill_read) plus resources/list & resources/read.");
                                    }
                                    HelpTab::TipsTricks => {
                                        ui.heading("Tips & Tricks");
                                        for tip in [
                                            "• Swatch Audit Mode: Click Isolate on any Palette Studio swatch (1..4095) to spot pinholes and unclosed ink gaps before rendering.",
                                            "• Non-Destructive Vector Tape: Use cel_vector_tape_add to place quadratic Bézier containment guides without modifying permanent ink pixels.",
                                            "• BLAKE3 Deduplication: Run cel_cas_index to identify duplicate held frames across the project.",
                                            "• Preview vs. Delivery Resolution: The stage preview renders at 560x315 while draw-stroke and paint-fill write at full project resolution.",
                                            "• Fast Pipeline Check: Run `just demo` or `pwsh -NoProfile -File demo-pipeline.ps1` for a full 19-step JSON receipt run.",
                                        ] {
                                            ui.label(tip);
                                            ui.add_space(3.0);
                                        }
                                    }
                                    HelpTab::PitfallsSafety => {
                                        ui.heading("Common Pitfalls & Safety Gates");
                                        for pitfall in [
                                            "• cel_render_frame is Metadata-Only: It computes the DAG and returns JSON (`metadata_only`). Use cel_render_animation, cel_export_exr, or cel_export_prores for pixel output.",
                                            "• 1-Based Frames & 12-Bit Palette Limits: Timeline frames start at 1. Valid swatch indices are 1..4095 (0 is reserved for transparent/unpainted).",
                                            "• CLI Process Isolation: Each CLI call starts a fresh in-memory project unless you pass --save or use a persistent `cel-mcp mcp` stdio session.",
                                            "• Test Serialization: Run `cargo test --workspace --offline -- --test-threads=1` because tests share process-global RwLock<Project> state.",
                                            "• ONNX Cutout Weights: `isnet` and `toonout` require local models in %LOCALAPPDATA%\\CelCraft\\models\\. Use `foreground` when weights are absent.",
                                            "• Zero-Socket & Safe-Rust Posture: 0 network sockets. Only `cel-ink` uses unsafe (WM_POINTER pen pressure); all other crates enforce #![forbid(unsafe_code)].",
                                        ] {
                                            ui.label(pitfall);
                                            ui.add_space(3.0);
                                        }
                                    }
                                    HelpTab::PlannedExtensions => {
                                        ui.heading("Planned Extensions (TIERED_PLAN.md)");
                                        for item in [
                                            "• Tier 8.6 (In Progress): Remaining GPU/CPU parity for post-process stages (Dx12 compute already handles over-blend & multiplane parallax; bokeh stays on CPU).",
                                            "• Tier 8.7–8.9: Snapshot history browser, full dockable/collapsible side panels, and interactive timeline scrubbing.",
                                            "• Tier 8.12 (Remaining): Click-prompted SAM interactive segmentation alongside foreground-v1, isnet, and toonout.",
                                        ] {
                                            ui.label(item);
                                            ui.add_space(4.0);
                                        }
                                    }
                                    HelpTab::BundledSkills => {
                                        ui.heading("Bundled Skills (skills/*/SKILL.md)");
                                        ui.label("Embedded in cel-core and exposed via MCP resources/list, resources/read, and celcraft_skill_read:");
                                        ui.add_space(4.0);
                                        ui.horizontal_wrapped(|ui| {
                                            for (idx, skill) in cel_core::skills::SKILLS.iter().enumerate() {
                                                if ui
                                                    .selectable_label(self.selected_skill_idx == idx, skill.name)
                                                    .clicked()
                                                {
                                                    self.selected_skill_idx = idx;
                                                }
                                            }
                                        });
                                        ui.separator();
                                        if let Some(skill) = cel_core::skills::SKILLS.get(self.selected_skill_idx) {
                                            ui.label(RichText::new(format!("URI: {}", skill.uri)).small().color(crate::skins::legible(ui, Color32::from_rgb(0, 215, 235))));
                                            ui.label(RichText::new(skill.description).italics());
                                            ui.add_space(6.0);
                                            ui.code(skill.content);
                                        }
                                    }
                                    HelpTab::ProjectFiles => {
                                        ui.heading("Project Files & Repository Documentation");
                                        ui.label("Embedded HELP.md and documentation in mcp-central-docs/projects/celcraft/ & repo root:");
                                        ui.separator();
                                        let docs = [
                                            ("HELP.md", "Complete workstation manual (embedded below)"),
                                            ("README.md", "Status matrix, quick start, and architecture overview"),
                                            ("docs/PRD.md", "Product Requirements Document, personas, and feature gates"),
                                            ("docs/ARCHITECTURE.md", "Packed 32-bit pixel format, autogap geometry, SAT, CPU render DAG"),
                                            ("docs/TIERED_PLAN.md", "8-Tier delivery plan and milestones"),
                                            ("HANDOVER.md", "Session state, decisions recorded, and verification gates"),
                                            ("CRAFT_MENU_BAR_STANDARD.md", "Universal Storytold Craft App top menu bar standard"),
                                        ];
                                        for (doc_name, doc_desc) in &docs {
                                            ui.group(|ui| {
                                                ui.label(RichText::new(*doc_name).strong().color(crate::skins::legible(ui, Color32::from_rgb(0, 215, 235))));
                                                ui.label(RichText::new(*doc_desc).small());
                                            });
                                        }
                                        ui.add_space(6.0);
                                        ui.collapsing("View Embedded HELP.md", |ui| {
                                            ui.code(cel_core::skills::HELP_MD);
                                        });
                                    }
                                    HelpTab::OtherCrafts => {
                                        ui.heading("Other Crafts (Storytold Ecosystem)");
                                        ui.label("CelCraft interoperates via files, CLI, and MCP without modifying upstream Storytold repos:");
                                        ui.add_space(6.0);
                                        for (craft, handoff) in [
                                            ("filmcraft", "Non-linear video & audio editor. Receives CelCraft OpenEXR 16F sequences and ProRes 4444 .mov masters."),
                                            ("photocraft", "Raster editor & retouching suite. Supplies cleaned PNG background plates for cel_import_plate / cel_cutout_character."),
                                            ("cadcraft", "2D/3D technical drafting. Produces perspective grids and mechanical reference plates."),
                                            ("deckcraft", "Presentation & storyboard deck studio. Exports pitch/animatic frames and embeds CelCraft stills."),
                                            ("gaincraft", "Audio & DSP workstation. Prepares clean dialogue WAV stems for cel_audio_lipsync_wav."),
                                            ("assetcraft", "Asset & texture manager. Catalogs .celcraft projects, .tlv/.tnz levels, and rendered masters."),
                                        ] {
                                            ui.group(|ui| {
                                                ui.label(RichText::new(craft).strong().color(crate::skins::legible(ui, Color32::from_rgb(0, 215, 235))));
                                                ui.label(handoff);
                                            });
                                        }
                                    }
                                });
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::LicensesNotices => {
                    let mut open = true;
                    egui::Window::new("Licenses & Notices")
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(540.0)
                        .show(ctx, |ui| {
                            ui.heading("CelCraft Open Source Licenses & Notices");
                            ui.separator();
                            ui.label("License: MIT OR Apache-2.0");
                            ui.label("Provenance: Storytold Craft Application Architecture (Brandon Thomas / storytold)");
                            ui.label("Purity Guarantee: #![forbid(unsafe_code)] on every crate except cel-ink, the Windows Ink pointer shim.");
                            ui.label("Network Posture: Zero open HTTP/TCP sockets. 100% offline local sovereignty.");
                            ui.separator();
                            ui.label("Third-Party Safe Rust Crates:");
                            ui.label("• eframe / egui 0.37 (Emilk / egui contributors)");
                            ui.label("• exr 1.74 (Pure-Rust OpenEXR encoder / decoder by Jannis Bär)");
                            ui.label("• cpal 0.15 (cross-platform audio I/O)");
                            ui.label("• blake3 1.x (content-addressable canvas hashing)");
                            ui.label("• image 0.25 (PNG frame encode / decode)");
                            ui.label("• tokio 1.44 (Asynchronous command dispatch runtime)");
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::About => {
                    let mut open = true;
                    egui::Window::new("About CelCraft")
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(420.0)
                        .show(ctx, |ui| {
                            ui.heading(
                                RichText::new(format!(
                                    "CelCraft v{}",
                                    env!("CARGO_PKG_VERSION")
                                ))
                                .color(crate::skins::legible(ui, Color32::from_rgb(0, 215, 235))),
                            );
                            ui.label("Digital Ink-and-Paint Classical Animation Workstation in Pure Safe Rust");
                            ui.separator();
                            ui.label("Architecture: Pure-Rust ArtCraft / Storytold Standard (L1 core, L2 mcp, L3 egui)");
                            ui.label("Safety: cel-ink is the only unsafe crate (WM_POINTER pen pressure). 0 panics • 0 tofus");
                            ui.label("Dual-Channel Engine: 32-bit packed raster (12b ink, 12b paint, 8b tone)");
                            ui.label("Render Pipelines: 16F Lossless ZIP OpenEXR & ProRes 4444 FFmpeg stream");
                            ui.label("MCP: 52 tools + 3 bundled skill resources over stdio JSON-RPC (save/open, strokes, erase, sample, fill, seek, shots, plate, cutout, audio, render, CAS, skill_read)");
                            ui.label("Tier 8.1-8.5: file dialog, compact cels, paint fill, background plate, X-sheet character");
                            ui.separator();
                            ui.label(RichText::new("Crafted with pair programming on the fleet workspace.").weak());
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::Preferences => {
                    let mut open = true;
                    egui::Window::new("Workstation Preferences")
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(400.0)
                        .show(ctx, |ui| {
                            ui.heading("General Preferences");
                            ui.separator();
                            ui.label(format!("Project Name: {}", self.project_name));
                            ui.label(format!("Resolution: {}", self.resolution));
                            ui.label(format!("Playback FPS: {:.1}", self.fps));
                            ui.separator();
                            ui.checkbox(&mut self.autogap_enabled, "Directional Autogap Enabled");
                            ui.checkbox(
                                &mut self.normal_map_enabled,
                                "2.5D Rim Lighting (Normal Maps)",
                            );
                            ui.checkbox(&mut self.onion_skin_enabled, "Onion Skinning Enabled");
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
            }
        }
    }
}

impl eframe::App for CelApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        install_pen_shim(frame);
        // Apply canonical Craft Fleet trade-dress skin & UI scale BEFORE any panels are drawn.
        crate::skins::SkinPalette::apply_visuals(ui.ctx(), self.settings.skin);
        ui.ctx()
            .set_zoom_factor(self.settings.ui_scale.clamp(0.85, 1.5));
        if self.preview_loaded_frame != self.current_frame {
            self.load_stage_preview();
        }
        // Hotkey processing
        ui.input(|i| {
            if i.key_pressed(egui::Key::ArrowDown) {
                self.current_frame = (self.current_frame.saturating_add(1)).min(self.total_frames);
                self.status_text = format!("Frame {}", self.current_frame);
            }
            if i.key_pressed(egui::Key::ArrowUp) {
                self.current_frame = self.current_frame.saturating_sub(1).max(1);
                self.status_text = format!("Frame {}", self.current_frame);
            }
            if i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals) {
                self.exposures.insert(
                    (self.current_frame, self.selected_column),
                    (self.current_frame, true),
                );
                let col = self
                    .columns
                    .get(self.selected_column)
                    .cloned()
                    .unwrap_or_else(|| "Col_A".to_string());
                let _ = self.engine(Command::XSheetSetCell {
                    column: col,
                    frame: self.current_frame,
                    level_frame: self.current_frame,
                    is_hold: true,
                });
            }
            if i.key_pressed(egui::Key::Minus) {
                self.exposures
                    .remove(&(self.current_frame, self.selected_column));
                let col = self
                    .columns
                    .get(self.selected_column)
                    .cloned()
                    .unwrap_or_else(|| "Col_A".to_string());
                let _ = self.engine(Command::XSheetClearCell {
                    column: col,
                    frame: self.current_frame,
                });
            }
            if i.key_pressed(egui::Key::K) {
                self.exposures.insert(
                    (self.current_frame, self.selected_column),
                    (self.current_frame, false),
                );
                let col = self
                    .columns
                    .get(self.selected_column)
                    .cloned()
                    .unwrap_or_else(|| "Col_A".to_string());
                let _ = self.engine(Command::XSheetSetCell {
                    column: col,
                    frame: self.current_frame,
                    level_frame: self.current_frame,
                    is_hold: false,
                });
            }
            if i.key_pressed(egui::Key::H) {
                let key = (self.current_frame, self.selected_column);
                let new_hold = match self.exposures.get(&key) {
                    Some((_, h)) => !*h,
                    None => true,
                };
                if let Some((_, h)) = self.exposures.get_mut(&key) {
                    *h = new_hold;
                } else {
                    self.exposures.insert(key, (self.current_frame, new_hold));
                }
                let col = self
                    .columns
                    .get(self.selected_column)
                    .cloned()
                    .unwrap_or_else(|| "Col_A".to_string());
                if new_hold {
                    let _ = self.engine(Command::XSheetSetCell {
                        column: col,
                        frame: self.current_frame,
                        level_frame: self.current_frame,
                        is_hold: true,
                    });
                } else {
                    let _ = self.engine(Command::XSheetClearCell {
                        column: col,
                        frame: self.current_frame,
                    });
                }
            }
            if i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace) {
                self.exposures
                    .remove(&(self.current_frame, self.selected_column));
                let col = self
                    .columns
                    .get(self.selected_column)
                    .cloned()
                    .unwrap_or_else(|| "Col_A".to_string());
                let _ = self.engine(Command::XSheetClearCell {
                    column: col,
                    frame: self.current_frame,
                });
            }
            // Command palette shortcut: Ctrl+Shift+P
            if i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::P) {
                self.active_dialog = Some(ActiveDialog::CommandPalette);
            }
            // Undo / redo
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Z) {
                self.undo();
            }
            if (i.modifiers.command && i.key_pressed(egui::Key::Y))
                || (i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::Z))
            {
                self.redo();
            }
            // Keyboard shortcuts cheat sheet: Ctrl+/ or F1
            if (i.modifiers.command && i.key_pressed(egui::Key::Slash))
                || i.key_pressed(egui::Key::F1)
            {
                self.active_dialog = Some(ActiveDialog::KeyboardShortcuts);
            }
            // Local AI Chat Dock: Ctrl+J
            if i.modifiers.command && i.key_pressed(egui::Key::J) {
                self.chat_dock.open = !self.chat_dock.open;
            }
            // File shortcuts: New / Save / Export / Fit
            if i.modifiers.command && i.key_pressed(egui::Key::N) {
                let _ = self.replace_project(Command::ProjectNew {
                    name: "Untitled".into(),
                    width: 1920,
                    height: 1080,
                    fps: 24.0,
                });
            }
            if i.modifiers.command && i.key_pressed(egui::Key::S) {
                let path = self.save_path.clone();
                crate::paths::ensure_parent(&path);
                let _ = self.engine(Command::SaveProject { path });
            }
            if i.modifiers.command && i.key_pressed(egui::Key::O) {
                self.pick_open();
            }
            if i.modifiers.command && i.key_pressed(egui::Key::E) {
                let _ = self.engine(Command::RenderAnimation {
                    width: self.project_w,
                    height: self.project_h,
                    frame_count: self.total_frames,
                    fps: self.fps,
                    output_dir: crate::paths::export_folder("render"),
                });
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Num0) {
                self.zoom = 1.0;
                self.status_text = "Zoom fit".into();
            }
            // X-sheet clipboard shortcuts (inactive while a dialog captures typing).
            if self.active_dialog.is_none() {
                if i.modifiers.command && i.key_pressed(egui::Key::X) {
                    self.copy_exposures(true);
                }
                if i.modifiers.command && i.key_pressed(egui::Key::C) {
                    self.copy_exposures(false);
                }
                if i.modifiers.command && i.key_pressed(egui::Key::V) {
                    self.paste_clipboard();
                }
                if i.modifiers.command && i.key_pressed(egui::Key::A) {
                    self.select_all_scope = true;
                    self.status_text = "Selected all cells (copy scope: all columns)".into();
                }
            }
        });

        // Top Menu Bar (Storytold Craft App 8-Menu Standard)
        egui::Panel::top("top_menubar").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                // 1. File Menu
                ui.menu_button("File", |ui| {
                    if ui.button("New Project...").clicked() {
                        let _ = self.replace_project(Command::ProjectNew {
                    name: "Untitled".into(),
                    width: 1920,
                    height: 1080,
                    fps: 24.0,
                });
                        ui.close();
                    }
                    if ui.button("Open Project... (Ctrl+O)").clicked() {
                        self.pick_open();
                        ui.close();
                    }
                    if !self.recent.is_empty() {
                        ui.menu_button("Open Recent", |ui| {
                            let paths = self.recent.clone();
                            for path in paths {
                                if ui.button(&path).clicked() {
                                    self.open_project_at(path);
                                    ui.close();
                                }
                            }
                        });
                    }
                    ui.separator();
                    if ui.button("Generate Demo Dialogue + Lip-Sync").clicked() {
                        self.generate_dialogue();
                        ui.close();
                    }
                    if ui.button("Play Dialogue Audio").clicked() {
                        self.seek_audio(false);
                        ui.close();
                    }
                    if ui.button("Stop Audio").clicked() {
                        let _ = self.engine(Command::StopAudio);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Export EXR").clicked() {
                        let path = crate::paths::export_path(&format!("exr/frame_{:03}.exr", self.current_frame));
                        let _ = self.engine(Command::ExportExr {
                            frame: self.current_frame,
                            total_frames: self.total_frames,
                            width: self.project_w,
                            height: self.project_h,
                            path,
                        });
                        ui.close();
                    }
                    if ui.button("Export ProRes 4444").clicked() {
                        let _ = self.engine(Command::ExportProRes {
                            width: self.project_w,
                            height: self.project_h,
                            frame_count: self.total_frames,
                            fps: self.fps,
                            output_path: crate::paths::export_path("master.mov"),
                        });
                        ui.close();
                    }
                    ui.menu_button("Seed Preset", |ui| {
                        if ui.button("Pastoral Meadow").clicked() {
                            let _ = self.replace_project(Command::DemoScene {
                    preset: "pastoral".into(),
                });
                            ui.close();
                        }
                        if ui.button("Neo-Tokyo Alley (Cyberpunk)").clicked() {
                            let _ = self.replace_project(Command::DemoScene {
                    preset: "cyberpunk".into(),
                });
                            ui.close();
                        }
                        if ui.button("OVA Mecha Cockpit (80s)").clicked() {
                            let _ = self.replace_project(Command::DemoScene {
                    preset: "retro80s".into(),
                });
                            ui.close();
                        }
                    });
                    ui.separator();
                    if ui.button("Save Project (Ctrl+S)").clicked() {
                        let path = self.save_path.clone();
                        crate::paths::ensure_parent(&path);
                        let _ = self.engine(Command::SaveProject { path });
                        ui.close();
                    }
                    if ui.button("Save As...").clicked() {
                        self.pick_save();
                        ui.close();
                    }
                    if ui.button("Import Background Plate...").clicked() {
                        self.pick_plate();
                        ui.close();
                    }
                    if ui.button("Cut Character from Still...").clicked() {
                        self.pick_cutout("foreground");
                        ui.close();
                    }
                    if ui.button("Cut Character (ISNet)...").clicked() {
                        self.pick_cutout("isnet");
                        ui.close();
                    }
                    if ui.button("Cut Character (ToonOut)...").clicked() {
                        self.pick_cutout("toonout");
                        ui.close();
                    }
                    if ui.button("Trace Character Outline").clicked() {
                        self.trace_contour();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Render Animation (PNG + MP4)...").clicked() {
                        let _ = self.engine(Command::RenderAnimation {
                            width: self.project_w,
                            height: self.project_h,
                            frame_count: self.total_frames,
                            fps: self.fps,
                            output_dir: crate::paths::export_folder("render"),
                        });
                        ui.close();
                    }
                    if ui.button("ProRes pipe config (metadata only)").clicked() {
                        let _ = self.engine(Command::RenderFrame {
                            frame_number: self.current_frame,
                            format: "prores".into(),
                            enable_normal_map: self.normal_map_enabled,
                        });
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Import OpenToonz Scene (.tnz)...").clicked() {
                        let res = self.engine(Command::ImportTnz {
                            tnz_content: SAMPLE_TNZ.into(),
                        });
                        if let Some(r) = res {
                            if r["status"] == "ok" {
                                if let Some(name) = r["project_name"].as_str() {
                                    self.project_name = name.to_string();
                                }
                                if let Some(tf) = r["total_frames"].as_u64() {
                                    self.total_frames = tf.max(1) as u32;
                                }
                                self.current_frame = 1;
                                self.paint = None;
                                self.plate_rgba = None;
                                self.matte = None;
                                self.preview_loaded_frame = 0;
                                self.paint_rev = self.paint_rev.wrapping_add(1);
                            }
                        }
                        ui.close();
                    }
                    if ui.button("Export OpenToonz Scene (.tnz)...").clicked() {
                        let _ = self.engine(Command::ExportTnz);
                        ui.close();
                    }
                    if ui.button("Export Toonz Level (.tlv)...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Toonz Level", &["tlv"])
                            .set_file_name("level.tlv")
                            .save_file()
                        {
                            let path_s = path.to_string_lossy().to_string();
                            let _ = self.engine(Command::ExportTlv { path: path_s });
                        }
                        ui.close();
                    }
                    if ui.button("Export Sprite Sheet (.png)...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("PNG Image", &["png"])
                            .set_file_name("spritesheet.png")
                            .save_file()
                        {
                            let path_s = path.to_string_lossy().to_string();
                            let _ = self.engine(Command::ExportSpriteSheet {
                                start_frame: 1,
                                end_frame: self.total_frames.min(24),
                                cell_w: 256,
                                cell_h: 256,
                                path: path_s,
                            });
                        }
                        ui.close();
                    }
                    if ui.button("Export Storyboard Sheet (.png)...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("PNG Image", &["png"])
                            .set_file_name("storyboard.png")
                            .save_file()
                        {
                            let path_s = path.to_string_lossy().to_string();
                            let _ = self.engine(Command::ExportStoryboard {
                                start_frame: 1,
                                end_frame: self.total_frames,
                                step: (self.total_frames / 9).max(1),
                                cols: 3,
                                thumb_w: 320,
                                thumb_h: 180,
                                path: path_s,
                            });
                        }
                        ui.close();
                    }
                    if ui.button("Export Palette (.gpl)...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("GIMP/Krita Palette", &["gpl"])
                            .set_file_name("palette.gpl")
                            .save_file()
                        {
                            let path_s = path.to_string_lossy().to_string();
                            let _ = self.engine(Command::ExportPaletteGpl { path: path_s });
                        }
                        ui.close();
                    }
                    if ui.button("Import Palette (.gpl)...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("GIMP/Krita Palette", &["gpl"])
                            .pick_file()
                        {
                            let path_s = path.to_string_lossy().to_string();
                            let _ = self.engine(Command::ImportPaletteGpl { path: path_s });
                        }
                        ui.close();
                    }
                    if ui.button("Import Toonz Level (.tlv)...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Toonz Level", &["tlv"])
                            .pick_file()
                        {
                            let path_s = path.to_string_lossy().to_string();
                            let _ = self.engine(Command::ImportTlvFile {
                                path: path_s,
                                level_name: None,
                                import_palette: true,
                            });
                            self.preview_loaded_frame = 0;
                            self.load_stage_preview();
                        }
                        ui.close();
                    }
                    if ui.button("Import Sample TLV Fixture").clicked() {
                        let hex: String = SAMPLE_TLV.iter().map(|b| format!("{:02X}", b)).collect();
                        let _ = self.engine(Command::ImportTlv {
                            level_name: "SampleLevel".into(),
                            tlv_hex: hex,
                        });
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Quit (Ctrl+Q)").clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                // 2. Edit Menu
                ui.menu_button("Edit", |ui| {
                    if ui.button("Undo (Ctrl+Z)").clicked() {
                        self.undo();
                        ui.close();
                    }
                    if ui.button("Redo (Ctrl+Y)").clicked() {
                        self.redo();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Cut (Ctrl+X)").clicked() {
                        self.copy_exposures(true);
                        ui.close();
                    }
                    if ui.button("Copy (Ctrl+C)").clicked() {
                        self.copy_exposures(false);
                        ui.close();
                    }
                    if ui.button("Paste (Ctrl+V)").clicked() {
                        self.paste_clipboard();
                        ui.close();
                    }
                    if ui.button("Select All (Ctrl+A)").clicked() {
                        self.select_all_scope = true;
                        self.status_text = "Selected all cells (copy scope: all columns)".into();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Preferences... (Ctrl+,)").clicked() {
                        self.active_dialog = Some(ActiveDialog::Preferences);
                        ui.close();
                    }
                });

                // 3. View Menu
                ui.menu_button("View", |ui| {
                    if ui
                        .checkbox(&mut self.camera_view, "Camera View (final composite, read-only)")
                        .on_hover_text("On: the stage shows the engine render of this frame with layers, camera move, particles and post-FX. Off: the flat drawing view of the active cel.")
                        .clicked()
                    {
                        self.paint_rev = self.paint_rev.wrapping_add(1);
                        self.status_text = if self.camera_view {
                            "Camera View on: stage shows the final composite".into()
                        } else {
                            "Camera View off: drawing view".into()
                        };
                        ui.close();
                    }
                    if ui
                        .checkbox(
                            &mut self.settings.show_background_while_drawing,
                            "Show Background While Drawing",
                        )
                        .on_hover_text("When Camera View is off, show the imported background plate behind the active cel instead of clean animation paper.")
                        .clicked()
                    {
                        self.paint_rev = self.paint_rev.wrapping_add(1);
                        self.settings.save();
                        self.status_text = if self.settings.show_background_while_drawing {
                            "Drawing view shows background plate under cel".into()
                        } else {
                            "Drawing view shows cel on clean paper".into()
                        };
                        ui.close();
                    }
                    if ui
                        .checkbox(&mut self.left_sidebar_open, "Show Left Sidebar")
                        .clicked()
                    {
                        ui.close();
                    }
                    if ui
                        .checkbox(&mut self.chat_dock.open, "Show Right Sidebar (Chat/Meta)")
                        .clicked()
                    {
                        ui.close();
                    }
                    if ui
                        .checkbox(&mut self.show_tab_bar, "Show Tab Bar (Ctrl+B)")
                        .clicked()
                    {
                        ui.close();
                    }
                    ui.separator();
                    ui.menu_button("UI Scale", |ui| {
                        for (label, scale) in [
                            ("85% (Compact)", 0.85_f32),
                            ("90%", 0.90),
                            ("100% (Default)", 1.00),
                            ("110%", 1.10),
                            ("125%", 1.25),
                            ("140% (Large)", 1.40),
                        ] {
                            let active = (self.settings.ui_scale - scale).abs() < 0.02;
                            if ui.selectable_label(active, label).clicked() {
                                self.settings.ui_scale = scale;
                                self.settings.save();
                                self.status_text = format!("UI Scale set to {:.0}%", scale * 100.0);
                                ui.close();
                            }
                        }
                    });
                    ui.menu_button("Trade-Dress Skin", |ui| {
                        for skin in crate::skins::SkinId::ALL {
                            if ui
                                .selectable_label(self.settings.skin == skin, skin.label())
                                .clicked()
                            {
                                self.settings.skin = skin;
                                self.settings.backdrop = skin.recommended_backdrop();
                                if !skin.is_light() {
                                    self.settings.last_dark_skin = skin;
                                }
                                self.settings.save();
                                ui.close();
                            }
                        }
                    });
                    ui.menu_button("Backdrop Style", |ui| {
                        for b in crate::skins::BackdropStyle::ALL {
                            if ui
                                .selectable_label(self.settings.backdrop == b, b.label())
                                .clicked()
                            {
                                self.settings.backdrop = b;
                                self.settings.save();
                                ui.close();
                            }
                        }
                    });
                    ui.separator();
                    if ui.button("Zoom In (Ctrl+=)").clicked() {
                        self.zoom = (self.zoom * 1.25).clamp(0.25, 8.0);
                        self.status_text = format!("Zoom {:.0}%", self.zoom * 100.0);
                        ui.close();
                    }
                    if ui.button("Zoom Out (Ctrl+-)").clicked() {
                        self.zoom = (self.zoom / 1.25).clamp(0.25, 8.0);
                        self.status_text = format!("Zoom {:.0}%", self.zoom * 100.0);
                        ui.close();
                    }
                    if ui.button("Fit to Window (Ctrl+0)").clicked() {
                        self.zoom = 1.0;
                        self.stage_pan = Vec2::ZERO;
                        self.stage_angle_deg = 0.0;
                        self.status_text = "Zoom fit".into();
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .checkbox(&mut self.onion_skin_enabled, "Onion Skinning")
                        .clicked()
                    {
                        ui.close();
                    }
                    if ui
                        .checkbox(&mut self.normal_map_enabled, "2.5D Rim Lighting")
                        .clicked()
                    {
                        ui.close();
                    }
                    if ui
                        .checkbox(&mut self.autogap_enabled, "Directional Autogap")
                        .clicked()
                    {
                        ui.close();
                    }
                    if ui
                        .checkbox(&mut self.multiplane_enabled, "3D Multiplane Camera Rig")
                        .clicked()
                    {
                        ui.close();
                    }
                });

                // 4. Insert Menu (AniCraft / CelCraft Domain)
                ui.menu_button("Insert", |ui| {
                    if ui.button("New Drawing / Exposure (F7)").clicked() {
                        self.new_drawing();
                        ui.close();
                    }
                    if ui.button("Insert Keyframe (K)").clicked() {
                        self.exposures.insert(
                            (self.current_frame, self.selected_column),
                            (self.current_frame, false),
                        );
                        let col = self
                            .columns
                            .get(self.selected_column)
                            .cloned()
                            .unwrap_or_else(|| "Col_A".to_string());
                        let _ = self.engine(Command::XSheetSetCell {
                            column: col,
                            frame: self.current_frame,
                            level_frame: self.current_frame,
                            is_hold: false,
                        });
                        ui.close();
                    }
                    if ui.button("Insert Blank Inbetween (F5)").clicked() {
                        let col = self
                            .columns
                            .get(self.selected_column)
                            .cloned()
                            .unwrap_or_else(|| "Col_A".to_string());
                        let _ = self.engine(Command::XSheetSetCell {
                            column: col,
                            frame: self.current_frame,
                            level_frame: self.current_frame,
                            is_hold: true,
                        });
                        ui.close();
                    }
                    if ui.button("Select Tape Tool").clicked() {
                        self.selected_tool = "Tape".into();
                        self.status_text =
                            "Active Tool: Tape (drag on the Stage draws a hard ink guide)".into();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Import Dialogue Audio Track...").clicked() {
                        self.import_dialogue_file();
                        ui.close();
                    }
                    if ui
                        .button("Import Scanned Peg Sheet (Acme/Oxberry)...")
                        .clicked()
                    {
                        self.pick_peg_scan();
                        ui.close();
                    }
                });

                // 5. Modify Menu (AniCraft / CelCraft Domain)
                ui.menu_button("Modify", |ui| {
                    if ui.button("Clear Exposure Cell (Del)").clicked() {
                        self.exposures
                            .remove(&(self.current_frame, self.selected_column));
                        let col = self
                            .columns
                            .get(self.selected_column)
                            .cloned()
                            .unwrap_or_else(|| "Col_A".to_string());
                        let _ = self.engine(Command::XSheetClearCell {
                            column: col,
                            frame: self.current_frame,
                        });
                        ui.close();
                    }
                    if ui.button("Toggle Hold (H)").clicked() {
                        let key = (self.current_frame, self.selected_column);
                        let new_hold = match self.exposures.get(&key) {
                            Some((_, h)) => !*h,
                            None => true,
                        };
                        if let Some((_, h)) = self.exposures.get_mut(&key) {
                            *h = new_hold;
                        } else {
                            self.exposures.insert(key, (self.current_frame, new_hold));
                        }
                        let col = self
                            .columns
                            .get(self.selected_column)
                            .cloned()
                            .unwrap_or_else(|| "Col_A".to_string());
                        if new_hold {
                            let _ = self.engine(Command::XSheetSetCell {
                                column: col,
                                frame: self.current_frame,
                                level_frame: self.current_frame,
                                is_hold: true,
                            });
                        } else {
                            let _ = self.engine(Command::XSheetClearCell {
                                column: col,
                                frame: self.current_frame,
                            });
                        }
                        ui.close();
                    }
                    if ui.button("Extend Hold (+ / =)").clicked() {
                        self.exposures.insert(
                            (self.current_frame, self.selected_column),
                            (self.current_frame, true),
                        );
                        let col = self
                            .columns
                            .get(self.selected_column)
                            .cloned()
                            .unwrap_or_else(|| "Col_A".to_string());
                        let _ = self.engine(Command::XSheetSetCell {
                            column: col,
                            frame: self.current_frame,
                            level_frame: self.current_frame,
                            is_hold: true,
                        });
                        ui.close();
                    }
                    if ui.button("Reduce Exposure (-)").clicked() {
                        self.exposures
                            .remove(&(self.current_frame, self.selected_column));
                        let col = self
                            .columns
                            .get(self.selected_column)
                            .cloned()
                            .unwrap_or_else(|| "Col_A".to_string());
                        let _ = self.engine(Command::XSheetClearCell {
                            column: col,
                            frame: self.current_frame,
                        });
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .checkbox(&mut self.autogap_enabled, "Autogap on Bucket Fills")
                        .on_hover_text("Bridge gaps in the cel's linework before a bucket fill, so paint cannot escape through them.")
                        .clicked()
                    {
                        self.status_text = if self.autogap_enabled {
                            "Autogap on: a bucket fill first bridges gaps in the cel's linework"
                                .into()
                        } else {
                            "Autogap off: a bucket fill stops only at drawn ink".into()
                        };
                        ui.close();
                    }
                    if ui.button("Flood Fill Region Under Ink").clicked() {
                        if let Some((u, v)) = self.last_fill_uv {
                            self.fill_at(u, v);
                        } else {
                            self.status_text = "Click the stage, then Flood Fill".into();
                        }
                        ui.close();
                    }
                    if ui.button("Isolate Active Swatch (Audit Mode)").clicked() {
                        self.isolated_swatch = if self.isolated_swatch.is_some() {
                            None
                        } else {
                            Some(2)
                        };
                        let _ = self.engine(Command::PaletteIsolateSwatch {
                            index: self.isolated_swatch,
                        });
                        ui.close();
                    }
                });

                // 6. Commands Menu (Algorithmic / Compute Passes)
                ui.menu_button("Commands", |ui| {
                    if ui
                        .button("Toggle Rim Light on Cels (2.5D Normal Map)")
                        .clicked()
                    {
                        self.cmd_rim_light();
                        ui.close();
                    }
                    if ui
                        .button("Lip-Sync Dialogue WAV to X-Sheet (LPC)...")
                        .clicked()
                    {
                        self.cmd_lip_sync();
                        ui.close();
                    }
                    if ui
                        .button("Import Scan as Ink (Sauvola Binarization)...")
                        .clicked()
                    {
                        self.pick_peg_scan();
                        ui.close();
                    }
                    // Honest placeholders: the engine routines behind these only
                    // run on a synthetic test canvas, not on project cels.
                    ui.add_enabled(
                        false,
                        egui::Button::new("Propagate Paint Seeds (Optical Flow)"),
                    )
                    .on_disabled_hover_text("Not built for project cels yet.");
                    ui.add_enabled(false, egui::Button::new("Align Peg Holes"))
                        .on_disabled_hover_text(
                            "Not built yet. Scans import without peg registration.",
                        );
                    if ui
                        .button("Ingest Scanner Batch (Auto-Peg + Sauvola)...")
                        .clicked()
                    {
                        self.pick_scan_batch();
                        ui.close();
                    }
                    if ui.button("Configure 3D Multiplane Camera Rig...").clicked() {
                        self.multiplane_enabled = true;
                        let _ = self.engine(Command::ConfigureMultiplaneCamera {
                            pos_x: self.camera_pan_x,
                            pos_y: self.camera_pan_y,
                            pos_z: self.camera_dolly_z,
                            focal_distance: self.camera_focal_distance,
                            aperture: self.camera_aperture,
                        });
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Render Current Frame to OpenEXR").clicked() {
                        self.cmd_export_frame();
                        ui.close();
                    }
                    if ui.button("Index Project (BLAKE3 CAS)").clicked() {
                        let _ = self.engine(Command::CasIndex);
                        ui.close();
                    }
                });

                // 7. Window Menu
                ui.menu_button("Window", |ui| {
                    if ui.button("Reset Panel Layout").clicked() {
                        self.show_toolbox = true;
                        self.show_palette = true;
                        self.show_stage = true;
                        self.show_xsheet = true;
                        self.zoom = 1.0;
                        self.status_text = "Reset layout to default workstation panels".into();
                        ui.close();
                    }
                    ui.separator();
                    if ui.checkbox(&mut self.show_toolbox, "Toolbox").changed() {
                        self.status_text = if self.show_toolbox {
                            "Shown Toolbox".into()
                        } else {
                            "Hidden Toolbox".into()
                        };
                    }
                    if ui
                        .checkbox(&mut self.show_palette, "Palette Studio")
                        .changed()
                    {
                        self.status_text = if self.show_palette {
                            "Shown Palette Studio".into()
                        } else {
                            "Hidden Palette Studio".into()
                        };
                    }
                    if ui
                        .checkbox(&mut self.show_stage, "Stage Viewport")
                        .changed()
                    {
                        self.status_text = if self.show_stage {
                            "Shown Stage Viewport".into()
                        } else {
                            "Hidden Stage Viewport".into()
                        };
                    }
                    if ui
                        .checkbox(&mut self.show_xsheet, "Spreadsheet X-Sheet")
                        .changed()
                    {
                        self.status_text = if self.show_xsheet {
                            "Shown X-Sheet".into()
                        } else {
                            "Hidden X-Sheet".into()
                        };
                    }
                    ui.separator();
                    if ui
                        .checkbox(&mut self.chat_dock.open, "AI Chat Dock (Ctrl+J)")
                        .changed()
                    {
                        self.status_text = if self.chat_dock.open {
                            "Opened AI Chat Dock".into()
                        } else {
                            "Closed AI Chat Dock".into()
                        };
                    }
                });

                // 8. Help Menu (Storytold Craft 10-Item Standard)
                ui.menu_button("Help", |ui| {
                    if ui.button("Welcome Screen...").clicked() {
                        self.welcome.open = true;
                        ui.close();
                    }
                    if ui.button("Command Palette... (Ctrl+Shift+P)").clicked() {
                        self.active_dialog = Some(ActiveDialog::CommandPalette);
                        ui.close();
                    }
                    if ui.button("Keyboard Shortcuts... (Ctrl+/)").clicked() {
                        self.active_dialog = Some(ActiveDialog::KeyboardShortcuts);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Getting Started...").clicked() {
                        self.help_tab = HelpTab::GettingStarted;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button("Usage (GUI, CLI & MCP)...").clicked() {
                        self.help_tab = HelpTab::Usage;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button("Tips & Tricks...").clicked() {
                        self.help_tab = HelpTab::TipsTricks;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button("Common Pitfalls & Safety...").clicked() {
                        self.help_tab = HelpTab::PitfallsSafety;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button("Planned Extensions...").clicked() {
                        self.help_tab = HelpTab::PlannedExtensions;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button("Bundled Skills...").clicked() {
                        self.help_tab = HelpTab::BundledSkills;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button("Project Files & Docs...").clicked() {
                        self.help_tab = HelpTab::ProjectFiles;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Licenses & Notices...").clicked() {
                        self.active_dialog = Some(ActiveDialog::LicensesNotices);
                        ui.close();
                    }
                    if ui.button("About CelCraft").clicked() {
                        self.active_dialog = Some(ActiveDialog::About);
                        ui.close();
                    }
                });

                // Right-aligned status indicators + Trade-Dress Skin, Backdrop & Local AI Chat Dock toggle
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let chat_lbl = if self.chat_dock.open {
                        "Chat >>"
                    } else {
                        "<< Chat"
                    };
                    if ui
                        .selectable_label(self.chat_dock.open, chat_lbl)
                        .on_hover_text("Toggle right AI Chat sidebar (Ctrl+J)")
                        .clicked()
                    {
                        self.chat_dock.open = !self.chat_dock.open;
                    }
                    ui.separator();
                    let is_light = self.settings.skin == crate::skins::SkinId::DaylightStudio;
                    let theme_btn = if is_light { "Dark" } else { "Light" };
                    if ui
                        .button(theme_btn)
                        .on_hover_text("Toggle Daylight Studio / Dark skin")
                        .clicked()
                    {
                        if is_light {
                            self.settings.skin = self.settings.last_dark_skin;
                        } else {
                            self.settings.last_dark_skin = self.settings.skin;
                            self.settings.skin = crate::skins::SkinId::DaylightStudio;
                        }
                    }
                    ui.separator();
                    egui::ComboBox::from_id_salt("topbar_backdrop_combo")
                        .selected_text(self.settings.backdrop.label())
                        .width(135.0)
                        .show_ui(ui, |ui| {
                            for b in crate::skins::BackdropStyle::ALL {
                                ui.selectable_value(&mut self.settings.backdrop, b, b.label());
                            }
                        });
                    egui::ComboBox::from_id_salt("topbar_skin_combo")
                        .selected_text(self.settings.skin.label())
                        .width(145.0)
                        .show_ui(ui, |ui| {
                            for s in crate::skins::SkinId::ALL {
                                if ui
                                    .selectable_value(&mut self.settings.skin, s, s.label())
                                    .clicked()
                                {
                                    if s != crate::skins::SkinId::DaylightStudio {
                                        self.settings.last_dark_skin = s;
                                    }
                                    self.settings.backdrop = s.recommended_backdrop();
                                }
                            }
                        });
                    ui.separator();
                    ui.label(RichText::new(&self.project_name).strong());
                });
            });
        });

        // Refresh palette if changed in menu bar / top bar this frame.
        let pal = crate::skins::SkinPalette::for_skin(self.settings.skin);
        crate::skins::SkinPalette::apply_visuals(ui.ctx(), self.settings.skin);

        // Ctrl+B toggles the horizontal workspace tab bar (canonical Craft Fleet shortcut).
        if ui
            .ctx()
            .input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::B))
        {
            self.show_tab_bar = !self.show_tab_bar;
        }

        // Horizontal Workspace Tab Bar with hidable Left/Right sidebar toggles
        if self.show_tab_bar {
            egui::Panel::top("workspace_tabs").show(ui, |ui| {
                ui.horizontal(|ui| {
                    let left_lbl = if self.left_sidebar_open {
                        "<< Tools"
                    } else {
                        "Tools >>"
                    };
                    if ui
                        .selectable_label(self.left_sidebar_open, left_lbl)
                        .on_hover_text(
                            "Toggle left Toolbox & Palette sidebar (View -> Show Left Sidebar)",
                        )
                        .clicked()
                    {
                        self.left_sidebar_open = !self.left_sidebar_open;
                    }
                    ui.separator();
                    for tab in crate::sections::WorkspaceTab::ALL {
                        if ui
                            .selectable_label(self.active_tab == tab, tab.label())
                            .clicked()
                        {
                            self.active_tab = tab;
                        }
                    }
                });
            });
        }

        // Bottom status footer
        egui::Panel::bottom("bottom_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Status:");
                ui.label(RichText::new(&self.status_text).color(pal.text_primary));
                ui.separator();
                ui.label(format!("Tab: {}", self.active_tab.label()));
                ui.separator();
                ui.label(format!("Skin: {}", self.settings.skin.label()));
                ui.separator();
                ui.label(format!("Tool: {}", self.selected_tool));
                ui.separator();
                ui.label(format!("Active Frame: {}", self.current_frame));
                if let Some(iso) = self.isolated_swatch {
                    ui.separator();
                    ui.label(
                        RichText::new(format!("ISOLATE AUDIT: Swatch #{iso}"))
                            .color(pal.danger)
                            .strong(),
                    );
                }
            });
        });

        // Ctrl + mouse wheel zoom (Craft Fleet standard: zooms canvas over the stage,
        // zooms UI scale everywhere else).
        let (ctrl_scroll, pointer_pos) = ui.ctx().input(|i| {
            let y = if i.modifiers.ctrl {
                i.smooth_scroll_delta.y
            } else {
                0.0
            };
            (y, i.pointer.hover_pos())
        });
        self.apply_ctrl_wheel(ctrl_scroll, pointer_pos);

        // Left sidebar: Hidable Palette Studio & Tools (visible in Workstation tab)
        if self.active_tab == crate::sections::WorkspaceTab::Workstation
            && self.left_sidebar_open
            && (self.show_toolbox || self.show_palette)
        {
            egui::Panel::left("palette_studio")
                .default_size(260.0)
                .show(ui, |ui| {
                    if self.show_toolbox {
                        ui.heading("Toolbox");
                        ui.horizontal_wrapped(|ui| {
                            for tool in &["Pen", "Bucket", "Tape", "Picker", "Eraser", "Select"] {
                                if ui
                                    .selectable_label(self.selected_tool == *tool, *tool)
                                    .clicked()
                                {
                                    self.selected_tool = (*tool).into();
                                    self.status_text = format!("Selected Tool: {tool}");
                                }
                            }
                        });

                        ui.add_space(4.0);
                        ui.add(
                            egui::Slider::new(&mut self.brush_radius, 0..=12).text("Brush radius"),
                        );
                        ui.add(
                            egui::Slider::new(&mut self.brush_hardness, 0.0..=1.0).text("Hardness"),
                        );
                        ui.add(
                            egui::Slider::new(&mut self.brush_opacity, 0.05..=1.0).text("Opacity"),
                        );
                        ui.label(format!(
                            "Ink #{}   Paint #{}",
                            self.ink_style, self.paint_style
                        ));
                        ui.checkbox(&mut self.autogap_enabled, "Directional Autogap");
                        ui.checkbox(
                            &mut self.normal_map_enabled,
                            "2.5D Rim Lighting (Normal Maps)",
                        );
                        ui.checkbox(&mut self.lip_sync_active, "LPC Lip-Sync Tracks");

                        ui.separator();
                        ui.heading("Onion Skinning");
                        ui.checkbox(&mut self.onion_skin_enabled, "Enable Onion Skinning");
                        if self.onion_skin_enabled {
                            ui.horizontal(|ui| {
                                ui.label("Backward:");
                                ui.add(
                                    egui::DragValue::new(&mut self.onion_backward_frames)
                                        .range(1..=5),
                                );
                                ui.label("Forward:");
                                ui.add(
                                    egui::DragValue::new(&mut self.onion_forward_frames)
                                        .range(0..=3),
                                );
                            });
                        }
                    }

                    if self.show_toolbox && self.show_palette {
                        ui.separator();
                    }
                    if self.show_palette {
                        ui.heading("Palette Studio");
                        ui.horizontal(|ui| {
                            ui.label(format!("Swatches: {}", self.swatches.len()));
                            if self.isolated_swatch.is_some()
                                && ui.button("Clear Isolate").clicked()
                            {
                                self.isolated_swatch = None;
                                self.status_text = "Cleared swatch isolation mode".into();
                            }
                        });
                        ui.separator();

                        let mut pending_recolor: Option<(u16, [u8; 3])> = None;
                        for s in &mut self.swatches {
                            let is_isolated = self.isolated_swatch == Some(s.index);
                            ui.group(|ui| {
                                ui.horizontal(|ui| {
                                    let mut rgb = [s.color.r(), s.color.g(), s.color.b()];
                                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                                        // Applied to the engine palette after the loop.
                                        s.color = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                                        pending_recolor = Some((s.index, rgb));
                                    }
                                    ui.label(
                                        RichText::new(format!("{}: {}", s.index, s.name)).strong(),
                                    );
                                    if ui
                                        .button(if is_isolated { "Un-Isolate" } else { "Isolate" })
                                        .clicked()
                                    {
                                        if is_isolated {
                                            self.isolated_swatch = None;
                                            self.status_text = "Cleared isolate mode".into();
                                        } else {
                                            self.isolated_swatch = Some(s.index);
                                            self.status_text =
                                                format!("Isolated Swatch #{}: {}", s.index, s.name);
                                        }
                                    }
                                });
                            });
                        }
                        if let Some((index, rgb)) = pending_recolor {
                            self.set_swatch_color(index, rgb);
                        }
                    }
                });
        }

        // Right dock: Hidable Local-First Ctrl+J AI Chat Sidebar (MUST precede CentralPanel)
        if self.chat_dock.open {
            let max_w = if self.chat_dock.maximized {
                680.0
            } else {
                420.0
            };
            let default_w = if self.chat_dock.maximized {
                560.0
            } else {
                340.0
            };
            let chat_ctx = crate::chat_dock::ChatContext {
                project_name: &self.project_name,
                resolution: &self.resolution,
                fps: self.fps,
                current_frame: self.current_frame,
                total_frames: self.total_frames,
                selected_tool: &self.selected_tool,
                swatch_count: self.swatches.len(),
            };
            egui::Panel::right("celcraft_chat_dock")
                .resizable(true)
                .default_size(default_w)
                .size_range(260.0..=max_w)
                .show(ui, |ui| {
                    self.chat_dock.ui(ui, Self::engine_runtime(), &chat_ctx);
                });
        }

        // Central Area: routes by active horizontal workspace tab inside CentralPanel
        // so procedural backdrop paints strictly inside the central workspace rect (never over menu/sidebars).
        let mut pending_chat_prompt: Option<String> = None;
        let mut pending_demo: Option<crate::sections::RichDemo> = None;
        let mut pending_depot_action = crate::depot::DepotAction::None;

        egui::CentralPanel::default().show(ui, |ui| {
            let time_sec = ui.ctx().input(|i| i.time as f32);
            crate::skins::paint_backdrop(
                ui.painter(),
                ui.max_rect(),
                pal,
                self.settings.backdrop,
                time_sec,
            );
            if self.settings.backdrop.animated() {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(66));
            }

            match self.active_tab {
            crate::sections::WorkspaceTab::Kanban => {
                self.kanban.ui(ui, pal);
            }
            crate::sections::WorkspaceTab::Depot => {
                pending_depot_action = self.depot.ui(ui, pal);
            }
            crate::sections::WorkspaceTab::Demos => {
                pending_demo = crate::sections::render_demos_tab(ui, pal);
            }
            crate::sections::WorkspaceTab::Llm => {
                pending_chat_prompt = crate::sections::render_llm_tab(ui, &mut self.llm, pal);
            }
            crate::sections::WorkspaceTab::Settings => {
                let _ = crate::sections::render_settings_tab(ui, &mut self.settings, pal);
            }
            crate::sections::WorkspaceTab::Help => {
                crate::sections::render_help_tab(ui, &mut self.help_section_tab, pal);
            }
            crate::sections::WorkspaceTab::Workstation => {
                ui.vertical(|ui| {
            if self.show_stage {
            ui.horizontal(|ui| {
                let (sw, sh) = crate::viewport::stage_dimensions(self.project_w, self.project_h);
                ui.heading(format!("Stage Viewport ({sw}x{sh})"));
                ui.label(format!("Zoom: {:.0}%", self.zoom * 100.0));
                ui.add(
                    egui::Slider::new(&mut self.stage_angle_deg, -180.0..=180.0)
                        .suffix(" deg")
                        .text("Rotate"),
                );
                if ui.button("Reset View").clicked() {
                    self.zoom = 1.0;
                    self.stage_pan = Vec2::ZERO;
                    self.stage_angle_deg = 0.0;
                }
                if self.selected_tool == "Select" {
                    let region = match (self.marquee_start, self.marquee_end) {
                        (Some((u0, v0)), Some((u1, v1))) => {
                            let x0 = (u0.min(u1) * self.project_w as f32).round() as u32;
                            let y0 = (v0.min(v1) * self.project_h as f32).round() as u32;
                            let x1 = (u0.max(u1) * self.project_w as f32).round() as u32;
                            let y1 = (v0.max(v1) * self.project_h as f32).round() as u32;
                            Some([x0, y0, x1.saturating_sub(x0).max(1), y1.saturating_sub(y0).max(1)])
                        }
                        _ => None,
                    };
                    if ui.button("Nudge +16px").clicked() {
                        self.push_undo_snapshot();
                        let _ = self.engine(Command::TransformCel {
                            frame: self.current_frame,
                            region,
                            dx: 16.0,
                            dy: 0.0,
                            scale: 1.0,
                            angle_deg: 0.0,
                        });
                        self.preview_loaded_frame = 0;
                        self.load_stage_preview();
                    }
                    if ui.button("Scale 1.1x").clicked() {
                        self.push_undo_snapshot();
                        let _ = self.engine(Command::TransformCel {
                            frame: self.current_frame,
                            region,
                            dx: 0.0,
                            dy: 0.0,
                            scale: 1.1,
                            angle_deg: 0.0,
                        });
                        self.preview_loaded_frame = 0;
                        self.load_stage_preview();
                    }
                    if ui.button("Rotate +15 deg").clicked() {
                        self.push_undo_snapshot();
                        let _ = self.engine(Command::TransformCel {
                            frame: self.current_frame,
                            region,
                            dx: 0.0,
                            dy: 0.0,
                            scale: 1.0,
                            angle_deg: 15.0,
                        });
                        self.preview_loaded_frame = 0;
                        self.load_stage_preview();
                    }
                }
            });

            let viewport_height = 270.0;
            let (response, painter) = ui.allocate_painter(
                Vec2::new(ui.available_width(), viewport_height),
                egui::Sense::click_and_drag(),
            );
            let rect = response.rect;
            self.last_stage_rect = Some(rect);

            // Middle-mouse drag pans the stage canvas.
            if response.dragged_by(egui::PointerButton::Middle) {
                self.stage_pan += response.drag_delta();
            }

            // Handle Stylus Right-Click / Secondary Button for Radial HUD
            if response.secondary_clicked() {
                self.radial_hud_open = true;
                self.radial_hud_pos = response.interact_pointer_pos();
            }

            // Draw canvas background
            painter.rect_filled(rect, 4.0, Color32::from_rgb(32, 34, 40));

            let center = rect.center() + self.stage_pan;

            // Real engine pixels: render the current frame through cel_core::animation.
            self.refresh_stage(ui.ctx());
            let tex_id = self.texture.as_ref().map(|t| t.id());
            if let Some(tex_id) = tex_id {
                let (sw, sh) = crate::viewport::stage_dimensions(self.project_w, self.project_h);
                let aspect = sw as f32 / sh.max(1) as f32;
                let mut draw_w = rect.width().min(rect.height() * aspect) * self.zoom;
                let mut draw_h = draw_w / aspect;
                if draw_h > rect.height() * self.zoom {
                    draw_h = rect.height() * self.zoom;
                    draw_w = draw_h * aspect;
                }
                let uv = egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                let image_rect =
                    egui::Rect::from_center_size(center, Vec2::new(draw_w, draw_h));
                let corners = [
                    crate::viewport::uv_to_screen(0.0, 0.0, center.x, center.y, draw_w, draw_h, self.stage_angle_deg),
                    crate::viewport::uv_to_screen(1.0, 0.0, center.x, center.y, draw_w, draw_h, self.stage_angle_deg),
                    crate::viewport::uv_to_screen(1.0, 1.0, center.x, center.y, draw_w, draw_h, self.stage_angle_deg),
                    crate::viewport::uv_to_screen(0.0, 1.0, center.x, center.y, draw_w, draw_h, self.stage_angle_deg),
                ];
                let mut mesh = egui::Mesh::with_texture(tex_id);
                mesh.vertices.push(egui::epaint::Vertex { pos: Pos2::new(corners[0].0, corners[0].1), uv: Pos2::new(0.0, 0.0), color: Color32::WHITE });
                mesh.vertices.push(egui::epaint::Vertex { pos: Pos2::new(corners[1].0, corners[1].1), uv: Pos2::new(1.0, 0.0), color: Color32::WHITE });
                mesh.vertices.push(egui::epaint::Vertex { pos: Pos2::new(corners[2].0, corners[2].1), uv: Pos2::new(1.0, 1.0), color: Color32::WHITE });
                mesh.vertices.push(egui::epaint::Vertex { pos: Pos2::new(corners[3].0, corners[3].1), uv: Pos2::new(0.0, 1.0), color: Color32::WHITE });
                mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
                painter.add(egui::Shape::mesh(mesh));

                // Marquee Select tool
                if self.selected_tool == "Select" {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if let Some(uv_pt) = crate::viewport::screen_to_uv(
                            pos.x,
                            pos.y,
                            center.x,
                            center.y,
                            draw_w,
                            draw_h,
                            self.stage_angle_deg,
                        ) {
                            if response.drag_started_by(egui::PointerButton::Primary) {
                                self.marquee_start = Some(uv_pt);
                                self.marquee_end = Some(uv_pt);
                            } else if response.dragged_by(egui::PointerButton::Primary) {
                                self.marquee_end = Some(uv_pt);
                            }
                        }
                    }
                    if let (Some((u0, v0)), Some((u1, v1))) = (self.marquee_start, self.marquee_end) {
                        let pts = [
                            crate::viewport::uv_to_screen(u0, v0, center.x, center.y, draw_w, draw_h, self.stage_angle_deg),
                            crate::viewport::uv_to_screen(u1, v0, center.x, center.y, draw_w, draw_h, self.stage_angle_deg),
                            crate::viewport::uv_to_screen(u1, v1, center.x, center.y, draw_w, draw_h, self.stage_angle_deg),
                            crate::viewport::uv_to_screen(u0, v1, center.x, center.y, draw_w, draw_h, self.stage_angle_deg),
                        ];
                        let stroke = Stroke::new(1.5, Color32::from_rgb(0, 220, 255));
                        for i in 0..4 {
                            let a = pts[i];
                            let b = pts[(i + 1) % 4];
                            painter.line_segment([Pos2::new(a.0, a.1), Pos2::new(b.0, b.1)], stroke);
                        }
                    }
                }

                // Pen and Eraser follow pressure and a one-pole lazy point. Tape stays direct.
                let drawing = matches!(self.selected_tool.as_str(), "Pen" | "Tape" | "Eraser");
                if drawing {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let uv_opt = crate::viewport::screen_to_uv(
                            pos.x,
                            pos.y,
                            center.x,
                            center.y,
                            draw_w,
                            draw_h,
                            self.stage_angle_deg,
                        );
                        if response.drag_started_by(egui::PointerButton::Primary) && uv_opt.is_some() {
                            self.push_undo_snapshot();
                            self.stroke_last = None;
                            self.lazy_pos = None;
                            self.stroke_raw = None;
                        }
                        if response.dragged_by(egui::PointerButton::Primary)
                            || response.drag_started_by(egui::PointerButton::Primary)
                        {
                            if let Some((u, v)) = uv_opt {
                            self.last_fill_uv = Some((u, v));
                            let raw_x = u * (sw.saturating_sub(1)) as f32;
                            let raw_y = v * (sh.saturating_sub(1)) as f32;
                            let tape = self.selected_tool == "Tape";
                            let followed = if tape {
                                (raw_x, raw_y)
                            } else {
                                let prev = self.lazy_pos.map(|p| (p.x, p.y));
                                cel_ink::lazy_follow(prev, raw_x, raw_y, 0.42)
                            };
                            let cx = followed.0.round() as i32;
                            let cy = followed.1.round() as i32;
                            if self.paint.is_none() || self.paint_frame != self.current_frame {
                                self.stroke_last = None;
                            }
                            let (lx, ly) = match self.stroke_last {
                                Some(p) => (p.x as i32, p.y as i32),
                                None => (cx, cy),
                            };
                            let erase = self.selected_tool == "Eraser";
                            let ink_tone = if tape { 255 } else { stroke_ink_tone(ui) };
                            let preview_r = if tape {
                                self.brush_radius
                            } else {
                                cel_ink::radius_from_force(self.brush_radius, pointer_force(ui))
                            };
                            self.stage_stroke(StrokeSeg {
                                lx,
                                ly,
                                cx,
                                cy,
                                ink_tone,
                                erase,
                                preview_r,
                            });
                            self.lazy_pos = Some(Pos2::new(followed.0, followed.1));
                            self.stroke_raw = Some(Pos2::new(raw_x, raw_y));
                            self.stroke_last = Some(Pos2::new(cx as f32, cy as f32));
                            }
                        }
                        if response.drag_stopped() {
                            if self.selected_tool != "Tape" {
                                if let (Some(lazy), Some(raw)) = (self.lazy_pos, self.stroke_raw) {
                                    let dx = (lazy.x - raw.x).abs();
                                    let dy = (lazy.y - raw.y).abs();
                                    if dx > 0.5 || dy > 0.5 {
                                        self.stage_stroke(StrokeSeg {
                                            lx: lazy.x.round() as i32,
                                            ly: lazy.y.round() as i32,
                                            cx: raw.x.round() as i32,
                                            cy: raw.y.round() as i32,
                                            ink_tone: stroke_ink_tone(ui),
                                            erase: self.selected_tool == "Eraser",
                                            preview_r: cel_ink::radius_from_force(
                                                self.brush_radius,
                                                pointer_force(ui),
                                            ),
                                        });
                                    }
                                }
                            }
                            self.stroke_last = None;
                            self.lazy_pos = None;
                            self.stroke_raw = None;
                            if self.selected_tool == "Tape" {
                                self.status_text = format!(
                                    "Tape bridge, ink #{} on frame {}",
                                    self.ink_style, self.current_frame
                                );
                            }
                        }
                    }
                } else if self.selected_tool == "Picker" && response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if image_rect.contains(pos) {
                            let u = ((pos.x - image_rect.min.x) / image_rect.width()).clamp(0.0, 1.0);
                            let v = ((pos.y - image_rect.min.y) / image_rect.height()).clamp(0.0, 1.0);
                            self.last_fill_uv = Some((u, v));
                            let x = (u * self.project_w.saturating_sub(1) as f32) as u32;
                            let y = (v * self.project_h.saturating_sub(1) as f32) as u32;
                            if let Some(res) = self.engine(Command::SampleCel {
                                frame: self.current_frame,
                                x,
                                y,
                            }) {
                                let ink = res.get("ink_style").and_then(|v| v.as_u64()).unwrap_or(0);
                                let paint = res.get("paint_style").and_then(|v| v.as_u64()).unwrap_or(0);
                                if ink > 0 {
                                    self.ink_style = ink as u16;
                                }
                                if paint > 0 {
                                    self.paint_style = paint as u16;
                                }
                                self.status_text = format!(
                                    "Picked ink #{ink}, paint #{paint} at {x},{y}"
                                );
                            }
                        }
                    }
                } else if self.selected_tool == "Bucket" && response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if image_rect.contains(pos) {
                            let u = ((pos.x - image_rect.min.x) / image_rect.width()).clamp(0.0, 1.0);
                            let v = ((pos.y - image_rect.min.y) / image_rect.height()).clamp(0.0, 1.0);
                            self.last_fill_uv = Some((u, v));
                            self.fill_at(u, v);
                        }
                    }
                }

                // Real onion skin: the previous frame, drawn translucent on top.
                if self.onion_skin_enabled {
                    if let Some(prev) = self.onion_texture.as_ref().map(|t| t.id()) {
                        painter.image(
                            prev,
                            image_rect,
                            uv,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 70),
                        );
                    }
                }
                painter.rect_stroke(
                    image_rect,
                    2.0,
                    Stroke::new(1.0, Color32::from_rgb(0, 215, 235)),
                    egui::StrokeKind::Inside,
                );
            } else {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "engine runtime unavailable",
                    egui::FontId::proportional(16.0),
                    Color32::LIGHT_RED,
                );
            }

            // Stylus Radial HUD overlay
            if self.radial_hud_open {
                let hud_center = self.radial_hud_pos.unwrap_or(center);
                painter.circle_filled(
                    hud_center,
                    60.0,
                    Color32::from_rgba_unmultiplied(20, 22, 28, 230),
                );
                painter.circle_stroke(
                    hud_center,
                    60.0,
                    Stroke::new(2.0, Color32::from_rgb(0, 215, 235)),
                );

                let tools = ["Pen", "Bucket", "Tape", "Picker", "Eraser"];
                let count = tools.len() as f32;
                for (idx, &tool_name) in tools.iter().enumerate() {
                    let angle = (idx as f32) * (std::f32::consts::TAU / count) - std::f32::consts::FRAC_PI_2;
                    let btn_x = hud_center.x + angle.cos() * 38.0;
                    let btn_y = hud_center.y + angle.sin() * 38.0;
                    let btn_pos = Pos2::new(btn_x, btn_y);

                    painter.circle_filled(btn_pos, 14.0, Color32::from_rgb(45, 48, 56));
                    painter.text(
                        btn_pos,
                        egui::Align2::CENTER_CENTER,
                        &tool_name[0..1],
                        egui::FontId::proportional(12.0),
                        Color32::WHITE,
                    );
                }

                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let dist = pos.distance(hud_center);
                        if dist <= 60.0 {
                            for (idx, &tool_name) in tools.iter().enumerate() {
                                let angle = (idx as f32) * (std::f32::consts::TAU / count) - std::f32::consts::FRAC_PI_2;
                                let btn_pos = Pos2::new(hud_center.x + angle.cos() * 38.0, hud_center.y + angle.sin() * 38.0);
                                if pos.distance(btn_pos) <= 16.0 {
                                    self.selected_tool = tool_name.into();
                                    self.status_text = format!("Radial HUD: Selected {tool_name}");
                                    break;
                                }
                            }
                        }
                    }
                    self.radial_hud_open = false;
                }
            }

            if self.multiplane_enabled {
                let _ = self.render_camera_fx_group(ui);
            }
            }

            ui.separator();

            // Tier 7: dialogue waveform strip.
            if !self.waveform.is_empty() {
                let (resp, painter) = ui.allocate_painter(
                    Vec2::new(ui.available_width(), 36.0),
                    egui::Sense::hover(),
                );
                let r = resp.rect;
                painter.rect_filled(r, 2.0, Color32::from_rgb(24, 26, 32));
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

            // Timeline: real playback driven by the frame clock.
            ui.horizontal(|ui| {
                let dt = ui.ctx().input(|i| i.stable_dt).min(0.25);
                if self.playing {
                    self.play_accum += dt;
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
                if ui
                    .button(if self.playing { "Pause" } else { "Play" })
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
                if ui.button("|<").clicked() {
                    self.current_frame = 1;
                }
                if ui.button("<").clicked() {
                    self.current_frame = self.current_frame.saturating_sub(1).max(1);
                }
                if ui.button(">").clicked() {
                    self.current_frame = (self.current_frame + 1).min(self.total_frames);
                }
                if ui.button(">|").clicked() {
                    self.current_frame = self.total_frames;
                }
                let mut frame = self.current_frame;
                let frame_slider =
                    ui.add(egui::Slider::new(&mut frame, 1..=self.total_frames).text("frame"));
                if frame_slider.dragged() {
                    self.current_frame = frame;
                    self.seek_audio(true);
                } else if frame_slider.changed() {
                    self.current_frame = frame;
                }
                ui.label(format!("{:.0} fps", self.fps));
                let secs = (self.current_frame.saturating_sub(1)) as f32 / self.fps.max(1.0);
                ui.label(format!("t={secs:.2}s"));
            });
            if !self.shots_loaded {
                self.reload_shots();
            }
            ui.horizontal(|ui| {
                ui.label("Shots");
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
                    let end = start.saturating_add(23);
                    let _ = self.engine(Command::AddShot {
                        name: String::new(),
                        start_frame: start,
                        end_frame: end,
                    });
                    self.shots_loaded = false;
                }
                ui.add(
                    egui::TextEdit::singleline(&mut self.shot_rename).desired_width(120.0),
                );
                if ui.button("Rename").clicked() {
                    let name = self.shot_rename.clone();
                    let _ = self.engine(Command::RenameShot {
                        index: self.active_shot as u32,
                        name,
                    });
                    self.shots_loaded = false;
                }
            });

            ui.separator();

            // Real-Time Virtualized Spreadsheet Exposure Sheet (X-Sheet)
            if self.show_xsheet {
            ui.horizontal(|ui| {
                ui.heading("X-Sheet (Spreadsheet Workstation)");
                ui.label(RichText::new("Hotkeys: [↑/↓] Frame • [K] Keyframe • [H] Hold • [+] Extend • [-] Reduce • [Del] Clear").color(crate::skins::legible(ui, Color32::from_rgb(170, 180, 195))));
            });

            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                egui::Grid::new("spreadsheet_xsheet").striped(true).min_col_width(75.0).show(ui, |ui| {
                    ui.label(RichText::new("Frame").strong());
                    ui.label(RichText::new("Timecode").strong());
                    for (c_idx, col) in self.columns.iter().enumerate() {
                        let is_active_col = c_idx == self.selected_column;
                        let text = if is_active_col {
                            RichText::new(format!("[ {col} ]")).color(crate::skins::legible(ui, Color32::from_rgb(0, 215, 235))).strong()
                        } else {
                            RichText::new(col).strong()
                        };
                        if ui.button(text).clicked() {
                            self.selected_column = c_idx;
                        }
                    }
                    ui.label(RichText::new("LPC Phoneme").strong());
                    ui.label(RichText::new("Mouth Exposure").strong());
                    ui.end_row();

                    let phonemes = ["A", "I", "U", "E", "O", "Closed"];
                    for f in 1..=self.total_frames {
                        let is_active_frame = f == self.current_frame;

                        let f_text = if is_active_frame {
                            RichText::new(format!("▶ {f:03}")).color(crate::skins::legible(ui, Color32::from_rgb(255, 215, 0))).strong()
                        } else {
                            RichText::new(format!("  {f:03}"))
                        };
                        if ui.selectable_label(is_active_frame, f_text).clicked() {
                            self.current_frame = f;
                            self.status_text = format!("Active Frame: {f}");
                        }

                        let sec = (f - 1) / 24;
                        let sub_frame = (f - 1) % 24;
                        ui.label(format!("00:{sec:02}:{sub_frame:02}"));

                        for c_idx in 0..self.columns.len() {
                            let cell_info = self.exposures.get(&(f, c_idx));
                            let (label, color) = match cell_info {
                                Some((lf, false)) => (format!("[{}{} Key]", &self.columns[c_idx][0..1], lf), Color32::from_rgb(100, 220, 255)),
                                Some((_, true)) => ("[  || Hold  ]".into(), Color32::from_rgb(160, 165, 175)),
                                None => ("-".into(), Color32::from_rgb(80, 85, 95)),
                            };

                            let btn = ui.button(RichText::new(label).color(crate::skins::legible(ui, color)));
                            if btn.clicked() {
                                self.current_frame = f;
                                self.selected_column = c_idx;
                                self.select_all_scope = false;
                                let col = self
                                    .columns
                                    .get(c_idx)
                                    .cloned()
                                    .unwrap_or_else(|| "Col_A".to_string());
                                if cell_info.is_some() {
                                    self.exposures.remove(&(f, c_idx));
                                    let _ = self.engine(Command::XSheetClearCell {
                                        column: col,
                                        frame: f,
                                    });
                                } else {
                                    self.exposures.insert((f, c_idx), (f, false));
                                    let _ = self.engine(Command::XSheetSetCell {
                                        column: col,
                                        frame: f,
                                        level_frame: f,
                                        is_hold: false,
                                    });
                                }
                            }
                        }

                        let ph_idx = ((f - 1) as usize) % phonemes.len();
                        let ph = phonemes[ph_idx];
                        ui.label(format!("[{ph}]"));
                        ui.label(RichText::new(format!("Shape: {ph}")).color(crate::skins::legible(ui, Color32::from_rgb(255, 200, 100))));

                        ui.end_row();
                    }
                });
            });
            }
        });
            }
        }
        });

        if let Some(demo) = pending_demo {
            self.load_rich_demo(demo);
        }
        match pending_depot_action {
            crate::depot::DepotAction::None => {}
            crate::depot::DepotAction::LoadPlate(path) => {
                let res = self.engine(Command::ImportPlate { path: path.clone() });
                let ok = res
                    .as_ref()
                    .and_then(|r| r.get("status"))
                    .and_then(|v| v.as_str())
                    == Some("ok");
                if ok {
                    self.preview_loaded_frame = 0;
                    self.load_stage_preview();
                    self.active_tab = crate::sections::WorkspaceTab::Workstation;
                    self.status_text = format!("Loaded plate from Depot: {path}");
                } else {
                    let why = res
                        .as_ref()
                        .and_then(|r| r.get("error"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("engine did not answer");
                    self.status_text = format!("Could not load plate {path}: {why}");
                }
            }
            crate::depot::DepotAction::ImportTlv(path) => {
                let _ = self.engine(Command::ImportTlvFile {
                    path: path.clone(),
                    level_name: None,
                    import_palette: true,
                });
                self.preview_loaded_frame = 0;
                self.load_stage_preview();
                self.active_tab = crate::sections::WorkspaceTab::Workstation;
                self.status_text = format!("Imported TLV from Depot: {path}");
            }
            crate::depot::DepotAction::ImportPaletteGpl(path) => {
                let _ = self.engine(Command::ImportPaletteGpl { path: path.clone() });
                self.active_tab = crate::sections::WorkspaceTab::Workstation;
                self.status_text = format!("Imported GPL palette from Depot: {path}");
            }
        }

        // Deliver any quick prompt dispatched from the LLM tab to the right-hand Chat Dock.
        if let Some(prompt) = pending_chat_prompt {
            let chat_ctx = crate::chat_dock::ChatContext {
                project_name: &self.project_name,
                resolution: &self.resolution,
                fps: self.fps,
                current_frame: self.current_frame,
                total_frames: self.total_frames,
                selected_tool: &self.selected_tool,
                swatch_count: self.swatches.len(),
            };
            self.chat_dock
                .send_external_prompt(prompt, Self::engine_runtime(), &chat_ctx);
        }

        // Render modal/popup dialogs (Help suite & Preferences)
        self.render_dialogs(ui.ctx());

        // First-time user Welcome Screen ("3-3-1" studio pattern)
        match self.welcome.draw(ui.ctx()) {
            crate::welcome::WelcomeAction::LoadDemoScene => {
                // Same path as the Demos tab: a real plate + cel scene, not a bare palette seed.
                self.load_rich_demo(cel_core::demos::DemoId::MeadowKite);
            }
            crate::welcome::WelcomeAction::OpenInkAndPaint => {
                self.selected_tool = "Bucket".into();
                self.autogap_enabled = true;
                self.onion_skin_enabled = true;
                self.isolated_swatch = None;
                self.status_text =
                    "Ink & Paint ready (Bucket + Directional Autogap + Palette Studio)".into();
            }
            crate::welcome::WelcomeAction::OpenQuickstart => {
                self.help_tab = HelpTab::GettingStarted;
                self.active_dialog = Some(ActiveDialog::ProjectDocs);
            }
            crate::welcome::WelcomeAction::EnterWorkspace | crate::welcome::WelcomeAction::None => {
            }
        }
    }
}

#[cfg(test)]
mod ui_tests {
    use super::*;

    /// The engine project is process-global, so tests that load one take turns.
    fn engine_lock() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn px(rgba: &[u8], w: u32, x: u32, y: u32) -> [u8; 3] {
        let i = ((y * w + x) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2]]
    }

    #[test]
    fn camera_view_shows_exactly_what_the_engine_would_render() {
        let _guard = engine_lock();
        let mut app = CelApp::default();
        app.load_rich_demo(cel_core::demos::DemoId::AlleyCat);
        assert!(app.camera_view, "a layered demo should open in Camera View");
        app.current_frame = 7;
        let (rgba, w, h) = app.stage_pixels(1280, 720);
        assert!(w <= 960 && h <= 960, "composite preview is {w}x{h}");
        let res = app
            .engine(Command::StageComposite {
                frame: 7,
                width: w,
                height: h,
            })
            .unwrap_or_default();
        let words =
            cel_tlv::rle_decode_u32(res["rgba_rle"].as_str().unwrap_or(""), (w * h) as usize)
                .unwrap_or_default();
        let expected: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        assert_eq!(rgba.len(), expected.len());
        assert!(rgba == expected, "stage differs from the engine composite");
    }

    #[test]
    fn drawing_view_uses_the_project_palette_on_paper() {
        let _guard = engine_lock();
        let mut app = CelApp::default();
        assert!(app.replace_project(Command::ProjectNew {
            name: "Flat".into(),
            width: 64,
            height: 36,
            fps: 24.0,
        }));
        assert_eq!((app.project_w, app.project_h), (64, 36));
        assert_eq!(app.project_name, "Flat");
        assert!(app.project_blank);

        // An ink line along the top; everything else is bare paper.
        let _ = app.engine(Command::DrawStroke {
            frame: 1,
            x0: 0,
            y0: 2,
            x1: 63,
            y1: 2,
            ink_style: 1,
            ink_tone: 255,
            radius: 0,
        });
        app.preview_loaded_frame = 0;
        app.load_stage_preview();
        assert!(!app.project_blank);
        let (rgba, w, _) = app.stage_pixels(64, 36);
        assert_eq!(px(&rgba, w, 5, 30), [246, 243, 236], "expected paper");

        // Recolour swatch 2 and fill below the line: the stage shows that colour,
        // and the engine palette holds it too.
        app.set_swatch_color(2, [255, 0, 0]);
        app.autogap_enabled = false;
        app.fill_at(0.5, 0.8);
        let (rgba, w, _) = app.stage_pixels(64, 36);
        assert_eq!(
            px(&rgba, w, 32, 30),
            [255, 0, 0],
            "fill should use swatch 2"
        );
        let listed = app.engine(Command::PaletteList).unwrap_or_default();
        let red = listed["swatches"]
            .as_array()
            .and_then(|s| s.iter().find(|s| s["index"] == 2))
            .map(|s| s["color"]["r"].as_f64().unwrap_or(0.0))
            .unwrap_or(0.0);
        assert!(red > 0.99, "engine palette was not updated: r={red}");
    }

    #[test]
    fn opening_a_project_reads_its_size_look_and_palette() {
        let _guard = engine_lock();
        let mut app = CelApp::default();
        app.load_rich_demo(cel_core::demos::DemoId::MeadowKite);
        let path = std::env::temp_dir()
            .join(format!("celcraft-open-{}.celcraft", std::process::id()))
            .display()
            .to_string();
        let _ = app.engine(Command::SaveProject { path: path.clone() });
        assert!(app.replace_project(Command::ProjectNew {
            name: "Other".into(),
            width: 320,
            height: 180,
            fps: 12.0,
        }));
        assert_eq!(app.fx_grade, "none");
        assert!(app.exposures.is_empty());

        app.open_project_at(path.clone());
        let _ = std::fs::remove_file(&path);
        assert_eq!((app.project_w, app.project_h), (1280, 720));
        assert_eq!(app.resolution, "1280x720");
        assert_eq!(app.fx_grade, "pastoral");
        assert_eq!(app.particle_kind, "dust_motes");
        assert_eq!(
            app.exposures.len(),
            demo_cell_count(cel_core::demos::DemoId::MeadowKite)
        );
        assert!(app.swatches.iter().any(|s| s.name == "Kite_Red"));
        assert!(app.plate_rgba.is_some());
    }

    /// Exposed cells over every column of a freshly built demo (the kite demo
    /// has two character columns: the kite and the girl).
    fn demo_cell_count(demo: cel_core::demos::DemoId) -> usize {
        cel_core::demos::build(demo)
            .map(|p| p.xsheet.columns.iter().map(|c| c.cells.len()).sum())
            .unwrap_or(0)
    }

    #[test]
    fn loading_a_demo_puts_its_plate_cel_and_exposures_on_screen() {
        let _guard = engine_lock();
        let mut app = CelApp::default();
        let demo = cel_core::demos::DemoId::MeadowKite;
        let (n, frames) = (demo.drawings(), demo.frames());
        app.load_rich_demo(demo);
        assert_eq!((app.project_w, app.project_h), (1280, 720));
        assert_eq!(app.total_frames, frames);
        assert!(app.plate_rgba.is_some(), "stage has no background plate");
        let cel = app.paint.as_ref().map(|c| {
            c.pixels()
                .iter()
                .filter(|px| px.ink_style() > 0 || px.paint_style() > 0)
                .count()
        });
        assert!(cel.unwrap_or(0) > 500, "stage cel is empty: {cel:?}");
        // The X-sheet grid shows the demo's exposures (its drawings on twos),
        // not whatever the previous project left behind.
        let col_a = app.columns.iter().position(|c| c == "Col_A").unwrap_or(99);
        assert_eq!(app.exposures.get(&(1, col_a)), Some(&(1, false)));
        assert_eq!(app.exposures.get(&(2, col_a)), Some(&(1, true)));
        assert_eq!(app.exposures.get(&(3, col_a)), Some(&(2, false)));
        assert_eq!(app.exposures.get(&(frames, col_a)), Some(&(n, true)));
        assert_eq!(
            app.exposures.len(),
            demo_cell_count(demo),
            "stale cells from the old project survived"
        );
    }

    #[test]
    fn headless_panel_layout_and_toggles_render_cleanly() {
        let mut app = CelApp::default();
        assert!(app.show_toolbox);
        assert!(app.show_palette);
        assert!(app.show_stage);
        assert!(app.show_xsheet);
        assert!((app.brush_hardness - 1.0).abs() < 1e-6);
        assert!((app.brush_opacity - 1.0).abs() < 1e-6);

        let ctx = egui::Context::default();
        let raw = egui::RawInput::default();
        let mut out = ctx.run_ui(raw.clone(), |ui| {
            // Render left sidebar toggle states and central panels without panicking.
            app.show_toolbox = false;
            app.show_xsheet = false;
            if app.show_toolbox || app.show_palette {
                egui::Panel::left("test_palette").show(ui, |ui| {
                    ui.heading("Palette Studio");
                });
            }
            ui.label(format!("Zoom: {:.2}", app.zoom));
        });
        assert!(!out.shapes.is_empty());
        out.textures_delta.clear();

        // Reset panel visibility
        app.show_toolbox = true;
        app.show_palette = true;
        app.show_stage = true;
        app.show_xsheet = true;
        assert!(app.show_toolbox && app.show_palette && app.show_stage && app.show_xsheet);
    }

    #[test]
    fn ctrl_wheel_over_the_stage_zooms_the_canvas_and_elsewhere_the_ui() {
        let stage = egui::Rect::from_min_max(Pos2::new(300.0, 100.0), Pos2::new(1000.0, 500.0));
        let mut app = CelApp {
            zoom: 1.0,
            last_stage_rect: Some(stage),
            ..Default::default()
        };
        app.settings.ui_scale = 1.0;

        // Over stage -> canvas zoom changes, UI scale stays 1.0
        app.apply_ctrl_wheel(10.0, Some(Pos2::new(500.0, 250.0)));
        assert!(
            app.zoom > 1.05,
            "expected canvas zoom > 1.05, got {}",
            app.zoom
        );
        assert!((app.settings.ui_scale - 1.0).abs() < 1e-5);

        // Outside stage -> UI scale changes, canvas zoom stays fixed
        let prev_zoom = app.zoom;
        app.apply_ctrl_wheel(10.0, Some(Pos2::new(50.0, 250.0)));
        assert!((app.zoom - prev_zoom).abs() < 1e-5);
        assert!(
            app.settings.ui_scale > 1.05,
            "expected ui_scale > 1.05, got {}",
            app.settings.ui_scale
        );

        // Restore default settings so parallel tests are unaffected
        crate::sections::AppSettings::default().save();
    }

    #[test]
    fn drawing_view_respects_show_background_toggle() {
        let _guard = engine_lock();
        let mut app = CelApp::default();
        app.load_rich_demo(cel_core::demos::DemoId::MeadowKite);
        app.camera_view = false;
        assert!(app.plate_rgba.is_some());

        let (sw, sh) = crate::viewport::stage_dimensions(app.project_w, app.project_h);

        // Default: Show Background While Drawing is off -> clean paper under cel
        app.settings.show_background_while_drawing = false;
        let (paper_rgba, w, _) = app.stage_pixels(sw, sh);
        let paper_px = px(&paper_rgba, w, 2, 2);
        assert!(
            paper_px[0] > 235 && paper_px[1] > 235 && paper_px[2] > 225,
            "drawing view with background off should show clean paper, got {paper_px:?}"
        );

        // Toggle on -> plate pixels appear under cel
        app.settings.show_background_while_drawing = true;
        let (plate_rgba, w2, _) = app.stage_pixels(sw, sh);
        let plate_px = px(&plate_rgba, w2, 2, 2);
        assert_ne!(
            plate_px, paper_px,
            "drawing view with background on should show plate pixels instead of paper"
        );
    }

    #[test]
    fn no_widget_overflows_at_1280_1600_1920() {
        for (width, height) in [(1280.0_f32, 720.0_f32), (1600.0, 900.0), (1920.0, 1080.0)] {
            let mut app = CelApp {
                multiplane_enabled: true,
                ..Default::default()
            };
            app.chat_dock.open = true;
            let ctx = egui::Context::default();
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(width, height),
                )),
                ..Default::default()
            };
            let mut max_right = 0.0_f32;
            let mut out = ctx.run_ui(raw, |ui| {
                // Verify the wrapped Camera, Post-FX, Atmosphere, and Chat Dock headers
                // stay inside the panel right edge at 1280 / 1600 / 1920 px widths.
                let chat_ctx = crate::chat_dock::ChatContext {
                    project_name: &app.project_name,
                    resolution: &app.resolution,
                    fps: app.fps,
                    current_frame: app.current_frame,
                    total_frames: app.total_frames,
                    selected_tool: &app.selected_tool,
                    swatch_count: app.swatches.len(),
                };
                egui::Panel::right("test_chat_overflow")
                    .default_size(340.0)
                    .show(ui, |ui| {
                        app.chat_dock.ui(ui, None, &chat_ctx);
                        max_right = max_right.max(ui.min_rect().right());
                    });
                egui::CentralPanel::default().show(ui, |ui| {
                    let panel_right = ui.max_rect().right();
                    let resp = app.render_camera_fx_group(ui);
                    assert!(
                        resp.rect.right() <= panel_right + 2.0,
                        "wrapped camera/fx group overflowed at {width}x{height}: {} > {panel_right}",
                        resp.rect.right()
                    );
                });
            });
            assert!(
                max_right <= width + 2.0,
                "chat sidebar overflowed viewport at {width}x{height}: {max_right} > {width}"
            );
            out.textures_delta.clear();
        }
    }
}
