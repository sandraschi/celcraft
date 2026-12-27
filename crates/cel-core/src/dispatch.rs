//! Universal Command Bus for headless CLI, MCP, and egui in-process UI.
#![forbid(unsafe_code)]

use crate::project::{Project, ProjectPreset, Shot};
use crate::scene;
use crate::tnz_import::{export_project_to_tnz, import_tnz_to_project, parse_tnz};
use cel_audio::analyze_dialogue_lip_sync;
use cel_dsp::{
    binarize_sauvola, compute_optical_flow, ingest_scanned_cel, propagate_seed, PegRegistration,
    SauvolaParams,
};
use cel_render::normal_map::{
    apply_cel_lighting, compute_distance_field, synthesize_normal_map, SurfaceNormal,
};
use cel_render::{
    cpu_parallax_rgba, parallax_rgba, ExportFormat, FrameRenderGraph, MultiplaneCamera,
    ProResPipeConfig, RenderNode,
};
use cel_tlv::autogap::{generate_autogap_barriers, AutogapConfig};
use cel_tlv::barrier::BarrierMask;
use cel_tlv::fill::flood_fill;
use cel_tlv::legacy_tlv::decode_tlv;
use cel_tlv::vector_tape::VectorTapeSegment;
use cel_tlv::{ColorRgba, PackedPixel, TlvCanvas};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::Write;
use std::sync::RwLock;

/// Canonical command variants.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "command", content = "params")]
pub enum Command {
    /// Return engine status, active crates, and memory footprint.
    Status,
    /// Create a new animation project.
    ProjectNew {
        name: String,
        width: u32,
        height: u32,
        fps: f32,
    },
    /// List all swatches in the active palette.
    PaletteList,
    /// Set or update a color swatch in the active palette.
    PaletteSetSwatch {
        index: u16,
        name: String,
        r: f32,
        g: f32,
        b: f32,
        a: f32,
        tag: Option<String>,
    },
    /// Get the current X-Sheet matrix.
    XSheetGet { column: Option<String> },
    /// Set an exposure cell in the X-Sheet.
    XSheetSetCell {
        column: String,
        frame: u32,
        level_frame: u32,
        is_hold: bool,
    },
    /// Clear an exposure cell in the X-Sheet.
    XSheetClearCell { column: String, frame: u32 },
    /// Isolate a swatch index for audit rendering, or None to clear isolation.
    PaletteIsolateSwatch { index: Option<u16> },
    /// Query dual-channel 32-bit canvas buffer information.
    CanvasInfo { width: u32, height: u32 },
    /// Load a deterministic demo scene preset ("pastoral", "cyberpunk", "retro80s").
    DemoScene { preset: String },
    /// Load a bundled studio demo as the active project: a painted plate, an
    /// animated ink-and-paint cel layer, camera keyframes, post-FX and particles.
    /// `demo` is `meadow-kite`, `alley-cat` or `cockpit-lock`.
    LoadDemo { demo: String },
    /// List the bundled studio demos with their slugs and descriptions.
    ListDemos,
    /// Summarise the active project without its pixels: name, size, timeline,
    /// columns, camera, post-FX, particles, layer count and whether it is blank.
    ProjectInfo,
    /// Composite `frame` exactly as delivery does (layers, camera, particles,
    /// post-FX) at `width` x `height` and return it as RLE `u32` RGBA words.
    StageComposite { frame: u32, width: u32, height: u32 },
    /// Run directional autogap detection to bridge line art gaps.
    AutogapBridge {
        max_gap_distance: Option<f32>,
        cone_angle_deg: Option<f32>,
    },
    /// Execute anti-aliasing aware scanline flood fill.
    FloodFill {
        seed_x: u32,
        seed_y: u32,
        paint_style: u16,
        use_autogap: bool,
    },
    /// Add a non-destructive vector tape Bézier segment.
    VectorTapeAdd {
        p0: (f32, f32),
        p1: (f32, f32),
        p2: (f32, f32),
    },
    /// Calculate Acme/Oxberry peg alignment registration.
    PegAlign {
        center_x: f64,
        center_y: f64,
        angle_deg: f64,
    },
    /// Run adaptive Sauvola binarization on an image scan with SAT.
    BinarizeScan {
        width: usize,
        height: usize,
        window_radius: Option<u32>,
        k: Option<f64>,
    },
    /// Render a frame through the Evaluator DAG.
    RenderFrame {
        frame_number: u32,
        format: String,
        enable_normal_map: bool,
    },
    /// Synthesize 2.5D surface normal maps from region mattes and apply rim lighting.
    NormalMapSynthesize {
        width: usize,
        height: usize,
        light_dir: [f32; 3],
        ambient: Option<f32>,
    },
    /// Analyze speech audio using LPC formant tracking and map to anime mouth shapes.
    AudioLipSync {
        sample_rate: Option<u32>,
        fps: Option<f32>,
        duration_sec: Option<f32>,
    },
    /// Calculate dense optical flow and propagate region fill seeds across keyframes.
    OpticalFlowPropagate {
        seed_x: u32,
        seed_y: u32,
        shift_x: i32,
        shift_y: i32,
    },
    /// Import an OpenToonz .tnz scene file directly into the project AST.
    ImportTnz { tnz_content: String },
    /// Open a `.tnz` scene file on disk along with its `.tlv` levels, `.tpl` palettes, and image plates.
    OpenScene { path: String },
    /// Export the active project as an OpenToonz .tnz scene file.
    ExportTnz,
    /// Decode and import an OpenToonz binary .tlv level into the project.
    ImportTlv { level_name: String, tlv_hex: String },
    /// Configure 3D multiplane camera rig and depth-of-field bokeh.
    ConfigureMultiplaneCamera {
        pos_x: f32,
        pos_y: f32,
        pos_z: f32,
        focal_distance: f32,
        aperture: f32,
    },
    /// Ingest a batch of scanned cels with automated peg deskew and Sauvola binarization.
    IngestScanBatch {
        level_name: String,
        width: usize,
        height: usize,
        frame_count: usize,
    },
    /// Render a deterministic anime-style animation to real PNG frames on disk.
    ///
    /// Unlike `RenderFrame` (metadata only), this writes pixels.
    RenderAnimation {
        width: u32,
        height: u32,
        frame_count: u32,
        fps: f32,
        output_dir: String,
    },
    /// Serialize the active project to JSON (used for undo snapshots).
    ProjectJson,
    /// Replace the active project from a JSON snapshot.
    LoadProjectJson { project_json: String },
    /// Save the active project to a `.celcraft` JSON file.
    SaveProject { path: String },
    /// Open a `.celcraft` project JSON file as the active project.
    OpenProject { path: String },
    /// Paint an ink stroke onto a frame's paint layer at project resolution.
    ///
    /// `radius` 0 is one pixel. Larger values stamp a disc. The radius is clamped to 64.
    DrawStroke {
        frame: u32,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        ink_style: u16,
        ink_tone: u8,
        radius: u32,
        #[serde(default)]
        column: Option<String>,
    },
    /// Paint a soft round ink stroke with radial falloff, opacity, and spacing (Tier 11.1).
    DrawSoftStroke {
        frame: u32,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        ink_style: u16,
        ink_tone: u8,
        radius: u32,
        hardness: f32,
        opacity: f32,
        spacing: f32,
    },
    /// Export the project's level cels (`paint_<n>`) and palette to an OpenToonz `.tlv` file (Tier 11.3).
    ExportTlv { path: String },
    /// Import an OpenToonz `.tlv` file from disk into `paint_<frame_id>` (or `<level_name>_<frame_id>`) and expose on the active shot's character column (Tier 11.3).
    ImportTlvFile {
        path: String,
        level_name: Option<String>,
        import_palette: bool,
    },
    /// Add or replace a depth-sorted compositing layer (PNG plate or X-sheet cel column) (Tier 13).
    AddLayer {
        name: String,
        plate_path: Option<String>,
        column: Option<String>,
        z_depth: f32,
        opacity: f32,
        blend: String,
    },
    /// List all compositing layers in the active project sorted back-to-front (Tier 13).
    ListLayers,
    /// Remove a compositing layer by name (Tier 13).
    RemoveLayer { name: String },
    /// Insert or update a keyframed multiplane camera pose at `frame` (Tier 13).
    SetCameraKeyframe {
        frame: u32,
        pos_x: f32,
        pos_y: f32,
        pos_z: f32,
        focal_distance: f32,
        aperture: f32,
        easing: String,
    },
    /// List all camera keyframes in the active project (Tier 13).
    ListCameraKeyframes,
    /// Configure post-FX (bloom, sun shafts, 2.5D rim light, color grade, film grain) (Tier 13).
    ConfigurePostFx {
        bloom_strength: f32,
        bloom_threshold: f32,
        bloom_radius: u32,
        sun_shafts: f32,
        sun_x: f32,
        sun_y: f32,
        rim_light: f32,
        grade_preset: String,
        grain: f32,
    },
    /// Translate, scale, and rotate a frame cel or rectangular selection `[x, y, w, h]` (Tier 13).
    TransformCel {
        frame: u32,
        region: Option<[u32; 4]>,
        dx: f32,
        dy: f32,
        scale: f32,
        angle_deg: f32,
        #[serde(default)]
        column: Option<String>,
    },
    /// Configure procedural atmospheric particles (rain, snow, cherry_blossoms, dust_motes) (Tier 14).
    ConfigureParticles {
        kind: String,
        density: u32,
        wind_x: f32,
        fall_speed: f32,
        size: f32,
        opacity: f32,
    },
    /// Generate intermediate inbetween cels between `from_frame` and `to_frame` and expose on X-sheet (Tier 15).
    GenerateInbetweens {
        from_frame: u32,
        to_frame: u32,
        steps: u32,
    },
    /// Refine the project's character cutout mask using positive (include) and negative (exclude) click points (Tier 15).
    RefineCutout {
        positive: Vec<(u32, u32)>,
        negative: Vec<(u32, u32)>,
        tolerance: f32,
    },
    /// Export transparent character cels for `start_frame..=end_frame` as a horizontal PNG sprite sheet (Tier 15).
    ExportSpriteSheet {
        start_frame: u32,
        end_frame: u32,
        cell_w: u32,
        cell_h: u32,
        path: String,
    },
    /// Export the active palette to GIMP/Krita/Clip Studio `.gpl` text format (Tier 15).
    ExportPaletteGpl { path: String },
    /// Import a GIMP/Krita `.gpl` palette file into the active project (Tier 15).
    ImportPaletteGpl { path: String },
    /// Draw a tapered cubic Bezier vector ink stroke into a frame cel (Tier 16).
    DrawBezierInk {
        frame: u32,
        p0: [f32; 2],
        p1: [f32; 2],
        p2: [f32; 2],
        p3: [f32; 2],
        ink_style: u16,
        ink_tone: u8,
        start_radius: f32,
        end_radius: f32,
        hardness: f32,
        #[serde(default)]
        column: Option<String>,
    },
    /// Generate an anime cel-shadow band inside `source_paint_style` pixels (Tier 16).
    AutoCelShadow {
        frame: u32,
        source_paint_style: u16,
        shadow_paint_style: u16,
        offset_x: i32,
        offset_y: i32,
        #[serde(default)]
        column: Option<String>,
    },
    /// Export a multi-panel storyboard contact sheet PNG (Tier 17).
    ExportStoryboard {
        start_frame: u32,
        end_frame: u32,
        step: u32,
        cols: u32,
        thumb_w: u32,
        thumb_h: u32,
        path: String,
    },
    /// Build a tinted character-cel onion-skin RLE preview (red past, cyan future) (Tier 17).
    OnionSkinPreview {
        frame: u32,
        backward: u32,
        forward: u32,
        width: u32,
        height: u32,
    },
    /// Batch-render every shot in `project.shots` into per-shot subdirectories (Tier 17).
    RenderAllShots {
        width: u32,
        height: u32,
        output_dir: String,
    },
    /// Clear ink and paint along a disc stroke. `radius` 0 is one pixel.
    EraseStroke {
        frame: u32,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        radius: u32,
        #[serde(default)]
        column: Option<String>,
    },
    /// Read the packed pixel on the cel exposed at `frame`.
    SampleCel {
        frame: u32,
        x: u32,
        y: u32,
        #[serde(default)]
        column: Option<String>,
    },
    /// Append an empty drawing and expose it on `Col_A` at `frame`.
    NewDrawing { frame: u32 },
    /// Binarize a scan into the cel exposed at `frame`. Peg holes are not detected.
    ImportScan { path: String, frame: u32 },
    /// Write a frame as OpenEXR 16-bit float.
    ExportExr {
        frame: u32,
        total_frames: u32,
        width: u32,
        height: u32,
        path: String,
    },
    /// Stream the sequence to FFmpeg as ProRes 4444 (yuva444p10le stdin pipe).
    ExportProRes {
        width: u32,
        height: u32,
        frame_count: u32,
        fps: f32,
        output_path: String,
    },
    /// Write a synthetic speech-like WAV for demos and tests.
    WriteDemoWav { path: String, seconds: f32 },
    /// Decode a WAV and return timeline waveform peaks.
    AudioWaveform { path: String, buckets: usize },
    /// Decode a WAV, run LPC lip-sync, and write exposures into an X-sheet column.
    AudioLipSyncWav {
        path: String,
        fps: f32,
        column: String,
    },
    /// Play a WAV through the default output device.
    PlayAudio { path: String },
    /// Play a WAV from a timeline frame. `scrub` plays a short faded window.
    SeekAudio {
        path: String,
        frame: u32,
        fps: f32,
        scrub: bool,
    },
    /// Append a shot. The active shot stays put.
    AddShot {
        name: String,
        start_frame: u32,
        end_frame: u32,
    },
    /// Rename one shot.
    RenameShot { index: u32, name: String },
    /// Choose which shot the character column comes from.
    SelectShot { index: u32 },
    /// List shots and the active index.
    ListShots,
    /// Stop audio playback.
    StopAudio,
    /// BLAKE3 content-address the project canvases and report duplicates.
    CasIndex,
    /// Flood-fill the paint channel of `paint_{frame}` at project resolution.
    PaintFill {
        frame: u32,
        x: u32,
        y: u32,
        paint_style: u16,
        /// Bridge gaps in the linework first so the fill cannot escape through them.
        #[serde(default)]
        use_autogap: bool,
        #[serde(default)]
        column: Option<String>,
    },
    /// Import a PNG plate as the shot background. Resampled to a 640px long edge.
    ImportPlate { path: String },
    /// Downsample the character cel and plate for the workstation preview.
    StagePreview { frame: u32, width: u32, height: u32 },
    /// Import a still, store it as the plate, and mask the figure.
    ///
    /// The runner is the weight-free corner-background mask (`foreground-v1`).
    /// `runner` is `foreground`, `isnet`, or `toonout`. Neural weights are read from the user cache.
    CutoutCharacter { path: String, runner: String },
    /// Write the figure outline onto the character cel as 1-pixel ink.
    TraceContour { frame: u32 },
    /// Read a bundled CelCraft skill (`SKILL.md`) by name.
    SkillRead { name: String },
    /// Create a new level in `Project::levels` (the scene cast) (Plan 02).
    LevelNew {
        name: String,
        #[serde(default)]
        kind: String,
        #[serde(default)]
        width: Option<u32>,
        #[serde(default)]
        height: Option<u32>,
    },
    /// List all levels in `Project::levels` (Plan 02).
    LevelList,
    /// Rename a level in `Project::levels` by id or name (Plan 02).
    LevelRename { id: String, new_name: String },
    /// Delete a level from `Project::levels` by id or name (Plan 02).
    LevelDelete { id: String },
    /// Duplicate a level and all its drawings under a new name (Plan 02).
    LevelDuplicate { id: String, new_name: String },
    /// Create an empty drawing at `frame` (e.g. `"1"` or `"12a"`) inside `level` (Plan 02).
    DrawingNew { level: String, frame: String },
    /// Append a new X-sheet column bound to `level_id` (Plan 02).
    ColumnAdd {
        name: String,
        level_id: String,
        #[serde(default)]
        kind: Option<String>,
    },
    /// Remove an X-sheet column by name while keeping its level in the scene cast (Plan 02).
    ColumnRemove { name: String },
    /// Reorder an X-sheet column from index `from` to index `to` (Plan 02).
    ColumnMove { from: usize, to: usize },
    /// Update visibility, lock, or opacity on an X-sheet column (Plan 02).
    ColumnSet {
        name: String,
        #[serde(default)]
        visible: Option<bool>,
        #[serde(default)]
        locked: Option<bool>,
        #[serde(default)]
        opacity: Option<f32>,
    },
    /// Expose a level's drawings onto a column starting at `start_frame` on ones/twos/threes (`step`) (Plan 02).
    ExposeLevel {
        level: String,
        column: String,
        start_frame: u32,
        step: u32,
    },
}

/// Global active project store for in-process and CLI dispatching.
static ACTIVE_PROJECT: RwLock<Option<Project>> = RwLock::new(None);
/// Global active working canvas for demo and testing operations.
static ACTIVE_CANVAS: RwLock<Option<TlvCanvas>> = RwLock::new(None);
/// Global active barrier mask.
static ACTIVE_BARRIER: RwLock<Option<BarrierMask>> = RwLock::new(None);

fn with_project<F, R>(f: F) -> R
where
    F: FnOnce(&mut Project) -> R,
{
    let mut lock = ACTIVE_PROJECT.write().unwrap_or_else(|e| e.into_inner());
    if lock.is_none() {
        *lock = Some(Project::seed(ProjectPreset::Pastoral));
    }
    match lock.as_mut() {
        Some(proj) => f(proj),
        None => unreachable!(),
    }
}

fn with_canvas<F, R>(f: F) -> R
where
    F: FnOnce(&mut TlvCanvas, &mut BarrierMask) -> R,
{
    let mut c_lock = ACTIVE_CANVAS.write().unwrap_or_else(|e| e.into_inner());
    let mut b_lock = ACTIVE_BARRIER.write().unwrap_or_else(|e| e.into_inner());

    if c_lock.is_none() {
        let mut canvas = TlvCanvas::new(100, 100);
        canvas.draw_line(10, 10, 30, 10, 1, 255);
        canvas.draw_line(35, 10, 60, 10, 1, 255);
        canvas.draw_line(60, 10, 60, 60, 1, 255);
        canvas.draw_line(10, 60, 60, 60, 1, 255);
        canvas.draw_line(10, 10, 10, 60, 1, 255);
        *c_lock = Some(canvas);
    }
    if b_lock.is_none() {
        *b_lock = Some(BarrierMask::new(100, 100));
    }

    match (c_lock.as_mut(), b_lock.as_mut()) {
        (Some(c), Some(b)) => f(c, b),
        _ => unreachable!(),
    }
}

/// Execute a command through the universal dispatch bus.
pub async fn dispatch(cmd: Command) -> Value {
    match cmd {
        Command::Status => json!({
            "status": "ok",
            "app": "celcraft",
            "version": env!("CARGO_PKG_VERSION"),
            "tier": "Tier 17: ink and paint, X-sheet, layered multiplane composite with camera keyframes, post-FX and particles, storyboard and batch render",
            "engine": "cel-tlv (dual-channel 32-bit packed raster)",
            "crates": [
                "cel-core",
                "cel-tlv",
                "cel-dsp",
                "cel-render",
                "cel-audio",
                "cel-mcp",
                "cel-ui"
            ],
            "zero_unsafe": true,
            "deterministic_oracles": true
        }),
        Command::ProjectNew {
            name,
            width,
            height,
            fps,
        } => {
            let proj = Project::new(name.clone(), width, height, fps);
            let summary = json!({
                "status": "created",
                "name": proj.name,
                "width": proj.width,
                "height": proj.height,
                "fps": proj.fps,
                "palette_swatches": proj.palette.len(),
                "columns": proj.xsheet.columns.len()
            });
            let mut lock = ACTIVE_PROJECT.write().unwrap_or_else(|e| e.into_inner());
            *lock = Some(proj);
            summary
        }
        Command::PaletteList => with_project(|proj| {
            let swatches = proj.palette.all_swatches();
            json!({
                "status": "ok",
                "palette_name": proj.palette.name,
                "count": swatches.len(),
                "swatches": swatches
            })
        }),
        Command::PaletteSetSwatch {
            index,
            name,
            r,
            g,
            b,
            a,
            tag,
        } => with_project(|proj| {
            let color = ColorRgba::new(r, g, b, a);
            match proj.palette.set_swatch(index, name.clone(), color, tag) {
                Ok(()) => json!({
                    "status": "ok",
                    "index": index,
                    "name": name,
                    "color": [r, g, b, a]
                }),
                Err(e) => json!({ "error": e }),
            }
        }),
        Command::XSheetGet { column } => with_project(|proj| {
            if let Some(col_name) = column {
                if let Some(col) = proj.xsheet.find_column(&col_name) {
                    json!({
                        "status": "ok",
                        "column": col
                    })
                } else {
                    json!({ "error": format!("column not found: {col_name}") })
                }
            } else {
                json!({
                    "status": "ok",
                    "total_frames": proj.xsheet.total_frames,
                    "columns": proj.xsheet.columns
                })
            }
        }),
        Command::XSheetSetCell {
            column,
            frame,
            level_frame,
            is_hold,
        } => with_project(|proj| {
            let ok = proj
                .xsheet
                .set_exposure(&column, frame, level_frame, is_hold);
            if ok {
                json!({
                    "status": "ok",
                    "column": column,
                    "frame": frame,
                    "level_frame": level_frame,
                    "is_hold": is_hold
                })
            } else {
                json!({ "error": format!("column not found: {column}") })
            }
        }),
        Command::XSheetClearCell { column, frame } => with_project(|p| {
            let cleared = p.xsheet.clear_exposure(&column, frame);
            if cleared {
                json!({
                    "status": "cleared",
                    "column": column,
                    "frame": frame
                })
            } else {
                json!({ "error": format!("column not found: {column}") })
            }
        }),
        Command::PaletteIsolateSwatch { index } => json!({
            "status": "ok",
            "isolated_swatch": index,
            "mode": if index.is_some() { "isolated_debug" } else { "full_composite" }
        }),
        Command::CanvasInfo { width, height } => {
            let total_pixels = (width as usize).saturating_mul(height as usize);
            let bytes_per_pixel = std::mem::size_of::<PackedPixel>();
            let ram_bytes = total_pixels.saturating_mul(bytes_per_pixel);
            json!({
                "status": "ok",
                "width": width,
                "height": height,
                "total_pixels": total_pixels,
                "bits_per_pixel": 32,
                "ram_bytes": ram_bytes,
                "ram_mb": (ram_bytes as f64) / (1024.0 * 1024.0),
                "format": "PackedPixel (12b ink, 12b paint, 8b tone)"
            })
        }
        Command::DemoScene { preset } => {
            let p_enum = match preset.to_lowercase().as_str() {
                "cyberpunk" | "cyber" => ProjectPreset::CyberpunkNeon,
                "retro80s" | "80s" | "ova" => ProjectPreset::Retro80sOva,
                _ => ProjectPreset::Pastoral,
            };
            let proj = Project::seed(p_enum);
            let summary = json!({
                "status": "seeded",
                "preset": format!("{p_enum:?}"),
                "name": proj.name,
                "resolution": format!("{}x{}", proj.width, proj.height),
                "palette_swatches": proj.palette.len(),
                "columns": proj.xsheet.columns.len(),
                "oracle": "deterministic"
            });
            let mut lock = ACTIVE_PROJECT.write().unwrap_or_else(|e| e.into_inner());
            *lock = Some(proj);
            summary
        }
        Command::ListDemos => {
            let demos: Vec<Value> = crate::demos::DemoId::ALL
                .iter()
                .map(|d| {
                    json!({
                        "demo": d.slug(),
                        "title": d.title(),
                        "summary": d.summary(),
                        "meta": d.meta()
                    })
                })
                .collect();
            json!({ "status": "ok", "count": demos.len(), "demos": demos })
        }
        Command::LoadDemo { demo } => {
            let Some(id) = crate::demos::DemoId::parse_str(&demo) else {
                let known: Vec<&str> = crate::demos::DemoId::ALL.iter().map(|d| d.slug()).collect();
                return json!({
                    "status": "error",
                    "error": format!("unknown demo: {demo}"),
                    "available": known
                });
            };
            match crate::demos::build(id) {
                Ok(proj) => {
                    let mut ink_pixels = 0usize;
                    let mut paint_pixels = 0usize;
                    for canvas in proj.canvases.values() {
                        for px in canvas.pixels() {
                            if px.ink_style() > 0 && px.ink_tone() > 0 {
                                ink_pixels += 1;
                            }
                            if px.paint_style() > 0 {
                                paint_pixels += 1;
                            }
                        }
                    }
                    let layers: Vec<&str> = proj.layers.iter().map(|l| l.name.as_str()).collect();
                    let summary = json!({
                        "status": "ok",
                        "demo": id.slug(),
                        "title": id.title(),
                        "resolution": format!("{}x{}", proj.width, proj.height),
                        "frames": proj.xsheet.total_frames,
                        "drawings": proj.canvases.len(),
                        "ink_pixels": ink_pixels,
                        "paint_pixels": paint_pixels,
                        "layers": layers,
                        "camera_keyframes": proj.camera_keyframes.len(),
                        "palette_swatches": proj.palette.len()
                    });
                    let mut lock = ACTIVE_PROJECT.write().unwrap_or_else(|e| e.into_inner());
                    *lock = Some(proj);
                    summary
                }
                Err(e) => json!({ "status": "error", "error": e }),
            }
        }
        Command::AutogapBridge {
            max_gap_distance,
            cone_angle_deg,
        } => with_canvas(|canvas, mask| {
            let config = AutogapConfig {
                max_gap_distance: max_gap_distance.unwrap_or(20.0),
                cone_angle_deg: cone_angle_deg.unwrap_or(60.0),
                align_angle_deg: 60.0,
                backtrack_k: 3,
            };
            let bridges = generate_autogap_barriers(canvas, &config, mask);
            json!({
                "status": "ok",
                "bridges_created": bridges,
                "max_gap": config.max_gap_distance,
                "cone_angle": config.cone_angle_deg
            })
        }),
        Command::FloodFill {
            seed_x,
            seed_y,
            paint_style,
            use_autogap,
        } => with_canvas(|canvas, mask| {
            if use_autogap {
                let config = AutogapConfig::default();
                let _ = generate_autogap_barriers(canvas, &config, mask);
            }
            match flood_fill(canvas, seed_x, seed_y, paint_style, Some(mask)) {
                Ok(filled) => json!({
                    "status": "ok",
                    "seed": [seed_x, seed_y],
                    "paint_style": paint_style,
                    "pixels_filled": filled,
                    "autogap_active": use_autogap
                }),
                Err(e) => json!({ "error": e.to_string() }),
            }
        }),
        Command::VectorTapeAdd { p0, p1, p2 } => with_canvas(|_canvas, mask| {
            let tape = VectorTapeSegment::new(p0, p1, p2);
            tape.rasterize_into(mask, 30);
            json!({
                "status": "ok",
                "vector_tape": {
                    "p0": [p0.0, p0.1],
                    "p1": [p1.0, p1.1],
                    "p2": [p2.0, p2.1]
                },
                "rasterized_into_barrier": true
            })
        }),
        Command::PegAlign {
            center_x,
            center_y,
            angle_deg,
        } => {
            let angle_rad = angle_deg.to_radians();
            let reg = PegRegistration::new(center_x, center_y, angle_rad);
            let matrix = reg.affine_matrix();
            json!({
                "status": "ok",
                "peg_registration": {
                    "center": [center_x, center_y],
                    "angle_deg": angle_deg,
                    "angle_rad": angle_rad,
                    "affine_matrix": matrix
                }
            })
        }
        Command::BinarizeScan {
            width,
            height,
            window_radius,
            k,
        } => {
            let params = SauvolaParams {
                window_radius: window_radius.unwrap_or(15),
                k: k.unwrap_or(0.35),
                r: 128.0,
            };
            let total = width.saturating_mul(height);
            let mut scan = vec![220u8; total];
            for i in 0..height {
                let row = i.saturating_mul(width);
                if let Some(p) = scan.get_mut(row.saturating_add(width / 2)) {
                    *p = 40;
                }
            }

            match binarize_sauvola(width, height, &scan, params) {
                Ok(output) => {
                    let ink_count = output.iter().filter(|&&p| p == 0).count();
                    json!({
                        "status": "ok",
                        "width": width,
                        "height": height,
                        "total_pixels": total,
                        "ink_pixels": ink_count,
                        "algorithm": "Sauvola (SAT O(1))"
                    })
                }
                Err(e) => json!({ "error": e.to_string() }),
            }
        }
        Command::RenderFrame {
            frame_number,
            format,
            enable_normal_map,
        } => {
            let fmt = match format.to_lowercase().as_str() {
                "exr" | "openexr" => ExportFormat::OpenExr16F,
                "prores" | "prores4444" => ExportFormat::ProRes4444,
                _ => ExportFormat::PngSequence,
            };
            let mut graph = FrameRenderGraph::new(frame_number);
            graph.add_node(RenderNode::LayerComposite {
                level_name: "Col_A".into(),
                frame_idx: frame_number,
                opacity: 1.0,
                blend_mode: "normal".into(),
            });
            if enable_normal_map {
                graph.add_node(RenderNode::NormalLighting {
                    enabled: true,
                    light_direction: [0.577, 0.577, 0.577],
                    rim_color: ColorRgba::new(0.4, 0.7, 1.0, 1.0),
                    ambient_intensity: 0.3,
                });
            }

            let prores_pipe = if fmt == ExportFormat::ProRes4444 {
                Some(ProResPipeConfig::default().ffmpeg_command_args())
            } else {
                None
            };

            json!({
                "status": "rendered",
                "frame": frame_number,
                "format": format!("{fmt:?}"),
                "dag_nodes": graph.nodes.len(),
                "normal_map_active": enable_normal_map,
                "prores_pipe_command": prores_pipe,
                "export": "metadata_only",
                "note": "RenderFrame computes the DAG and returns metadata; it writes no pixels. Use render-animation to write real PNG frames."
            })
        }
        Command::NormalMapSynthesize {
            width,
            height,
            light_dir,
            ambient,
        } => {
            let total = width.saturating_mul(height);
            let mut mask = vec![false; total];
            // Synthetic circular region
            let cx = (width / 2) as f32;
            let cy = (height / 2) as f32;
            let radius = (width.min(height) / 3) as f32;
            for y in 0..height {
                for x in 0..width {
                    let dx = (x as f32) - cx;
                    let dy = (y as f32) - cy;
                    if (dx * dx + dy * dy) <= (radius * radius) {
                        if let Some(m) = mask.get_mut(y * width + x) {
                            *m = true;
                        }
                    }
                }
            }

            let dist = compute_distance_field(width, height, &mask);
            let cpu_normals = synthesize_normal_map(width, height, &dist, 10.0);
            let synth =
                cel_render::normal_map::synthesize_normal_map_auto(width, height, &dist, 10.0);
            let normals_match = synth.normals.len() == cpu_normals.len()
                && synth.normals.iter().zip(cpu_normals.iter()).all(|(a, b)| {
                    (a.x - b.x).abs() < 1e-4 && (a.y - b.y).abs() < 1e-4 && (a.z - b.z).abs() < 1e-4
                });
            let normals = synth.normals;

            // Sample lighting on center and edge
            let center_normal = normals
                .get((height / 2) * width + (width / 2))
                .copied()
                .unwrap_or(SurfaceNormal::FLAT);
            let edge_normal = normals
                .get(((cy - radius + 2.0) as usize) * width + (width / 2))
                .copied()
                .unwrap_or(SurfaceNormal::FLAT);

            let base = ColorRgba::new(0.9, 0.7, 0.5, 1.0);
            let rim = ColorRgba::new(0.2, 0.8, 1.0, 1.0);
            let amb = ambient.unwrap_or(0.35);

            let lit_center = apply_cel_lighting(base, center_normal, &light_dir, rim, amb);
            let lit_edge = apply_cel_lighting(base, edge_normal, &light_dir, rim, amb);

            json!({
                "status": "ok",
                "width": width,
                "height": height,
                "total_normals": normals.len(),
                "normal_device": synth.device,
                "normal_detail": synth.detail,
                "normal_matches_cpu": normals_match,
                "center_normal": [center_normal.x, center_normal.y, center_normal.z],
                "edge_normal": [edge_normal.x, edge_normal.y, edge_normal.z],
                "lit_center_color": [lit_center.r, lit_center.g, lit_center.b],
                "lit_edge_rim_color": [lit_edge.r, lit_edge.g, lit_edge.b]
            })
        }
        Command::AudioLipSync {
            sample_rate,
            fps,
            duration_sec,
        } => {
            let sr = sample_rate.unwrap_or(16000);
            let f_rate = fps.unwrap_or(24.0);
            let dur = duration_sec.unwrap_or(1.0);

            // Generate synthetic speech-like utterance (sine wave sweeping through vowels)
            let total_samples = ((sr as f32) * dur) as usize;
            let mut samples = Vec::with_capacity(total_samples);
            for i in 0..total_samples {
                let t = (i as f32) / (sr as f32);
                // Swept tone simulating speech cadence
                let freq = 200.0 + 400.0 * (t * 4.0).sin().abs();
                let amp = (t * 6.0).sin().abs(); // envelope
                samples.push(amp * (2.0 * std::f32::consts::PI * freq * t).sin());
            }

            match analyze_dialogue_lip_sync(&samples, sr, f_rate) {
                Ok(exposures) => {
                    let mouth_shapes: Vec<String> = exposures
                        .iter()
                        .map(|e| e.phoneme.as_str().to_string())
                        .collect();
                    json!({
                        "status": "ok",
                        "sample_rate": sr,
                        "fps": f_rate,
                        "frames_classified": exposures.len(),
                        "mouth_shapes": mouth_shapes,
                        "oracle": "LPC Formant (A/I/U/E/O)"
                    })
                }
                Err(e) => json!({ "error": e.to_string() }),
            }
        }
        Command::OpticalFlowPropagate {
            seed_x,
            seed_y,
            shift_x,
            shift_y,
        } => {
            let width = 50;
            let height = 50;
            let mut prev = vec![255u8; width * height];
            let mut curr = vec![255u8; width * height];

            let px = seed_x as usize;
            let py = seed_y as usize;
            if px < width && py < height {
                if let Some(p) = prev.get_mut(py * width + px) {
                    *p = 0;
                }
            }

            let nx = ((seed_x as i32) + shift_x).clamp(0, width as i32 - 1) as usize;
            let ny = ((seed_y as i32) + shift_y).clamp(0, height as i32 - 1) as usize;
            if let Some(p) = curr.get_mut(ny * width + nx) {
                *p = 0;
            }

            match compute_optical_flow(&prev, &curr, width, height, 8) {
                Ok(flow) => {
                    let (prop_x, prop_y) = propagate_seed(seed_x, seed_y, &flow, width, height);
                    json!({
                        "status": "ok",
                        "initial_seed": [seed_x, seed_y],
                        "target_shift": [shift_x, shift_y],
                        "propagated_seed": [prop_x, prop_y],
                        "algorithm": "Block Matching Optical Flow"
                    })
                }
                Err(e) => json!({ "error": e.to_string() }),
            }
        }
        Command::ImportTnz { tnz_content } => match parse_tnz(&tnz_content) {
            Ok(scene) => {
                let proj = import_tnz_to_project(&scene);
                let col_count = proj.xsheet.column_count();
                let total_frames = proj.xsheet.total_frames;
                let proj_name = proj.name.clone();

                let mut lock = ACTIVE_PROJECT.write().unwrap_or_else(|e| e.into_inner());
                *lock = Some(proj);

                json!({
                    "status": "ok",
                    "project_name": proj_name,
                    "columns": col_count,
                    "total_frames": total_frames,
                    "imported_from": "OpenToonz .tnz"
                })
            }
            Err(e) => json!({ "error": e }),
        },
        Command::OpenScene { path } => {
            match crate::open_scene::open_scene(std::path::Path::new(&path)) {
                Ok((proj, report)) => {
                    let mut lock = ACTIVE_PROJECT.write().unwrap_or_else(|e| e.into_inner());
                    *lock = Some(proj);
                    json!({
                        "status": "ok",
                        "path": path,
                        "scene_name": report.scene_name,
                        "width": report.width,
                        "height": report.height,
                        "fps": report.fps,
                        "total_frames": report.total_frames,
                        "tlv_levels_loaded": report.tlv_levels_loaded,
                        "tlv_drawings_loaded": report.tlv_drawings_loaded,
                        "plate_layers_loaded": report.plate_layers_loaded,
                        "palettes_loaded": report.palettes_loaded,
                        "warnings": report.warnings
                    })
                }
                Err(e) => json!({ "error": e }),
            }
        }
        Command::ExportTnz => with_project(|proj| {
            let tnz = export_project_to_tnz(proj);
            json!({
                "status": "ok",
                "tnz": tnz,
                "project_name": proj.name
            })
        }),
        Command::ImportTlv {
            level_name,
            tlv_hex,
        } => {
            let raw_bytes: Result<Vec<u8>, _> = (0..tlv_hex.len())
                .step_by(2)
                .map(|i| {
                    if i + 2 <= tlv_hex.len() {
                        u8::from_str_radix(&tlv_hex[i..i + 2], 16).map_err(|e| e.to_string())
                    } else {
                        Err("odd hex length".to_string())
                    }
                })
                .collect();

            match raw_bytes {
                Ok(bytes) => match decode_tlv(&bytes) {
                    Ok(tlv_file) => with_project(|proj| {
                        let frame_count = tlv_file.frames.len();
                        for (fid, canvas) in tlv_file.frames {
                            let key = format!("{}_{}", level_name, fid);
                            proj.canvases.insert(key, canvas);
                        }
                        json!({
                            "status": "ok",
                            "level_name": level_name,
                            "frames_imported": frame_count,
                            "palette_swatches": tlv_file.palette.len(),
                            "canvas_dimensions": [tlv_file.width, tlv_file.height]
                        })
                    }),
                    Err(e) => json!({ "error": e.to_string() }),
                },
                Err(e) => json!({ "error": format!("invalid hex: {}", e) }),
            }
        }
        Command::ConfigureMultiplaneCamera {
            pos_x,
            pos_y,
            pos_z,
            focal_distance,
            aperture,
        } => {
            let cam = MultiplaneCamera {
                pos_x,
                pos_y,
                pos_z,
                focal_distance,
                aperture,
                fov_deg: 60.0,
            };
            with_project(|p| {
                p.camera = cam;
            });

            let fg_z = (focal_distance / 2.0).max(10.0);
            let bg_z = focal_distance * 2.0;
            let (scale_fg, coc_fg) = cam.evaluate_depth(fg_z);
            let (scale_focal, coc_focal) = cam.evaluate_depth(focal_distance);
            let (scale_bg, coc_bg) = cam.evaluate_depth(bg_z);
            let probe = parallax_probe(&cam, fg_z, bg_z);

            json!({
                "status": "ok",
                "camera": {
                    "pos_x": pos_x,
                    "pos_y": pos_y,
                    "pos_z": pos_z,
                    "focal_distance": focal_distance,
                    "aperture": aperture
                },
                "multiplane_depth_samples": {
                    "foreground": { "scale": scale_fg, "coc_blur": coc_fg },
                    "focal_plane": { "scale": scale_focal, "coc_blur": coc_focal },
                    "background": { "scale": scale_bg, "coc_blur": coc_bg }
                },
                "parallax_device": probe.device,
                "parallax_detail": probe.detail,
                "parallax_matches_cpu": probe.matches_cpu,
                "parallax_marker": {
                    "foreground_x": probe.foreground_x,
                    "background_x": probe.background_x
                }
            })
        }
        Command::IngestScanBatch {
            level_name,
            width,
            height,
            frame_count,
        } => with_project(|proj| {
            let mut processed = 0;
            let col_idx = proj
                .xsheet
                .ensure_column(&level_name, &format!("level_{}", level_name));

            for f in 1..=frame_count {
                let mut raw = vec![240u8; width * height];
                // Simulate scan pencil line
                let line_y =
                    ((height / 2) as i32 + (f as i32 * 2)).clamp(0, height as i32 - 1) as usize;
                for x in (width / 4)..(3 * width / 4) {
                    if let Some(p) = raw.get_mut(line_y * width + x) {
                        *p = 40;
                    }
                }

                if let Ok(binarized) = ingest_scanned_cel(width, height, &raw, None, None) {
                    let mut canvas = TlvCanvas::new(width as u32, height as u32);
                    for y in 0..height {
                        for x in 0..width {
                            let idx = y * width + x;
                            if let Some(&b) = binarized.get(idx) {
                                if b < 128 {
                                    let _ = canvas.set_pixel(
                                        x as u32,
                                        y as u32,
                                        PackedPixel::new(1, 0, 255 - b),
                                    );
                                }
                            }
                        }
                    }
                    let key = format!("{}_{}", level_name, f);
                    proj.canvases.insert(key, canvas);
                    proj.xsheet.set_cell_at(f as u32, col_idx, f as u32, false);
                    processed += 1;
                }
            }

            json!({
                "status": "ok",
                "level_name": level_name,
                "frames_ingested": processed,
                "pipeline": "Acme/Oxberry Affine Warp + O(1) Sauvola Binarization SAT"
            })
        }),
        Command::RenderAnimation {
            width,
            height,
            frame_count,
            fps,
            output_dir,
        } => {
            let dir = std::path::Path::new(&output_dir);
            if let Err(e) = std::fs::create_dir_all(dir) {
                return json!({
                    "status": "error",
                    "error": format!("cannot create output dir: {e}")
                });
            }

            let total = frame_count.max(1);
            let (source, parallax, bokeh, dialogue) = with_project(|project| {
                (
                    scene::delivery_source(project, 1),
                    scene::camera_moves(project),
                    if project.camera.aperture > 0.5 {
                        "cpu"
                    } else {
                        "off"
                    },
                    project.dialogue_path.clone(),
                )
            });
            let mut written = 0u32;
            let mut last = String::new();
            for f in 0..total {
                let rgba = with_project(|project| {
                    scene::compose_delivery_rgba(project, f + 1, width, height)
                });
                let path = dir.join(format!("frame_{:04}.png", f + 1));
                let Some(img) = image::RgbaImage::from_raw(width, height, rgba) else {
                    return json!({
                        "status": "error",
                        "error": "rgba buffer did not match frame dimensions"
                    });
                };
                match img.save(&path) {
                    Ok(()) => {
                        written += 1;
                        last = path.display().to_string();
                    }
                    Err(e) => {
                        return json!({
                            "status": "error",
                            "error": format!("failed to write {}: {e}", path.display())
                        });
                    }
                }
            }

            json!({
                "status": "ok",
                "frames_written": written,
                "output_dir": output_dir,
                "width": width,
                "height": height,
                "fps": fps,
                "first_frame": dir.join("frame_0001.png").display().to_string(),
                "last_frame": last,
                "source": source,
                "engine": "layer stack (plate, cels, particles, post-FX) -> PNG",
                "composite_device": cel_render::last_composite().0,
                "composite_detail": cel_render::last_composite().1,
                "parallax_applied": parallax,
                "bokeh": bokeh,
                "dialogue_path": dialogue
            })
        }
        Command::ProjectJson => with_project(|p| match serde_json::to_value(p) {
            Ok(v) => json!({ "status": "ok", "project": v }),
            Err(e) => json!({ "status": "error", "error": e.to_string() }),
        }),
        Command::LoadProjectJson { project_json } => {
            match serde_json::from_str::<Project>(&project_json) {
                Ok(mut proj) => {
                    scene::ensure_shot(&mut proj);
                    let name = proj.name.clone();
                    let frames = proj.total_drawing_count();
                    let mut lock = ACTIVE_PROJECT.write().unwrap_or_else(|e| e.into_inner());
                    *lock = Some(proj);
                    json!({ "status": "ok", "project_name": name, "canvases": frames })
                }
                Err(e) => json!({ "status": "error", "error": e.to_string() }),
            }
        }
        Command::SaveProject { path } => with_project(|p| {
            scene::ensure_shot(p);
            match serde_json::to_string_pretty(p) {
                Ok(text) => match std::fs::write(&path, text) {
                    Ok(()) => json!({
                        "status": "ok",
                        "path": path,
                        "format": p.file_format,
                        "project_name": p.name,
                        "canvases": p.total_drawing_count(),
                        "has_plate": p.plate.is_some(),
                        "has_matte": p.matte.is_some()
                    }),
                    Err(e) => json!({ "status": "error", "error": e.to_string() }),
                },
                Err(e) => json!({ "status": "error", "error": e.to_string() }),
            }
        }),
        Command::OpenProject { path } => match std::fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str::<Project>(&text) {
                Ok(mut proj) => {
                    scene::ensure_shot(&mut proj);
                    let name = proj.name.clone();
                    let frames = proj.total_drawing_count();
                    let has_plate = proj.plate.is_some();
                    let has_matte = proj.matte.is_some();
                    let mut lock = ACTIVE_PROJECT.write().unwrap_or_else(|e| e.into_inner());
                    *lock = Some(proj);
                    json!({
                        "status": "ok",
                        "project_name": name,
                        "canvases": frames,
                        "path": path,
                        "has_plate": has_plate,
                        "has_matte": has_matte
                    })
                }
                Err(e) => json!({ "status": "error", "error": e.to_string() }),
            },
            Err(e) => json!({ "status": "error", "error": e.to_string() }),
        },
        Command::DrawStroke {
            frame,
            x0,
            y0,
            x1,
            y1,
            ink_style,
            ink_tone,
            radius,
            column,
        } => with_project(|p| {
            let (w, h) = (p.width, p.height);
            let target_col = resolve_target_column(p, column.as_deref());
            if p.xsheet.find_column(&target_col).is_some_and(|c| c.locked) {
                return json!({ "status": "error", "error": format!("column '{target_col}' is locked") });
            }
            let key = scene::cel_key_for_column(p, &target_col, frame);
            let Some(canvas) = p.cel_for_column_mut(&target_col, frame) else {
                return json!({ "status": "error", "error": "cel not available" });
            };
            canvas.draw_brush_line(
                x0,
                y0,
                x1,
                y1,
                cel_tlv::BrushLine {
                    ink_style,
                    tone: ink_tone,
                    radius,
                },
            );
            json!({
                "status": "ok",
                "frame": frame,
                "column": target_col,
                "canvas_key": key,
                "width": w,
                "height": h,
                "radius": radius.min(64),
                "stroke": [x0, y0, x1, y1]
            })
        }),
        Command::DrawSoftStroke {
            frame,
            x0,
            y0,
            x1,
            y1,
            ink_style,
            ink_tone,
            radius,
            hardness,
            opacity,
            spacing,
        } => with_project(|p| {
            let (w, h) = (p.width, p.height);
            let key = scene::cel_key(p, frame);
            let Some(canvas) = p.cel_mut(frame) else {
                return json!({ "status": "error", "error": "cel not available" });
            };
            let dabs = canvas.draw_soft_brush_line(
                x0,
                y0,
                x1,
                y1,
                cel_tlv::SoftBrush {
                    ink_style,
                    tone: ink_tone,
                    radius,
                    hardness,
                    opacity,
                    spacing,
                },
            );
            json!({
                "status": "ok",
                "frame": frame,
                "canvas_key": key,
                "width": w,
                "height": h,
                "radius": radius.min(64),
                "hardness": hardness.clamp(0.0, 1.0),
                "opacity": opacity.clamp(0.0, 1.0),
                "spacing": spacing.clamp(0.05, 4.0),
                "dabs": dabs,
                "stroke": [x0, y0, x1, y1]
            })
        }),
        Command::ExportTlv { path } => with_project(|p| {
            let max_idx = p
                .palette
                .all_swatches()
                .iter()
                .map(|s| s.index as usize)
                .max()
                .unwrap_or(0);
            let mut palette_rgba = vec![[0u8; 4]; max_idx.saturating_add(1)];
            for s in p.palette.all_swatches() {
                if let Some(slot) = palette_rgba.get_mut(s.index as usize) {
                    *slot = [
                        (s.color.r.clamp(0.0, 1.0) * 255.0).round() as u8,
                        (s.color.g.clamp(0.0, 1.0) * 255.0).round() as u8,
                        (s.color.b.clamp(0.0, 1.0) * 255.0).round() as u8,
                        (s.color.a.clamp(0.0, 1.0) * 255.0).round() as u8,
                    ];
                }
            }

            let char_col = scene::active_shot(p)
                .map(|s| s.character_column.as_str())
                .unwrap_or("Col_A");
            let char_lvl_id = p
                .xsheet
                .find_column(char_col)
                .map(|c| c.level_id.as_str())
                .filter(|id| !id.is_empty())
                .unwrap_or("level_a");
            let mut frame_pairs: Vec<(u32, &TlvCanvas)> = p
                .level(char_lvl_id)
                .map(|lvl| {
                    lvl.drawings
                        .iter()
                        .filter_map(|(fid, d)| match d {
                            crate::level::Drawing::Cel(c) => Some((fid.number, c)),
                            crate::level::Drawing::Image(_) => None,
                        })
                        .collect()
                })
                .unwrap_or_default();
            if frame_pairs.is_empty() {
                frame_pairs = p
                    .canvases
                    .iter()
                    .filter_map(|(k, c)| {
                        k.strip_prefix("paint_")
                            .and_then(|s| s.parse::<u32>().ok())
                            .map(|fid| (fid, c))
                    })
                    .collect();
            }
            frame_pairs.sort_by_key(|(fid, _)| *fid);
            if frame_pairs.is_empty() {
                return json!({
                    "status": "error",
                    "error": "no paint_<frame> canvases in active project to export"
                });
            }

            let (w, h) = (p.width, p.height);
            match cel_tlv::legacy_tlv::encode_tlv(w, h, &palette_rgba, &frame_pairs) {
                Ok(bytes) => {
                    if let Some(parent) = std::path::Path::new(&path).parent() {
                        if !parent.as_os_str().is_empty() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                    }
                    match std::fs::write(&path, &bytes) {
                        Ok(()) => json!({
                            "status": "ok",
                            "path": path,
                            "width": w,
                            "height": h,
                            "frames_exported": frame_pairs.len(),
                            "palette_swatches": palette_rgba.len(),
                            "bytes": bytes.len()
                        }),
                        Err(e) => json!({ "status": "error", "error": e.to_string() }),
                    }
                }
                Err(e) => json!({ "status": "error", "error": e.to_string() }),
            }
        }),
        Command::ImportTlvFile {
            path,
            level_name,
            import_palette,
        } => match std::fs::read(&path) {
            Ok(bytes) => match decode_tlv(&bytes) {
                Ok(tlv_file) => with_project(|p| {
                    let prefix = level_name.unwrap_or_else(|| "paint".to_string());
                    let col = scene::active_shot(p)
                        .map(|shot| shot.character_column.clone())
                        .unwrap_or_else(|| "Col_A".to_string());
                    let frame_count = tlv_file.frames.len();
                    if import_palette {
                        for (idx, rgba) in tlv_file.palette.iter().enumerate() {
                            if idx == 0 || idx > 4095 {
                                continue;
                            }
                            let _ = p.palette.set_swatch(
                                idx as u16,
                                format!("TLV_{idx}"),
                                cel_tlv::ColorRgba::new(
                                    rgba[0] as f32 / 255.0,
                                    rgba[1] as f32 / 255.0,
                                    rgba[2] as f32 / 255.0,
                                    rgba[3] as f32 / 255.0,
                                ),
                                Some("tlv".into()),
                            );
                        }
                    }
                    if prefix == "paint" {
                        p.xsheet.ensure_column(&col, "level_a");
                    }
                    for (fid, canvas) in tlv_file.frames {
                        if prefix == "paint" {
                            p.xsheet.set_exposure(&col, fid, fid, false);
                            p.insert_cel_for_column(&col, fid, canvas);
                        } else {
                            let (w, h) = (canvas.width(), canvas.height());
                            if let Some(lvl) = p.level_mut(&prefix) {
                                lvl.insert_cel(crate::level::FrameId::new(fid), canvas);
                            } else {
                                let mut lvl = crate::level::Level::new_cel(
                                    prefix.clone(),
                                    prefix.clone(),
                                    w,
                                    h,
                                );
                                lvl.insert_cel(crate::level::FrameId::new(fid), canvas);
                                p.levels.push(lvl);
                            }
                        }
                    }
                    json!({
                        "status": "ok",
                        "path": path,
                        "level_name": prefix,
                        "column": col,
                        "frames_imported": frame_count,
                        "palette_swatches": tlv_file.palette.len(),
                        "canvas_dimensions": [tlv_file.width, tlv_file.height]
                    })
                }),
                Err(e) => json!({ "status": "error", "error": e.to_string() }),
            },
            Err(e) => json!({ "status": "error", "error": e.to_string() }),
        },
        Command::AddLayer {
            name,
            plate_path,
            column,
            z_depth,
            opacity,
            blend,
        } => {
            let source = if let Some(path) = plate_path {
                match scene::import_plate_file(&path) {
                    Ok(plate) => crate::project::LayerSource::Plate(plate),
                    Err(e) => return json!({ "status": "error", "error": e }),
                }
            } else {
                let col = column.unwrap_or_else(|| "Col_A".to_string());
                crate::project::LayerSource::CelColumn { column: col }
            };
            let blend_mode = cel_render::BlendMode::parse_str(&blend);
            with_project(|p| {
                p.layers.retain(|l| l.name != name);
                p.layers.push(crate::project::SceneLayer {
                    name: name.clone(),
                    z_depth: z_depth.max(10.0),
                    opacity: opacity.clamp(0.0, 1.0),
                    blend: blend_mode,
                    visible: true,
                    source,
                });
                json!({
                    "status": "ok",
                    "name": name,
                    "z_depth": z_depth.max(10.0),
                    "opacity": opacity.clamp(0.0, 1.0),
                    "blend": blend_mode,
                    "layer_count": p.layers.len()
                })
            })
        }
        Command::ListLayers => with_project(|p| {
            let mut ordered = p.layers.clone();
            ordered.sort_by(|a, b| {
                b.z_depth
                    .partial_cmp(&a.z_depth)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let items: Vec<Value> = ordered
                .iter()
                .map(|l| {
                    json!({
                        "name": l.name,
                        "z_depth": l.z_depth,
                        "opacity": l.opacity,
                        "blend": l.blend,
                        "visible": l.visible,
                        "kind": match &l.source {
                            crate::project::LayerSource::Plate(_) => "plate",
                            crate::project::LayerSource::CelColumn { .. } => "cel_column",
                        }
                    })
                })
                .collect();
            json!({ "status": "ok", "count": items.len(), "layers": items })
        }),
        Command::RemoveLayer { name } => with_project(|p| {
            let before = p.layers.len();
            p.layers.retain(|l| l.name != name);
            json!({
                "status": "ok",
                "removed": p.layers.len() < before,
                "layer_count": p.layers.len()
            })
        }),
        Command::SetCameraKeyframe {
            frame,
            pos_x,
            pos_y,
            pos_z,
            focal_distance,
            aperture,
            easing,
        } => with_project(|p| {
            let ease = crate::project::CameraEasing::parse_str(&easing);
            p.camera_keyframes.retain(|k| k.frame != frame);
            p.camera_keyframes.push(crate::project::CameraKeyframe {
                frame,
                pos_x,
                pos_y,
                pos_z,
                focal_distance: focal_distance.max(10.0),
                aperture: aperture.max(0.0),
                easing: ease,
            });
            p.camera_keyframes.sort_by_key(|k| k.frame);
            json!({
                "status": "ok",
                "frame": frame,
                "easing": ease,
                "keyframe_count": p.camera_keyframes.len()
            })
        }),
        Command::ListCameraKeyframes => with_project(|p| {
            json!({
                "status": "ok",
                "count": p.camera_keyframes.len(),
                "keyframes": p.camera_keyframes
            })
        }),
        Command::ConfigurePostFx {
            bloom_strength,
            bloom_threshold,
            bloom_radius,
            sun_shafts,
            sun_x,
            sun_y,
            rim_light,
            grade_preset,
            grain,
        } => with_project(|p| {
            let preset = cel_render::GradePreset::parse_str(&grade_preset);
            p.post_fx.bloom_strength = bloom_strength.clamp(0.0, 2.0);
            p.post_fx.bloom_threshold = bloom_threshold.clamp(0.0, 0.99);
            p.post_fx.bloom_radius = bloom_radius.clamp(1, 24);
            p.post_fx.sun_shafts = sun_shafts.clamp(0.0, 1.0);
            p.post_fx.sun_x = sun_x.clamp(0.0, 1.0);
            p.post_fx.sun_y = sun_y.clamp(0.0, 1.0);
            p.post_fx.rim_light = rim_light.clamp(0.0, 1.0);
            p.post_fx.grade_preset = preset;
            p.post_fx.grain = grain.clamp(0.0, 0.25);
            json!({
                "status": "ok",
                "post_fx": p.post_fx,
                "active": p.post_fx.is_post_active()
            })
        }),
        Command::TransformCel {
            frame,
            region,
            dx,
            dy,
            scale,
            angle_deg,
            column,
        } => with_project(|p| {
            let target_col = resolve_target_column(p, column.as_deref());
            if p.xsheet.find_column(&target_col).is_some_and(|c| c.locked) {
                return json!({ "status": "error", "error": format!("column '{target_col}' is locked") });
            }
            let key = scene::cel_key_for_column(p, &target_col, frame);
            if p.cel_for_column(&target_col, frame).is_none() {
                return json!({
                    "status": "ok",
                    "frame": frame,
                    "column": target_col,
                    "canvas_key": key,
                    "pixels_written": 0
                });
            }
            let Some(canvas) = p.cel_for_column_mut(&target_col, frame) else {
                return json!({
                    "status": "ok",
                    "frame": frame,
                    "column": target_col,
                    "canvas_key": key,
                    "pixels_written": 0
                });
            };
            let written = canvas.transform_region(region, dx, dy, scale, angle_deg);
            json!({
                "status": "ok",
                "frame": frame,
                "column": target_col,
                "canvas_key": key,
                "pixels_written": written
            })
        }),
        Command::ConfigureParticles {
            kind,
            density,
            wind_x,
            fall_speed,
            size,
            opacity,
        } => with_project(|p| {
            p.particles.kind = cel_render::ParticleKind::parse_str(&kind);
            p.particles.density = density.min(400);
            p.particles.wind_x = wind_x;
            p.particles.fall_speed = fall_speed;
            p.particles.size = size.clamp(0.25, 4.0);
            p.particles.opacity = opacity.clamp(0.0, 1.0);
            json!({
                "status": "ok",
                "particles": p.particles,
                "active": p.particles.is_active()
            })
        }),
        Command::GenerateInbetweens {
            from_frame,
            to_frame,
            steps,
        } => with_project(|p| {
            match crate::tween::generate_inbetweens(p, from_frame, to_frame, steps) {
                Ok(frames) => json!({
                    "status": "ok",
                    "from_frame": from_frame,
                    "to_frame": to_frame,
                    "created_frames": frames
                }),
                Err(e) => json!({ "status": "error", "error": e }),
            }
        }),
        Command::RefineCutout {
            positive,
            negative,
            tolerance,
        } => with_project(|p| {
            let Some(plate) = &p.plate else {
                return json!({
                    "status": "error",
                    "error": "no background plate loaded; run import-plate or cutout-character first"
                });
            };
            let (w, h) = (plate.width, plate.height);
            let expected = (w as usize).saturating_mul(h as usize);
            let Ok(words) = cel_tlv::rle_decode_u32(&plate.rle, expected) else {
                return json!({ "status": "error", "error": "failed to decode plate RLE" });
            };
            let mut rgba = Vec::with_capacity(words.len().saturating_mul(4));
            for word in words {
                rgba.push((word & 0xff) as u8);
                rgba.push(((word >> 8) & 0xff) as u8);
                rgba.push(((word >> 16) & 0xff) as u8);
                rgba.push(((word >> 24) & 0xff) as u8);
            }
            let init_mask = if let Some(matte) = &p.matte {
                if matte.width == w && matte.height == h {
                    cel_tlv::rle_decode_u32(&matte.rle, expected)
                        .map(|m| {
                            m.into_iter()
                                .map(|v| if v >= 128 { 255u8 } else { 0u8 })
                                .collect()
                        })
                        .unwrap_or_else(|_| vec![0u8; expected])
                } else {
                    vec![0u8; expected]
                }
            } else {
                vec![0u8; expected]
            };
            let refined = cel_cutout::refine_mask_with_clicks(
                &rgba, w, h, &init_mask, &positive, &negative, tolerance,
            );
            let figure_pixels = refined.iter().filter(|&&v| v >= 128).count();
            let mask_words: Vec<u32> = refined.iter().map(|&v| v as u32).collect();
            p.matte = Some(crate::project::CharacterMatte {
                width: w,
                height: h,
                rle: cel_tlv::rle_encode_u32(&mask_words),
                runner: "click-refine-v1".into(),
            });
            json!({
                "status": "ok",
                "width": w,
                "height": h,
                "figure_pixels": figure_pixels,
                "runner": "click-refine-v1"
            })
        }),
        Command::ExportSpriteSheet {
            start_frame,
            end_frame,
            cell_w,
            cell_h,
            path,
        } => with_project(|p| {
            match crate::tween::export_sprite_sheet(
                p,
                start_frame,
                end_frame,
                cell_w,
                cell_h,
                &path,
            ) {
                Ok((frames, width, height)) => json!({
                    "status": "ok",
                    "path": path,
                    "frames": frames,
                    "sheet_width": width,
                    "sheet_height": height
                }),
                Err(e) => json!({ "status": "error", "error": e }),
            }
        }),
        Command::ExportPaletteGpl { path } => {
            with_project(
                |p| match crate::tween::export_palette_gpl(&p.palette, &path) {
                    Ok(swatches) => json!({ "status": "ok", "path": path, "swatches": swatches }),
                    Err(e) => json!({ "status": "error", "error": e }),
                },
            )
        }
        Command::ImportPaletteGpl { path } => {
            with_project(
                |p| match crate::tween::import_palette_gpl(&mut p.palette, &path) {
                    Ok(swatches) => {
                        json!({ "status": "ok", "path": path, "swatches_imported": swatches })
                    }
                    Err(e) => json!({ "status": "error", "error": e }),
                },
            )
        }
        Command::DrawBezierInk {
            frame,
            p0,
            p1,
            p2,
            p3,
            ink_style,
            ink_tone,
            start_radius,
            end_radius,
            hardness,
            column,
        } => with_project(|p| {
            let target_col = resolve_target_column(p, column.as_deref());
            if p.xsheet.find_column(&target_col).is_some_and(|c| c.locked) {
                return json!({ "status": "error", "error": format!("column '{target_col}' is locked") });
            }
            let key = scene::cel_key_for_column(p, &target_col, frame);
            let Some(canvas) = p.cel_for_column_mut(&target_col, frame) else {
                return json!({ "status": "error", "error": "cel not available" });
            };
            let segs = cel_tlv::draw_bezier_ink(
                canvas,
                cel_tlv::BezierInk {
                    p0: (p0[0], p0[1]),
                    p1: (p1[0], p1[1]),
                    p2: (p2[0], p2[1]),
                    p3: (p3[0], p3[1]),
                    ink_style,
                    ink_tone,
                    start_radius,
                    end_radius,
                    hardness,
                },
            );
            json!({
                "status": "ok",
                "frame": frame,
                "column": target_col,
                "canvas_key": key,
                "segments": segs
            })
        }),
        Command::AutoCelShadow {
            frame,
            source_paint_style,
            shadow_paint_style,
            offset_x,
            offset_y,
            column,
        } => with_project(|p| {
            let target_col = resolve_target_column(p, column.as_deref());
            if p.xsheet.find_column(&target_col).is_some_and(|c| c.locked) {
                return json!({ "status": "error", "error": format!("column '{target_col}' is locked") });
            }
            let key = scene::cel_key_for_column(p, &target_col, frame);
            if p.cel_for_column(&target_col, frame).is_none() {
                return json!({ "status": "ok", "frame": frame, "column": target_col, "shaded_pixels": 0 });
            }
            let Some(canvas) = p.cel_for_column_mut(&target_col, frame) else {
                return json!({ "status": "ok", "frame": frame, "column": target_col, "shaded_pixels": 0 });
            };
            let shaded = crate::cel_shadow::apply_auto_cel_shadow(
                canvas,
                source_paint_style,
                shadow_paint_style,
                offset_x,
                offset_y,
            );
            json!({
                "status": "ok",
                "frame": frame,
                "column": target_col,
                "canvas_key": key,
                "shaded_pixels": shaded
            })
        }),
        Command::ExportStoryboard {
            start_frame,
            end_frame,
            step,
            cols,
            thumb_w,
            thumb_h,
            path,
        } => with_project(|p| {
            match crate::storyboard::export_storyboard_sheet(
                p,
                start_frame,
                end_frame,
                step,
                cols,
                thumb_w,
                thumb_h,
                &path,
            ) {
                Ok((panels, width, height)) => json!({
                    "status": "ok",
                    "path": path,
                    "panels": panels,
                    "sheet_width": width,
                    "sheet_height": height
                }),
                Err(e) => json!({ "status": "error", "error": e }),
            }
        }),
        Command::OnionSkinPreview {
            frame,
            backward,
            forward,
            width,
            height,
        } => with_project(|p| {
            let (rle, ghost_pixels) = crate::storyboard::build_cel_onion_skin_rle(
                p, frame, backward, forward, width, height,
            );
            json!({
                "status": "ok",
                "frame": frame,
                "width": width,
                "height": height,
                "ghost_pixels": ghost_pixels,
                "onion_rle": rle
            })
        }),
        Command::RenderAllShots {
            width,
            height,
            output_dir,
        } => with_project(|p| {
            let saved_active = p.active_shot;
            let shot_count = p.shots.len();
            let mut results = Vec::with_capacity(shot_count);
            for idx in 0..shot_count {
                p.active_shot = idx;
                let (name, start, end) = match p.shots.get(idx) {
                    Some(s) => (s.name.clone(), s.start_frame, s.end_frame),
                    None => continue,
                };
                let slug: String = name
                    .chars()
                    .map(|c| {
                        if c.is_ascii_alphanumeric() {
                            c.to_ascii_lowercase()
                        } else {
                            '_'
                        }
                    })
                    .collect();
                let shot_dir = std::path::Path::new(&output_dir).join(&slug);
                if let Err(e) = std::fs::create_dir_all(&shot_dir) {
                    results
                        .push(json!({ "shot": name, "status": "error", "error": e.to_string() }));
                    continue;
                }
                let count = end.saturating_sub(start).saturating_add(1).min(240);
                let mut written = 0u32;
                for offset in 0..count {
                    let f = start + offset;
                    let rgba = scene::compose_delivery_rgba(p, f, width, height);
                    if let Some(img) = image::RgbaImage::from_raw(width, height, rgba) {
                        let fp = shot_dir.join(format!("frame_{f:04}.png"));
                        if img.save(&fp).is_ok() {
                            written += 1;
                        }
                    }
                }
                results.push(json!({
                    "shot": name,
                    "dir": shot_dir.to_string_lossy().to_string(),
                    "frames_written": written
                }));
            }
            p.active_shot = saved_active;
            json!({
                "status": "ok",
                "shots_rendered": results.len(),
                "shots": results
            })
        }),
        Command::EraseStroke {
            frame,
            x0,
            y0,
            x1,
            y1,
            radius,
            column,
        } => with_project(|p| {
            let target_col = resolve_target_column(p, column.as_deref());
            if p.xsheet.find_column(&target_col).is_some_and(|c| c.locked) {
                return json!({ "status": "error", "error": format!("column '{target_col}' is locked") });
            }
            let key = scene::cel_key_for_column(p, &target_col, frame);
            if p.cel_for_column(&target_col, frame).is_none() {
                return json!({
                    "status": "ok",
                    "frame": frame,
                    "column": target_col,
                    "erased": false
                });
            }
            let Some(canvas) = p.cel_for_column_mut(&target_col, frame) else {
                return json!({
                    "status": "ok",
                    "frame": frame,
                    "column": target_col,
                    "erased": false
                });
            };
            canvas.erase_brush_line(x0, y0, x1, y1, radius);
            json!({
                "status": "ok",
                "frame": frame,
                "column": target_col,
                "canvas_key": key,
                "erased": true,
                "radius": radius.min(64)
            })
        }),
        Command::SampleCel {
            frame,
            x,
            y,
            column,
        } => with_project(|p| {
            let target_col = resolve_target_column(p, column.as_deref());
            let Some(canvas) = p.cel_for_column(&target_col, frame) else {
                return json!({
                    "status": "ok",
                    "frame": frame,
                    "column": target_col,
                    "empty": true,
                    "ink_style": 0,
                    "paint_style": 0,
                    "ink_tone": 0
                });
            };
            if x >= canvas.width() || y >= canvas.height() {
                return json!({
                    "status": "error",
                    "error": "sample is outside the cel"
                });
            }
            let pixel = canvas
                .get_pixel(x, y)
                .unwrap_or(cel_tlv::PackedPixel::EMPTY);
            json!({
                "status": "ok",
                "frame": frame,
                "x": x,
                "y": y,
                "empty": false,
                "ink_style": pixel.ink_style(),
                "paint_style": pixel.paint_style(),
                "ink_tone": pixel.ink_tone()
            })
        }),
        Command::NewDrawing { frame } => with_project(|p| {
            let frame = frame.max(1);
            let mut next = 1u32;
            if let Some(lvl) = p.level("level_a") {
                for fid in lvl.drawings.keys() {
                    next = next.max(fid.number.saturating_add(1));
                }
            }
            for key in p.canvases.keys() {
                if let Some(rest) = key.strip_prefix("paint_") {
                    if let Ok(n) = rest.parse::<u32>() {
                        next = next.max(n.saturating_add(1));
                    }
                }
            }
            let key = format!("paint_{next}");
            p.xsheet.ensure_column("Col_A", "level_a");
            let exposed = p.xsheet.set_exposure("Col_A", frame, next, false);
            p.insert_cel_for_column("Col_A", frame, TlvCanvas::new(p.width, p.height));
            json!({
                "status": "ok",
                "frame": frame,
                "level_frame": next,
                "canvas_key": key,
                "column": "Col_A",
                "exposed": exposed,
                "total_frames": p.xsheet.total_frames
            })
        }),
        Command::ImportScan { path, frame } => {
            let frame = frame.max(1);
            let (width, height) = with_project(|p| (p.width, p.height));
            match scene::import_scan_cel(&path, width, height) {
                Ok((canvas, ink)) => with_project(|p| {
                    let level = p
                        .xsheet
                        .find_column("Col_A")
                        .and_then(|col| col.get_cell(frame))
                        .map(|cell| cell.level_frame)
                        .filter(|level| *level > 0)
                        .unwrap_or(frame);
                    let key = format!("paint_{level}");
                    p.xsheet.ensure_column("Col_A", "level_a");
                    let exposed = p.xsheet.set_exposure("Col_A", frame, level, false);
                    p.insert_cel_for_column("Col_A", frame, canvas);
                    json!({
                        "status": "ok",
                        "path": path,
                        "frame": frame,
                        "level_frame": level,
                        "canvas_key": key,
                        "ink_pixels": ink,
                        "width": width,
                        "height": height,
                        "exposed": exposed,
                        "peg_holes": "not detected"
                    })
                }),
                Err(e) => json!({ "status": "error", "error": e }),
            }
        }
        Command::ExportExr {
            frame,
            total_frames,
            width,
            height,
            path,
        } => {
            let rgba = with_project(|project| {
                scene::compose_delivery_rgba(project, frame.max(1), width, height)
            });
            let source = with_project(|project| scene::delivery_source(project, frame.max(1)));
            let mut colors = Vec::with_capacity((width as usize).saturating_mul(height as usize));
            for px in rgba.chunks(4) {
                let r = px.first().copied().unwrap_or(0) as f32 / 255.0;
                let g = px.get(1).copied().unwrap_or(0) as f32 / 255.0;
                let b = px.get(2).copied().unwrap_or(0) as f32 / 255.0;
                let a = px.get(3).copied().unwrap_or(255) as f32 / 255.0;
                colors.push(ColorRgba::new(r, g, b, a));
            }
            if let Some(parent) = std::path::Path::new(&path).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            match cel_render::export_openexr_16f(&path, width as usize, height as usize, &colors) {
                Ok(()) => json!({
                    "status": "ok",
                    "path": path,
                    "frame": frame,
                    "width": width,
                    "height": height,
                    "format": "OpenEXR 16F",
                    "source": source,
                    "total_frames": total_frames
                }),
                Err(e) => json!({ "status": "error", "error": e.to_string() }),
            }
        }
        Command::ExportProRes {
            width,
            height,
            frame_count,
            fps,
            output_path,
        } => {
            let config = cel_render::ProResPipeConfig {
                width,
                height,
                fps,
                output_path: output_path.clone(),
                profile: "4444".into(),
            };
            if let Some(parent) = std::path::Path::new(&output_path).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let spawned = std::process::Command::new("ffmpeg")
                .args(config.ffmpeg_command_args())
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::piped())
                .spawn();
            let mut child = match spawned {
                Ok(c) => c,
                Err(e) => {
                    return json!({
                        "status": "error",
                        "error": format!("ffmpeg unavailable: {e}")
                    });
                }
            };
            // Drain FFmpeg's stderr on a thread; an undrained pipe deadlocks the encoder.
            let err_pipe = child.stderr.take();
            let mut err_thread: Option<std::thread::JoinHandle<String>> = None;
            if err_pipe.is_some() {
                if let Ok(handle) = std::thread::Builder::new()
                    .name("celcraft-ffmpeg-stderr".into())
                    .spawn(move || {
                        use std::io::Read;
                        let mut buf = Vec::new();
                        if let Some(mut pipe) = err_pipe {
                            let _ = pipe.read_to_end(&mut buf);
                        }
                        let text = String::from_utf8_lossy(&buf);
                        let chars: Vec<char> = text.chars().collect();
                        let start = chars.len().saturating_sub(2048);
                        chars[start..].iter().collect::<String>()
                    })
                {
                    err_thread = Some(handle);
                }
            }
            let Some(mut stdin) = child.stdin.take() else {
                return json!({ "status": "error", "error": "ffmpeg stdin unavailable" });
            };
            let total = frame_count.max(1);
            let source = with_project(|project| scene::delivery_source(project, 1));
            let mut bytes_written: u64 = 0;
            let mut write_error: Option<String> = None;
            for f in 0..total {
                let rgba = with_project(|project| {
                    scene::compose_delivery_rgba(project, f + 1, width, height)
                });
                for px in rgba.chunks(4) {
                    let r = px.first().copied().unwrap_or(0) as f32 / 255.0;
                    let g = px.get(1).copied().unwrap_or(0) as f32 / 255.0;
                    let b = px.get(2).copied().unwrap_or(0) as f32 / 255.0;
                    let a = px.get(3).copied().unwrap_or(255) as f32 / 255.0;
                    let yuva =
                        cel_render::ProResPipeConfig::rgba_to_yuva10(ColorRgba::new(r, g, b, a));
                    for v in yuva {
                        if stdin.write_all(&v.to_le_bytes()).is_err() {
                            write_error = Some("ffmpeg pipe closed".into());
                            break;
                        }
                        bytes_written = bytes_written.saturating_add(2);
                    }
                    if write_error.is_some() {
                        break;
                    }
                }
                if write_error.is_some() {
                    break;
                }
            }
            drop(stdin);
            let status = child.wait();
            let mut err_tail = String::new();
            if let Some(handle) = err_thread {
                match handle.join() {
                    Ok(text) => err_tail = text,
                    Err(_) => err_tail = "stderr thread failed".into(),
                }
            }
            match (write_error, status) {
                (None, Ok(s)) if s.success() => json!({
                    "status": "ok",
                    "path": output_path,
                    "frames": total,
                    "fps": fps,
                    "bytes_written": bytes_written,
                    "pipeline": "ProRes 4444 yuva444p10le -> ffmpeg stdin",
                    "source": source
                }),
                (Some(e), _) => json!({ "status": "error", "error": e }),
                (None, Ok(s)) => json!({
                    "status": "error",
                    "error": format!("ffmpeg exited with {s}: {err_tail}")
                }),
                (None, Err(e)) => json!({ "status": "error", "error": e.to_string() }),
            }
        }
        Command::WriteDemoWav { path, seconds } => {
            if let Some(parent) = std::path::Path::new(&path).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            match cel_audio::write_demo_wav(&path, seconds) {
                Ok(()) => json!({
                    "status": "ok",
                    "path": path,
                    "seconds": seconds,
                    "sample_rate": 16000,
                    "encoding": "PCM 16-bit mono"
                }),
                Err(e) => json!({ "status": "error", "error": e.to_string() }),
            }
        }
        Command::AudioWaveform { path, buckets } => match cel_audio::read_wav(&path) {
            Ok(audio) => {
                let list = cel_audio::peaks(&audio.samples, buckets);
                let duration = audio.samples.len() as f32 / audio.sample_rate as f32;
                json!({
                    "status": "ok",
                    "path": path,
                    "sample_rate": audio.sample_rate,
                    "channels": audio.channels,
                    "duration_sec": duration,
                    "buckets": list.len(),
                    "peaks": list
                })
            }
            Err(e) => json!({ "status": "error", "error": e.to_string() }),
        },
        Command::AudioLipSyncWav { path, fps, column } => match cel_audio::read_wav(&path) {
            Ok(audio) => {
                match cel_audio::analyze_dialogue_lip_sync(&audio.samples, audio.sample_rate, fps) {
                    Ok(exposures) => {
                        let inserted = with_project(|p| {
                            p.dialogue_path = path.clone();
                            let idx = p.xsheet.ensure_column(&column, &column);
                            for e in &exposures {
                                p.xsheet.set_cell_at(e.frame, idx, e.frame, false);
                            }
                            p.xsheet.column_count()
                        });
                        json!({
                            "status": "ok",
                            "path": path,
                            "column": column,
                            "fps": fps,
                            "exposures": exposures,
                            "columns": inserted
                        })
                    }
                    Err(e) => json!({ "status": "error", "error": e.to_string() }),
                }
            }
            Err(e) => json!({ "status": "error", "error": e.to_string() }),
        },
        Command::PlayAudio { path } => match cel_audio::read_wav(&path) {
            Ok(audio) => match cel_audio::play(audio.samples.clone(), audio.sample_rate) {
                Ok(()) => json!({
                    "status": "ok",
                    "path": path,
                    "sample_rate": audio.sample_rate,
                    "samples": audio.samples.len(),
                    "playing": true
                }),
                Err(e) => json!({ "status": "error", "error": e.to_string() }),
            },
            Err(e) => json!({ "status": "error", "error": e.to_string() }),
        },
        Command::SeekAudio {
            path,
            frame,
            fps,
            scrub,
        } => match cel_audio::read_wav(&path) {
            Ok(audio) => {
                let start = cel_audio::frame_sample(frame, fps, audio.sample_rate);
                let played = if scrub {
                    cel_audio::scrub(audio.samples, audio.sample_rate, start)
                } else {
                    cel_audio::play_from(audio.samples, audio.sample_rate, start)
                };
                match played {
                    Ok(()) => json!({
                        "status": "ok",
                        "path": path,
                        "frame": frame,
                        "start_sample": start,
                        "scrub": scrub
                    }),
                    Err(e) => json!({ "status": "error", "error": e.to_string() }),
                }
            }
            Err(e) => json!({ "status": "error", "error": e.to_string() }),
        },
        Command::AddShot {
            name,
            start_frame,
            end_frame,
        } => with_project(|p| {
            scene::ensure_shot(p);
            let start = start_frame.max(1);
            let end = end_frame.max(start);
            let name = if name.trim().is_empty() {
                format!("Shot {:02}", p.shots.len() + 1)
            } else {
                name
            };
            p.shots.push(Shot {
                name: name.clone(),
                start_frame: start,
                end_frame: end,
                character_column: "Col_A".into(),
                background: "BG".into(),
            });
            json!({
                "status": "ok",
                "index": p.shots.len().saturating_sub(1),
                "name": name,
                "shots": p.shots.len()
            })
        }),
        Command::RenameShot { index, name } => with_project(|p| {
            let Some(shot) = p.shots.get_mut(index as usize) else {
                return json!({ "status": "error", "error": "shot index out of range" });
            };
            shot.name = name.clone();
            json!({ "status": "ok", "index": index, "name": name })
        }),
        Command::SelectShot { index } => with_project(|p| {
            scene::ensure_shot(p);
            if index as usize >= p.shots.len() {
                return json!({ "status": "error", "error": "shot index out of range" });
            }
            p.active_shot = index as usize;
            let name = p
                .shots
                .get(p.active_shot)
                .map(|s| s.name.clone())
                .unwrap_or_default();
            json!({
                "status": "ok",
                "index": p.active_shot,
                "name": name,
                "character_column": p.shots.get(p.active_shot).map(|s| s.character_column.clone()).unwrap_or_default()
            })
        }),
        Command::ListShots => with_project(|p| {
            scene::ensure_shot(p);
            json!({
                "status": "ok",
                "active": p.active_shot,
                "shots": p.shots
            })
        }),
        Command::StopAudio => match cel_audio::stop() {
            Ok(()) => json!({ "status": "ok", "playing": false }),
            Err(e) => json!({ "status": "error", "error": e.to_string() }),
        },
        Command::CasIndex => with_project(|p| {
            let mut by_hash: std::collections::HashMap<String, Vec<String>> =
                std::collections::HashMap::new();
            let mut count = 0usize;
            for lvl in &p.levels {
                for (fid, drawing) in &lvl.drawings {
                    if let crate::level::Drawing::Cel(canvas) = drawing {
                        let mut hasher = blake3::Hasher::new();
                        for px in canvas.pixels() {
                            hasher.update(&px.to_u32().to_le_bytes());
                        }
                        let hash = hasher.finalize().to_hex().to_string();
                        by_hash
                            .entry(hash)
                            .or_default()
                            .push(format!("{}_{fid}", lvl.id));
                        count += 1;
                    }
                }
            }
            if count == 0 {
                for (key, canvas) in &p.canvases {
                    let mut hasher = blake3::Hasher::new();
                    for px in canvas.pixels() {
                        hasher.update(&px.to_u32().to_le_bytes());
                    }
                    let hash = hasher.finalize().to_hex().to_string();
                    by_hash.entry(hash).or_default().push(key.clone());
                    count += 1;
                }
            }
            let unique = by_hash.len();
            let duplicates: Vec<Vec<String>> = by_hash
                .into_iter()
                .filter(|(_, keys)| keys.len() > 1)
                .map(|(hash, mut keys)| {
                    keys.sort();
                    let mut row = vec![format!("blake3:{hash}")];
                    row.extend(keys);
                    row
                })
                .collect();
            json!({
                "status": "ok",
                "canvases": count,
                "unique": unique,
                "duplicate_groups": duplicates.len(),
                "duplicates": duplicates,
                "algorithm": "BLAKE3"
            })
        }),
        Command::PaintFill {
            frame,
            x,
            y,
            paint_style,
            use_autogap,
            column,
        } => with_project(|p| {
            let target_col = resolve_target_column(p, column.as_deref());
            if p.xsheet.find_column(&target_col).is_some_and(|c| c.locked) {
                return json!({ "status": "error", "error": format!("column '{target_col}' is locked") });
            }
            match scene::paint_fill_for_column(
                p,
                &target_col,
                frame,
                x,
                y,
                paint_style,
                use_autogap,
            ) {
                Ok(filled) => json!({
                    "status": "ok",
                    "frame": frame,
                    "column": target_col,
                    "canvas_key": scene::cel_key_for_column(p, &target_col, frame),
                    "pixels_filled": filled,
                    "paint_style": paint_style,
                    "autogap": use_autogap
                }),
                Err(e) => json!({ "status": "error", "error": e }),
            }
        }),
        Command::ProjectInfo => with_project(|p| {
            scene::ensure_shot(p);
            let columns: Vec<&str> = p.xsheet.columns.iter().map(|c| c.name.as_str()).collect();
            let layers: Vec<&str> = p.layers.iter().map(|l| l.name.as_str()).collect();
            json!({
                "status": "ok",
                "name": p.name,
                "width": p.width,
                "height": p.height,
                "fps": p.fps,
                "total_frames": p.xsheet.total_frames,
                "columns": columns,
                "drawings": p.total_drawing_count(),
                "blank": scene::is_blank(p),
                "has_plate": scene::background_plate(p).is_some(),
                "layer_count": p.layers.len(),
                "layers": layers,
                "camera": p.camera,
                "camera_keyframes": p.camera_keyframes.len(),
                "camera_moves": scene::camera_moves(p),
                "post_fx": p.post_fx,
                "particles": p.particles,
                "palette_swatches": p.palette.len(),
                "shots": p.shots.len(),
                "active_shot": p.active_shot,
                "dialogue_path": p.dialogue_path
            })
        }),
        Command::StageComposite {
            frame,
            width,
            height,
        } => with_project(|p| {
            let width = width.clamp(1, 4096);
            let height = height.clamp(1, 4096);
            let rgba = scene::compose_delivery_rgba(p, frame.max(1), width, height);
            let words: Vec<u32> = rgba
                .chunks(4)
                .map(|px| {
                    let byte = |i: usize| px.get(i).copied().unwrap_or(0);
                    u32::from_le_bytes([byte(0), byte(1), byte(2), byte(3)])
                })
                .collect();
            json!({
                "status": "ok",
                "frame": frame.max(1),
                "width": width,
                "height": height,
                "source": scene::delivery_source(p, frame.max(1)),
                "rgba_rle": cel_tlv::rle_encode_u32(&words)
            })
        }),
        Command::ImportPlate { path } => match scene::import_plate_file(&path) {
            Ok(plate) => with_project(|p| {
                let width = plate.width;
                let height = plate.height;
                p.plate = Some(plate);
                p.matte = None;
                scene::ensure_shot(p);
                json!({
                    "status": "ok",
                    "path": path,
                    "width": width,
                    "height": height,
                    "max_edge": scene::PLATE_MAX_EDGE
                })
            }),
            Err(e) => json!({ "status": "error", "error": e }),
        },
        Command::StagePreview {
            frame,
            width,
            height,
        } => with_project(|p| match scene::stage_preview(p, frame, width, height) {
            Ok(preview) => json!({
                "status": "ok",
                "frame": frame,
                "width": width.max(1),
                "height": height.max(1),
                "cel_key": preview.cel_key,
                "blank": scene::is_blank(p),
                "shot": preview.shot,
                "paint_rle": preview.paint_rle,
                "plate_rle": preview.plate_rle,
                "has_plate": preview.has_plate,
                "matte_rle": preview.matte_rle,
                "has_matte": preview.has_matte
            }),
            Err(e) => json!({ "status": "error", "error": e }),
        }),
        Command::CutoutCharacter { path, runner } => match scene::cutout_still(&path, &runner) {
            Ok((plate, matte, figure_pixels)) => with_project(|p| {
                let width = plate.width;
                let height = plate.height;
                let runner = matte.runner.clone();
                p.plate = Some(plate);
                p.matte = Some(matte);
                scene::ensure_shot(p);
                json!({
                    "status": "ok",
                    "path": path,
                    "width": width,
                    "height": height,
                    "runner": runner,
                    "figure_pixels": figure_pixels,
                    "cutout_device": cel_cutout::last_toonout_device()
                })
            }),
            Err(e) => json!({ "status": "error", "error": e }),
        },
        Command::TraceContour { frame } => with_project(|p| match scene::trace_contour(p, frame) {
            Ok((cel_key, ink_pixels, runner)) => json!({
                "status": "ok",
                "frame": frame,
                "cel_key": cel_key,
                "ink_pixels": ink_pixels,
                "runner": runner
            }),
            Err(e) => json!({ "status": "error", "error": e }),
        }),
        Command::SkillRead { name } => match crate::skills::skill_read(&name) {
            Ok(payload) => payload,
            Err(e) => json!({ "status": "error", "error": e }),
        },
        Command::LevelNew {
            name,
            kind,
            width,
            height,
        } => with_project(|p| {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                return json!({ "status": "error", "error": "level name must not be empty" });
            }
            let level_kind = parse_level_kind(&kind);
            let w = width.unwrap_or(p.width).max(1);
            let h = height.unwrap_or(p.height).max(1);
            let id = unique_level_id(p, trimmed);
            let mut lvl = crate::level::Level::new_cel(id.clone(), trimmed.to_string(), w, h);
            lvl.kind = level_kind;
            p.levels.push(lvl);
            json!({
                "status": "ok",
                "id": id,
                "name": trimmed,
                "kind": level_kind,
                "size": [w, h],
                "level_count": p.levels.len()
            })
        }),
        Command::LevelList => with_project(|p| {
            let items: Vec<Value> = p
                .levels
                .iter()
                .map(|lvl| {
                    let drawings: Vec<String> =
                        lvl.drawings.keys().map(ToString::to_string).collect();
                    json!({
                        "id": lvl.id,
                        "name": lvl.name,
                        "kind": lvl.kind,
                        "size": [lvl.size.0, lvl.size.1],
                        "dpi": [lvl.dpi.0, lvl.dpi.1],
                        "drawing_count": lvl.drawings.len(),
                        "drawings": drawings,
                        "source_path": lvl.source_path
                    })
                })
                .collect();
            json!({ "status": "ok", "count": items.len(), "levels": items })
        }),
        Command::LevelRename { id, new_name } => with_project(|p| {
            let trimmed = new_name.trim();
            if trimmed.is_empty() {
                return json!({ "status": "error", "error": "new_name must not be empty" });
            }
            let Some(lvl) = find_level_mut(p, &id) else {
                return json!({ "status": "error", "error": format!("level '{id}' not found") });
            };
            lvl.name = trimmed.to_string();
            json!({ "status": "ok", "id": lvl.id, "name": lvl.name })
        }),
        Command::LevelDelete { id } => with_project(|p| {
            let before = p.levels.len();
            p.levels.retain(|l| l.id != id && l.name != id);
            json!({
                "status": "ok",
                "id": id,
                "removed": p.levels.len() < before,
                "level_count": p.levels.len()
            })
        }),
        Command::LevelDuplicate { id, new_name } => with_project(|p| {
            let trimmed = new_name.trim();
            if trimmed.is_empty() {
                return json!({ "status": "error", "error": "new_name must not be empty" });
            }
            let Some(mut cloned) = find_level(p, &id).cloned() else {
                return json!({ "status": "error", "error": format!("level '{id}' not found") });
            };
            let source_id = cloned.id.clone();
            let new_id = unique_level_id(p, trimmed);
            cloned.id = new_id.clone();
            cloned.name = trimmed.to_string();
            let drawing_count = cloned.drawings.len();
            p.levels.push(cloned);
            json!({
                "status": "ok",
                "source_id": source_id,
                "id": new_id,
                "name": trimmed,
                "drawing_count": drawing_count,
                "level_count": p.levels.len()
            })
        }),
        Command::DrawingNew { level, frame } => with_project(|p| {
            let Some(lvl) = find_level_mut(p, &level) else {
                return json!({ "status": "error", "error": format!("level '{level}' not found") });
            };
            let fid = if frame.trim().is_empty() {
                let next_num = lvl
                    .drawings
                    .keys()
                    .map(|k| k.number)
                    .max()
                    .unwrap_or(0)
                    .saturating_add(1);
                crate::level::FrameId::new(next_num)
            } else {
                match crate::level::FrameId::parse(&frame) {
                    Ok(parsed) => parsed,
                    Err(e) => return json!({ "status": "error", "error": e }),
                }
            };
            let (w, h) = (lvl.size.0.max(1), lvl.size.1.max(1));
            lvl.insert_cel(fid, TlvCanvas::new(w, h));
            json!({
                "status": "ok",
                "level_id": lvl.id,
                "frame": fid.to_string(),
                "drawing_count": lvl.drawings.len()
            })
        }),
        Command::ColumnAdd {
            name,
            level_id,
            kind,
        } => with_project(|p| {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                return json!({ "status": "error", "error": "column name must not be empty" });
            }
            if p.xsheet.find_column(trimmed).is_some() {
                return json!({
                    "status": "error",
                    "error": format!("column '{trimmed}' already exists")
                });
            }
            let mut col = crate::xsheet::Column::new(trimmed, level_id.clone());
            if let Some(k) = kind.as_deref() {
                col.kind = parse_column_kind(k);
            }
            p.xsheet.columns.push(col);
            let idx = p.xsheet.columns.len().saturating_sub(1);
            json!({
                "status": "ok",
                "name": trimmed,
                "level_id": level_id,
                "index": idx,
                "column_count": p.xsheet.columns.len()
            })
        }),
        Command::ColumnRemove { name } => with_project(|p| {
            let before = p.xsheet.columns.len();
            p.xsheet.columns.retain(|c| c.name != name);
            json!({
                "status": "ok",
                "name": name,
                "removed": p.xsheet.columns.len() < before,
                "column_count": p.xsheet.columns.len(),
                "level_count": p.levels.len()
            })
        }),
        Command::ColumnMove { from, to } => with_project(|p| {
            let len = p.xsheet.columns.len();
            if from >= len || to >= len {
                return json!({
                    "status": "error",
                    "error": format!("column index out of bounds (from={from}, to={to}, len={len})")
                });
            }
            let col = p.xsheet.columns.remove(from);
            p.xsheet.columns.insert(to, col);
            let names: Vec<&str> = p.xsheet.columns.iter().map(|c| c.name.as_str()).collect();
            json!({
                "status": "ok",
                "from": from,
                "to": to,
                "columns": names
            })
        }),
        Command::ColumnSet {
            name,
            visible,
            locked,
            opacity,
        } => with_project(|p| {
            let Some(col) = p.xsheet.find_column_mut(&name) else {
                return json!({ "status": "error", "error": format!("column '{name}' not found") });
            };
            if let Some(v) = visible {
                col.visible = v;
            }
            if let Some(l) = locked {
                col.locked = l;
            }
            if let Some(o) = opacity {
                col.opacity = o.clamp(0.0, 1.0);
            }
            json!({
                "status": "ok",
                "name": col.name,
                "visible": col.visible,
                "locked": col.locked,
                "opacity": col.opacity
            })
        }),
        Command::ExposeLevel {
            level,
            column,
            start_frame,
            step,
        } => with_project(|p| {
            let Some(lvl) = find_level(p, &level) else {
                return json!({ "status": "error", "error": format!("level '{level}' not found") });
            };
            let level_id = lvl.id.clone();
            let drawing_ids: Vec<crate::level::FrameId> = lvl.drawings.keys().copied().collect();
            if drawing_ids.is_empty() {
                return json!({
                    "status": "error",
                    "error": format!("level '{level_id}' has no drawings to expose")
                });
            }
            let step = step.max(1);
            let start = start_frame.max(1);
            if let Some(col) = p.xsheet.find_column_mut(&column) {
                col.level_id = level_id.clone();
            } else {
                p.xsheet.ensure_column(&column, &level_id);
            }
            let mut cells_written = 0u32;
            for (idx, fid) in drawing_ids.iter().enumerate() {
                let base = start.saturating_add((idx as u32).saturating_mul(step));
                p.xsheet.set_exposure(&column, base, fid.number, false);
                cells_written = cells_written.saturating_add(1);
                for hold_offset in 1..step {
                    let f = base.saturating_add(hold_offset);
                    p.xsheet.set_exposure(&column, f, fid.number, true);
                    cells_written = cells_written.saturating_add(1);
                }
            }
            json!({
                "status": "ok",
                "level_id": level_id,
                "column": column,
                "start_frame": start,
                "step": step,
                "drawings_exposed": drawing_ids.len(),
                "cells_written": cells_written,
                "total_frames": p.xsheet.total_frames
            })
        }),
    }
}

fn resolve_target_column(p: &Project, explicit: Option<&str>) -> String {
    if let Some(col) = explicit.map(str::trim).filter(|s| !s.is_empty()) {
        return col.to_string();
    }
    scene::active_shot(p)
        .map(|s| s.character_column.clone())
        .unwrap_or_else(|| "Col_A".into())
}

fn parse_level_kind(raw: &str) -> crate::level::LevelKind {
    match raw.trim().to_ascii_lowercase().as_str() {
        "full_color" | "fullcolor" | "image" => crate::level::LevelKind::FullColor,
        "sound" | "audio" => crate::level::LevelKind::Sound,
        "vector" => crate::level::LevelKind::Vector,
        "mesh" => crate::level::LevelKind::Mesh,
        _ => crate::level::LevelKind::ToonzRaster,
    }
}

fn parse_column_kind(raw: &str) -> crate::level::ColumnKind {
    match raw.trim().to_ascii_lowercase().as_str() {
        "sound" | "audio" => crate::level::ColumnKind::Sound,
        "palette" => crate::level::ColumnKind::Palette,
        "mesh" => crate::level::ColumnKind::Mesh,
        _ => crate::level::ColumnKind::Level,
    }
}

fn unique_level_id(p: &Project, name: &str) -> String {
    let slug: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let slug = slug.trim_matches('_');
    let base = if slug.is_empty() {
        "level".to_string()
    } else {
        format!("level_{slug}")
    };
    if p.level(&base).is_none() {
        return base;
    }
    let mut n = 2u32;
    loop {
        let candidate = format!("{base}_{n}");
        if p.level(&candidate).is_none() {
            return candidate;
        }
        n = n.saturating_add(1);
    }
}

fn find_level<'a>(p: &'a Project, key: &str) -> Option<&'a crate::level::Level> {
    p.levels.iter().find(|l| l.id == key || l.name == key)
}

fn find_level_mut<'a>(p: &'a mut Project, key: &str) -> Option<&'a mut crate::level::Level> {
    p.levels.iter_mut().find(|l| l.id == key || l.name == key)
}

struct ParallaxProbe {
    device: String,
    detail: String,
    matches_cpu: bool,
    foreground_x: i32,
    background_x: i32,
}

fn parallax_probe(
    camera: &MultiplaneCamera,
    foreground_z: f32,
    background_z: f32,
) -> ParallaxProbe {
    let width = 32u32;
    let mut row = vec![0u8; (width as usize).saturating_mul(4)];
    let marker = 16usize.saturating_mul(4);
    if let Some(slot) = row.get_mut(marker) {
        *slot = 255;
    }
    if let Some(slot) = row.get_mut(marker.saturating_add(3)) {
        *slot = 255;
    }
    let foreground = parallax_rgba(&row, width, 1, camera, foreground_z);
    let foreground_cpu = cpu_parallax_rgba(&row, width, 1, camera, foreground_z);
    let background = parallax_rgba(&row, width, 1, camera, background_z);
    let background_cpu = cpu_parallax_rgba(&row, width, 1, camera, background_z);
    ParallaxProbe {
        device: background.device,
        detail: background.detail,
        matches_cpu: foreground.pixels == foreground_cpu && background.pixels == background_cpu,
        foreground_x: first_red(&foreground.pixels),
        background_x: first_red(&background.pixels),
    }
}

fn first_red(rgba: &[u8]) -> i32 {
    for (index, px) in rgba.chunks(4).enumerate() {
        if px.first().copied().unwrap_or(0) == 255 {
            return index as i32;
        }
    }
    -1
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    // These tests share process-global ACTIVE_PROJECT/ACTIVE_CANVAS state, so every
    // test acquires this process-wide async mutex so parallel `cargo test` is deterministic.
    fn test_lock() -> &'static tokio::sync::Mutex<()> {
        static LOCK: std::sync::OnceLock<tokio::sync::Mutex<()>> = std::sync::OnceLock::new();
        LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
    }

    #[tokio::test]
    async fn test_dispatch_status_tier5() {
        let _guard = test_lock().lock().await;
        let res = dispatch(Command::Status).await;
        assert_eq!(res["status"], "ok");
        assert_eq!(res["version"], env!("CARGO_PKG_VERSION"));
        assert!(res["tier"].as_str().unwrap_or("").starts_with("Tier 17"));
    }

    #[tokio::test]
    async fn load_demo_makes_a_real_scene_the_active_project() {
        let _guard = test_lock().lock().await;
        let listed = dispatch(Command::ListDemos).await;
        assert_eq!(listed["count"], 3);

        let unknown = dispatch(Command::LoadDemo {
            demo: "windmill".into(),
        })
        .await;
        assert_eq!(unknown["status"], "error");
        assert_eq!(unknown["available"][0], "meadow-kite");

        let loaded = dispatch(Command::LoadDemo {
            demo: "alley-cat".into(),
        })
        .await;
        assert_eq!(loaded["status"], "ok", "{loaded}");
        // The loop length is the demo's own (48 since the cat walks the alley).
        assert_eq!(
            loaded["drawings"],
            crate::demos::DemoId::AlleyCat.drawings()
        );
        assert!(loaded["ink_pixels"].as_u64().unwrap_or(0) > 20_000);
        assert!(loaded["paint_pixels"].as_u64().unwrap_or(0) > 20_000);

        let preview = dispatch(Command::StagePreview {
            frame: 1,
            width: 64,
            height: 36,
        })
        .await;
        assert_eq!(preview["has_plate"], true);
        assert_eq!(preview["cel_key"], "paint_1");

        let layers = dispatch(Command::ListLayers).await;
        assert_eq!(layers["count"], 2);
        assert_eq!(layers["layers"][0]["kind"], "plate");

        // What the workstation mirrors into its controls.
        let info = dispatch(Command::ProjectInfo).await;
        assert_eq!(info["status"], "ok", "{info}");
        assert_eq!(info["name"], "Neon Alley Cat");
        assert_eq!(info["width"], 1280);
        assert_eq!(info["height"], 720);
        assert_eq!(
            info["total_frames"],
            crate::demos::DemoId::AlleyCat.frames()
        );
        assert_eq!(info["blank"], false);
        assert_eq!(info["layer_count"], 2);
        assert_eq!(info["post_fx"]["grade_preset"], "cyberpunk_neon");
        assert_eq!(info["particles"]["kind"], "rain");
        assert_eq!(info["camera_keyframes"], 3);
        assert!(info["columns"]
            .as_array()
            .map(|c| c.iter().any(|n| n == "Col_A"))
            .unwrap_or(false));

        // The stage composite is the delivery frame, not a simplified stand-in.
        let composite = dispatch(Command::StageComposite {
            frame: 5,
            width: 64,
            height: 36,
        })
        .await;
        assert_eq!(composite["status"], "ok", "{composite}");
        let words =
            cel_tlv::rle_decode_u32(composite["rgba_rle"].as_str().unwrap_or(""), 64 * 36).unwrap();
        let expected = with_project(|p| scene::compose_delivery_rgba(p, 5, 64, 36));
        let got: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        assert_eq!(got, expected);

        // A keyframed camera move is reported as parallax.
        let dir = std::env::temp_dir().join(format!("celcraft-demo-report-{}", std::process::id()));
        let rendered = dispatch(Command::RenderAnimation {
            width: 32,
            height: 18,
            frame_count: 2,
            fps: 24.0,
            output_dir: dir.display().to_string(),
        })
        .await;
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(rendered["status"], "ok", "{rendered}");
        assert_eq!(rendered["parallax_applied"], true);
        assert_eq!(rendered["source"], "layers");

        // Leave the default project behind for the tests that follow.
        let _ = dispatch(Command::DemoScene {
            preset: "pastoral".into(),
        })
        .await;
        let blank = dispatch(Command::ProjectInfo).await;
        assert_eq!(blank["blank"], true);
    }

    #[tokio::test]
    async fn test_dispatch_tier4_xsheet_clear_and_isolate_swatch() {
        let _guard = test_lock().lock().await;
        let _ = dispatch(Command::DemoScene {
            preset: "pastoral".into(),
        })
        .await;
        // Set cell then clear it
        let set_res = dispatch(Command::XSheetSetCell {
            column: "Col_A".into(),
            frame: 99,
            level_frame: 5,
            is_hold: false,
        })
        .await;
        assert_eq!(set_res["status"], "ok");

        let clear_res = dispatch(Command::XSheetClearCell {
            column: "Col_A".into(),
            frame: 99,
        })
        .await;
        assert_eq!(clear_res["status"], "cleared");

        // Isolate swatch
        let iso_res = dispatch(Command::PaletteIsolateSwatch { index: Some(3) }).await;
        assert_eq!(iso_res["status"], "ok");
        assert_eq!(iso_res["isolated_swatch"], 3);
        assert_eq!(iso_res["mode"], "isolated_debug");

        let uniso_res = dispatch(Command::PaletteIsolateSwatch { index: None }).await;
        assert_eq!(uniso_res["status"], "ok");
        assert_eq!(uniso_res["mode"], "full_composite");
    }

    #[tokio::test]
    async fn test_deterministic_presets_snapshot() {
        let _guard = test_lock().lock().await;
        let pastoral = dispatch(Command::DemoScene {
            preset: "pastoral".into(),
        })
        .await;
        assert_eq!(pastoral["preset"], "Pastoral");
        assert_eq!(pastoral["palette_swatches"], 4);
        assert_eq!(pastoral["resolution"], "1920x1080");

        let cyber = dispatch(Command::DemoScene {
            preset: "cyberpunk".into(),
        })
        .await;
        assert_eq!(cyber["preset"], "CyberpunkNeon");
        assert_eq!(cyber["resolution"], "3840x2160");

        let retro = dispatch(Command::DemoScene {
            preset: "retro80s".into(),
        })
        .await;
        assert_eq!(retro["preset"], "Retro80sOva");
    }

    #[tokio::test]
    async fn test_dispatch_tier3_render_and_normal_map() {
        let _guard = test_lock().lock().await;
        let render_res = dispatch(Command::RenderFrame {
            frame_number: 1,
            format: "exr".into(),
            enable_normal_map: true,
        })
        .await;
        assert_eq!(render_res["status"], "rendered");
        assert_eq!(render_res["export"], "metadata_only");

        let normal_res = dispatch(Command::NormalMapSynthesize {
            width: 30,
            height: 30,
            light_dir: [0.577, 0.577, 0.577],
            ambient: Some(0.3),
        })
        .await;
        assert_eq!(normal_res["status"], "ok");
    }

    #[tokio::test]
    async fn test_dispatch_tier3_audio_and_optical_flow() {
        let _guard = test_lock().lock().await;
        let audio_res = dispatch(Command::AudioLipSync {
            sample_rate: Some(16000),
            fps: Some(24.0),
            duration_sec: Some(0.5),
        })
        .await;
        assert_eq!(audio_res["status"], "ok");
        assert!(audio_res["frames_classified"].as_u64().unwrap_or(0) > 0);

        let flow_res = dispatch(Command::OpticalFlowPropagate {
            seed_x: 10,
            seed_y: 10,
            shift_x: 2,
            shift_y: 1,
        })
        .await;
        assert_eq!(flow_res["status"], "ok");
    }

    #[tokio::test]
    async fn test_dispatch_tier5_tnz_and_multiplane() {
        let _guard = test_lock().lock().await;
        let sample_tnz = r#"
<generator> "OpenToonz 1.6" </generator>
<version> 71 0 </version>
<camera>
  <cameraName> "Dispatch Shot" </cameraName>
  <cameraRes> 1920 1080 </cameraRes>
  <frameRate> 24.0 </frameRate>
</camera>
<levels>
  <level id="1">
    <levelName> "Actor_Ink" </levelName>
    <levelPath> "levels/actor.tlv" </levelPath>
  </level>
</levels>
<columns>
  <column type="level">
    <levelId> 1 </levelId>
    <cells>
      <cell frame="1" count="4"/>
    </cells>
  </column>
</columns>
"#;

        let import_res = dispatch(Command::ImportTnz {
            tnz_content: sample_tnz.to_string(),
        })
        .await;
        assert_eq!(import_res["status"], "ok");
        assert_eq!(import_res["project_name"], "Dispatch Shot");

        let export_res = dispatch(Command::ExportTnz).await;
        assert_eq!(export_res["status"], "ok");
        assert!(export_res["tnz"].as_str().unwrap().contains("<generator>"));

        let cam_res = dispatch(Command::ConfigureMultiplaneCamera {
            pos_x: 50.0,
            pos_y: 20.0,
            pos_z: 0.0,
            focal_distance: 1000.0,
            aperture: 12.0,
        })
        .await;
        assert_eq!(cam_res["status"], "ok");
        assert!(
            cam_res["multiplane_depth_samples"]["foreground"]["coc_blur"]
                .as_f64()
                .unwrap()
                > 0.0
        );
        assert_eq!(cam_res["parallax_matches_cpu"], true);
        let device = cam_res["parallax_device"].as_str().unwrap_or("");
        assert!(
            device == "gpu" || device == "cpu",
            "parallax device should be gpu or cpu, got {cam_res}"
        );
        assert!(
            !cam_res["parallax_detail"].as_str().unwrap_or("").is_empty(),
            "parallax detail should name the adapter or the CPU fallback"
        );
    }

    #[tokio::test]
    async fn test_dispatch_tier5_scan_batch_and_tlv() {
        let _guard = test_lock().lock().await;
        use cel_tlv::legacy_tlv::encode_tlv;

        // Test scan batch ingestion
        let scan_res = dispatch(Command::IngestScanBatch {
            level_name: "ScanCol".to_string(),
            width: 40,
            height: 40,
            frame_count: 3,
        })
        .await;
        assert_eq!(scan_res["status"], "ok");
        assert_eq!(scan_res["frames_ingested"], 3);

        // Test TLV binary encode/decode dispatch
        let canvas = TlvCanvas::new(20, 20);
        let palette = vec![[0, 0, 0, 0], [10, 10, 10, 255]];
        let frames = vec![(1, &canvas)];
        let encoded = encode_tlv(20, 20, &palette, &frames).unwrap();
        let hex_str: String = encoded.iter().map(|b| format!("{:02x}", b)).collect();

        let tlv_res = dispatch(Command::ImportTlv {
            level_name: "ImportedCol".to_string(),
            tlv_hex: hex_str,
        })
        .await;
        assert_eq!(tlv_res["status"], "ok");
        assert_eq!(tlv_res["frames_imported"], 1);
    }

    #[tokio::test]
    async fn test_project_save_open_roundtrip_and_draw_stroke() {
        let _guard = test_lock().lock().await;
        let _ = dispatch(Command::DemoScene {
            preset: "pastoral".into(),
        })
        .await;

        let stroke = dispatch(Command::DrawStroke {
            frame: 3,
            x0: 10,
            y0: 10,
            x1: 100,
            y1: 40,
            ink_style: 1,
            ink_tone: 255,
            radius: 0,
            column: None,
        })
        .await;
        assert_eq!(stroke["status"], "ok");
        assert_eq!(stroke["canvas_key"], "paint_3");

        let path =
            std::env::temp_dir().join(format!("celcraft-test-{}.celcraft", std::process::id()));
        let path_s = path.to_string_lossy().to_string();
        let saved = dispatch(Command::SaveProject {
            path: path_s.clone(),
        })
        .await;
        assert_eq!(saved["status"], "ok");
        assert!(saved["canvases"].as_u64().unwrap_or(0) >= 1);

        let _ = dispatch(Command::ProjectNew {
            name: "Blank".into(),
            width: 640,
            height: 360,
            fps: 12.0,
        })
        .await;
        let opened = dispatch(Command::OpenProject {
            path: path_s.clone(),
        })
        .await;
        assert_eq!(opened["status"], "ok");
        assert!(opened["canvases"].as_u64().unwrap_or(0) >= 1);

        let snap = dispatch(Command::ProjectJson).await;
        assert_eq!(snap["status"], "ok");
        let text = serde_json::to_string(&snap["project"]).unwrap_or_default();
        let loaded = dispatch(Command::LoadProjectJson { project_json: text }).await;
        assert_eq!(loaded["status"], "ok");

        let _ = std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn test_tier7_audio_exr_and_cas() {
        let _guard = test_lock().lock().await;
        let dir = std::env::temp_dir();
        let pid = std::process::id();
        let wav = dir.join(format!("celcraft-t7-{pid}.wav"));
        let exr = dir.join(format!("celcraft-t7-{pid}.exr"));
        let wav_s = wav.to_string_lossy().to_string();
        let exr_s = exr.to_string_lossy().to_string();

        let wrote = dispatch(Command::WriteDemoWav {
            path: wav_s.clone(),
            seconds: 1.0,
        })
        .await;
        assert_eq!(wrote["status"], "ok");

        let wf = dispatch(Command::AudioWaveform {
            path: wav_s.clone(),
            buckets: 64,
        })
        .await;
        assert_eq!(wf["status"], "ok");
        assert_eq!(wf["buckets"].as_u64().unwrap_or(0), 64);

        let lip = dispatch(Command::AudioLipSyncWav {
            path: wav_s.clone(),
            fps: 24.0,
            column: "Dialogue".into(),
        })
        .await;
        assert_eq!(lip["status"], "ok");
        assert!(lip["exposures"].as_array().map(|a| a.len()).unwrap_or(0) > 0);

        let exr_res = dispatch(Command::ExportExr {
            frame: 1,
            total_frames: 24,
            width: 64,
            height: 36,
            path: exr_s.clone(),
        })
        .await;
        assert_eq!(exr_res["status"], "ok");
        let size = std::fs::metadata(&exr).map(|m| m.len()).unwrap_or(0);
        assert!(
            size > 1000,
            "EXR should contain pixel data, got {size} bytes"
        );

        let _ = dispatch(Command::ProjectNew {
            name: "CasTest".into(),
            width: 64,
            height: 36,
            fps: 24.0,
        })
        .await;
        for frame in 1..=2 {
            let _ = dispatch(Command::DrawStroke {
                frame,
                x0: 1,
                y0: 1,
                x1: 30,
                y1: 20,
                ink_style: 1,
                ink_tone: 255,
                radius: 0,
                column: None,
            })
            .await;
        }
        let cas = dispatch(Command::CasIndex).await;
        assert_eq!(cas["status"], "ok");
        assert_eq!(cas["canvases"].as_u64().unwrap_or(0), 2);
        assert_eq!(cas["unique"].as_u64().unwrap_or(0), 1);
        assert_eq!(cas["duplicate_groups"].as_u64().unwrap_or(0), 1);

        let _ = std::fs::remove_file(wav);
        let _ = std::fs::remove_file(exr);
    }

    #[tokio::test]
    async fn test_tier8_compact_fill_plate_and_xsheet_cel() {
        let _guard = test_lock().lock().await;
        let dir = std::env::temp_dir();
        let pid = std::process::id();
        let path = dir.join(format!("celcraft-t8-{pid}.celcraft"));
        let png = dir.join(format!("celcraft-t8-{pid}.png"));
        let path_s = path.to_string_lossy().to_string();
        let png_s = png.to_string_lossy().to_string();

        let _ = dispatch(Command::ProjectNew {
            name: "Tier8".into(),
            width: 32,
            height: 24,
            fps: 24.0,
        })
        .await;
        let stroke = dispatch(Command::DrawStroke {
            frame: 2,
            x0: 1,
            y0: 1,
            x1: 20,
            y1: 1,
            ink_style: 1,
            ink_tone: 255,
            radius: 0,
            column: None,
        })
        .await;
        assert_eq!(stroke["status"], "ok");

        let filled = dispatch(Command::PaintFill {
            frame: 2,
            x: 4,
            y: 8,
            paint_style: 2,
            use_autogap: false,
            column: None,
        })
        .await;
        assert_eq!(filled["status"], "ok");
        assert!(filled["pixels_filled"].as_u64().unwrap_or(0) > 10);

        let held = dispatch(Command::XSheetSetCell {
            column: "Col_A".into(),
            frame: 5,
            level_frame: 2,
            is_hold: true,
        })
        .await;
        assert_eq!(held["status"], "ok");

        let preview = dispatch(Command::StagePreview {
            frame: 5,
            width: 16,
            height: 12,
        })
        .await;
        assert_eq!(preview["status"], "ok");
        assert_eq!(preview["cel_key"], "paint_2");
        assert_eq!(preview["shot"], "Shot 01");
        let rle = preview["paint_rle"].as_str().unwrap_or("");
        let cel = cel_tlv::canvas_from_rle(16, 12, rle).unwrap_or_else(|_| TlvCanvas::new(1, 1));
        assert!(
            cel.pixels().iter().any(|px| px.ink_style() > 0),
            "held frame must show the level-2 cel"
        );

        let mut img = image::RgbaImage::new(4, 2);
        for px in img.pixels_mut() {
            *px = image::Rgba([180, 20, 20, 255]);
        }
        img.save(&png).unwrap();
        let plate = dispatch(Command::ImportPlate {
            path: png_s.clone(),
        })
        .await;
        assert_eq!(plate["status"], "ok");
        assert_eq!(plate["width"].as_u64().unwrap_or(0), 4);

        let saved = dispatch(Command::SaveProject {
            path: path_s.clone(),
        })
        .await;
        assert_eq!(saved["status"], "ok");
        assert_eq!(saved["has_plate"], true);
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(text.contains("\"rle\""));
        assert!(!text.contains("\"pixels\""));
        let bytes = std::fs::metadata(&path)
            .map(|m| m.len())
            .unwrap_or(u64::MAX);
        assert!(
            bytes < 80_000,
            "compact project should stay small, got {bytes} bytes"
        );

        let _ = dispatch(Command::ProjectNew {
            name: "Blank".into(),
            width: 8,
            height: 8,
            fps: 12.0,
        })
        .await;
        let opened = dispatch(Command::OpenProject { path: path_s }).await;
        assert_eq!(opened["status"], "ok");
        assert_eq!(opened["has_plate"], true);
        let again = dispatch(Command::StagePreview {
            frame: 5,
            width: 16,
            height: 12,
        })
        .await;
        assert_eq!(again["has_plate"], true);
        assert_eq!(again["cel_key"], "paint_2");

        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&png);
    }

    #[tokio::test]
    async fn test_delivery_uses_plate_and_cel() {
        let _guard = test_lock().lock().await;
        let dir = std::env::temp_dir();
        let pid = std::process::id();
        let png = dir.join(format!("celcraft-plate-{pid}.png"));
        let frame = dir.join(format!("celcraft-out-{pid}"));
        let png_s = png.to_string_lossy().to_string();
        let out_s = frame.to_string_lossy().to_string();

        let _ = dispatch(Command::ProjectNew {
            name: "Delivery".into(),
            width: 16,
            height: 12,
            fps: 24.0,
        })
        .await;
        let mut img = image::RgbaImage::new(4, 2);
        for px in img.pixels_mut() {
            *px = image::Rgba([220, 10, 10, 255]);
        }
        img.save(&png).unwrap();
        let plate = dispatch(Command::ImportPlate { path: png_s }).await;
        assert_eq!(plate["status"], "ok");
        let stroke = dispatch(Command::DrawStroke {
            frame: 1,
            x0: 0,
            y0: 0,
            x1: 15,
            y1: 0,
            ink_style: 1,
            ink_tone: 255,
            radius: 0,
            column: None,
        })
        .await;
        assert_eq!(stroke["status"], "ok");

        let rendered = dispatch(Command::RenderAnimation {
            width: 8,
            height: 4,
            frame_count: 1,
            fps: 24.0,
            output_dir: out_s.clone(),
        })
        .await;
        assert_eq!(rendered["status"], "ok");
        assert_eq!(rendered["source"], "plate+cel");
        let device = rendered["composite_device"].as_str().unwrap_or("");
        assert!(
            device == "gpu" || device == "cpu",
            "composite device should be gpu or cpu, got {rendered}"
        );
        assert!(
            !rendered["composite_detail"]
                .as_str()
                .unwrap_or("")
                .is_empty(),
            "composite detail should name the adapter or the CPU fallback"
        );
        let written = frame.join("frame_0001.png");
        let out = image::open(&written)
            .map(|im| im.to_rgba8())
            .unwrap_or_default();
        let corner = out
            .get_pixel_checked(0, 3)
            .copied()
            .unwrap_or(image::Rgba([0, 0, 0, 0]));
        assert!(
            corner[0] > 150 && corner[1] < 80,
            "plate should cover the meadow, got {corner:?}"
        );
        let mut saw_ink = false;
        for px in out.pixels() {
            if px[0] < 40 && px[1] < 40 && px[2] < 40 {
                saw_ink = true;
            }
        }
        assert!(saw_ink, "character ink should land in the exported frame");

        let _ = std::fs::remove_file(&png);
        let _ = std::fs::remove_dir_all(&frame);
    }

    #[tokio::test]
    async fn test_cutout_masks_a_blob_and_traces_ink() {
        let _guard = test_lock().lock().await;
        let dir = std::env::temp_dir();
        let pid = std::process::id();
        let png = dir.join(format!("celcraft-cutout-{pid}.png"));
        let project = dir.join(format!("celcraft-cutout-{pid}.celcraft"));
        let png_s = png.to_string_lossy().to_string();
        let project_s = project.to_string_lossy().to_string();

        let _ = dispatch(Command::ProjectNew {
            name: "Cutout".into(),
            width: 32,
            height: 24,
            fps: 24.0,
        })
        .await;

        let mut img = image::RgbaImage::new(32, 24);
        for px in img.pixels_mut() {
            *px = image::Rgba([20, 40, 180, 255]);
        }
        for y in 6..18 {
            for x in 8..24 {
                img.put_pixel(x, y, image::Rgba([220, 30, 30, 255]));
            }
        }
        img.save(&png).unwrap();

        let cut = dispatch(Command::CutoutCharacter {
            path: png_s,
            runner: "foreground".into(),
        })
        .await;
        assert_eq!(cut["status"], "ok");
        assert_eq!(cut["runner"], "foreground-v1");
        assert!(cut["figure_pixels"].as_u64().unwrap_or(0) > 50);

        let preview = dispatch(Command::StagePreview {
            frame: 1,
            width: 32,
            height: 24,
        })
        .await;
        assert_eq!(preview["has_matte"], true);
        let rle = preview["matte_rle"].as_str().unwrap_or("");
        let words = cel_tlv::rle_decode_u32(rle, 32 * 24).unwrap_or_default();
        assert_eq!(
            words.first().copied().unwrap_or(255),
            0,
            "corner stays empty"
        );
        let center = (12 * 32 + 16) as usize;
        assert_eq!(words.get(center).copied().unwrap_or(0), 255);

        let traced = dispatch(Command::TraceContour { frame: 1 }).await;
        assert_eq!(traced["status"], "ok");
        assert!(traced["ink_pixels"].as_u64().unwrap_or(0) > 8);
        let again = dispatch(Command::StagePreview {
            frame: 1,
            width: 32,
            height: 24,
        })
        .await;
        let paint = again["paint_rle"].as_str().unwrap_or("");
        let cel = cel_tlv::canvas_from_rle(32, 24, paint).unwrap_or_else(|_| TlvCanvas::new(1, 1));
        assert!(cel.pixels().iter().any(|px| px.ink_style() > 0));

        let saved = dispatch(Command::SaveProject {
            path: project_s.clone(),
        })
        .await;
        assert_eq!(saved["has_matte"], true);
        let text = std::fs::read_to_string(&project).unwrap_or_default();
        assert!(text.contains("foreground-v1"));

        let _ = dispatch(Command::ProjectNew {
            name: "Empty".into(),
            width: 8,
            height: 8,
            fps: 24.0,
        })
        .await;
        let opened = dispatch(Command::OpenProject { path: project_s }).await;
        assert_eq!(opened["has_matte"], true);

        let _ = std::fs::remove_file(&png);
        let _ = std::fs::remove_file(&project);
    }

    /// Local only. Skipped unless the ONNX cache and a still are both on disk.
    #[tokio::test]
    #[ignore = "needs %LOCALAPPDATA%\\CelCraft\\models\\isnetis.onnx and a still"]
    async fn test_isnet_sample_when_present() {
        let _guard = test_lock().lock().await;
        let sample = std::env::temp_dir().join("celcraft-isnet-sample.png");
        let weights = cel_cutout::isnet_weights_path();
        if !sample.is_file() || !weights.is_file() {
            return;
        }
        let cut = dispatch(Command::CutoutCharacter {
            path: sample.to_string_lossy().to_string(),
            runner: "isnet".into(),
        })
        .await;
        assert_eq!(cut["status"], "ok", "{cut}");
        assert_eq!(cut["runner"], "isnet-onnx");
        let width = cut["width"].as_u64().unwrap_or(0) as u32;
        let height = cut["height"].as_u64().unwrap_or(0) as u32;
        let pixels = cut["figure_pixels"].as_u64().unwrap_or(0);
        assert!(pixels > 100, "figure {pixels}");
        assert!(
            pixels < (width as u64) * (height as u64),
            "mask filled the frame"
        );

        let preview = dispatch(Command::StagePreview {
            frame: 1,
            width,
            height,
        })
        .await;
        let rle = preview["matte_rle"].as_str().unwrap_or("");
        let words =
            cel_tlv::rle_decode_u32(rle, (width as usize) * (height as usize)).unwrap_or_default();
        let mut img = image::GrayImage::new(width.max(1), height.max(1));
        for (index, word) in words.iter().enumerate() {
            let x = (index as u32) % width.max(1);
            let y = (index as u32) / width.max(1);
            img.put_pixel(x, y, image::Luma([if *word >= 128 { 255 } else { 0 }]));
        }
        let out = std::env::temp_dir().join("celcraft-isnet-mask.png");
        img.save(&out).unwrap();
    }

    /// Local only. Skipped unless the ToonOut ONNX and a still are both on disk.
    #[tokio::test]
    #[ignore = "needs birefnet-toonout-fp16.onnx in the user cache and a still"]
    async fn test_toonout_sample_when_present() {
        let _guard = test_lock().lock().await;
        let sample = std::env::temp_dir().join("celcraft-isnet-sample.png");
        let weights = cel_cutout::toonout_weights_path();
        if !sample.is_file() || !weights.is_file() {
            return;
        }
        let cut = dispatch(Command::CutoutCharacter {
            path: sample.to_string_lossy().to_string(),
            runner: "toonout".into(),
        })
        .await;
        assert_eq!(cut["status"], "ok", "{cut}");
        assert_eq!(cut["runner"], "toonout-onnx");
        let device = cut["cutout_device"].as_str().unwrap_or("");
        assert!(device == "directml" || device == "cpu", "device {device}");
        let width = cut["width"].as_u64().unwrap_or(0) as u32;
        let height = cut["height"].as_u64().unwrap_or(0) as u32;
        let pixels = cut["figure_pixels"].as_u64().unwrap_or(0);
        assert!(pixels > 100, "figure {pixels}");
        assert!(
            pixels < (width as u64) * (height as u64),
            "mask filled the frame"
        );

        let preview = dispatch(Command::StagePreview {
            frame: 1,
            width,
            height,
        })
        .await;
        let rle = preview["matte_rle"].as_str().unwrap_or("");
        let words =
            cel_tlv::rle_decode_u32(rle, (width as usize) * (height as usize)).unwrap_or_default();
        let mut img = image::GrayImage::new(width.max(1), height.max(1));
        for (index, word) in words.iter().enumerate() {
            let x = (index as u32) % width.max(1);
            let y = (index as u32) / width.max(1);
            img.put_pixel(x, y, image::Luma([if *word >= 128 { 255 } else { 0 }]));
        }
        let out = std::env::temp_dir().join("celcraft-toonout-mask.png");
        img.save(&out).unwrap();
    }

    #[tokio::test]
    async fn test_brush_radius_eraser_and_sample() {
        let _guard = test_lock().lock().await;
        let _ = dispatch(Command::ProjectNew {
            name: "Brush".into(),
            width: 32,
            height: 24,
            fps: 24.0,
        })
        .await;
        let stroke = dispatch(Command::DrawStroke {
            frame: 1,
            x0: 8,
            y0: 8,
            x1: 8,
            y1: 8,
            ink_style: 4,
            ink_tone: 255,
            radius: 2,
            column: None,
        })
        .await;
        assert_eq!(stroke["status"], "ok");
        assert_eq!(stroke["radius"], 2);
        let center = dispatch(Command::SampleCel {
            frame: 1,
            x: 8,
            y: 8,
            column: None,
        })
        .await;
        assert_eq!(center["ink_style"], 4);
        let edge = dispatch(Command::SampleCel {
            frame: 1,
            x: 10,
            y: 8,
            column: None,
        })
        .await;
        assert_eq!(edge["ink_style"], 4);
        let outside = dispatch(Command::SampleCel {
            frame: 1,
            x: 14,
            y: 8,
            column: None,
        })
        .await;
        assert_eq!(outside["ink_style"], 0);
        let erased = dispatch(Command::EraseStroke {
            frame: 1,
            x0: 8,
            y0: 8,
            x1: 8,
            y1: 8,
            radius: 2,
            column: None,
        })
        .await;
        assert_eq!(erased["erased"], true);
        let after = dispatch(Command::SampleCel {
            frame: 1,
            x: 8,
            y: 8,
            column: None,
        })
        .await;
        assert_eq!(after["ink_style"], 0);
        assert_eq!(after["paint_style"], 0);
    }

    #[tokio::test]
    async fn test_new_drawing_receives_the_stroke_and_a_scan() {
        let _guard = test_lock().lock().await;
        let _ = dispatch(Command::ProjectNew {
            name: "Drawings".into(),
            width: 16,
            height: 12,
            fps: 24.0,
        })
        .await;
        let first = dispatch(Command::NewDrawing { frame: 4 }).await;
        assert_eq!(first["level_frame"], 1);
        assert_eq!(first["canvas_key"], "paint_1");
        assert_eq!(first["exposed"], true);
        let second = dispatch(Command::NewDrawing { frame: 4 }).await;
        assert_eq!(second["level_frame"], 2);
        assert_eq!(second["canvas_key"], "paint_2");

        let stroke = dispatch(Command::DrawStroke {
            frame: 4,
            x0: 1,
            y0: 1,
            x1: 4,
            y1: 1,
            ink_style: 1,
            ink_tone: 255,
            radius: 0,
            column: None,
        })
        .await;
        assert_eq!(stroke["canvas_key"], "paint_2");

        let png = std::env::temp_dir().join(format!("celcraft-scan-{}.png", std::process::id()));
        let mut img = image::RgbaImage::new(16, 12);
        for (x, y, px) in img.enumerate_pixels_mut() {
            let dark = y >= 8;
            *px = image::Rgba(if dark {
                [0, 0, 0, 255]
            } else {
                [255, 255, 255, 255]
            });
            let _ = x;
        }
        img.save(&png).unwrap();
        let scan = dispatch(Command::ImportScan {
            path: png.to_string_lossy().to_string(),
            frame: 4,
        })
        .await;
        assert_eq!(scan["status"], "ok", "{scan}");
        assert_eq!(scan["canvas_key"], "paint_2");
        assert!(scan["ink_pixels"].as_u64().unwrap_or(0) > 0, "{scan}");
        let _ = std::fs::remove_file(png);
    }

    #[tokio::test]
    async fn test_tier16_17_bezier_shadow_storyboard_onion_and_batch_shots() {
        let _guard = test_lock().lock().await;
        let dir = std::env::temp_dir();
        let pid = std::process::id();
        let story_png = dir.join(format!("celcraft-t17-story-{pid}.png"));
        let batch_dir = dir.join(format!("celcraft-t17-shots-{pid}"));

        let _ = dispatch(Command::ProjectNew {
            name: "Tier16_17".into(),
            width: 48,
            height: 36,
            fps: 24.0,
        })
        .await;
        let bez = dispatch(Command::DrawBezierInk {
            frame: 1,
            p0: [4.0, 28.0],
            p1: [16.0, 6.0],
            p2: [32.0, 6.0],
            p3: [44.0, 28.0],
            ink_style: 1,
            ink_tone: 255,
            start_radius: 3.0,
            end_radius: 0.0,
            hardness: 0.8,
            column: None,
        })
        .await;
        assert_eq!(bez["status"], "ok");
        assert!(bez["segments"].as_u64().unwrap_or(0) >= 8);

        let _ = dispatch(Command::PaintFill {
            frame: 1,
            x: 24,
            y: 24,
            paint_style: 3,
            use_autogap: false,
            column: None,
        })
        .await;
        let shadow = dispatch(Command::AutoCelShadow {
            frame: 1,
            source_paint_style: 3,
            shadow_paint_style: 4,
            offset_x: 3,
            offset_y: 3,
            column: None,
        })
        .await;
        assert_eq!(shadow["status"], "ok");
        assert!(shadow["shaded_pixels"].as_u64().unwrap_or(0) > 0);

        let onion = dispatch(Command::OnionSkinPreview {
            frame: 2,
            backward: 1,
            forward: 1,
            width: 48,
            height: 36,
        })
        .await;
        assert_eq!(onion["status"], "ok");
        assert!(onion["ghost_pixels"].as_u64().unwrap_or(0) > 0);

        let story = dispatch(Command::ExportStoryboard {
            start_frame: 1,
            end_frame: 4,
            step: 1,
            cols: 2,
            thumb_w: 64,
            thumb_h: 36,
            path: story_png.to_string_lossy().to_string(),
        })
        .await;
        assert_eq!(story["status"], "ok", "{story}");
        assert_eq!(story["panels"], 4);

        let _ = dispatch(Command::AddShot {
            name: "Shot 02".into(),
            start_frame: 2,
            end_frame: 3,
        })
        .await;
        let batch = dispatch(Command::RenderAllShots {
            width: 32,
            height: 24,
            output_dir: batch_dir.to_string_lossy().to_string(),
        })
        .await;
        assert_eq!(batch["status"], "ok", "{batch}");
        assert_eq!(batch["shots_rendered"], 2);

        let _ = std::fs::remove_file(story_png);
        let _ = std::fs::remove_dir_all(batch_dir);
    }

    #[tokio::test]
    async fn test_tier14_15_particles_tween_refine_sprite_and_gpl() {
        let _guard = test_lock().lock().await;
        let dir = std::env::temp_dir();
        let pid = std::process::id();
        let sprite_png = dir.join(format!("celcraft-t15-sprite-{pid}.png"));
        let gpl_file = dir.join(format!("celcraft-t15-{pid}.gpl"));
        let plate_png = dir.join(format!("celcraft-t15-plate-{pid}.png"));

        let mut img = image::RgbaImage::new(24, 24);
        for (x, _y, px) in img.enumerate_pixels_mut() {
            *px = if x < 12 {
                image::Rgba([20, 40, 200, 255])
            } else {
                image::Rgba([220, 40, 40, 255])
            };
        }
        img.save(&plate_png).unwrap();

        let _ = dispatch(Command::ProjectNew {
            name: "Tier14_15".into(),
            width: 32,
            height: 32,
            fps: 24.0,
        })
        .await;
        let parts = dispatch(Command::ConfigureParticles {
            kind: "cherry_blossoms".into(),
            density: 40,
            wind_x: 0.2,
            fall_speed: 0.4,
            size: 1.0,
            opacity: 0.8,
        })
        .await;
        assert_eq!(parts["active"], true);

        let _ = dispatch(Command::ImportPlate {
            path: plate_png.to_string_lossy().to_string(),
        })
        .await;
        let refined = dispatch(Command::RefineCutout {
            positive: vec![(18, 12)],
            negative: vec![(4, 12)],
            tolerance: 40.0,
        })
        .await;
        assert_eq!(refined["status"], "ok", "{refined}");
        assert!(refined["figure_pixels"].as_u64().unwrap_or(0) > 50);

        let _ = dispatch(Command::DrawStroke {
            frame: 1,
            x0: 4,
            y0: 16,
            x1: 6,
            y1: 16,
            ink_style: 1,
            ink_tone: 255,
            radius: 1,
            column: None,
        })
        .await;
        let _ = dispatch(Command::DrawStroke {
            frame: 5,
            x0: 20,
            y0: 16,
            x1: 22,
            y1: 16,
            ink_style: 1,
            ink_tone: 255,
            radius: 1,
            column: None,
        })
        .await;
        let tween = dispatch(Command::GenerateInbetweens {
            from_frame: 1,
            to_frame: 5,
            steps: 1,
        })
        .await;
        assert_eq!(tween["status"], "ok", "{tween}");

        let sheet = dispatch(Command::ExportSpriteSheet {
            start_frame: 1,
            end_frame: 3,
            cell_w: 16,
            cell_h: 16,
            path: sprite_png.to_string_lossy().to_string(),
        })
        .await;
        assert_eq!(sheet["status"], "ok", "{sheet}");
        assert_eq!(sheet["sheet_width"], 48);

        let gpl_out = dispatch(Command::ExportPaletteGpl {
            path: gpl_file.to_string_lossy().to_string(),
        })
        .await;
        assert_eq!(gpl_out["status"], "ok");
        let gpl_in = dispatch(Command::ImportPaletteGpl {
            path: gpl_file.to_string_lossy().to_string(),
        })
        .await;
        assert_eq!(gpl_in["status"], "ok");

        let _ = std::fs::remove_file(sprite_png);
        let _ = std::fs::remove_file(gpl_file);
        let _ = std::fs::remove_file(plate_png);
    }

    #[tokio::test]
    async fn test_tier13_cinematic_layers_camera_postfx_and_transform() {
        let _guard = test_lock().lock().await;
        let dir = std::env::temp_dir();
        let pid = std::process::id();
        let sky_png = dir.join(format!("celcraft-t13-sky-{pid}.png"));
        let sky_s = sky_png.to_string_lossy().to_string();
        let mut img = image::RgbaImage::new(32, 24);
        for px in img.pixels_mut() {
            *px = image::Rgba([40, 80, 180, 255]);
        }
        img.save(&sky_png).unwrap();

        let _ = dispatch(Command::ProjectNew {
            name: "CinematicTest".into(),
            width: 32,
            height: 24,
            fps: 24.0,
        })
        .await;
        let _ = dispatch(Command::DrawStroke {
            frame: 1,
            x0: 8,
            y0: 8,
            x1: 8,
            y1: 8,
            ink_style: 1,
            ink_tone: 255,
            radius: 1,
            column: None,
        })
        .await;
        let xform = dispatch(Command::TransformCel {
            frame: 1,
            region: Some([6, 6, 5, 5]),
            dx: 6.0,
            dy: 2.0,
            scale: 1.0,
            angle_deg: 0.0,
            column: None,
        })
        .await;
        assert_eq!(xform["status"], "ok");
        assert!(xform["pixels_written"].as_u64().unwrap_or(0) >= 1);
        let moved = dispatch(Command::SampleCel {
            frame: 1,
            x: 14,
            y: 10,
            column: None,
        })
        .await;
        assert_eq!(moved["ink_style"], 1);

        let l1 = dispatch(Command::AddLayer {
            name: "Sky".into(),
            plate_path: Some(sky_s),
            column: None,
            z_depth: 2000.0,
            opacity: 1.0,
            blend: "normal".into(),
        })
        .await;
        assert_eq!(l1["status"], "ok");
        let l2 = dispatch(Command::AddLayer {
            name: "Hero".into(),
            plate_path: None,
            column: Some("Col_A".into()),
            z_depth: 500.0,
            opacity: 1.0,
            blend: "normal".into(),
        })
        .await;
        assert_eq!(l2["layer_count"], 2);

        let k1 = dispatch(Command::SetCameraKeyframe {
            frame: 1,
            pos_x: 0.0,
            pos_y: 0.0,
            pos_z: 0.0,
            focal_distance: 1000.0,
            aperture: 0.0,
            easing: "ease_in_out".into(),
        })
        .await;
        assert_eq!(k1["status"], "ok");
        let k2 = dispatch(Command::SetCameraKeyframe {
            frame: 10,
            pos_x: 40.0,
            pos_y: 0.0,
            pos_z: 100.0,
            focal_distance: 1000.0,
            aperture: 2.0,
            easing: "linear".into(),
        })
        .await;
        assert_eq!(k2["keyframe_count"], 2);

        let fx = dispatch(Command::ConfigurePostFx {
            bloom_strength: 0.5,
            bloom_threshold: 0.7,
            bloom_radius: 4,
            sun_shafts: 0.6,
            sun_x: 0.8,
            sun_y: 0.2,
            rim_light: 0.7,
            grade_preset: "golden_hour".into(),
            grain: 0.02,
        })
        .await;
        assert_eq!(fx["active"], true);

        let out_dir = dir.join(format!("celcraft-t13-out-{pid}"));
        let rendered = dispatch(Command::RenderAnimation {
            width: 32,
            height: 24,
            frame_count: 3,
            fps: 24.0,
            output_dir: out_dir.to_string_lossy().to_string(),
        })
        .await;
        assert_eq!(rendered["status"], "ok", "{rendered}");
        let _ = std::fs::remove_file(sky_png);
        let _ = std::fs::remove_dir_all(out_dir);
    }

    #[tokio::test]
    async fn test_tier11_soft_brush_and_tlv_roundtrip() {
        let _guard = test_lock().lock().await;
        let dir = std::env::temp_dir();
        let pid = std::process::id();
        let tlv_path = dir.join(format!("celcraft-t11-{pid}.tlv"));
        let tlv_s = tlv_path.to_string_lossy().to_string();

        let _ = dispatch(Command::ProjectNew {
            name: "Tier11".into(),
            width: 48,
            height: 36,
            fps: 24.0,
        })
        .await;
        let soft = dispatch(Command::DrawSoftStroke {
            frame: 1,
            x0: 12,
            y0: 12,
            x1: 28,
            y1: 12,
            ink_style: 1,
            ink_tone: 255,
            radius: 5,
            hardness: 0.25,
            opacity: 0.85,
            spacing: 0.5,
        })
        .await;
        assert_eq!(soft["status"], "ok");
        assert!(soft["dabs"].as_u64().unwrap_or(0) >= 2);

        let center = dispatch(Command::SampleCel {
            frame: 1,
            x: 12,
            y: 12,
            column: None,
        })
        .await;
        let edge = dispatch(Command::SampleCel {
            frame: 1,
            x: 12,
            y: 16,
            column: None,
        })
        .await;
        assert!(center["ink_tone"].as_u64().unwrap_or(0) > edge["ink_tone"].as_u64().unwrap_or(0));

        let exported = dispatch(Command::ExportTlv {
            path: tlv_s.clone(),
        })
        .await;
        assert_eq!(exported["status"], "ok", "{exported}");
        assert_eq!(exported["frames_exported"], 1);
        assert!(exported["bytes"].as_u64().unwrap_or(0) > 18);

        // Fresh project, import the .tlv back in, verify pixels survive round-trip.
        let _ = dispatch(Command::ProjectNew {
            name: "Tier11Import".into(),
            width: 48,
            height: 36,
            fps: 24.0,
        })
        .await;
        let imported = dispatch(Command::ImportTlvFile {
            path: tlv_s.clone(),
            level_name: None,
            import_palette: true,
        })
        .await;
        assert_eq!(imported["status"], "ok", "{imported}");
        assert_eq!(imported["frames_imported"], 1);
        let reloaded = dispatch(Command::SampleCel {
            frame: 1,
            x: 12,
            y: 12,
            column: None,
        })
        .await;
        assert_eq!(reloaded["ink_style"], center["ink_style"]);
        assert_eq!(reloaded["ink_tone"], center["ink_tone"]);

        let _ = std::fs::remove_file(tlv_path);
    }

    #[tokio::test]
    async fn test_tier10_camera_shots_and_dialogue_path() {
        let _guard = test_lock().lock().await;
        let dir = std::env::temp_dir();
        let pid = std::process::id();
        let out = dir.join(format!("celcraft-t10-{pid}"));
        let wav = dir.join(format!("celcraft-t10-{pid}.wav"));
        let out_s = out.to_string_lossy().to_string();
        let wav_s = wav.to_string_lossy().to_string();

        let _ = dispatch(Command::ProjectNew {
            name: "Tier10".into(),
            width: 16,
            height: 12,
            fps: 24.0,
        })
        .await;
        let plain = dispatch(Command::RenderAnimation {
            width: 8,
            height: 4,
            frame_count: 1,
            fps: 24.0,
            output_dir: out_s.clone(),
        })
        .await;
        assert_eq!(plain["parallax_applied"], false);
        assert_eq!(plain["bokeh"], "off");

        let cam = dispatch(Command::ConfigureMultiplaneCamera {
            pos_x: 4.0,
            pos_y: 0.0,
            pos_z: 0.0,
            focal_distance: 1000.0,
            aperture: 0.0,
        })
        .await;
        assert_eq!(cam["status"], "ok");
        let shifted = dispatch(Command::RenderAnimation {
            width: 8,
            height: 4,
            frame_count: 1,
            fps: 24.0,
            output_dir: out_s,
        })
        .await;
        assert_eq!(shifted["parallax_applied"], true);
        assert_eq!(shifted["bokeh"], "off");

        let added = dispatch(Command::AddShot {
            name: "Shot 02".into(),
            start_frame: 25,
            end_frame: 48,
        })
        .await;
        assert_eq!(added["status"], "ok");
        let selected = dispatch(Command::SelectShot { index: 1 }).await;
        assert_eq!(selected["name"], "Shot 02");
        let renamed = dispatch(Command::RenameShot {
            index: 1,
            name: "Closeup".into(),
        })
        .await;
        assert_eq!(renamed["status"], "ok");
        let listed = dispatch(Command::ListShots).await;
        assert_eq!(listed["active"], 1);
        assert_eq!(listed["shots"][1]["name"], "Closeup");

        let wrote = dispatch(Command::WriteDemoWav {
            path: wav_s.clone(),
            seconds: 0.2,
        })
        .await;
        assert_eq!(wrote["status"], "ok");
        let lip = dispatch(Command::AudioLipSyncWav {
            path: wav_s.clone(),
            fps: 24.0,
            column: "Dialogue".into(),
        })
        .await;
        assert_eq!(lip["status"], "ok", "{lip}");
        let again = dispatch(Command::ListShots).await;
        let _ = again;
        let saved = dispatch(Command::ProjectJson).await;
        let path = saved["project"]["dialogue_path"].as_str().unwrap_or("");
        assert_eq!(path, wav_s);

        let _ = std::fs::remove_file(wav);
        let _ = std::fs::remove_dir_all(dir.join(format!("celcraft-t10-{pid}")));
    }

    #[tokio::test]
    async fn expose_level_fills_cells_on_ones_twos_and_threes() {
        let _guard = test_lock().lock().await;
        let _ = dispatch(Command::ProjectNew {
            name: "ExposeStepTest".into(),
            width: 32,
            height: 24,
            fps: 24.0,
        })
        .await;

        let lvl = dispatch(Command::LevelNew {
            name: "Hero".into(),
            kind: "toonz_raster".into(),
            width: Some(32),
            height: Some(24),
        })
        .await;
        assert_eq!(lvl["status"], "ok", "{lvl}");
        let lvl_id = lvl["id"].as_str().unwrap_or("").to_string();
        for f in ["1", "2", "3"] {
            let d = dispatch(Command::DrawingNew {
                level: lvl_id.clone(),
                frame: f.into(),
            })
            .await;
            assert_eq!(d["status"], "ok", "{d}");
        }

        // Ones (step = 1): frames 1, 2, 3 -> drawings 1, 2, 3 (no holds)
        let ones = dispatch(Command::ExposeLevel {
            level: lvl_id.clone(),
            column: "Ones".into(),
            start_frame: 1,
            step: 1,
        })
        .await;
        assert_eq!(ones["status"], "ok", "{ones}");
        assert_eq!(ones["cells_written"], 3);

        // Twos (step = 2): frames 1..=6 -> (1, 1h, 2, 2h, 3, 3h)
        let twos = dispatch(Command::ExposeLevel {
            level: lvl_id.clone(),
            column: "Twos".into(),
            start_frame: 1,
            step: 2,
        })
        .await;
        assert_eq!(twos["status"], "ok", "{twos}");
        assert_eq!(twos["cells_written"], 6);

        // Threes (step = 3): frames 1..=9 -> (1, 1h, 1h, 2, 2h, 2h, 3, 3h, 3h)
        let threes = dispatch(Command::ExposeLevel {
            level: lvl_id,
            column: "Threes".into(),
            start_frame: 1,
            step: 3,
        })
        .await;
        assert_eq!(threes["status"], "ok", "{threes}");
        assert_eq!(threes["cells_written"], 9);

        with_project(|p| {
            let c1 = p.xsheet.find_column("Ones");
            assert_eq!(
                c1.and_then(|c| c.get_cell(1))
                    .map(|e| (e.level_frame, e.is_hold)),
                Some((1, false))
            );
            assert_eq!(
                c1.and_then(|c| c.get_cell(3))
                    .map(|e| (e.level_frame, e.is_hold)),
                Some((3, false))
            );

            let c2 = p.xsheet.find_column("Twos");
            assert_eq!(
                c2.and_then(|c| c.get_cell(1))
                    .map(|e| (e.level_frame, e.is_hold)),
                Some((1, false))
            );
            assert_eq!(
                c2.and_then(|c| c.get_cell(2))
                    .map(|e| (e.level_frame, e.is_hold)),
                Some((1, true))
            );
            assert_eq!(
                c2.and_then(|c| c.get_cell(3))
                    .map(|e| (e.level_frame, e.is_hold)),
                Some((2, false))
            );
            assert_eq!(
                c2.and_then(|c| c.get_cell(6))
                    .map(|e| (e.level_frame, e.is_hold)),
                Some((3, true))
            );

            let c3 = p.xsheet.find_column("Threes");
            assert_eq!(
                c3.and_then(|c| c.get_cell(1))
                    .map(|e| (e.level_frame, e.is_hold)),
                Some((1, false))
            );
            assert_eq!(
                c3.and_then(|c| c.get_cell(2))
                    .map(|e| (e.level_frame, e.is_hold)),
                Some((1, true))
            );
            assert_eq!(
                c3.and_then(|c| c.get_cell(3))
                    .map(|e| (e.level_frame, e.is_hold)),
                Some((1, true))
            );
            assert_eq!(
                c3.and_then(|c| c.get_cell(7))
                    .map(|e| (e.level_frame, e.is_hold)),
                Some((3, false))
            );
            assert_eq!(
                c3.and_then(|c| c.get_cell(9))
                    .map(|e| (e.level_frame, e.is_hold)),
                Some((3, true))
            );
        });
    }

    #[tokio::test]
    async fn drawing_into_one_column_leaves_the_other_untouched() {
        let _guard = test_lock().lock().await;
        let _ = dispatch(Command::ProjectNew {
            name: "IsolatedCols".into(),
            width: 32,
            height: 24,
            fps: 24.0,
        })
        .await;

        let stroke_a = dispatch(Command::DrawStroke {
            frame: 1,
            x0: 4,
            y0: 4,
            x1: 4,
            y1: 4,
            ink_style: 1,
            ink_tone: 255,
            radius: 0,
            column: Some("Col_A".into()),
        })
        .await;
        assert_eq!(stroke_a["status"], "ok", "{stroke_a}");

        let stroke_b = dispatch(Command::DrawStroke {
            frame: 1,
            x0: 12,
            y0: 12,
            x1: 12,
            y1: 12,
            ink_style: 2,
            ink_tone: 255,
            radius: 0,
            column: Some("Col_B".into()),
        })
        .await;
        assert_eq!(stroke_b["status"], "ok", "{stroke_b}");

        let a_at_a = dispatch(Command::SampleCel {
            frame: 1,
            x: 4,
            y: 4,
            column: Some("Col_A".into()),
        })
        .await;
        let a_at_b = dispatch(Command::SampleCel {
            frame: 1,
            x: 12,
            y: 12,
            column: Some("Col_A".into()),
        })
        .await;
        let b_at_b = dispatch(Command::SampleCel {
            frame: 1,
            x: 12,
            y: 12,
            column: Some("Col_B".into()),
        })
        .await;
        let b_at_a = dispatch(Command::SampleCel {
            frame: 1,
            x: 4,
            y: 4,
            column: Some("Col_B".into()),
        })
        .await;

        assert_eq!(a_at_a["ink_style"], 1);
        assert_eq!(a_at_b["ink_style"], 0);
        assert_eq!(b_at_b["ink_style"], 2);
        assert_eq!(b_at_a["ink_style"], 0);
    }

    #[tokio::test]
    async fn removing_a_column_keeps_its_level_in_the_cast() {
        let _guard = test_lock().lock().await;
        let _ = dispatch(Command::ProjectNew {
            name: "KeepCast".into(),
            width: 32,
            height: 24,
            fps: 24.0,
        })
        .await;

        let lvl = dispatch(Command::LevelNew {
            name: "Kite".into(),
            kind: "toonz_raster".into(),
            width: None,
            height: None,
        })
        .await;
        let lvl_id = lvl["id"].as_str().unwrap_or("").to_string();
        let added = dispatch(Command::ColumnAdd {
            name: "KiteCol".into(),
            level_id: lvl_id.clone(),
            kind: None,
        })
        .await;
        assert_eq!(added["status"], "ok", "{added}");

        let removed = dispatch(Command::ColumnRemove {
            name: "KiteCol".into(),
        })
        .await;
        assert_eq!(removed["status"], "ok", "{removed}");
        assert_eq!(removed["removed"], true);
        assert_eq!(removed["level_count"], 1);

        let listed = dispatch(Command::LevelList).await;
        assert_eq!(listed["count"], 1);
        assert_eq!(listed["levels"][0]["id"], lvl_id);
    }
}
