//! Universal Command Bus for headless CLI, MCP, and egui in-process UI.
#![forbid(unsafe_code)]

use crate::project::{Project, ProjectPreset};
use cel_dsp::{binarize_sauvola, PegRegistration, SauvolaParams};
use cel_tlv::autogap::{generate_autogap_barriers, AutogapConfig};
use cel_tlv::barrier::BarrierMask;
use cel_tlv::fill::flood_fill;
use cel_tlv::vector_tape::VectorTapeSegment;
use cel_tlv::{ColorRgba, PackedPixel, TlvCanvas};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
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
    /// Query dual-channel 32-bit canvas buffer information.
    CanvasInfo { width: u32, height: u32 },
    /// Load a deterministic demo scene preset ("ghibli", "cyberpunk", "retro80s").
    DemoScene { preset: String },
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
        *lock = Some(Project::seed(ProjectPreset::GhibliPastoral));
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
        // Draw test shape: box with a 4px gap
        canvas.draw_line(10, 10, 30, 10, 1, 255);
        canvas.draw_line(35, 10, 60, 10, 1, 255); // 5px gap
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
///
/// Guaranteed to never panic: errors are captured and encoded in standard JSON.
pub async fn dispatch(cmd: Command) -> Value {
    match cmd {
        Command::Status => json!({
            "status": "ok",
            "app": "celcraft",
            "version": "0.2.0",
            "tier": "Tier 2: Real Geometry, Directional Autogap & DSP Binarization",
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
                _ => ProjectPreset::GhibliPastoral,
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
            // Deterministic scan test fixture (100x100 grayscale gradient with simulated pencil strokes)
            let total = width.saturating_mul(height);
            let mut scan = vec![220u8; total];
            for i in 0..height {
                let row = i.saturating_mul(width);
                if let Some(p) = scan.get_mut(row.saturating_add(width / 2)) {
                    *p = 40; // Simulated dark center line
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_dispatch_status() {
        let res = dispatch(Command::Status).await;
        assert_eq!(res["status"], "ok");
        assert_eq!(res["app"], "celcraft");
        assert_eq!(res["version"], "0.2.0");
    }

    #[tokio::test]
    async fn test_dispatch_tier2_autogap_and_fill() {
        let autogap_res = dispatch(Command::AutogapBridge {
            max_gap_distance: Some(15.0),
            cone_angle_deg: Some(60.0),
        })
        .await;
        assert_eq!(autogap_res["status"], "ok");

        let fill_res = dispatch(Command::FloodFill {
            seed_x: 20,
            seed_y: 20,
            paint_style: 2,
            use_autogap: true,
        })
        .await;
        assert_eq!(fill_res["status"], "ok");
        assert!(fill_res["pixels_filled"].as_u64().unwrap_or(0) > 0);
    }

    #[tokio::test]
    async fn test_dispatch_tier2_peg_and_binarize() {
        let peg_res = dispatch(Command::PegAlign {
            center_x: 10.0,
            center_y: 15.0,
            angle_deg: 1.5,
        })
        .await;
        assert_eq!(peg_res["status"], "ok");

        let bin_res = dispatch(Command::BinarizeScan {
            width: 50,
            height: 50,
            window_radius: Some(5),
            k: Some(0.3),
        })
        .await;
        assert_eq!(bin_res["status"], "ok");
        assert!(bin_res["ink_pixels"].as_u64().unwrap_or(0) > 0);
    }
}
