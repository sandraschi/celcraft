//! Layered image and cel asset ingestion (PSD / TVPaint / Multi-slice).
//!
//! Converts multi-layer RGBA bitmaps into indexed dual-channel `PackedPixel`
//! canvases and establishes columns in the X-sheet matrix.
#![forbid(unsafe_code)]

use crate::project::Project;
use cel_tlv::{ColorRgba, PackedPixel, TlvCanvas};
use serde::{Deserialize, Serialize};

/// An RGBA slice representing a layer extracted from a layered format (PSD, TVPaint, PNG stack).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LayerSlice {
    pub layer_name: String,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<[u8; 4]>,
}

/// Ingests a set of layered slices into an existing or new project.
/// Returns the list of imported canvas keys.
pub fn import_layered_slices(
    slices: &[LayerSlice],
    project: &mut Project,
) -> Result<Vec<String>, String> {
    if slices.is_empty() {
        return Err("no layer slices provided for ingestion".to_string());
    }

    let mut imported_keys = Vec::new();

    for (layer_idx, slice) in slices.iter().enumerate() {
        let expected = (slice.width as usize).saturating_mul(slice.height as usize);
        if slice.rgba.len() != expected {
            return Err(format!(
                "layer '{}' buffer length {} does not match dimensions {}x{}",
                slice.layer_name,
                slice.rgba.len(),
                slice.width,
                slice.height
            ));
        }

        let mut canvas = TlvCanvas::new(slice.width, slice.height);

        for y in 0..slice.height {
            for x in 0..slice.width {
                let idx = (y as usize) * (slice.width as usize) + (x as usize);
                let [r, g, b, a] = slice.rgba[idx];

                if a == 0 {
                    continue;
                }

                // Ink contour heuristic: dark pixels (intensity < 60)
                let brightness = (r as u32 + g as u32 + b as u32) / 3;
                let pixel = if brightness < 60 {
                    // Dark line: set ink_style = 1, tone = a
                    PackedPixel::new(1, 0, a)
                } else {
                    // Color fill: map or insert swatch into palette
                    let swatch_idx = 2 + (layer_idx as u16 % 100);
                    let color = ColorRgba::new(
                        r as f32 / 255.0,
                        g as f32 / 255.0,
                        b as f32 / 255.0,
                        a as f32 / 255.0,
                    );
                    let _ = project.palette.set_swatch(
                        swatch_idx,
                        format!("{}_Swatch", slice.layer_name),
                        color,
                        None,
                    );
                    PackedPixel::new(0, swatch_idx, 0)
                };

                let _ = canvas.set_pixel(x, y, pixel);
            }
        }

        let canvas_key = format!("{}_frame1", slice.layer_name);
        project.canvases.insert(canvas_key.clone(), canvas);
        let col_idx = project
            .xsheet
            .ensure_column(&slice.layer_name, &format!("level_{}", layer_idx + 1));
        project.xsheet.set_cell_at(1, col_idx, 1, false);

        imported_keys.push(canvas_key);
    }

    Ok(imported_keys)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn test_layered_slices_ingest() {
        let mut proj = Project::new("Layer Test", 32, 32, 24.0);

        // Slice 1: Ink outline
        let mut ink_rgba = vec![[0, 0, 0, 0]; 32 * 32];
        for x in 10..20 {
            ink_rgba[15 * 32 + x] = [10, 10, 10, 255]; // Dark line
        }

        // Slice 2: Paint fill
        let mut paint_rgba = vec![[0, 0, 0, 0]; 32 * 32];
        for x in 10..20 {
            paint_rgba[16 * 32 + x] = [200, 50, 50, 255]; // Red paint
        }

        let slices = vec![
            LayerSlice {
                layer_name: "Ink_Layer".to_string(),
                width: 32,
                height: 32,
                rgba: ink_rgba,
            },
            LayerSlice {
                layer_name: "Color_Layer".to_string(),
                width: 32,
                height: 32,
                rgba: paint_rgba,
            },
        ];

        let keys = import_layered_slices(&slices, &mut proj).unwrap();
        assert_eq!(keys.len(), 2);
        assert!(proj.canvases.contains_key("Ink_Layer_frame1"));
        assert!(proj.canvases.contains_key("Color_Layer_frame1"));

        let ink_canvas = proj.canvases.get("Ink_Layer_frame1").unwrap();
        let pixel_ink = ink_canvas.get_pixel(15, 15).unwrap();
        assert_eq!(pixel_ink.ink_style(), 1);
        assert_eq!(pixel_ink.ink_tone(), 255);

        let color_canvas = proj.canvases.get("Color_Layer_frame1").unwrap();
        let pixel_color = color_canvas.get_pixel(15, 16).unwrap();
        assert!(pixel_color.paint_style() >= 2);
    }
}
