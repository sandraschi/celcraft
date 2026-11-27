//! Tier 15 studio tools: keyframe inbetweening, sprite-sheet export, and GIMP/Krita `.gpl` palette interop.
#![forbid(unsafe_code)]

use crate::animation;
use crate::palette::Palette;
use crate::project::Project;
use crate::scene;
use cel_tlv::{ColorRgba, PackedPixel, TlvCanvas};

/// Bounding box and centroid of non-empty pixels in a `TlvCanvas`.
fn canvas_bounds(canvas: &TlvCanvas) -> Option<(f32, f32, f32, f32)> {
    let mut min_x = u32::MAX;
    let mut min_y = u32::MAX;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut count = 0u64;
    let mut sum_x = 0.0f64;
    let mut sum_y = 0.0f64;
    for y in 0..canvas.height() {
        for x in 0..canvas.width() {
            if let Ok(px) = canvas.get_pixel(x, y) {
                if px != PackedPixel::EMPTY {
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                    sum_x += x as f64;
                    sum_y += y as f64;
                    count += 1;
                }
            }
        }
    }
    if count == 0 {
        return None;
    }
    let cx = (sum_x / count as f64) as f32;
    let cy = (sum_y / count as f64) as f32;
    let bw = (max_x.saturating_sub(min_x) + 1) as f32;
    let bh = (max_y.saturating_sub(min_y) + 1) as f32;
    Some((cx, cy, bw, bh))
}

/// Generate `steps` intermediate inbetween cels between `from_frame` and `to_frame`
/// by interpolating centroid translation and scale, then expose them on the active shot's column.
pub fn generate_inbetweens(
    project: &mut Project,
    from_frame: u32,
    to_frame: u32,
    steps: u32,
) -> Result<Vec<u32>, String> {
    if steps == 0 || steps > 64 {
        return Err("steps must be between 1 and 64".into());
    }
    if to_frame <= from_frame {
        return Err("to_frame must be greater than from_frame".into());
    }
    let from_key = scene::cel_key(project, from_frame);
    let to_key = scene::cel_key(project, to_frame);
    let from_canvas = project
        .canvases
        .get(&from_key)
        .cloned()
        .ok_or_else(|| format!("source cel `{from_key}` not found"))?;
    let to_canvas = project
        .canvases
        .get(&to_key)
        .cloned()
        .ok_or_else(|| format!("target cel `{to_key}` not found"))?;

    let (cx0, cy0, bw0, bh0) =
        canvas_bounds(&from_canvas).ok_or_else(|| "source cel is empty".to_string())?;
    let (cx1, cy1, bw1, bh1) =
        canvas_bounds(&to_canvas).ok_or_else(|| "target cel is empty".to_string())?;

    let total_dx = cx1 - cx0;
    let total_dy = cy1 - cy0;
    let area0 = (bw0 * bh0).max(1.0);
    let area1 = (bw1 * bh1).max(1.0);
    let target_scale = (area1 / area0).sqrt().clamp(0.25, 4.0);

    let col = scene::active_shot(project)
        .map(|s| s.character_column.clone())
        .unwrap_or_else(|| "Col_A".into());
    project.xsheet.ensure_column(&col, "level_a");

    let span = (to_frame - from_frame) as f32;
    let mut created_frames = Vec::with_capacity(steps as usize);
    for i in 1..=steps {
        let t = (i as f32) / ((steps + 1) as f32);
        let smooth_t = t * t * (3.0 - 2.0 * t);
        let target_frame = from_frame + ((span * t).round() as u32).max(1);
        let mut mid = from_canvas.clone();
        let dx = total_dx * smooth_t;
        let dy = total_dy * smooth_t;
        let scale = 1.0 + (target_scale - 1.0) * smooth_t;
        let _ = mid.transform_region(None, dx, dy, scale, 0.0);

        let key = format!("paint_{target_frame}");
        project.canvases.insert(key, mid);
        project
            .xsheet
            .set_exposure(&col, target_frame, target_frame, false);
        created_frames.push(target_frame);
    }
    Ok(created_frames)
}

/// Export transparent character cels for `start_frame..=end_frame` as a horizontal PNG sprite sheet.
/// Returns `(frame_count, sheet_width, sheet_height)`.
pub fn export_sprite_sheet(
    project: &Project,
    start_frame: u32,
    end_frame: u32,
    cell_w: u32,
    cell_h: u32,
    path: &str,
) -> Result<(u32, u32, u32), String> {
    if end_frame < start_frame {
        return Err("end_frame must be >= start_frame".into());
    }
    let count = (end_frame - start_frame + 1).min(256);
    let cw = cell_w.clamp(8, 2048);
    let ch = cell_h.clamp(8, 2048);
    let sheet_w = cw.saturating_mul(count);
    let mut sheet = image::RgbaImage::new(sheet_w, ch);

    for i in 0..count {
        let frame = start_frame + i;
        let key = scene::cel_key(project, frame);
        if let Some(canvas) = project.canvases.get(&key) {
            let scaled = scene::downsample_canvas(canvas, cw, ch);
            let rgba = animation::composite_rgba(&scaled, &project.palette);
            for y in 0..ch {
                for x in 0..cw {
                    let base = ((y as usize) * (cw as usize) + (x as usize)) * 4;
                    let px = image::Rgba([
                        rgba.get(base).copied().unwrap_or(0),
                        rgba.get(base + 1).copied().unwrap_or(0),
                        rgba.get(base + 2).copied().unwrap_or(0),
                        rgba.get(base + 3).copied().unwrap_or(0),
                    ]);
                    sheet.put_pixel(i * cw + x, y, px);
                }
            }
        }
    }

    if let Some(parent) = std::path::Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    sheet.save(path).map_err(|e| e.to_string())?;
    Ok((count, sheet_w, ch))
}

/// Export the active palette to GIMP/Krita/Clip Studio `.gpl` text format.
pub fn export_palette_gpl(palette: &Palette, path: &str) -> Result<usize, String> {
    let swatches = palette.all_swatches();
    let mut out = format!("GIMP Palette\nName: {}\nColumns: 8\n#\n", palette.name);
    for s in &swatches {
        let r = (s.color.r.clamp(0.0, 1.0) * 255.0).round() as u8;
        let g = (s.color.g.clamp(0.0, 1.0) * 255.0).round() as u8;
        let b = (s.color.b.clamp(0.0, 1.0) * 255.0).round() as u8;
        out.push_str(&format!("{r:3} {g:3} {b:3}\t{}\n", s.name));
    }
    if let Some(parent) = std::path::Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    std::fs::write(path, out).map_err(|e| e.to_string())?;
    Ok(swatches.len())
}

/// Import a GIMP/Krita `.gpl` palette file into `palette` starting at swatch index 1.
pub fn import_palette_gpl(palette: &mut Palette, path: &str) -> Result<usize, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut idx = 1u16;
    let mut imported = 0usize;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with('#')
            || line.starts_with("GIMP")
            || line.starts_with("Name:")
            || line.starts_with("Columns:")
        {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 {
            continue;
        }
        let (Ok(r), Ok(g), Ok(b)) = (
            parts[0].parse::<u8>(),
            parts[1].parse::<u8>(),
            parts[2].parse::<u8>(),
        ) else {
            continue;
        };
        let name = if parts.len() > 3 {
            parts[3..].join(" ")
        } else {
            format!("GPL_{idx}")
        };
        if idx <= 4095 {
            let _ = palette.set_swatch(
                idx,
                name,
                ColorRgba::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0),
                Some("gpl".into()),
            );
            idx = idx.saturating_add(1);
            imported += 1;
        }
    }
    Ok(imported)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inbetweens_and_gpl_palette_roundtrip() {
        let mut proj = Project::new("TweenTest", 32, 32, 24.0);
        let mut c1 = TlvCanvas::new(32, 32);
        let _ = c1.set_ink(6, 16, 1, 255);
        let mut c5 = TlvCanvas::new(32, 32);
        let _ = c5.set_ink(22, 16, 1, 255);
        proj.canvases.insert("paint_1".into(), c1);
        proj.canvases.insert("paint_5".into(), c5);

        let frames = generate_inbetweens(&mut proj, 1, 5, 1).unwrap_or_default();
        assert_eq!(frames, vec![3]);
        let mid = proj.canvases.get("paint_3").cloned();
        assert!(mid.is_some());
        if let Some(m) = mid {
            assert_eq!(
                m.get_pixel(14, 16)
                    .unwrap_or(PackedPixel::EMPTY)
                    .ink_style(),
                1
            );
        }

        let gpl = std::env::temp_dir().join(format!("celcraft-t15-{}.gpl", std::process::id()));
        let gpl_s = gpl.to_string_lossy().to_string();
        let written = export_palette_gpl(&proj.palette, &gpl_s).unwrap_or(0);
        assert!(written >= 4);
        let mut fresh = Palette::new("Fresh");
        let loaded = import_palette_gpl(&mut fresh, &gpl_s).unwrap_or(0);
        assert_eq!(loaded, written);
        let _ = std::fs::remove_file(gpl);
    }
}
