//! cel-mcp: CLI-first binary and pure-stdio MCP JSON-RPC 2026-07-28 server.
//!
//! Subcommands support human-readable and machine-readable `--json` output.
//! In `mcp` mode, stdout carries exclusively JSON-RPC line framing.
#![forbid(unsafe_code)]

mod mcp;

use cel_core::{dispatch, Command};
use clap::{Parser, Subcommand};
use serde_json::Value;
use std::sync::OnceLock;
use tokio::runtime::Runtime;

#[derive(Parser)]
#[command(
    name = "cel-mcp",
    version,
    about = "CelCraft CLI and FastMCP JSON-RPC server"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Show animation engine status and memory metrics
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Create a new project
    ProjectNew {
        #[arg(long)]
        name: String,
        #[arg(long, default_value_t = 1920)]
        width: u32,
        #[arg(long, default_value_t = 1080)]
        height: u32,
        #[arg(long, default_value_t = 24.0)]
        fps: f32,
        #[arg(long)]
        json: bool,
    },
    /// List all swatches in the active palette
    PaletteList {
        #[arg(long)]
        json: bool,
    },
    /// Set or update a color swatch in the active palette
    PaletteSet {
        #[arg(long)]
        index: u16,
        #[arg(long)]
        name: String,
        #[arg(long)]
        r: f32,
        #[arg(long)]
        g: f32,
        #[arg(long)]
        b: f32,
        #[arg(long, default_value_t = 1.0)]
        a: f32,
        #[arg(long)]
        tag: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Inspect exposure matrix
    XsheetGet {
        #[arg(long)]
        column: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Set an exposure cell in the X-Sheet
    XsheetSetCell {
        #[arg(long)]
        column: String,
        #[arg(long)]
        frame: u32,
        #[arg(long)]
        level_frame: u32,
        #[arg(long)]
        is_hold: bool,
        #[arg(long)]
        json: bool,
    },
    /// Inspect dual-channel 32-bit canvas memory metrics
    CanvasInfo {
        #[arg(long, default_value_t = 1920)]
        width: u32,
        #[arg(long, default_value_t = 1080)]
        height: u32,
        #[arg(long)]
        json: bool,
    },
    /// Seed a deterministic demo scene preset (pastoral, cyberpunk, retro80s)
    DemoScene {
        #[arg(long, default_value = "pastoral")]
        preset: String,
        #[arg(long)]
        json: bool,
    },
    /// Load a bundled studio demo (meadow-kite, alley-cat, cockpit-lock); --save writes it as a .celcraft project
    LoadDemo {
        #[arg(long, default_value = "meadow-kite")]
        demo: String,
        /// Save the loaded demo to this .celcraft path
        #[arg(long)]
        save: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// List the bundled studio demos
    ListDemos {
        #[arg(long)]
        json: bool,
    },
    /// Run directional autogap detection to bridge line art gaps
    AutogapBridge {
        #[arg(long)]
        max_gap: Option<f32>,
        #[arg(long)]
        cone_angle: Option<f32>,
        #[arg(long)]
        json: bool,
    },
    /// Execute anti-aliasing aware scanline flood fill
    FloodFill {
        #[arg(long)]
        seed_x: u32,
        #[arg(long)]
        seed_y: u32,
        #[arg(long)]
        paint_style: u16,
        #[arg(long)]
        use_autogap: bool,
        #[arg(long)]
        json: bool,
    },
    /// Place a non-destructive vector tape Bézier guide line
    VectorTapeAdd {
        #[arg(long)]
        x0: f32,
        #[arg(long)]
        y0: f32,
        #[arg(long)]
        x1: f32,
        #[arg(long)]
        y1: f32,
        #[arg(long)]
        x2: f32,
        #[arg(long)]
        y2: f32,
        #[arg(long)]
        json: bool,
    },
    /// Compute Acme/Oxberry peg alignment registration
    PegAlign {
        #[arg(long)]
        center_x: f64,
        #[arg(long)]
        center_y: f64,
        #[arg(long)]
        angle_deg: f64,
        #[arg(long)]
        json: bool,
    },
    /// Run Sauvola adaptive binarization on pencil line scan
    BinarizeScan {
        #[arg(long, default_value_t = 100)]
        width: usize,
        #[arg(long, default_value_t = 100)]
        height: usize,
        #[arg(long)]
        window_radius: Option<u32>,
        #[arg(long)]
        k: Option<f64>,
        #[arg(long)]
        json: bool,
    },
    /// Render a frame with DAG nodes and optional 2.5D normal mapping
    RenderFrame {
        #[arg(long, default_value_t = 1)]
        frame: u32,
        #[arg(long, default_value = "exr")]
        format: String,
        #[arg(long)]
        enable_normal_map: bool,
        #[arg(long)]
        json: bool,
    },
    /// Synthesize 2.5D normal maps and rim lighting
    NormalMap {
        #[arg(long, default_value_t = 100)]
        width: usize,
        #[arg(long, default_value_t = 100)]
        height: usize,
        #[arg(long, default_value_t = 0.577)]
        lx: f32,
        #[arg(long, default_value_t = 0.577)]
        ly: f32,
        #[arg(long, default_value_t = 0.577)]
        lz: f32,
        #[arg(long)]
        json: bool,
    },
    /// Run Levinson-Durbin LPC formant lip-sync analysis
    LipSync {
        #[arg(long, default_value_t = 16000)]
        sample_rate: u32,
        #[arg(long, default_value_t = 24.0)]
        fps: f32,
        #[arg(long, default_value_t = 1.0)]
        duration: f32,
        #[arg(long)]
        json: bool,
    },
    /// Propagate region fill seeds using dense optical flow
    OpticalFlow {
        #[arg(long)]
        seed_x: u32,
        #[arg(long)]
        seed_y: u32,
        #[arg(long, default_value_t = 2)]
        shift_x: i32,
        #[arg(long, default_value_t = 1)]
        shift_y: i32,
        #[arg(long)]
        json: bool,
    },
    /// Clear an exposure cell at (column, frame) in the X-Sheet
    XsheetClear {
        #[arg(long)]
        column: String,
        #[arg(long)]
        frame: u32,
        #[arg(long)]
        json: bool,
    },
    /// Isolate a swatch index for audit inspection
    PaletteIsolate {
        #[arg(long)]
        index: Option<u16>,
        #[arg(long)]
        json: bool,
    },
    /// Import an OpenToonz .tnz scene file
    ImportTnz {
        #[arg(long)]
        content: Option<String>,
        #[arg(long)]
        path: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Open a .tnz scene file on disk along with its .tlv levels, .tpl palettes, and image plates
    OpenScene {
        #[arg(long)]
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// Export the current project as an OpenToonz .tnz scene file
    ExportTnz {
        #[arg(long)]
        json: bool,
    },
    /// Decode and import an OpenToonz binary .tlv level
    ImportTlv {
        #[arg(long)]
        level_name: String,
        #[arg(long)]
        hex: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Configure 3D multiplane camera rig and depth-of-field bokeh
    CameraMultiplane {
        #[arg(long, default_value_t = 0.0)]
        pos_x: f32,
        #[arg(long, default_value_t = 0.0)]
        pos_y: f32,
        #[arg(long, default_value_t = 0.0)]
        pos_z: f32,
        #[arg(long, default_value_t = 1000.0)]
        focal_distance: f32,
        #[arg(long, default_value_t = 8.0)]
        aperture: f32,
        #[arg(long)]
        json: bool,
    },
    /// Ingest a batch of scanned cels with automated peg deskew and Sauvola binarization
    ScanBatch {
        #[arg(long)]
        level_name: String,
        #[arg(long, default_value_t = 100)]
        width: usize,
        #[arg(long, default_value_t = 100)]
        height: usize,
        #[arg(long, default_value_t = 5)]
        frames: usize,
        #[arg(long)]
        json: bool,
    },
    /// Run as pure-stdio MCP JSON-RPC 2026-07-28 server
    Mcp,
    /// Save the active project to a .celcraft JSON file
    SaveProject {
        #[arg(long)]
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// Open a .celcraft project JSON file
    OpenProject {
        #[arg(long)]
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// Paint a straight ink stroke onto a frame's paint layer
    DrawStroke {
        #[arg(long)]
        frame: u32,
        #[arg(long)]
        x0: i32,
        #[arg(long)]
        y0: i32,
        #[arg(long)]
        x1: i32,
        #[arg(long)]
        y1: i32,
        #[arg(long, default_value_t = 1)]
        ink_style: u16,
        #[arg(long, default_value_t = 255)]
        ink_tone: u8,
        /// Disc radius in pixels. 0 is a single pixel. Clamped to 64.
        #[arg(long, default_value_t = 0)]
        radius: u32,
        /// Save the project to this .celcraft path after drawing (one process = one state)
        #[arg(long)]
        save: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Paint a soft round ink stroke with radial falloff, opacity, and spacing
    DrawSoftStroke {
        #[arg(long)]
        frame: u32,
        #[arg(long)]
        x0: i32,
        #[arg(long)]
        y0: i32,
        #[arg(long)]
        x1: i32,
        #[arg(long)]
        y1: i32,
        #[arg(long, default_value_t = 1)]
        ink_style: u16,
        #[arg(long, default_value_t = 255)]
        ink_tone: u8,
        #[arg(long, default_value_t = 4)]
        radius: u32,
        #[arg(long, default_value_t = 0.5)]
        hardness: f32,
        #[arg(long, default_value_t = 1.0)]
        opacity: f32,
        #[arg(long, default_value_t = 0.25)]
        spacing: f32,
        #[arg(long)]
        json: bool,
    },
    /// Export the project's paint_<n> cels and palette to an OpenToonz .tlv file
    ExportTlv {
        #[arg(long)]
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// Import an OpenToonz .tlv file from disk into paint_<frame> cels
    ImportTlvFile {
        #[arg(long)]
        path: String,
        #[arg(long)]
        level_name: Option<String>,
        #[arg(long, default_value_t = true)]
        import_palette: bool,
        #[arg(long)]
        json: bool,
    },
    /// Add a depth-sorted compositing layer (PNG plate or X-sheet cel column)
    AddLayer {
        #[arg(long)]
        name: String,
        #[arg(long)]
        plate_path: Option<String>,
        #[arg(long)]
        column: Option<String>,
        #[arg(long, default_value_t = 1000.0)]
        z_depth: f32,
        #[arg(long, default_value_t = 1.0)]
        opacity: f32,
        #[arg(long, default_value = "normal")]
        blend: String,
        #[arg(long)]
        json: bool,
    },
    /// List depth-sorted compositing layers
    ListLayers {
        #[arg(long)]
        json: bool,
    },
    /// Remove a compositing layer by name
    RemoveLayer {
        #[arg(long)]
        name: String,
        #[arg(long)]
        json: bool,
    },
    /// Set a keyframed multiplane camera pose on a frame
    SetCameraKeyframe {
        #[arg(long)]
        frame: u32,
        #[arg(long, default_value_t = 0.0)]
        pos_x: f32,
        #[arg(long, default_value_t = 0.0)]
        pos_y: f32,
        #[arg(long, default_value_t = 0.0)]
        pos_z: f32,
        #[arg(long, default_value_t = 1000.0)]
        focal_distance: f32,
        #[arg(long, default_value_t = 0.0)]
        aperture: f32,
        #[arg(long, default_value = "ease_in_out")]
        easing: String,
        #[arg(long)]
        json: bool,
    },
    /// List all camera keyframes
    ListCameraKeyframes {
        #[arg(long)]
        json: bool,
    },
    /// Configure post-FX (bloom, sun shafts, 2.5D rim light, color grade, grain)
    ConfigurePostFx {
        #[arg(long, default_value_t = 0.0)]
        bloom_strength: f32,
        #[arg(long, default_value_t = 0.72)]
        bloom_threshold: f32,
        #[arg(long, default_value_t = 8)]
        bloom_radius: u32,
        #[arg(long, default_value_t = 0.0)]
        sun_shafts: f32,
        #[arg(long, default_value_t = 0.78)]
        sun_x: f32,
        #[arg(long, default_value_t = 0.18)]
        sun_y: f32,
        #[arg(long, default_value_t = 0.0)]
        rim_light: f32,
        #[arg(long, default_value = "none")]
        grade_preset: String,
        #[arg(long, default_value_t = 0.0)]
        grain: f32,
        #[arg(long)]
        json: bool,
    },
    /// Translate, scale, and rotate a frame cel or rectangular selection
    TransformCel {
        #[arg(long)]
        frame: u32,
        #[arg(long, default_value_t = 0.0)]
        dx: f32,
        #[arg(long, default_value_t = 0.0)]
        dy: f32,
        #[arg(long, default_value_t = 1.0)]
        scale: f32,
        #[arg(long, default_value_t = 0.0)]
        angle_deg: f32,
        #[arg(long)]
        json: bool,
    },
    /// Configure procedural atmospheric particles (rain, snow, cherry_blossoms, dust_motes)
    ConfigureParticles {
        #[arg(long, default_value = "none")]
        kind: String,
        #[arg(long, default_value_t = 90)]
        density: u32,
        #[arg(long, default_value_t = 0.18)]
        wind_x: f32,
        #[arg(long, default_value_t = 0.55)]
        fall_speed: f32,
        #[arg(long, default_value_t = 1.0)]
        size: f32,
        #[arg(long, default_value_t = 0.75)]
        opacity: f32,
        #[arg(long)]
        json: bool,
    },
    /// Generate intermediate inbetween cels between two keyframes
    GenerateInbetweens {
        #[arg(long)]
        from_frame: u32,
        #[arg(long)]
        to_frame: u32,
        #[arg(long, default_value_t = 1)]
        steps: u32,
        #[arg(long)]
        json: bool,
    },
    /// Refine the active plate's cutout mask using a positive or negative seed click
    RefineCutout {
        #[arg(long)]
        pos_x: Option<u32>,
        #[arg(long)]
        pos_y: Option<u32>,
        #[arg(long)]
        neg_x: Option<u32>,
        #[arg(long)]
        neg_y: Option<u32>,
        #[arg(long, default_value_t = 42.0)]
        tolerance: f32,
        #[arg(long)]
        json: bool,
    },
    /// Export transparent character cels as a horizontal PNG sprite sheet
    ExportSpriteSheet {
        #[arg(long, default_value_t = 1)]
        start_frame: u32,
        #[arg(long, default_value_t = 8)]
        end_frame: u32,
        #[arg(long, default_value_t = 256)]
        cell_w: u32,
        #[arg(long, default_value_t = 256)]
        cell_h: u32,
        #[arg(long)]
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// Export the active palette to GIMP/Krita .gpl text format
    ExportPaletteGpl {
        #[arg(long)]
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// Import a GIMP/Krita .gpl palette file into the active project
    ImportPaletteGpl {
        #[arg(long)]
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// Draw a tapered cubic Bezier vector ink curve onto a frame cel
    DrawBezierInk {
        #[arg(long)]
        frame: u32,
        #[arg(long)]
        x0: f32,
        #[arg(long)]
        y0: f32,
        #[arg(long)]
        x1: f32,
        #[arg(long)]
        y1: f32,
        #[arg(long)]
        x2: f32,
        #[arg(long)]
        y2: f32,
        #[arg(long)]
        x3: f32,
        #[arg(long)]
        y3: f32,
        #[arg(long, default_value_t = 1)]
        ink_style: u16,
        #[arg(long, default_value_t = 255)]
        ink_tone: u8,
        #[arg(long, default_value_t = 3.0)]
        start_radius: f32,
        #[arg(long, default_value_t = 0.5)]
        end_radius: f32,
        #[arg(long, default_value_t = 0.8)]
        hardness: f32,
        #[arg(long)]
        json: bool,
    },
    /// Generate an automatic anime cel-shadow band inside a painted region
    AutoCelShadow {
        #[arg(long)]
        frame: u32,
        #[arg(long, default_value_t = 3)]
        source_paint_style: u16,
        #[arg(long, default_value_t = 4)]
        shadow_paint_style: u16,
        #[arg(long, default_value_t = 6)]
        offset_x: i32,
        #[arg(long, default_value_t = 6)]
        offset_y: i32,
        #[arg(long)]
        json: bool,
    },
    /// Export a multi-panel storyboard contact sheet PNG
    ExportStoryboard {
        #[arg(long, default_value_t = 1)]
        start_frame: u32,
        #[arg(long, default_value_t = 24)]
        end_frame: u32,
        #[arg(long, default_value_t = 4)]
        step: u32,
        #[arg(long, default_value_t = 3)]
        cols: u32,
        #[arg(long, default_value_t = 320)]
        thumb_w: u32,
        #[arg(long, default_value_t = 180)]
        thumb_h: u32,
        #[arg(long)]
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// Batch-render every shot in the project into per-shot subdirectories
    RenderAllShots {
        #[arg(long, default_value_t = 640)]
        width: u32,
        #[arg(long, default_value_t = 360)]
        height: u32,
        #[arg(long)]
        output_dir: String,
        #[arg(long)]
        json: bool,
    },
    /// Clear ink and paint along a disc stroke
    EraseStroke {
        #[arg(long)]
        frame: u32,
        #[arg(long)]
        x0: i32,
        #[arg(long)]
        y0: i32,
        #[arg(long)]
        x1: i32,
        #[arg(long)]
        y1: i32,
        /// Disc radius in pixels. 0 is a single pixel.
        #[arg(long, default_value_t = 0)]
        radius: u32,
        #[arg(long)]
        json: bool,
    },
    /// Read ink, paint, and tone at one cel pixel
    SampleCel {
        #[arg(long)]
        frame: u32,
        #[arg(long)]
        x: u32,
        #[arg(long)]
        y: u32,
        #[arg(long)]
        json: bool,
    },
    /// Append an empty drawing and expose it on Col_A
    NewDrawing {
        #[arg(long, default_value_t = 1)]
        frame: u32,
        #[arg(long)]
        json: bool,
    },
    /// Binarize a scan into the cel exposed at this frame
    ImportScan {
        #[arg(long)]
        path: String,
        #[arg(long, default_value_t = 1)]
        frame: u32,
        #[arg(long)]
        json: bool,
    },
    /// Flood-fill the paint channel of a frame at project resolution
    PaintFill {
        #[arg(long)]
        frame: u32,
        #[arg(long)]
        x: u32,
        #[arg(long)]
        y: u32,
        #[arg(long, default_value_t = 2)]
        paint_style: u16,
        /// Bridge gaps in the linework first so the fill cannot escape
        #[arg(long)]
        use_autogap: bool,
        #[arg(long)]
        json: bool,
    },
    /// Summarise the active project (size, timeline, camera, post-FX, layers)
    ProjectInfo {
        #[arg(long)]
        json: bool,
    },
    /// Import an image (PNG, JPEG, BMP, TIFF, WebP) as the shot background plate
    ImportPlate {
        #[arg(long)]
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// Mask the figure in a still and store the still as the plate
    CutoutCharacter {
        #[arg(long)]
        path: String,
        /// `foreground` (local mask), `isnet` (SkyTNT ONNX), or `toonout` (BiRefNet ONNX). Weights stay in the user cache.
        #[arg(long, default_value = "foreground")]
        runner: String,
        #[arg(long)]
        json: bool,
    },
    /// Write the figure outline onto the character cel as 1-pixel ink
    TraceContour {
        #[arg(long, default_value_t = 1)]
        frame: u32,
        #[arg(long)]
        json: bool,
    },
    /// Downsample the character cel and plate for a stage preview
    StagePreview {
        #[arg(long, default_value_t = 1)]
        frame: u32,
        #[arg(long, default_value_t = 560)]
        width: u32,
        #[arg(long, default_value_t = 315)]
        height: u32,
        #[arg(long)]
        json: bool,
    },
    /// Write one frame as OpenEXR 16-bit float
    ExportExr {
        #[arg(long, default_value_t = 1)]
        frame: u32,
        #[arg(long, default_value_t = 24)]
        total_frames: u32,
        #[arg(long, default_value_t = 640)]
        width: u32,
        #[arg(long, default_value_t = 360)]
        height: u32,
        #[arg(long)]
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// Stream the rendered sequence to FFmpeg as ProRes 4444
    ExportProRes {
        #[arg(long, default_value_t = 640)]
        width: u32,
        #[arg(long, default_value_t = 360)]
        height: u32,
        #[arg(long, default_value_t = 48)]
        frames: u32,
        #[arg(long, default_value_t = 24.0)]
        fps: f32,
        #[arg(long, default_value = "demo-output/master.mov")]
        out: String,
        #[arg(long)]
        json: bool,
    },
    /// Write a synthetic speech-like dialogue WAV
    WriteDemoWav {
        #[arg(long, default_value = "demo-output/dialogue.wav")]
        path: String,
        #[arg(long, default_value_t = 2.0)]
        seconds: f32,
        #[arg(long)]
        json: bool,
    },
    /// Decode a WAV and print waveform peaks
    AudioWaveform {
        #[arg(long)]
        path: String,
        #[arg(long, default_value_t = 128)]
        buckets: usize,
        #[arg(long)]
        json: bool,
    },
    /// Decode a WAV and write LPC lip-sync exposures into an X-sheet column
    AudioLipSync {
        #[arg(long)]
        path: String,
        #[arg(long, default_value_t = 24.0)]
        fps: f32,
        #[arg(long, default_value = "Dialogue")]
        column: String,
        #[arg(long)]
        json: bool,
    },
    /// Play a WAV through the default output device
    PlayAudio {
        #[arg(long)]
        path: String,
        /// Block for the clip duration so the process does not exit mid-playback
        #[arg(long)]
        wait: bool,
        #[arg(long)]
        json: bool,
    },
    /// Play a WAV from a timeline frame
    SeekAudio {
        #[arg(long)]
        path: String,
        #[arg(long, default_value_t = 1)]
        frame: u32,
        #[arg(long, default_value_t = 24.0)]
        fps: f32,
        /// Play a short faded window instead of the rest of the file
        #[arg(long)]
        scrub: bool,
        #[arg(long)]
        json: bool,
    },
    /// Append a shot
    AddShot {
        #[arg(long, default_value = "")]
        name: String,
        #[arg(long, default_value_t = 1)]
        start_frame: u32,
        #[arg(long, default_value_t = 24)]
        end_frame: u32,
        #[arg(long)]
        json: bool,
    },
    /// Rename a shot
    RenameShot {
        #[arg(long)]
        index: u32,
        #[arg(long)]
        name: String,
        #[arg(long)]
        json: bool,
    },
    /// Select the active shot
    SelectShot {
        #[arg(long)]
        index: u32,
        #[arg(long)]
        json: bool,
    },
    /// List shots
    ListShots {
        #[arg(long)]
        json: bool,
    },
    /// Stop audio playback
    StopAudio {
        #[arg(long)]
        json: bool,
    },
    /// BLAKE3 content-address the project canvases and report duplicates
    CasIndex {
        #[arg(long)]
        json: bool,
    },
    /// Create a new level in the scene cast
    LevelNew {
        #[arg(long)]
        name: String,
        #[arg(long, default_value = "toonz_raster")]
        kind: String,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
        #[arg(long)]
        json: bool,
    },
    /// List all levels in the scene cast
    LevelList {
        #[arg(long)]
        json: bool,
    },
    /// Rename a level in the scene cast
    LevelRename {
        #[arg(long)]
        id: String,
        #[arg(long)]
        new_name: String,
        #[arg(long)]
        json: bool,
    },
    /// Delete a level from the scene cast
    LevelDelete {
        #[arg(long)]
        id: String,
        #[arg(long)]
        json: bool,
    },
    /// Duplicate a level and its drawings under a new name
    LevelDuplicate {
        #[arg(long)]
        id: String,
        #[arg(long)]
        new_name: String,
        #[arg(long)]
        json: bool,
    },
    /// Create an empty drawing at frame (e.g. 1 or 12a) inside a level
    DrawingNew {
        #[arg(long)]
        level: String,
        #[arg(long, default_value = "")]
        frame: String,
        #[arg(long)]
        json: bool,
    },
    /// Append a new X-sheet column bound to a level
    ColumnAdd {
        #[arg(long)]
        name: String,
        #[arg(long)]
        level_id: String,
        #[arg(long)]
        kind: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Remove an X-sheet column while keeping its level in the scene cast
    ColumnRemove {
        #[arg(long)]
        name: String,
        #[arg(long)]
        json: bool,
    },
    /// Move an X-sheet column from index `from` to index `to`
    ColumnMove {
        #[arg(long)]
        from: usize,
        #[arg(long)]
        to: usize,
        #[arg(long)]
        json: bool,
    },
    /// Update visibility, lock, or opacity on an X-sheet column
    ColumnSet {
        #[arg(long)]
        name: String,
        #[arg(long)]
        visible: Option<bool>,
        #[arg(long)]
        locked: Option<bool>,
        #[arg(long)]
        opacity: Option<f32>,
        #[arg(long)]
        json: bool,
    },
    /// Expose a level's drawings onto a column starting at start_frame on ones/twos/threes
    ExposeLevel {
        #[arg(long)]
        level: String,
        #[arg(long)]
        column: String,
        #[arg(long, default_value_t = 1)]
        start_frame: u32,
        #[arg(long, default_value_t = 1)]
        step: u32,
        #[arg(long)]
        json: bool,
    },
    /// Render a deterministic anime-style animation to real PNG frames (+ MP4/GIF via ffmpeg)
    RenderAnimation {
        /// Load this bundled demo first (meadow-kite, alley-cat, cockpit-lock)
        #[arg(long)]
        demo: Option<String>,
        #[arg(long, default_value_t = 640)]
        width: u32,
        #[arg(long, default_value_t = 360)]
        height: u32,
        /// Frame count. Defaults to the demo length with --demo, otherwise 48
        #[arg(long)]
        frames: Option<u32>,
        #[arg(long, default_value_t = 24.0)]
        fps: f32,
        #[arg(long, default_value = "demo-output/animation")]
        out: String,
        /// Skip MP4/GIF assembly and only write PNG frames
        #[arg(long)]
        no_video: bool,
        #[arg(long)]
        json: bool,
    },
}

fn rt() -> &'static Runtime {
    static RT: OnceLock<Runtime> = OnceLock::new();
    RT.get_or_init(|| match Runtime::new() {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("failed to initialize tokio runtime: {e}");
            std::process::exit(1);
        }
    })
}

fn print_output(val: &Value, json_mode: bool) {
    if json_mode {
        if let Ok(text) = serde_json::to_string_pretty(val) {
            println!("{text}");
        } else {
            println!("{{\"error\":\"failed to serialize json\"}}");
        }
    } else {
        if let Ok(text) = serde_json::to_string_pretty(val) {
            println!("{text}");
        }
    }
}

fn encode_video(dir: &str, fps: f32, width: u32, dialogue: Option<&str>) -> Value {
    use std::process::Command as Proc;
    let input = format!("{dir}/frame_%04d.png");
    let mp4 = format!("{dir}/animation.mp4");
    let gif = format!("{dir}/animation.gif");
    let fps_s = format!("{fps}");
    let scale = format!("scale={width}:-1:flags=lanczos");

    let mp4_ok = Proc::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-framerate"])
        .arg(&fps_s)
        .arg("-i")
        .arg(&input)
        .args(["-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "18"])
        .arg(&mp4)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !mp4_ok {
        return serde_json::json!({
            "status": "unavailable",
            "hint": "ffmpeg not found or failed; PNG frames are still on disk"
        });
    }

    let gif_ok = Proc::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-framerate"])
        .arg(&fps_s)
        .arg("-i")
        .arg(&input)
        .arg("-vf")
        .arg(&scale)
        .arg(&gif)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    let dialogue_mp4 = dialogue.and_then(|wav| {
        if !std::path::Path::new(wav).is_file() {
            return None;
        }
        let mixed = format!("{dir}/animation_dialogue.mp4");
        let ok = Proc::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-i"])
            .arg(&mp4)
            .arg("-i")
            .arg(wav)
            .args(["-c:v", "copy", "-c:a", "aac", "-shortest"])
            .arg(&mixed)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            Some(mixed)
        } else {
            None
        }
    });

    serde_json::json!({
        "status": "ok",
        "mp4": mp4,
        "gif": if gif_ok { Value::String(gif) } else { Value::Null },
        "dialogue_mp4": dialogue_mp4,
        "fps": fps
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Clap's help tree for the full subcommand set needs more than the default
    // Windows main-thread stack; run the CLI on a larger stack.
    let handle = std::thread::Builder::new()
        .name("cel-mcp-main".into())
        .stack_size(32 * 1024 * 1024)
        .spawn(|| real_main().map_err(|e| e.to_string()))?;
    match handle.join() {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => Err(e.into()),
        Err(_) => Err("cel-mcp main thread panicked".into()),
    }
}

fn real_main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Mcp => {
            mcp::run_stdio(rt())?;
        }
        Cmd::Status { json } => {
            let res = rt().block_on(dispatch(Command::Status));
            print_output(&res, json);
        }
        Cmd::ProjectNew {
            name,
            width,
            height,
            fps,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ProjectNew {
                name,
                width,
                height,
                fps,
            }));
            print_output(&res, json);
        }
        Cmd::PaletteList { json } => {
            let res = rt().block_on(dispatch(Command::PaletteList));
            print_output(&res, json);
        }
        Cmd::PaletteSet {
            index,
            name,
            r,
            g,
            b,
            a,
            tag,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::PaletteSetSwatch {
                index,
                name,
                r,
                g,
                b,
                a,
                tag,
            }));
            print_output(&res, json);
        }
        Cmd::XsheetGet { column, json } => {
            let res = rt().block_on(dispatch(Command::XSheetGet { column }));
            print_output(&res, json);
        }
        Cmd::XsheetSetCell {
            column,
            frame,
            level_frame,
            is_hold,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::XSheetSetCell {
                column,
                frame,
                level_frame,
                is_hold,
            }));
            print_output(&res, json);
        }
        Cmd::CanvasInfo {
            width,
            height,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::CanvasInfo { width, height }));
            print_output(&res, json);
        }
        Cmd::LoadDemo { demo, save, json } => {
            let mut result = rt().block_on(dispatch(Command::LoadDemo { demo }));
            if result["status"] == "ok" {
                if let Some(path) = save {
                    let saved = rt().block_on(dispatch(Command::SaveProject { path }));
                    if let Some(obj) = result.as_object_mut() {
                        obj.insert("saved".to_string(), saved);
                    }
                }
            }
            print_output(&result, json);
        }
        Cmd::ListDemos { json } => {
            let res = rt().block_on(dispatch(Command::ListDemos));
            print_output(&res, json);
        }
        Cmd::DemoScene { preset, json } => {
            let res = rt().block_on(dispatch(Command::DemoScene { preset }));
            print_output(&res, json);
        }
        Cmd::AutogapBridge {
            max_gap,
            cone_angle,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::AutogapBridge {
                max_gap_distance: max_gap,
                cone_angle_deg: cone_angle,
            }));
            print_output(&res, json);
        }
        Cmd::FloodFill {
            seed_x,
            seed_y,
            paint_style,
            use_autogap,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::FloodFill {
                seed_x,
                seed_y,
                paint_style,
                use_autogap,
            }));
            print_output(&res, json);
        }
        Cmd::VectorTapeAdd {
            x0,
            y0,
            x1,
            y1,
            x2,
            y2,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::VectorTapeAdd {
                p0: (x0, y0),
                p1: (x1, y1),
                p2: (x2, y2),
            }));
            print_output(&res, json);
        }
        Cmd::PegAlign {
            center_x,
            center_y,
            angle_deg,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::PegAlign {
                center_x,
                center_y,
                angle_deg,
            }));
            print_output(&res, json);
        }
        Cmd::BinarizeScan {
            width,
            height,
            window_radius,
            k,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::BinarizeScan {
                width,
                height,
                window_radius,
                k,
            }));
            print_output(&res, json);
        }
        Cmd::RenderFrame {
            frame,
            format,
            enable_normal_map,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::RenderFrame {
                frame_number: frame,
                format,
                enable_normal_map,
            }));
            print_output(&res, json);
        }
        Cmd::NormalMap {
            width,
            height,
            lx,
            ly,
            lz,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::NormalMapSynthesize {
                width,
                height,
                light_dir: [lx, ly, lz],
                ambient: None,
            }));
            print_output(&res, json);
        }
        Cmd::LipSync {
            sample_rate,
            fps,
            duration,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::AudioLipSync {
                sample_rate: Some(sample_rate),
                fps: Some(fps),
                duration_sec: Some(duration),
            }));
            print_output(&res, json);
        }
        Cmd::OpticalFlow {
            seed_x,
            seed_y,
            shift_x,
            shift_y,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::OpticalFlowPropagate {
                seed_x,
                seed_y,
                shift_x,
                shift_y,
            }));
            print_output(&res, json);
        }
        Cmd::XsheetClear {
            column,
            frame,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::XSheetClearCell { column, frame }));
            print_output(&res, json);
        }
        Cmd::PaletteIsolate { index, json } => {
            let res = rt().block_on(dispatch(Command::PaletteIsolateSwatch { index }));
            print_output(&res, json);
        }
        Cmd::ImportTnz {
            content,
            path,
            json,
        } => {
            let tnz_text = if let Some(c) = content {
                c
            } else if let Some(p) = path {
                std::fs::read_to_string(&p).unwrap_or_else(|e| format!("<error> {} </error>", e))
            } else {
                "<error> no content or path provided </error>".to_string()
            };
            let res = rt().block_on(dispatch(Command::ImportTnz {
                tnz_content: tnz_text,
            }));
            print_output(&res, json);
        }
        Cmd::OpenScene { path, json } => {
            let res = rt().block_on(dispatch(Command::OpenScene { path }));
            print_output(&res, json);
        }
        Cmd::ExportTnz { json } => {
            let res = rt().block_on(dispatch(Command::ExportTnz));
            print_output(&res, json);
        }
        Cmd::ImportTlv {
            level_name,
            hex,
            json,
        } => {
            let hex_str = hex.unwrap_or_default();
            let res = rt().block_on(dispatch(Command::ImportTlv {
                level_name,
                tlv_hex: hex_str,
            }));
            print_output(&res, json);
        }
        Cmd::CameraMultiplane {
            pos_x,
            pos_y,
            pos_z,
            focal_distance,
            aperture,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ConfigureMultiplaneCamera {
                pos_x,
                pos_y,
                pos_z,
                focal_distance,
                aperture,
            }));
            print_output(&res, json);
        }
        Cmd::ScanBatch {
            level_name,
            width,
            height,
            frames,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::IngestScanBatch {
                level_name,
                width,
                height,
                frame_count: frames,
            }));
            print_output(&res, json);
        }
        Cmd::RenderAnimation {
            demo,
            width,
            height,
            frames,
            fps,
            out,
            no_video,
            json,
        } => {
            let mut demo_frames = None;
            if let Some(name) = demo {
                let loaded = rt().block_on(dispatch(Command::LoadDemo { demo: name }));
                if loaded["status"] != "ok" {
                    print_output(&loaded, json);
                    return Ok(());
                }
                demo_frames = loaded["frames"].as_u64().map(|n| n as u32);
            }
            let frames = frames.or(demo_frames).unwrap_or(48);
            let res = rt().block_on(dispatch(Command::RenderAnimation {
                width,
                height,
                frame_count: frames,
                fps,
                output_dir: out.clone(),
            }));
            let mut result = res;
            if result["status"] == "ok" && !no_video {
                let dialogue = result
                    .get("dialogue_path")
                    .and_then(|v| v.as_str())
                    .filter(|path| !path.is_empty())
                    .map(|path| path.to_string());
                let video = encode_video(&out, fps, width, dialogue.as_deref());
                if let Some(obj) = result.as_object_mut() {
                    obj.insert("video".to_string(), video);
                }
            }
            print_output(&result, json);
        }
        Cmd::SaveProject { path, json } => {
            let res = rt().block_on(dispatch(Command::SaveProject { path }));
            print_output(&res, json);
        }
        Cmd::OpenProject { path, json } => {
            let res = rt().block_on(dispatch(Command::OpenProject { path }));
            print_output(&res, json);
        }
        Cmd::DrawStroke {
            frame,
            x0,
            y0,
            x1,
            y1,
            ink_style,
            ink_tone,
            radius,
            save,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::DrawStroke {
                frame,
                x0,
                y0,
                x1,
                y1,
                ink_style,
                ink_tone,
                radius,
                column: None,
            }));
            let mut result = res;
            if let Some(path) = save {
                let saved = rt().block_on(dispatch(Command::SaveProject { path }));
                if let Some(obj) = result.as_object_mut() {
                    obj.insert("saved".to_string(), saved);
                }
            }
            print_output(&result, json);
        }
        Cmd::DrawSoftStroke {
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
            json,
        } => {
            let res = rt().block_on(dispatch(Command::DrawSoftStroke {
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
            }));
            print_output(&res, json);
        }
        Cmd::ExportTlv { path, json } => {
            let res = rt().block_on(dispatch(Command::ExportTlv { path }));
            print_output(&res, json);
        }
        Cmd::ImportTlvFile {
            path,
            level_name,
            import_palette,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ImportTlvFile {
                path,
                level_name,
                import_palette,
            }));
            print_output(&res, json);
        }
        Cmd::AddLayer {
            name,
            plate_path,
            column,
            z_depth,
            opacity,
            blend,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::AddLayer {
                name,
                plate_path,
                column,
                z_depth,
                opacity,
                blend,
            }));
            print_output(&res, json);
        }
        Cmd::ListLayers { json } => {
            let res = rt().block_on(dispatch(Command::ListLayers));
            print_output(&res, json);
        }
        Cmd::RemoveLayer { name, json } => {
            let res = rt().block_on(dispatch(Command::RemoveLayer { name }));
            print_output(&res, json);
        }
        Cmd::SetCameraKeyframe {
            frame,
            pos_x,
            pos_y,
            pos_z,
            focal_distance,
            aperture,
            easing,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::SetCameraKeyframe {
                frame,
                pos_x,
                pos_y,
                pos_z,
                focal_distance,
                aperture,
                easing,
            }));
            print_output(&res, json);
        }
        Cmd::ListCameraKeyframes { json } => {
            let res = rt().block_on(dispatch(Command::ListCameraKeyframes));
            print_output(&res, json);
        }
        Cmd::ConfigurePostFx {
            bloom_strength,
            bloom_threshold,
            bloom_radius,
            sun_shafts,
            sun_x,
            sun_y,
            rim_light,
            grade_preset,
            grain,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ConfigurePostFx {
                bloom_strength,
                bloom_threshold,
                bloom_radius,
                sun_shafts,
                sun_x,
                sun_y,
                rim_light,
                grade_preset,
                grain,
            }));
            print_output(&res, json);
        }
        Cmd::TransformCel {
            frame,
            dx,
            dy,
            scale,
            angle_deg,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::TransformCel {
                frame,
                region: None,
                dx,
                dy,
                scale,
                angle_deg,
                column: None,
            }));
            print_output(&res, json);
        }
        Cmd::ConfigureParticles {
            kind,
            density,
            wind_x,
            fall_speed,
            size,
            opacity,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ConfigureParticles {
                kind,
                density,
                wind_x,
                fall_speed,
                size,
                opacity,
            }));
            print_output(&res, json);
        }
        Cmd::GenerateInbetweens {
            from_frame,
            to_frame,
            steps,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::GenerateInbetweens {
                from_frame,
                to_frame,
                steps,
            }));
            print_output(&res, json);
        }
        Cmd::RefineCutout {
            pos_x,
            pos_y,
            neg_x,
            neg_y,
            tolerance,
            json,
        } => {
            let positive = match (pos_x, pos_y) {
                (Some(x), Some(y)) => vec![(x, y)],
                _ => Vec::new(),
            };
            let negative = match (neg_x, neg_y) {
                (Some(x), Some(y)) => vec![(x, y)],
                _ => Vec::new(),
            };
            let res = rt().block_on(dispatch(Command::RefineCutout {
                positive,
                negative,
                tolerance,
            }));
            print_output(&res, json);
        }
        Cmd::ExportSpriteSheet {
            start_frame,
            end_frame,
            cell_w,
            cell_h,
            path,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ExportSpriteSheet {
                start_frame,
                end_frame,
                cell_w,
                cell_h,
                path,
            }));
            print_output(&res, json);
        }
        Cmd::ExportPaletteGpl { path, json } => {
            let res = rt().block_on(dispatch(Command::ExportPaletteGpl { path }));
            print_output(&res, json);
        }
        Cmd::ImportPaletteGpl { path, json } => {
            let res = rt().block_on(dispatch(Command::ImportPaletteGpl { path }));
            print_output(&res, json);
        }
        Cmd::DrawBezierInk {
            frame,
            x0,
            y0,
            x1,
            y1,
            x2,
            y2,
            x3,
            y3,
            ink_style,
            ink_tone,
            start_radius,
            end_radius,
            hardness,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::DrawBezierInk {
                frame,
                p0: [x0, y0],
                p1: [x1, y1],
                p2: [x2, y2],
                p3: [x3, y3],
                ink_style,
                ink_tone,
                start_radius,
                end_radius,
                hardness,
                column: None,
            }));
            print_output(&res, json);
        }
        Cmd::AutoCelShadow {
            frame,
            source_paint_style,
            shadow_paint_style,
            offset_x,
            offset_y,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::AutoCelShadow {
                frame,
                source_paint_style,
                shadow_paint_style,
                offset_x,
                offset_y,
                column: None,
            }));
            print_output(&res, json);
        }
        Cmd::ExportStoryboard {
            start_frame,
            end_frame,
            step,
            cols,
            thumb_w,
            thumb_h,
            path,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ExportStoryboard {
                start_frame,
                end_frame,
                step,
                cols,
                thumb_w,
                thumb_h,
                path,
            }));
            print_output(&res, json);
        }
        Cmd::RenderAllShots {
            width,
            height,
            output_dir,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::RenderAllShots {
                width,
                height,
                output_dir,
            }));
            print_output(&res, json);
        }
        Cmd::EraseStroke {
            frame,
            x0,
            y0,
            x1,
            y1,
            radius,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::EraseStroke {
                frame,
                x0,
                y0,
                x1,
                y1,
                radius,
                column: None,
            }));
            print_output(&res, json);
        }
        Cmd::SampleCel { frame, x, y, json } => {
            let res = rt().block_on(dispatch(Command::SampleCel {
                frame,
                x,
                y,
                column: None,
            }));
            print_output(&res, json);
        }
        Cmd::NewDrawing { frame, json } => {
            let res = rt().block_on(dispatch(Command::NewDrawing { frame }));
            print_output(&res, json);
        }
        Cmd::ImportScan { path, frame, json } => {
            let res = rt().block_on(dispatch(Command::ImportScan { path, frame }));
            print_output(&res, json);
        }
        Cmd::PaintFill {
            frame,
            x,
            y,
            paint_style,
            use_autogap,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::PaintFill {
                frame,
                x,
                y,
                paint_style,
                use_autogap,
                column: None,
            }));
            print_output(&res, json);
        }
        Cmd::ProjectInfo { json } => {
            let res = rt().block_on(dispatch(Command::ProjectInfo));
            print_output(&res, json);
        }
        Cmd::ImportPlate { path, json } => {
            let res = rt().block_on(dispatch(Command::ImportPlate { path }));
            print_output(&res, json);
        }
        Cmd::CutoutCharacter { path, runner, json } => {
            let res = rt().block_on(dispatch(Command::CutoutCharacter { path, runner }));
            print_output(&res, json);
        }
        Cmd::TraceContour { frame, json } => {
            let res = rt().block_on(dispatch(Command::TraceContour { frame }));
            print_output(&res, json);
        }
        Cmd::StagePreview {
            frame,
            width,
            height,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::StagePreview {
                frame,
                width,
                height,
            }));
            print_output(&res, json);
        }
        Cmd::ExportExr {
            frame,
            total_frames,
            width,
            height,
            path,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ExportExr {
                frame,
                total_frames,
                width,
                height,
                path,
            }));
            print_output(&res, json);
        }
        Cmd::ExportProRes {
            width,
            height,
            frames,
            fps,
            out,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ExportProRes {
                width,
                height,
                frame_count: frames,
                fps,
                output_path: out,
            }));
            print_output(&res, json);
        }
        Cmd::WriteDemoWav {
            path,
            seconds,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::WriteDemoWav { path, seconds }));
            print_output(&res, json);
        }
        Cmd::AudioWaveform {
            path,
            buckets,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::AudioWaveform { path, buckets }));
            print_output(&res, json);
        }
        Cmd::AudioLipSync {
            path,
            fps,
            column,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::AudioLipSyncWav { path, fps, column }));
            print_output(&res, json);
        }
        Cmd::PlayAudio { path, wait, json } => {
            let res = rt().block_on(dispatch(Command::PlayAudio { path }));
            if wait && res["status"] == "ok" {
                let samples = res["samples"].as_u64().unwrap_or(0) as f64;
                let rate = res["sample_rate"].as_u64().unwrap_or(16_000).max(1) as f64;
                let secs = (samples / rate).clamp(0.0, 60.0);
                std::thread::sleep(std::time::Duration::from_secs_f64(secs));
            }
            print_output(&res, json);
        }
        Cmd::SeekAudio {
            path,
            frame,
            fps,
            scrub,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::SeekAudio {
                path,
                frame,
                fps,
                scrub,
            }));
            print_output(&res, json);
        }
        Cmd::AddShot {
            name,
            start_frame,
            end_frame,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::AddShot {
                name,
                start_frame,
                end_frame,
            }));
            print_output(&res, json);
        }
        Cmd::RenameShot { index, name, json } => {
            let res = rt().block_on(dispatch(Command::RenameShot { index, name }));
            print_output(&res, json);
        }
        Cmd::SelectShot { index, json } => {
            let res = rt().block_on(dispatch(Command::SelectShot { index }));
            print_output(&res, json);
        }
        Cmd::ListShots { json } => {
            let res = rt().block_on(dispatch(Command::ListShots));
            print_output(&res, json);
        }
        Cmd::StopAudio { json } => {
            let res = rt().block_on(dispatch(Command::StopAudio));
            print_output(&res, json);
        }
        Cmd::CasIndex { json } => {
            let res = rt().block_on(dispatch(Command::CasIndex));
            print_output(&res, json);
        }
        Cmd::LevelNew {
            name,
            kind,
            width,
            height,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::LevelNew {
                name,
                kind,
                width,
                height,
            }));
            print_output(&res, json);
        }
        Cmd::LevelList { json } => {
            let res = rt().block_on(dispatch(Command::LevelList));
            print_output(&res, json);
        }
        Cmd::LevelRename { id, new_name, json } => {
            let res = rt().block_on(dispatch(Command::LevelRename { id, new_name }));
            print_output(&res, json);
        }
        Cmd::LevelDelete { id, json } => {
            let res = rt().block_on(dispatch(Command::LevelDelete { id }));
            print_output(&res, json);
        }
        Cmd::LevelDuplicate { id, new_name, json } => {
            let res = rt().block_on(dispatch(Command::LevelDuplicate { id, new_name }));
            print_output(&res, json);
        }
        Cmd::DrawingNew { level, frame, json } => {
            let res = rt().block_on(dispatch(Command::DrawingNew { level, frame }));
            print_output(&res, json);
        }
        Cmd::ColumnAdd {
            name,
            level_id,
            kind,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ColumnAdd {
                name,
                level_id,
                kind,
            }));
            print_output(&res, json);
        }
        Cmd::ColumnRemove { name, json } => {
            let res = rt().block_on(dispatch(Command::ColumnRemove { name }));
            print_output(&res, json);
        }
        Cmd::ColumnMove { from, to, json } => {
            let res = rt().block_on(dispatch(Command::ColumnMove { from, to }));
            print_output(&res, json);
        }
        Cmd::ColumnSet {
            name,
            visible,
            locked,
            opacity,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ColumnSet {
                name,
                visible,
                locked,
                opacity,
            }));
            print_output(&res, json);
        }
        Cmd::ExposeLevel {
            level,
            column,
            start_frame,
            step,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ExposeLevel {
                level,
                column,
                start_frame,
                step,
            }));
            print_output(&res, json);
        }
    }

    Ok(())
}
