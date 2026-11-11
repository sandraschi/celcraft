//! Universal Command Bus for headless CLI, MCP, and egui in-process UI.
#![forbid(unsafe_code)]

use crate::project::{Project, ProjectPreset};
use cel_tlv::{ColorRgba, PackedPixel};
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
}

/// Global active project store for in-process and CLI dispatching.
static ACTIVE_PROJECT: RwLock<Option<Project>> = RwLock::new(None);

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

/// Execute a command through the universal dispatch bus.
///
/// Guaranteed to never panic: errors are captured and encoded in standard JSON.
pub async fn dispatch(cmd: Command) -> Value {
    match cmd {
        Command::Status => json!({
            "status": "ok",
            "app": "celcraft",
            "version": "0.1.0",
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
    }

    #[tokio::test]
    async fn test_dispatch_palette_and_xsheet() {
        let set_res = dispatch(Command::PaletteSetSwatch {
            index: 10,
            name: "Highlight_Gold".into(),
            r: 1.0,
            g: 0.84,
            b: 0.0,
            a: 1.0,
            tag: Some("fx".into()),
        })
        .await;
        assert_eq!(set_res["status"], "ok");

        let list_res = dispatch(Command::PaletteList).await;
        assert_eq!(list_res["status"], "ok");

        let cell_res = dispatch(Command::XSheetSetCell {
            column: "Col_A".into(),
            frame: 5,
            level_frame: 2,
            is_hold: false,
        })
        .await;
        assert_eq!(cell_res["status"], "ok");
    }
}
