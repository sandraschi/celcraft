//! cel-mcp: Pure-stdio JSON-RPC MCP 2026-07-28 server implementation.
//!
//! Stdout carries strictly line-delimited JSON-RPC messages.
//! Diagnostics and logs go to stderr via eprintln!.
#![forbid(unsafe_code)]

use cel_core::{dispatch, Command};
use serde_json::{json, Map, Value};
use std::io::{BufRead, Write};
use tokio::runtime::Runtime;

pub const PROTOCOL_VERSION: &str = "2026-07-28";

type Args = Map<String, Value>;

struct Tool {
    name: &'static str,
    description: &'static str,
    schema: fn() -> Value,
    build: fn(&Args) -> Result<Command, String>,
}

fn obj(props: Value, required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": props,
        "required": required
    })
}

fn req_str(a: &Args, key: &str) -> Result<String, String> {
    match a.get(key) {
        Some(Value::String(s)) if !s.trim().is_empty() => Ok(s.clone()),
        Some(_) => Err(format!("argument `{key}` must be a non-empty string")),
        None => Err(format!("missing required argument `{key}`")),
    }
}

fn req_u32(a: &Args, key: &str) -> Result<u32, String> {
    match a.get(key) {
        Some(Value::Number(n)) => n
            .as_u64()
            .map(|v| v as u32)
            .ok_or_else(|| format!("`{key}` must be an unsigned integer")),
        None => Err(format!("missing required argument `{key}`")),
        Some(_) => Err(format!("`{key}` must be a number")),
    }
}

fn req_i32(a: &Args, key: &str) -> Result<i32, String> {
    match a.get(key) {
        Some(Value::Number(n)) => n
            .as_i64()
            .map(|v| v as i32)
            .ok_or_else(|| format!("`{key}` must be an integer")),
        None => Err(format!("missing required argument `{key}`")),
        Some(_) => Err(format!("`{key}` must be a number")),
    }
}

fn req_f32(a: &Args, key: &str) -> Result<f32, String> {
    match a.get(key) {
        Some(Value::Number(n)) => n
            .as_f64()
            .map(|v| v as f32)
            .ok_or_else(|| format!("`{key}` must be a float")),
        None => Err(format!("missing required argument `{key}`")),
        Some(_) => Err(format!("`{key}` must be a number")),
    }
}

fn req_f64(a: &Args, key: &str) -> Result<f64, String> {
    match a.get(key) {
        Some(Value::Number(n)) => n.as_f64().ok_or_else(|| format!("`{key}` must be a float")),
        None => Err(format!("missing required argument `{key}`")),
        Some(_) => Err(format!("`{key}` must be a number")),
    }
}

fn opt_str(a: &Args, key: &str) -> Result<Option<String>, String> {
    match a.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if s.trim().is_empty() => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(format!("`{key}` must be a string")),
    }
}

fn opt_bool(a: &Args, key: &str) -> Result<bool, String> {
    match a.get(key) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("`{key}` must be a boolean")),
    }
}

fn opt_f32(a: &Args, key: &str) -> Result<Option<f32>, String> {
    match a.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => Ok(n.as_f64().map(|v| v as f32)),
        Some(_) => Err(format!("`{key}` must be a number")),
    }
}

fn opt_u32(a: &Args, key: &str) -> Result<Option<u32>, String> {
    match a.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => Ok(n.as_u64().map(|v| v as u32)),
        Some(_) => Err(format!("`{key}` must be an unsigned integer")),
    }
}

fn opt_f64(a: &Args, key: &str) -> Result<Option<f64>, String> {
    match a.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => Ok(n.as_f64()),
        Some(_) => Err(format!("`{key}` must be a float")),
    }
}

fn tools() -> &'static [Tool] {
    &[
        Tool {
            name: "cel_status",
            description: "Query CelCraft animation engine health, active crates, and memory status.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::Status),
        },
        Tool {
            name: "cel_project_new",
            description: "Create a new CelCraft animation project with name, resolution, and frame rate.",
            schema: || obj(json!({
                "name": { "type": "string", "description": "Project title" },
                "width": { "type": "integer", "description": "Width in pixels (e.g. 1920)" },
                "height": { "type": "integer", "description": "Height in pixels (e.g. 1080)" },
                "fps": { "type": "number", "description": "Playback frame rate (e.g. 24.0)" }
            }), &["name", "width", "height", "fps"]),
            build: |a| Ok(Command::ProjectNew {
                name: req_str(a, "name")?,
                width: req_u32(a, "width")?,
                height: req_u32(a, "height")?,
                fps: req_f32(a, "fps")?,
            }),
        },
        Tool {
            name: "cel_palette_list",
            description: "List all swatches in the active animation palette LUT.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::PaletteList),
        },
        Tool {
            name: "cel_palette_set",
            description: "Set or recolor a swatch in the active palette (swatch index 1..4095).",
            schema: || obj(json!({
                "index": { "type": "integer", "description": "Swatch index (1..4095)" },
                "name": { "type": "string", "description": "Swatch name (e.g. Skin_Shadow)" },
                "r": { "type": "number", "description": "Red channel (0.0 to 1.0)" },
                "g": { "type": "number", "description": "Green channel (0.0 to 1.0)" },
                "b": { "type": "number", "description": "Blue channel (0.0 to 1.0)" },
                "a": { "type": "number", "description": "Alpha channel (0.0 to 1.0)" },
                "tag": { "type": "string", "description": "Optional category tag" }
            }), &["index", "name", "r", "g", "b", "a"]),
            build: |a| Ok(Command::PaletteSetSwatch {
                index: req_u32(a, "index")? as u16,
                name: req_str(a, "name")?,
                r: req_f32(a, "r")?,
                g: req_f32(a, "g")?,
                b: req_f32(a, "b")?,
                a: req_f32(a, "a")?,
                tag: opt_str(a, "tag")?,
            }),
        },
        Tool {
            name: "cel_xsheet_get",
            description: "Read X-Sheet matrix exposures across frames and columns.",
            schema: || obj(json!({
                "column": { "type": "string", "description": "Optional column name to filter" }
            }), &[]),
            build: |a| Ok(Command::XSheetGet {
                column: opt_str(a, "column")?,
            }),
        },
        Tool {
            name: "cel_xsheet_set_cell",
            description: "Assign an animation drawing/exposure to a specific frame and column in the X-Sheet.",
            schema: || obj(json!({
                "column": { "type": "string", "description": "Target column name (e.g. Col_A)" },
                "frame": { "type": "integer", "description": "Timeline frame index (1-based)" },
                "level_frame": { "type": "integer", "description": "Drawing index in level" },
                "is_hold": { "type": "boolean", "description": "True if this is an extended hold" }
            }), &["column", "frame", "level_frame"]),
            build: |a| Ok(Command::XSheetSetCell {
                column: req_str(a, "column")?,
                frame: req_u32(a, "frame")?,
                level_frame: req_u32(a, "level_frame")?,
                is_hold: opt_bool(a, "is_hold")?,
            }),
        },
        Tool {
            name: "cel_canvas_info",
            description: "Inspect 32-bit dual-channel packed canvas memory metrics for a given resolution.",
            schema: || obj(json!({
                "width": { "type": "integer", "description": "Canvas width" },
                "height": { "type": "integer", "description": "Canvas height" }
            }), &["width", "height"]),
            build: |a| Ok(Command::CanvasInfo {
                width: req_u32(a, "width")?,
                height: req_u32(a, "height")?,
            }),
        },
        Tool {
            name: "cel_demo_scene",
            description: "Seed a complete deterministic animation production preset (pastoral, cyberpunk, retro80s).",
            schema: || obj(json!({
                "preset": { "type": "string", "description": "Preset identifier: pastoral, cyberpunk, or retro80s" }
            }), &["preset"]),
            build: |a| Ok(Command::DemoScene {
                preset: req_str(a, "preset")?,
            }),
        },
        Tool {
            name: "cel_load_demo",
            description: "Load a bundled studio demo as the active project: painted background plate, a 12-drawing ink-and-paint cel layer on twos, camera keyframes, post-FX and particles. Follow with cel_render_animation or cel_stage_preview.",
            schema: || obj(json!({
                "demo": { "type": "string", "description": "Demo slug: meadow-kite, alley-cat, or cockpit-lock" }
            }), &["demo"]),
            build: |a| Ok(Command::LoadDemo {
                demo: req_str(a, "demo")?,
            }),
        },
        Tool {
            name: "cel_list_demos",
            description: "List the bundled studio demos with slug, title and what each one contains.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::ListDemos),
        },
        Tool {
            name: "cel_autogap_bridge",
            description: "Detect unclosed line endpoints and bridge gaps with virtual directional barriers.",
            schema: || obj(json!({
                "max_gap_distance": { "type": "number", "description": "Maximum gap distance in pixels (default 20.0)" },
                "cone_angle_deg": { "type": "number", "description": "Departure cone angle tolerance in degrees (default 60.0)" }
            }), &[]),
            build: |a| Ok(Command::AutogapBridge {
                max_gap_distance: opt_f32(a, "max_gap_distance")?,
                cone_angle_deg: opt_f32(a, "cone_angle_deg")?,
            }),
        },
        Tool {
            name: "cel_flood_fill",
            description: "Execute anti-aliasing aware scanline flood fill bleeding underneath edges with autogap containment.",
            schema: || obj(json!({
                "seed_x": { "type": "integer", "description": "Starting X coordinate" },
                "seed_y": { "type": "integer", "description": "Starting Y coordinate" },
                "paint_style": { "type": "integer", "description": "Palette swatch index to fill with" },
                "use_autogap": { "type": "boolean", "description": "Enable automatic gap bridging before fill" }
            }), &["seed_x", "seed_y", "paint_style"]),
            build: |a| Ok(Command::FloodFill {
                seed_x: req_u32(a, "seed_x")?,
                seed_y: req_u32(a, "seed_y")?,
                paint_style: req_u32(a, "paint_style")? as u16,
                use_autogap: opt_bool(a, "use_autogap")?,
            }),
        },
        Tool {
            name: "cel_vector_tape_add",
            description: "Place a non-destructive quadratic Bézier guide line to contain fills without modifying raster art.",
            schema: || obj(json!({
                "x0": { "type": "number", "description": "Start point X" },
                "y0": { "type": "number", "description": "Start point Y" },
                "x1": { "type": "number", "description": "Control point X" },
                "y1": { "type": "number", "description": "Control point Y" },
                "x2": { "type": "number", "description": "End point X" },
                "y2": { "type": "number", "description": "End point Y" }
            }), &["x0", "y0", "x1", "y1", "x2", "y2"]),
            build: |a| Ok(Command::VectorTapeAdd {
                p0: (req_f32(a, "x0")?, req_f32(a, "y0")?),
                p1: (req_f32(a, "x1")?, req_f32(a, "y1")?),
                p2: (req_f32(a, "x2")?, req_f32(a, "y2")?),
            }),
        },
        Tool {
            name: "cel_peg_align",
            description: "Compute Acme/Oxberry 3-peg registration and affine transformation matrix.",
            schema: || obj(json!({
                "center_x": { "type": "number", "description": "Center peg hole X translation" },
                "center_y": { "type": "number", "description": "Center peg hole Y translation" },
                "angle_deg": { "type": "number", "description": "Rotation baseline angle in degrees" }
            }), &["center_x", "center_y", "angle_deg"]),
            build: |a| Ok(Command::PegAlign {
                center_x: req_f64(a, "center_x")?,
                center_y: req_f64(a, "center_y")?,
                angle_deg: req_f64(a, "angle_deg")?,
            }),
        },
        Tool {
            name: "cel_binarize_scan",
            description: "Run constant-time O(1) Sauvola adaptive binarization on paper pencil line scans.",
            schema: || obj(json!({
                "width": { "type": "integer", "description": "Scan width" },
                "height": { "type": "integer", "description": "Scan height" },
                "window_radius": { "type": "integer", "description": "Local window radius (default 15)" },
                "k": { "type": "number", "description": "Sauvola control factor k (default 0.35)" }
            }), &["width", "height"]),
            build: |a| Ok(Command::BinarizeScan {
                width: req_u32(a, "width")? as usize,
                height: req_u32(a, "height")? as usize,
                window_radius: opt_u32(a, "window_radius")?,
                k: opt_f64(a, "k")?,
            }),
        },
        Tool {
            name: "cel_render_frame",
            description: "Evaluate DAG and render a frame with optional 2.5D normal mapping and export format (exr, prores, png).",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Frame number to render" },
                "format": { "type": "string", "description": "Export format: exr, prores, or png" },
                "enable_normal_map": { "type": "boolean", "description": "Enable 2.5D normal map synthesis and rim lighting" }
            }), &["frame", "format"]),
            build: |a| Ok(Command::RenderFrame {
                frame_number: req_u32(a, "frame")?,
                format: req_str(a, "format")?,
                enable_normal_map: opt_bool(a, "enable_normal_map")?,
            }),
        },
        Tool {
            name: "cel_normal_map_synthesize",
            description: "Synthesize 2.5D surface normal vectors from 2D flat region mattes via Euclidean Distance Transforms and apply rim lighting.",
            schema: || obj(json!({
                "width": { "type": "integer", "description": "Canvas width" },
                "height": { "type": "integer", "description": "Canvas height" },
                "lx": { "type": "number", "description": "Light direction X" },
                "ly": { "type": "number", "description": "Light direction Y" },
                "lz": { "type": "number", "description": "Light direction Z" },
                "ambient": { "type": "number", "description": "Ambient light intensity (0.0 to 1.0)" }
            }), &["width", "height", "lx", "ly", "lz"]),
            build: |a| Ok(Command::NormalMapSynthesize {
                width: req_u32(a, "width")? as usize,
                height: req_u32(a, "height")? as usize,
                light_dir: [req_f32(a, "lx")?, req_f32(a, "ly")?, req_f32(a, "lz")?],
                ambient: opt_f32(a, "ambient")?,
            }),
        },
        Tool {
            name: "cel_audio_lip_sync",
            description: "Analyze dialogue audio using Levinson-Durbin LPC formant estimation and map into standard 5-shape anime mouth tracks.",
            schema: || obj(json!({
                "sample_rate": { "type": "integer", "description": "Audio sample rate (e.g. 16000 or 44100)" },
                "fps": { "type": "number", "description": "Animation playback frame rate (e.g. 24.0)" },
                "duration_sec": { "type": "number", "description": "Audio duration in seconds" }
            }), &[]),
            build: |a| Ok(Command::AudioLipSync {
                sample_rate: opt_u32(a, "sample_rate")?,
                fps: opt_f32(a, "fps")?,
                duration_sec: opt_f32(a, "duration_sec")?,
            }),
        },
        Tool {
            name: "cel_optical_flow_propagate",
            description: "Calculate dense optical flow motion vectors between adjacent frames and forward-propagate region fill seeds.",
            schema: || obj(json!({
                "seed_x": { "type": "integer", "description": "Starting seed X" },
                "seed_y": { "type": "integer", "description": "Starting seed Y" },
                "shift_x": { "type": "integer", "description": "Frame deformation vector X" },
                "shift_y": { "type": "integer", "description": "Frame deformation vector Y" }
            }), &["seed_x", "seed_y", "shift_x", "shift_y"]),
            build: |a| Ok(Command::OpticalFlowPropagate {
                seed_x: req_u32(a, "seed_x")?,
                seed_y: req_u32(a, "seed_y")?,
                shift_x: req_i32(a, "shift_x")?,
                shift_y: req_i32(a, "shift_y")?,
            }),
        },
        Tool {
            name: "cel_xsheet_clear_cell",
            description: "Clear an exposure cell at (column, frame) in the X-Sheet matrix.",
            schema: || obj(json!({
                "column": { "type": "string", "description": "Column identifier (e.g. Col_A)" },
                "frame": { "type": "integer", "description": "Frame index (1-based)" }
            }), &["column", "frame"]),
            build: |a| Ok(Command::XSheetClearCell {
                column: req_str(a, "column")?,
                frame: req_u32(a, "frame")?,
            }),
        },
        Tool {
            name: "cel_palette_isolate_swatch",
            description: "Isolate a specific swatch index for audit inspection or clear isolation.",
            schema: || obj(json!({
                "index": { "type": "integer", "description": "Swatch index to isolate (1..4095), or omit to clear" }
            }), &[]),
            build: |a| {
                let idx = opt_u32(a, "index")?.map(|v| v as u16);
                Ok(Command::PaletteIsolateSwatch { index: idx })
            },
        },
        Tool {
            name: "cel_import_tnz",
            description: "Import an OpenToonz .tnz scene file directly into the project AST.",
            schema: || obj(json!({
                "tnz_content": { "type": "string", "description": "Raw XML/tag contents of the .tnz file" }
            }), &["tnz_content"]),
            build: |a| Ok(Command::ImportTnz {
                tnz_content: req_str(a, "tnz_content")?,
            }),
        },
        Tool {
            name: "cel_open_scene",
            description: "Open a .tnz scene file on disk along with its .tlv levels, sibling .tpl palettes, and background image plates.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Path to the .tnz scene file on disk" }
            }), &["path"]),
            build: |a| Ok(Command::OpenScene {
                path: req_str(a, "path")?,
            }),
        },
        Tool {
            name: "cel_export_tnz",
            description: "Export the active project as an OpenToonz .tnz scene file.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::ExportTnz),
        },
        Tool {
            name: "cel_import_tlv",
            description: "Decode and import an OpenToonz binary .tlv level into the project AST.",
            schema: || obj(json!({
                "level_name": { "type": "string", "description": "Target level name" },
                "tlv_hex": { "type": "string", "description": "Hex-encoded binary bytes of the .tlv file" }
            }), &["level_name", "tlv_hex"]),
            build: |a| Ok(Command::ImportTlv {
                level_name: req_str(a, "level_name")?,
                tlv_hex: req_str(a, "tlv_hex")?,
            }),
        },
        Tool {
            name: "cel_configure_multiplane_camera",
            description: "Configure the multiplane camera. Returns depth samples and a parallax probe (parallax_device, parallax_matches_cpu). Bokeh radius stays on the CPU.",
            schema: || obj(json!({
                "pos_x": { "type": "number", "description": "Camera pan X in pixels" },
                "pos_y": { "type": "number", "description": "Camera pan Y in pixels" },
                "pos_z": { "type": "number", "description": "Camera dolly Z in pixels" },
                "focal_distance": { "type": "number", "description": "Razor-sharp focal plane Z in pixels" },
                "aperture": { "type": "number", "description": "Lens aperture diameter controlling bokeh blur" }
            }), &["pos_x", "pos_y", "pos_z", "focal_distance", "aperture"]),
            build: |a| Ok(Command::ConfigureMultiplaneCamera {
                pos_x: req_f32(a, "pos_x")?,
                pos_y: req_f32(a, "pos_y")?,
                pos_z: req_f32(a, "pos_z")?,
                focal_distance: req_f32(a, "focal_distance")?,
                aperture: req_f32(a, "aperture")?,
            }),
        },
        Tool {
            name: "cel_scan_ingest_batch",
            description: "Ingest a batch of scanned cels with automated peg deskew and O(1) Sauvola adaptive binarization.",
            schema: || obj(json!({
                "level_name": { "type": "string", "description": "Target level name" },
                "width": { "type": "integer", "description": "Scan width in pixels" },
                "height": { "type": "integer", "description": "Scan height in pixels" },
                "frame_count": { "type": "integer", "description": "Number of scan frames to process" }
            }), &["level_name", "width", "height", "frame_count"]),
            build: |a| Ok(Command::IngestScanBatch {
                level_name: req_str(a, "level_name")?,
                width: req_u32(a, "width")? as usize,
                height: req_u32(a, "height")? as usize,
                frame_count: req_u32(a, "frame_count")? as usize,
            }),
        },
        Tool {
            name: "cel_render_animation",
            description: "Render a deterministic anime-style animation to real PNG frames on disk, then assemble MP4/GIF with ffmpeg when available. This is the tool that produces visible pixels; cel_render_frame only returns metadata.",
            schema: || obj(json!({
                "width": { "type": "integer", "description": "Frame width in pixels (default 640)" },
                "height": { "type": "integer", "description": "Frame height in pixels (default 360)" },
                "frame_count": { "type": "integer", "description": "Number of frames to render (default 48)" },
                "fps": { "type": "number", "description": "Frame rate used for video assembly (default 24)" },
                "output_dir": { "type": "string", "description": "Directory to write frame_0001.png ... into" }
            }), &["output_dir"]),
            build: |a| Ok(Command::RenderAnimation {
                width: opt_u32(a, "width")?.unwrap_or(640),
                height: opt_u32(a, "height")?.unwrap_or(360),
                frame_count: opt_u32(a, "frame_count")?.unwrap_or(48),
                fps: opt_f32(a, "fps")?.unwrap_or(24.0),
                output_dir: req_str(a, "output_dir")?,
            }),
        },
        Tool {
            name: "cel_save_project",
            description: "Save the active project (palette, X-sheet, paint layers) to a .celcraft JSON file.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Destination .celcraft path" }
            }), &["path"]),
            build: |a| Ok(Command::SaveProject {
                path: req_str(a, "path")?,
            }),
        },
        Tool {
            name: "cel_open_project",
            description: "Open a .celcraft project JSON file as the active project.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Source .celcraft path" }
            }), &["path"]),
            build: |a| Ok(Command::OpenProject {
                path: req_str(a, "path")?,
            }),
        },
        Tool {
            name: "cel_draw_stroke",
            description: "Paint a straight ink stroke onto a frame's paint layer at project resolution.",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Target frame number" },
                "x0": { "type": "integer", "description": "Start X" },
                "y0": { "type": "integer", "description": "Start Y" },
                "x1": { "type": "integer", "description": "End X" },
                "y1": { "type": "integer", "description": "End Y" },
                "ink_style": { "type": "integer", "description": "Palette ink index (default 1)" },
                "ink_tone": { "type": "integer", "description": "Ink coverage 0-255 (default 255)" },
                "radius": { "type": "integer", "description": "Disc radius in pixels. 0 is one pixel (default 0). Clamped to 64." }
            }), &["frame", "x0", "y0", "x1", "y1"]),
            build: |a| Ok(Command::DrawStroke {
                frame: req_u32(a, "frame")?,
                x0: req_i32(a, "x0")?,
                y0: req_i32(a, "y0")?,
                x1: req_i32(a, "x1")?,
                y1: req_i32(a, "y1")?,
                ink_style: req_u32(a, "ink_style").unwrap_or(1) as u16,
                ink_tone: req_u32(a, "ink_tone").unwrap_or(255) as u8,
                radius: opt_u32(a, "radius")?.unwrap_or(0),
                column: opt_str(a, "column")?,
            }),
        },
        Tool {
            name: "cel_draw_soft_stroke",
            description: "Paint a soft round ink stroke with radial falloff (hardness), opacity, and stamp spacing onto a frame cel.",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Target frame number" },
                "x0": { "type": "integer", "description": "Start X" },
                "y0": { "type": "integer", "description": "Start Y" },
                "x1": { "type": "integer", "description": "End X" },
                "y1": { "type": "integer", "description": "End Y" },
                "ink_style": { "type": "integer", "description": "Palette ink index (default 1)" },
                "ink_tone": { "type": "integer", "description": "Ink coverage 0-255 (default 255)" },
                "radius": { "type": "integer", "description": "Disc radius in pixels (default 4, clamped to 64)" },
                "hardness": { "type": "number", "description": "Edge hardness 0.0 (soft) to 1.0 (hard), default 0.5" },
                "opacity": { "type": "number", "description": "Brush opacity 0.0..1.0, default 1.0" },
                "spacing": { "type": "number", "description": "Stamp spacing as fraction of radius (0.05..4.0), default 0.25" }
            }), &["frame", "x0", "y0", "x1", "y1"]),
            build: |a| Ok(Command::DrawSoftStroke {
                frame: req_u32(a, "frame")?,
                x0: req_i32(a, "x0")?,
                y0: req_i32(a, "y0")?,
                x1: req_i32(a, "x1")?,
                y1: req_i32(a, "y1")?,
                ink_style: req_u32(a, "ink_style").unwrap_or(1) as u16,
                ink_tone: req_u32(a, "ink_tone").unwrap_or(255) as u8,
                radius: opt_u32(a, "radius")?.unwrap_or(4),
                hardness: opt_f32(a, "hardness")?.unwrap_or(0.5),
                opacity: opt_f32(a, "opacity")?.unwrap_or(1.0),
                spacing: opt_f32(a, "spacing")?.unwrap_or(0.25),
            }),
        },
        Tool {
            name: "cel_export_tlv",
            description: "Export the active project's paint_<n> cels and palette to an OpenToonz .tlv binary level file on disk.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Output .tlv file path" }
            }), &["path"]),
            build: |a| Ok(Command::ExportTlv {
                path: req_str(a, "path")?,
            }),
        },
        Tool {
            name: "cel_import_tlv_file",
            description: "Import an OpenToonz .tlv file from disk into paint_<frame> cels and expose them on the active shot's character column.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Input .tlv file path" },
                "level_name": { "type": "string", "description": "Optional level prefix (default: paint)" },
                "import_palette": { "type": "boolean", "description": "Import TLV palette swatches into the project (default: false)" }
            }), &["path"]),
            build: |a| Ok(Command::ImportTlvFile {
                path: req_str(a, "path")?,
                level_name: opt_str(a, "level_name")?,
                import_palette: opt_bool(a, "import_palette")?,
            }),
        },
        Tool {
            name: "cel_add_layer",
            description: "Add or update a depth-sorted compositing layer (PNG plate or X-sheet cel column) with blend mode and opacity.",
            schema: || obj(json!({
                "name": { "type": "string", "description": "Unique layer name" },
                "plate_path": { "type": "string", "description": "Optional PNG plate file path" },
                "column": { "type": "string", "description": "Optional X-sheet cel column name (default Col_A when plate_path omitted)" },
                "z_depth": { "type": "number", "description": "Depth from camera (higher = farther, e.g. 2000 sky, 500 character)" },
                "opacity": { "type": "number", "description": "Opacity 0.0..1.0 (default 1.0)" },
                "blend": { "type": "string", "description": "Blend mode: normal, multiply, screen, add, overlay" }
            }), &["name"]),
            build: |a| Ok(Command::AddLayer {
                name: req_str(a, "name")?,
                plate_path: opt_str(a, "plate_path")?,
                column: opt_str(a, "column")?,
                z_depth: opt_f32(a, "z_depth")?.unwrap_or(1000.0),
                opacity: opt_f32(a, "opacity")?.unwrap_or(1.0),
                blend: opt_str(a, "blend")?.unwrap_or_else(|| "normal".into()),
            }),
        },
        Tool {
            name: "cel_list_layers",
            description: "List all depth-sorted compositing layers in the active project.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::ListLayers),
        },
        Tool {
            name: "cel_remove_layer",
            description: "Remove a compositing layer by name.",
            schema: || obj(json!({
                "name": { "type": "string", "description": "Layer name to remove" }
            }), &["name"]),
            build: |a| Ok(Command::RemoveLayer {
                name: req_str(a, "name")?,
            }),
        },
        Tool {
            name: "cel_set_camera_keyframe",
            description: "Set or update a keyframed multiplane camera pose on a timeline frame with easing.",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Timeline frame number" },
                "pos_x": { "type": "number", "description": "Camera pan X" },
                "pos_y": { "type": "number", "description": "Camera pan Y" },
                "pos_z": { "type": "number", "description": "Camera dolly Z" },
                "focal_distance": { "type": "number", "description": "Focal plane Z distance (default 1000)" },
                "aperture": { "type": "number", "description": "Bokeh aperture (0 = sharp)" },
                "easing": { "type": "string", "description": "linear, ease_in_out, or cubic" }
            }), &["frame"]),
            build: |a| Ok(Command::SetCameraKeyframe {
                frame: req_u32(a, "frame")?,
                pos_x: opt_f32(a, "pos_x")?.unwrap_or(0.0),
                pos_y: opt_f32(a, "pos_y")?.unwrap_or(0.0),
                pos_z: opt_f32(a, "pos_z")?.unwrap_or(0.0),
                focal_distance: opt_f32(a, "focal_distance")?.unwrap_or(1000.0),
                aperture: opt_f32(a, "aperture")?.unwrap_or(0.0),
                easing: opt_str(a, "easing")?.unwrap_or_else(|| "ease_in_out".into()),
            }),
        },
        Tool {
            name: "cel_list_camera_keyframes",
            description: "List all multiplane camera keyframes sorted by frame.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::ListCameraKeyframes),
        },
        Tool {
            name: "cel_configure_post_fx",
            description: "Configure delivery post-FX: bloom, radial sun shafts, 2.5D rim light, color-grade preset, and film grain.",
            schema: || obj(json!({
                "bloom_strength": { "type": "number", "description": "Bloom glow intensity 0.0..2.0" },
                "bloom_threshold": { "type": "number", "description": "Bright-pass luma threshold 0.0..0.99 (default 0.72)" },
                "bloom_radius": { "type": "integer", "description": "Bloom blur radius in pixels 1..24 (default 8)" },
                "sun_shafts": { "type": "number", "description": "Radial sun-shaft intensity 0.0..1.0" },
                "sun_x": { "type": "number", "description": "Normalized sun X 0.0..1.0 (default 0.78)" },
                "sun_y": { "type": "number", "description": "Normalized sun Y 0.0..1.0 (default 0.18)" },
                "rim_light": { "type": "number", "description": "2.5D normal-map character rim-light strength 0.0..1.0" },
                "grade_preset": { "type": "string", "description": "none, golden_hour, twilight, pastoral, cyberpunk_neon" },
                "grain": { "type": "number", "description": "Film grain strength 0.0..0.25" }
            }), &[]),
            build: |a| Ok(Command::ConfigurePostFx {
                bloom_strength: opt_f32(a, "bloom_strength")?.unwrap_or(0.0),
                bloom_threshold: opt_f32(a, "bloom_threshold")?.unwrap_or(0.72),
                bloom_radius: opt_u32(a, "bloom_radius")?.unwrap_or(8),
                sun_shafts: opt_f32(a, "sun_shafts")?.unwrap_or(0.0),
                sun_x: opt_f32(a, "sun_x")?.unwrap_or(0.78),
                sun_y: opt_f32(a, "sun_y")?.unwrap_or(0.18),
                rim_light: opt_f32(a, "rim_light")?.unwrap_or(0.0),
                grade_preset: opt_str(a, "grade_preset")?.unwrap_or_else(|| "none".into()),
                grain: opt_f32(a, "grain")?.unwrap_or(0.0),
            }),
        },
        Tool {
            name: "cel_transform_cel",
            description: "Translate, scale, and rotate a frame cel (or optional [x,y,w,h] rectangular selection).",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Target frame number" },
                "dx": { "type": "number", "description": "Horizontal translation in pixels" },
                "dy": { "type": "number", "description": "Vertical translation in pixels" },
                "scale": { "type": "number", "description": "Uniform scale factor (default 1.0)" },
                "angle_deg": { "type": "number", "description": "Rotation in degrees (default 0.0)" }
            }), &["frame"]),
            build: |a| Ok(Command::TransformCel {
                frame: req_u32(a, "frame")?,
                region: None,
                dx: opt_f32(a, "dx")?.unwrap_or(0.0),
                dy: opt_f32(a, "dy")?.unwrap_or(0.0),
                scale: opt_f32(a, "scale")?.unwrap_or(1.0),
                angle_deg: opt_f32(a, "angle_deg")?.unwrap_or(0.0),
                column: opt_str(a, "column")?,
            }),
        },
        Tool {
            name: "cel_configure_particles",
            description: "Configure procedural atmospheric particles (none, rain, snow, cherry_blossoms, dust_motes).",
            schema: || obj(json!({
                "kind": { "type": "string", "description": "none, rain, snow, cherry_blossoms, or dust_motes" },
                "density": { "type": "integer", "description": "Particle count 0..400 (default 90)" },
                "wind_x": { "type": "number", "description": "Horizontal wind speed (default 0.18)" },
                "fall_speed": { "type": "number", "description": "Vertical fall speed (default 0.55)" },
                "size": { "type": "number", "description": "Size multiplier 0.25..4.0 (default 1.0)" },
                "opacity": { "type": "number", "description": "Opacity 0.0..1.0 (default 0.75)" }
            }), &["kind"]),
            build: |a| Ok(Command::ConfigureParticles {
                kind: req_str(a, "kind")?,
                density: opt_u32(a, "density")?.unwrap_or(90),
                wind_x: opt_f32(a, "wind_x")?.unwrap_or(0.18),
                fall_speed: opt_f32(a, "fall_speed")?.unwrap_or(0.55),
                size: opt_f32(a, "size")?.unwrap_or(1.0),
                opacity: opt_f32(a, "opacity")?.unwrap_or(0.75),
            }),
        },
        Tool {
            name: "cel_generate_inbetweens",
            description: "Generate intermediate inbetween cels between two keyframes by interpolating motion and scale, then expose them on the X-sheet.",
            schema: || obj(json!({
                "from_frame": { "type": "integer", "description": "Start keyframe number" },
                "to_frame": { "type": "integer", "description": "End keyframe number" },
                "steps": { "type": "integer", "description": "Number of inbetween drawings to generate (1..64)" }
            }), &["from_frame", "to_frame"]),
            build: |a| Ok(Command::GenerateInbetweens {
                from_frame: req_u32(a, "from_frame")?,
                to_frame: req_u32(a, "to_frame")?,
                steps: opt_u32(a, "steps")?.unwrap_or(1),
            }),
        },
        Tool {
            name: "cel_refine_cutout",
            description: "Refine the active plate's character cutout mask with positive (include) or negative (exclude) seed coordinates.",
            schema: || obj(json!({
                "pos_x": { "type": "integer", "description": "Optional positive seed X" },
                "pos_y": { "type": "integer", "description": "Optional positive seed Y" },
                "neg_x": { "type": "integer", "description": "Optional negative seed X" },
                "neg_y": { "type": "integer", "description": "Optional negative seed Y" },
                "tolerance": { "type": "number", "description": "RGB color distance tolerance 5..180 (default 42)" }
            }), &[]),
            build: |a| {
                let positive = match (opt_u32(a, "pos_x")?, opt_u32(a, "pos_y")?) {
                    (Some(x), Some(y)) => vec![(x, y)],
                    _ => Vec::new(),
                };
                let negative = match (opt_u32(a, "neg_x")?, opt_u32(a, "neg_y")?) {
                    (Some(x), Some(y)) => vec![(x, y)],
                    _ => Vec::new(),
                };
                Ok(Command::RefineCutout {
                    positive,
                    negative,
                    tolerance: opt_f32(a, "tolerance")?.unwrap_or(42.0),
                })
            },
        },
        Tool {
            name: "cel_export_sprite_sheet",
            description: "Export transparent character cels for a frame range into a horizontal PNG sprite sheet.",
            schema: || obj(json!({
                "start_frame": { "type": "integer", "description": "First frame (default 1)" },
                "end_frame": { "type": "integer", "description": "Last frame (default 8)" },
                "cell_w": { "type": "integer", "description": "Cell width in pixels (default 256)" },
                "cell_h": { "type": "integer", "description": "Cell height in pixels (default 256)" },
                "path": { "type": "string", "description": "Output PNG path" }
            }), &["path"]),
            build: |a| Ok(Command::ExportSpriteSheet {
                start_frame: opt_u32(a, "start_frame")?.unwrap_or(1),
                end_frame: opt_u32(a, "end_frame")?.unwrap_or(8),
                cell_w: opt_u32(a, "cell_w")?.unwrap_or(256),
                cell_h: opt_u32(a, "cell_h")?.unwrap_or(256),
                path: req_str(a, "path")?,
            }),
        },
        Tool {
            name: "cel_export_palette_gpl",
            description: "Export the active palette to GIMP/Krita/Clip Studio .gpl text format.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Output .gpl file path" }
            }), &["path"]),
            build: |a| Ok(Command::ExportPaletteGpl {
                path: req_str(a, "path")?,
            }),
        },
        Tool {
            name: "cel_import_palette_gpl",
            description: "Import a GIMP/Krita .gpl palette file into the active project.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Input .gpl file path" }
            }), &["path"]),
            build: |a| Ok(Command::ImportPaletteGpl {
                path: req_str(a, "path")?,
            }),
        },
        Tool {
            name: "cel_draw_bezier_ink",
            description: "Draw a tapered cubic Bezier vector ink curve onto a frame cel.",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Target frame number" },
                "x0": { "type": "number", "description": "Start point X" },
                "y0": { "type": "number", "description": "Start point Y" },
                "x1": { "type": "number", "description": "Control point 1 X" },
                "y1": { "type": "number", "description": "Control point 1 Y" },
                "x2": { "type": "number", "description": "Control point 2 X" },
                "y2": { "type": "number", "description": "Control point 2 Y" },
                "x3": { "type": "number", "description": "End point X" },
                "y3": { "type": "number", "description": "End point Y" },
                "ink_style": { "type": "integer", "description": "Ink swatch index (default 1)" },
                "ink_tone": { "type": "integer", "description": "Ink coverage 0..255 (default 255)" },
                "start_radius": { "type": "number", "description": "Start brush radius in px (default 3.0)" },
                "end_radius": { "type": "number", "description": "End brush radius in px (default 0.5)" },
                "hardness": { "type": "number", "description": "Edge hardness 0..1 (default 0.8)" }
            }), &["frame", "x0", "y0", "x1", "y1", "x2", "y2", "x3", "y3"]),
            build: |a| Ok(Command::DrawBezierInk {
                frame: req_u32(a, "frame")?,
                p0: [req_f32(a, "x0")?, req_f32(a, "y0")?],
                p1: [req_f32(a, "x1")?, req_f32(a, "y1")?],
                p2: [req_f32(a, "x2")?, req_f32(a, "y2")?],
                p3: [req_f32(a, "x3")?, req_f32(a, "y3")?],
                ink_style: opt_u32(a, "ink_style")?.unwrap_or(1) as u16,
                ink_tone: opt_u32(a, "ink_tone")?.unwrap_or(255) as u8,
                start_radius: opt_f32(a, "start_radius")?.unwrap_or(3.0),
                end_radius: opt_f32(a, "end_radius")?.unwrap_or(0.5),
                hardness: opt_f32(a, "hardness")?.unwrap_or(0.8),
                column: opt_str(a, "column")?,
            }),
        },
        Tool {
            name: "cel_auto_cel_shadow",
            description: "Generate an anime cel-shadow band inside a painted region along a 2D light offset.",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Target frame number" },
                "source_paint_style": { "type": "integer", "description": "Base paint swatch index (default 3)" },
                "shadow_paint_style": { "type": "integer", "description": "Shadow paint swatch index (default 4)" },
                "offset_x": { "type": "integer", "description": "Horizontal shadow offset in px (default 6)" },
                "offset_y": { "type": "integer", "description": "Vertical shadow offset in px (default 6)" }
            }), &["frame"]),
            build: |a| Ok(Command::AutoCelShadow {
                frame: req_u32(a, "frame")?,
                source_paint_style: opt_u32(a, "source_paint_style")?.unwrap_or(3) as u16,
                shadow_paint_style: opt_u32(a, "shadow_paint_style")?.unwrap_or(4) as u16,
                offset_x: opt_f32(a, "offset_x")?.unwrap_or(6.0) as i32,
                offset_y: opt_f32(a, "offset_y")?.unwrap_or(6.0) as i32,
                column: opt_str(a, "column")?,
            }),
        },
        Tool {
            name: "cel_export_storyboard",
            description: "Export a multi-panel storyboard contact sheet PNG sampling frames across a grid.",
            schema: || obj(json!({
                "start_frame": { "type": "integer", "description": "First frame (default 1)" },
                "end_frame": { "type": "integer", "description": "Last frame (default 24)" },
                "step": { "type": "integer", "description": "Frame sampling step (default 4)" },
                "cols": { "type": "integer", "description": "Grid columns (default 3)" },
                "thumb_w": { "type": "integer", "description": "Panel width (default 320)" },
                "thumb_h": { "type": "integer", "description": "Panel height (default 180)" },
                "path": { "type": "string", "description": "Output PNG path" }
            }), &["path"]),
            build: |a| Ok(Command::ExportStoryboard {
                start_frame: opt_u32(a, "start_frame")?.unwrap_or(1),
                end_frame: opt_u32(a, "end_frame")?.unwrap_or(24),
                step: opt_u32(a, "step")?.unwrap_or(4),
                cols: opt_u32(a, "cols")?.unwrap_or(3),
                thumb_w: opt_u32(a, "thumb_w")?.unwrap_or(320),
                thumb_h: opt_u32(a, "thumb_h")?.unwrap_or(180),
                path: req_str(a, "path")?,
            }),
        },
        Tool {
            name: "cel_onion_skin_preview",
            description: "Build a tinted character-cel onion-skin RLE preview (red past frames, cyan future frames).",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Active frame number" },
                "backward": { "type": "integer", "description": "Past frames to ghost (default 2)" },
                "forward": { "type": "integer", "description": "Future frames to ghost (default 1)" },
                "width": { "type": "integer", "description": "Preview width (default 640)" },
                "height": { "type": "integer", "description": "Preview height (default 360)" }
            }), &["frame"]),
            build: |a| Ok(Command::OnionSkinPreview {
                frame: req_u32(a, "frame")?,
                backward: opt_u32(a, "backward")?.unwrap_or(2),
                forward: opt_u32(a, "forward")?.unwrap_or(1),
                width: opt_u32(a, "width")?.unwrap_or(640),
                height: opt_u32(a, "height")?.unwrap_or(360),
            }),
        },
        Tool {
            name: "cel_render_all_shots",
            description: "Batch-render every shot in the active project into per-shot subdirectories.",
            schema: || obj(json!({
                "width": { "type": "integer", "description": "Frame width (default 640)" },
                "height": { "type": "integer", "description": "Frame height (default 360)" },
                "output_dir": { "type": "string", "description": "Root output directory" }
            }), &["output_dir"]),
            build: |a| Ok(Command::RenderAllShots {
                width: opt_u32(a, "width")?.unwrap_or(640),
                height: opt_u32(a, "height")?.unwrap_or(360),
                output_dir: req_str(a, "output_dir")?,
            }),
        },
        Tool {
            name: "cel_erase_stroke",
            description: "Clear ink and paint along a disc stroke on a frame cel. Radius 0 is one pixel.",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Target frame number" },
                "x0": { "type": "integer", "description": "Start X" },
                "y0": { "type": "integer", "description": "Start Y" },
                "x1": { "type": "integer", "description": "End X" },
                "y1": { "type": "integer", "description": "End Y" },
                "radius": { "type": "integer", "description": "Disc radius in pixels. 0 is one pixel (default 0)." }
            }), &["frame", "x0", "y0", "x1", "y1"]),
            build: |a| Ok(Command::EraseStroke {
                frame: req_u32(a, "frame")?,
                x0: req_i32(a, "x0")?,
                y0: req_i32(a, "y0")?,
                x1: req_i32(a, "x1")?,
                y1: req_i32(a, "y1")?,
                radius: opt_u32(a, "radius")?.unwrap_or(0),
                column: opt_str(a, "column")?,
            }),
        },
        Tool {
            name: "cel_sample_cel",
            description: "Read ink style, paint style, and ink tone at one pixel of a frame cel.",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Target frame number" },
                "x": { "type": "integer", "description": "Pixel X" },
                "y": { "type": "integer", "description": "Pixel Y" }
            }), &["frame", "x", "y"]),
            build: |a| Ok(Command::SampleCel {
                frame: req_u32(a, "frame")?,
                x: req_u32(a, "x")?,
                y: req_u32(a, "y")?,
                column: opt_str(a, "column")?,
            }),
        },
        Tool {
            name: "cel_new_drawing",
            description: "Append an empty drawing and expose it on Col_A at the given timeline frame.",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Timeline frame that shows the new drawing (default 1)" }
            }), &[]),
            build: |a| Ok(Command::NewDrawing {
                frame: opt_u32(a, "frame")?.unwrap_or(1),
            }),
        },
        Tool {
            name: "cel_import_scan",
            description: "Binarize a scan image into the cel exposed on Col_A at this frame. Peg holes are not detected.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Image path" },
                "frame": { "type": "integer", "description": "Timeline frame (default 1)" }
            }), &["path"]),
            build: |a| Ok(Command::ImportScan {
                path: req_str(a, "path")?,
                frame: opt_u32(a, "frame")?.unwrap_or(1),
            }),
        },
        Tool {
            name: "cel_project_json",
            description: "Return the active project as JSON (used for undo snapshots).",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::ProjectJson),
        },
        Tool {
            name: "cel_export_exr",
            description: "Write one rendered frame as OpenEXR 16-bit float.",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Frame number (default 1)" },
                "total_frames": { "type": "integer", "description": "Sequence length for the animation phase (default 24)" },
                "width": { "type": "integer", "description": "Frame width (default 640)" },
                "height": { "type": "integer", "description": "Frame height (default 360)" },
                "path": { "type": "string", "description": "Output .exr path" }
            }), &["path"]),
            build: |a| Ok(Command::ExportExr {
                frame: opt_u32(a, "frame")?.unwrap_or(1),
                total_frames: opt_u32(a, "total_frames")?.unwrap_or(24),
                width: opt_u32(a, "width")?.unwrap_or(640),
                height: opt_u32(a, "height")?.unwrap_or(360),
                path: req_str(a, "path")?,
            }),
        },
        Tool {
            name: "cel_export_prores",
            description: "Stream the rendered sequence to FFmpeg as ProRes 4444 (yuva444p10le stdin pipe).",
            schema: || obj(json!({
                "width": { "type": "integer", "description": "Frame width (default 640)" },
                "height": { "type": "integer", "description": "Frame height (default 360)" },
                "frame_count": { "type": "integer", "description": "Frames to stream (default 48)" },
                "fps": { "type": "number", "description": "Frame rate (default 24)" },
                "output_path": { "type": "string", "description": "Output .mov path" }
            }), &["output_path"]),
            build: |a| Ok(Command::ExportProRes {
                width: opt_u32(a, "width")?.unwrap_or(640),
                height: opt_u32(a, "height")?.unwrap_or(360),
                frame_count: opt_u32(a, "frame_count")?.unwrap_or(48),
                fps: opt_f32(a, "fps")?.unwrap_or(24.0),
                output_path: req_str(a, "output_path")?,
            }),
        },
        Tool {
            name: "cel_write_demo_wav",
            description: "Write a synthetic speech-like 16 kHz WAV for demo/test use.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Output .wav path" },
                "seconds": { "type": "number", "description": "Duration in seconds (default 2.0)" }
            }), &["path"]),
            build: |a| Ok(Command::WriteDemoWav {
                path: req_str(a, "path")?,
                seconds: opt_f32(a, "seconds")?.unwrap_or(2.0),
            }),
        },
        Tool {
            name: "cel_audio_waveform",
            description: "Decode a WAV and return timeline waveform peaks.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Input .wav path" },
                "buckets": { "type": "integer", "description": "Number of peak buckets (default 128)" }
            }), &["path"]),
            build: |a| Ok(Command::AudioWaveform {
                path: req_str(a, "path")?,
                buckets: opt_u32(a, "buckets")?.unwrap_or(128) as usize,
            }),
        },
        Tool {
            name: "cel_audio_lipsync_wav",
            description: "Decode a WAV, run LPC lip-sync, and write A/I/U/E/O exposures into an X-sheet column.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Input .wav path" },
                "fps": { "type": "number", "description": "Project frame rate (default 24)" },
                "column": { "type": "string", "description": "X-sheet column name (default Dialogue)" }
            }), &["path"]),
            build: |a| Ok(Command::AudioLipSyncWav {
                path: req_str(a, "path")?,
                fps: opt_f32(a, "fps")?.unwrap_or(24.0),
                column: opt_str(a, "column")?.unwrap_or_else(|| "Dialogue".into()),
            }),
        },
        Tool {
            name: "cel_play_audio",
            description: "Play a WAV through the default output device via CPAL.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Input .wav path" }
            }), &["path"]),
            build: |a| Ok(Command::PlayAudio {
                path: req_str(a, "path")?,
            }),
        },
        Tool {
            name: "cel_seek_audio",
            description: "Play a WAV from a timeline frame. scrub=true plays a short faded window.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "Input .wav path" },
                "frame": { "type": "integer", "description": "1-based timeline frame (default 1)" },
                "fps": { "type": "number", "description": "Project frame rate (default 24)" },
                "scrub": { "type": "boolean", "description": "Play a short window instead of the rest of the file" }
            }), &["path"]),
            build: |a| Ok(Command::SeekAudio {
                path: req_str(a, "path")?,
                frame: opt_u32(a, "frame")?.unwrap_or(1),
                fps: opt_f32(a, "fps")?.unwrap_or(24.0),
                scrub: a.get("scrub").and_then(|v| v.as_bool()).unwrap_or(false),
            }),
        },
        Tool {
            name: "cel_add_shot",
            description: "Append a shot. The active shot stays put.",
            schema: || obj(json!({
                "name": { "type": "string", "description": "Shot name. Empty picks the next Shot NN." },
                "start_frame": { "type": "integer", "description": "First frame (default 1)" },
                "end_frame": { "type": "integer", "description": "Last frame (default 24)" }
            }), &[]),
            build: |a| Ok(Command::AddShot {
                name: a.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                start_frame: opt_u32(a, "start_frame")?.unwrap_or(1),
                end_frame: opt_u32(a, "end_frame")?.unwrap_or(24),
            }),
        },
        Tool {
            name: "cel_rename_shot",
            description: "Rename a shot by index.",
            schema: || obj(json!({
                "index": { "type": "integer", "description": "Shot index" },
                "name": { "type": "string", "description": "New name" }
            }), &["index", "name"]),
            build: |a| Ok(Command::RenameShot {
                index: req_u32(a, "index")?,
                name: req_str(a, "name")?,
            }),
        },
        Tool {
            name: "cel_select_shot",
            description: "Select the shot whose character column the stage and delivery use.",
            schema: || obj(json!({
                "index": { "type": "integer", "description": "Shot index" }
            }), &["index"]),
            build: |a| Ok(Command::SelectShot {
                index: req_u32(a, "index")?,
            }),
        },
        Tool {
            name: "cel_list_shots",
            description: "List shots and the active index.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::ListShots),
        },
        Tool {
            name: "cel_stop_audio",
            description: "Stop CPAL playback.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::StopAudio),
        },
        Tool {
            name: "cel_cas_index",
            description: "BLAKE3 content-address every project canvas and report duplicate groups.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::CasIndex),
        },
        Tool {
            name: "cel_paint_fill",
            description: "Flood-fill the paint channel of paint_<frame> at project resolution. Ink cores stop the fill.",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Timeline frame to fill" },
                "x": { "type": "integer", "description": "Seed X in project pixels" },
                "y": { "type": "integer", "description": "Seed Y in project pixels" },
                "paint_style": { "type": "integer", "description": "Palette paint index (default 2)" },
                "use_autogap": { "type": "boolean", "description": "Bridge gaps in the linework first so the fill cannot escape (default false)" }
            }), &["frame", "x", "y"]),
            build: |a| Ok(Command::PaintFill {
                frame: req_u32(a, "frame")?,
                x: req_u32(a, "x")?,
                y: req_u32(a, "y")?,
                paint_style: req_u32(a, "paint_style").unwrap_or(2) as u16,
                use_autogap: a.get("use_autogap").and_then(|v| v.as_bool()).unwrap_or(false),
                column: opt_str(a, "column")?,
            }),
        },
        Tool {
            name: "cel_project_info",
            description: "Summarise the active project without its pixels: name, size, fps, timeline length, columns, camera, post-FX, particles, layer count and whether it is blank.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::ProjectInfo),
        },
        Tool {
            name: "cel_import_plate",
            description: "Import a PNG as the shot background plate. Resampled so the long edge is at most 640.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "PNG path" }
            }), &["path"]),
            build: |a| Ok(Command::ImportPlate {
                path: req_str(a, "path")?,
            }),
        },
        Tool {
            name: "cel_cutout_character",
            description: "Mask the figure in a still and store the still as the plate. runner=foreground is the local corner-color mask. runner=isnet runs SkyTNT ISNet. runner=toonout runs ToonOut (BiRefNet) through ONNX Runtime, DirectML when the session loads.",
            schema: || obj(json!({
                "path": { "type": "string", "description": "PNG (or other image) path" },
                "runner": { "type": "string", "description": "foreground (default), isnet, or toonout" }
            }), &["path"]),
            build: |a| Ok(Command::CutoutCharacter {
                path: req_str(a, "path")?,
                runner: opt_str(a, "runner")?.unwrap_or_else(|| "foreground".into()),
            }),
        },
        Tool {
            name: "cel_trace_contour",
            description: "Write the figure outline onto the character cel as 1-pixel ink.",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Timeline frame (default 1)" }
            }), &[]),
            build: |a| Ok(Command::TraceContour {
                frame: opt_u32(a, "frame")?.unwrap_or(1),
            }),
        },
        Tool {
            name: "cel_stage_preview",
            description: "Downsample the X-sheet character cel and the background plate for the workstation stage.",
            schema: || obj(json!({
                "frame": { "type": "integer", "description": "Timeline frame (default 1)" },
                "width": { "type": "integer", "description": "Preview width (default 560)" },
                "height": { "type": "integer", "description": "Preview height (default 315)" }
            }), &[]),
            build: |a| Ok(Command::StagePreview {
                frame: opt_u32(a, "frame")?.unwrap_or(1),
                width: opt_u32(a, "width")?.unwrap_or(560),
                height: opt_u32(a, "height")?.unwrap_or(315),
            }),
        },
        Tool {
            name: "celcraft_skill_read",
            description: "Read a bundled CelCraft domain skill (SKILL.md) by name.",
            schema: || obj(json!({
                "name": { "type": "string", "description": "Bundled skill name (celcraft-workflow, celcraft-ink-paint, or celcraft-lipsync)" }
            }), &["name"]),
            build: |a| Ok(Command::SkillRead {
                name: req_str(a, "name")?,
            }),
        },
        Tool {
            name: "cel_level_new",
            description: "Create a new animation level in the scene cast (Project::levels).",
            schema: || obj(json!({
                "name": { "type": "string", "description": "Display name for the level" },
                "kind": { "type": "string", "description": "toonz_raster (default), full_color, sound, vector, or mesh" },
                "width": { "type": "integer", "description": "Optional pixel width (defaults to project width)" },
                "height": { "type": "integer", "description": "Optional pixel height (defaults to project height)" }
            }), &["name"]),
            build: |a| Ok(Command::LevelNew {
                name: req_str(a, "name")?,
                kind: opt_str(a, "kind")?.unwrap_or_else(|| "toonz_raster".into()),
                width: opt_u32(a, "width")?,
                height: opt_u32(a, "height")?,
            }),
        },
        Tool {
            name: "cel_level_list",
            description: "List all animation levels in the active project's scene cast.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::LevelList),
        },
        Tool {
            name: "cel_level_rename",
            description: "Rename a level in the scene cast by id or current name.",
            schema: || obj(json!({
                "id": { "type": "string", "description": "Level id or current name" },
                "new_name": { "type": "string", "description": "New display name" }
            }), &["id", "new_name"]),
            build: |a| Ok(Command::LevelRename {
                id: req_str(a, "id")?,
                new_name: req_str(a, "new_name")?,
            }),
        },
        Tool {
            name: "cel_level_delete",
            description: "Delete a level from the scene cast by id or name.",
            schema: || obj(json!({
                "id": { "type": "string", "description": "Level id or name" }
            }), &["id"]),
            build: |a| Ok(Command::LevelDelete {
                id: req_str(a, "id")?,
            }),
        },
        Tool {
            name: "cel_level_duplicate",
            description: "Duplicate an existing level and all of its drawings under a new name.",
            schema: || obj(json!({
                "id": { "type": "string", "description": "Source level id or name" },
                "new_name": { "type": "string", "description": "Name for the duplicated level" }
            }), &["id", "new_name"]),
            build: |a| Ok(Command::LevelDuplicate {
                id: req_str(a, "id")?,
                new_name: req_str(a, "new_name")?,
            }),
        },
        Tool {
            name: "cel_drawing_new",
            description: "Create an empty drawing at frame (e.g. '1' or '12a', or empty for next number) inside a level.",
            schema: || obj(json!({
                "level": { "type": "string", "description": "Level id or name" },
                "frame": { "type": "string", "description": "Frame id (e.g. '1', '12a'); omit or empty to append next number" }
            }), &["level"]),
            build: |a| Ok(Command::DrawingNew {
                level: req_str(a, "level")?,
                frame: opt_str(a, "frame")?.unwrap_or_default(),
            }),
        },
        Tool {
            name: "cel_column_add",
            description: "Append a new X-sheet column bound to a level id.",
            schema: || obj(json!({
                "name": { "type": "string", "description": "Column display name" },
                "level_id": { "type": "string", "description": "Level id in the scene cast" },
                "kind": { "type": "string", "description": "Optional column kind: level (default), sound, palette, or mesh" }
            }), &["name", "level_id"]),
            build: |a| Ok(Command::ColumnAdd {
                name: req_str(a, "name")?,
                level_id: req_str(a, "level_id")?,
                kind: opt_str(a, "kind")?,
            }),
        },
        Tool {
            name: "cel_column_remove",
            description: "Remove an X-sheet column by name while keeping its level in the scene cast.",
            schema: || obj(json!({
                "name": { "type": "string", "description": "Column name to remove" }
            }), &["name"]),
            build: |a| Ok(Command::ColumnRemove {
                name: req_str(a, "name")?,
            }),
        },
        Tool {
            name: "cel_column_move",
            description: "Reorder an X-sheet column from index `from` to index `to`.",
            schema: || obj(json!({
                "from": { "type": "integer", "description": "Zero-based source column index" },
                "to": { "type": "integer", "description": "Zero-based destination column index" }
            }), &["from", "to"]),
            build: |a| Ok(Command::ColumnMove {
                from: req_u32(a, "from")? as usize,
                to: req_u32(a, "to")? as usize,
            }),
        },
        Tool {
            name: "cel_column_set",
            description: "Update visibility, lock state, or opacity (0.0..1.0) on an X-sheet column.",
            schema: || obj(json!({
                "name": { "type": "string", "description": "Column name" },
                "visible": { "type": "boolean", "description": "Show or hide column in compositing" },
                "locked": { "type": "boolean", "description": "Lock or unlock column against edits" },
                "opacity": { "type": "number", "description": "Column opacity 0.0..1.0" }
            }), &["name"]),
            build: |a| Ok(Command::ColumnSet {
                name: req_str(a, "name")?,
                visible: a.get("visible").and_then(|v| v.as_bool()),
                locked: a.get("locked").and_then(|v| v.as_bool()),
                opacity: opt_f32(a, "opacity")?,
            }),
        },
        Tool {
            name: "cel_expose_level",
            description: "Expose all drawings of a level onto an X-sheet column starting at start_frame on ones/twos/threes (step).",
            schema: || obj(json!({
                "level": { "type": "string", "description": "Level id or name" },
                "column": { "type": "string", "description": "Target X-sheet column name" },
                "start_frame": { "type": "integer", "description": "First timeline frame (default 1)" },
                "step": { "type": "integer", "description": "Exposure step: 1 = ones, 2 = twos, 3 = threes (default 1)" }
            }), &["level", "column"]),
            build: |a| Ok(Command::ExposeLevel {
                level: req_str(a, "level")?,
                column: req_str(a, "column")?,
                start_frame: opt_u32(a, "start_frame")?.unwrap_or(1),
                step: opt_u32(a, "step")?.unwrap_or(1),
            }),
        },
    ]
}

/// Revisions this server can answer in. On `initialize` the client's requested version is
/// echoed when listed, else [`PROTOCOL_VERSION`] (MCP version negotiation, as in devcraft).
/// Claude Code rejected a fixed 2026-07-28 reply ("protocol version is not supported"), BUG-098.
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &[
    PROTOCOL_VERSION,
    "2025-11-25",
    "2025-06-18",
    "2025-03-26",
    "2024-11-05",
];

fn negotiate_protocol(params: Option<&serde_json::Value>) -> &'static str {
    let asked = params
        .and_then(|p| p.get("protocolVersion"))
        .and_then(serde_json::Value::as_str);
    SUPPORTED_PROTOCOL_VERSIONS
        .iter()
        .copied()
        .find(|v| Some(*v) == asked)
        .unwrap_or(PROTOCOL_VERSION)
}

/// Run the stdio JSON-RPC loop.
pub fn run_stdio(rt: &Runtime) -> Result<(), Box<dyn std::error::Error>> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();

    let mut line = String::new();
    while reader.read_line(&mut line)? > 0 {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            line.clear();
            continue;
        }

        let msg: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err_resp = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("parse error: {e}") }
                });
                writeln!(writer, "{}", err_resp)?;
                writer.flush()?;
                line.clear();
                continue;
            }
        };

        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");

        // Notifications (no id) require no response
        if id.is_none() {
            line.clear();
            continue;
        }
        let req_id = id.unwrap_or(Value::Null);

        let response = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "protocolVersion": negotiate_protocol(msg.get("params")),
                    "capabilities": {
                        "tools": { "listChanged": false },
                        "resources": { "listChanged": false }
                    },
                    "serverInfo": {
                        "name": "cel-mcp",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            }),
            "resources/list" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "resources": cel_core::skills::mcp_resources()
                }
            }),
            "resources/read" => {
                let uri = msg
                    .get("params")
                    .and_then(|p| p.get("uri"))
                    .and_then(|u| u.as_str())
                    .unwrap_or("");
                if let Some(s) = cel_core::skills::skill_by_uri(uri) {
                    json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {
                            "contents": [{
                                "uri": s.uri,
                                "mimeType": "text/markdown",
                                "text": s.content
                            }]
                        }
                    })
                } else {
                    json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "error": { "code": -32002, "message": format!("Resource not found: {uri}") }
                    })
                }
            }
            "tools/list" => {
                let tool_list: Vec<Value> = tools()
                    .iter()
                    .map(|t| {
                        json!({
                            "name": t.name,
                            "description": t.description,
                            "inputSchema": (t.schema)()
                        })
                    })
                    .collect();
                json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "result": { "tools": tool_list }
                })
            }
            "tools/call" => {
                let params = msg.get("params").cloned().unwrap_or(Value::Null);
                let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
                let empty_map = Map::new();
                let arguments = params
                    .get("arguments")
                    .and_then(|a| a.as_object())
                    .unwrap_or(&empty_map);

                if let Some(tool) = tools().iter().find(|t| t.name == tool_name) {
                    match (tool.build)(arguments) {
                        Ok(cmd) => {
                            let result_val = rt.block_on(dispatch(cmd));
                            json!({
                                "jsonrpc": "2.0",
                                "id": req_id,
                                "result": {
                                    "content": [{
                                        "type": "text",
                                        "text": serde_json::to_string_pretty(&result_val).unwrap_or_default()
                                    }]
                                }
                            })
                        }
                        Err(build_err) => json!({
                            "jsonrpc": "2.0",
                            "id": req_id,
                            "result": {
                                "isError": true,
                                "content": [{
                                    "type": "text",
                                    "text": format!("invalid arguments for {tool_name}: {build_err}")
                                }]
                            }
                        }),
                    }
                } else {
                    json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "error": { "code": -32601, "message": format!("unknown tool: {tool_name}") }
                    })
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "error": { "code": -32601, "message": format!("unsupported method: {method}") }
            }),
        };

        writeln!(writer, "{}", response)?;
        writer.flush()?;
        line.clear();
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_exposes_celcraft_skill_read_and_resources() {
        assert!(tools().iter().any(|t| t.name == "celcraft_skill_read"));
        let resources = cel_core::skills::mcp_resources();
        assert_eq!(resources.len(), 3);
        for res in &resources {
            let uri = res.get("uri").and_then(|v| v.as_str()).unwrap_or("");
            assert!(cel_core::skills::skill_by_uri(uri).is_some());
        }
    }

    /// The tool count is quoted in several documents and drifted three times
    /// (42, 52, 73 while the server had more). Each document must match the server.
    #[test]
    fn documented_tool_counts_match_the_server() {
        let count = tools().len();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let needle = format!("{count} tools");
        for doc in [
            "README.md",
            "HELP.md",
            "docs/README.md",
            "docs/ARCHITECTURE.md",
            "docs/PRD.md",
            "mcpb/manifest.json",
        ] {
            let text = std::fs::read_to_string(root.join(doc)).unwrap_or_default();
            assert!(
                text.contains(&needle),
                "{doc} does not say \"{needle}\"; update it or the tool list"
            );
        }
    }
}

#[cfg(test)]
mod bug098_negotiate_tests {
    use super::*;

    #[test]
    fn initialize_echoes_a_supported_client_version() {
        let p = |v: &str| serde_json::json!({ "protocolVersion": v });
        assert_eq!(negotiate_protocol(Some(&p("2024-11-05"))), "2024-11-05");
        assert_eq!(negotiate_protocol(Some(&p("2025-06-18"))), "2025-06-18");
        assert_eq!(negotiate_protocol(Some(&p("1999-01-01"))), PROTOCOL_VERSION);
        assert_eq!(negotiate_protocol(None), PROTOCOL_VERSION);
    }
}
