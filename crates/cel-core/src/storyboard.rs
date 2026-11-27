//! Storyboard contact-sheet exporter and real character-cel onion skinning helper.
#![forbid(unsafe_code)]

use crate::animation;
use crate::project::Project;
use crate::scene;
use cel_tlv::rle_encode_u32;

/// Export a multi-panel storyboard contact sheet PNG sampling `start_frame..=end_frame`
/// across `cols` columns with dark gutters between panels.
/// Returns `(panel_count, sheet_width, sheet_height)`.
#[allow(clippy::too_many_arguments)]
pub fn export_storyboard_sheet(
    project: &Project,
    start_frame: u32,
    end_frame: u32,
    step: u32,
    cols: u32,
    thumb_w: u32,
    thumb_h: u32,
    path: &str,
) -> Result<(u32, u32, u32), String> {
    if end_frame < start_frame {
        return Err("end_frame must be >= start_frame".into());
    }
    let step = step.max(1);
    let cols = cols.clamp(1, 12);
    let tw = thumb_w.clamp(64, 640);
    let th = thumb_h.clamp(36, 360);
    let pad = 8u32;

    let mut frames = Vec::new();
    let mut f = start_frame;
    while f <= end_frame && frames.len() < 64 {
        frames.push(f);
        f = f.saturating_add(step);
    }
    if frames.is_empty() {
        return Err("no frames selected for storyboard".into());
    }

    let count = frames.len() as u32;
    let rows = count.div_ceil(cols);
    let sheet_w = cols * tw + (cols + 1) * pad;
    let sheet_h = rows * th + (rows + 1) * pad;
    let mut sheet = image::RgbaImage::from_pixel(sheet_w, sheet_h, image::Rgba([22, 24, 30, 255]));

    for (idx, &frame) in frames.iter().enumerate() {
        let col = (idx as u32) % cols;
        let row = (idx as u32) / cols;
        let ox = pad + col * (tw + pad);
        let oy = pad + row * (th + pad);
        let rgba = scene::compose_delivery_rgba(project, frame, tw, th);
        for y in 0..th {
            for x in 0..tw {
                let base = ((y as usize) * (tw as usize) + (x as usize)) * 4;
                let px = image::Rgba([
                    rgba.get(base).copied().unwrap_or(0),
                    rgba.get(base + 1).copied().unwrap_or(0),
                    rgba.get(base + 2).copied().unwrap_or(0),
                    255,
                ]);
                sheet.put_pixel(ox + x, oy + y, px);
            }
        }
    }

    if let Some(parent) = std::path::Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    sheet.save(path).map_err(|e| e.to_string())?;
    Ok((count, sheet_w, sheet_h))
}

/// Composite tinted character-cel onion skinning (red-tinted past frames, cyan-tinted future frames)
/// into a compact base64 RLE `u32` RGBA buffer at `(width, height)`.
pub fn build_cel_onion_skin_rle(
    project: &Project,
    frame: u32,
    backward: u32,
    forward: u32,
    width: u32,
    height: u32,
) -> (String, usize) {
    let w = width.max(1);
    let h = height.max(1);
    let total = (w as usize).saturating_mul(h as usize);
    let mut out = vec![0u8; total.saturating_mul(4)];
    let mut ghost_pixels = 0usize;

    let mut blend_ghost = |target_frame: u32, tint: [u8; 3], opacity: f32| {
        let key = scene::cel_key(project, target_frame);
        let Some(canvas) = project.canvases.get(&key) else {
            return;
        };
        let scaled = scene::downsample_canvas(canvas, w, h);
        let rgba = animation::composite_rgba(&scaled, &project.palette);
        for (dst, src) in out.chunks_mut(4).zip(rgba.chunks(4)) {
            let sa = (src.get(3).copied().unwrap_or(0) as f32 / 255.0) * opacity;
            if sa <= 0.01 {
                continue;
            }
            let a_u8 = (sa.clamp(0.0, 1.0) * 255.0).round() as u8;
            if a_u8 > dst[3] {
                dst[0] = tint[0];
                dst[1] = tint[1];
                dst[2] = tint[2];
                dst[3] = a_u8;
                ghost_pixels = ghost_pixels.saturating_add(1);
            }
        }
    };

    for step in 1..=backward.min(5) {
        if frame > step {
            let alpha = (0.45 / step as f32).clamp(0.1, 0.45);
            blend_ghost(frame - step, [235, 85, 110], alpha);
        }
    }
    for step in 1..=forward.min(3) {
        let alpha = (0.40 / step as f32).clamp(0.1, 0.40);
        blend_ghost(frame + step, [70, 200, 245], alpha);
    }

    let mut words = Vec::with_capacity(total);
    for px in out.chunks(4) {
        let r = px.first().copied().unwrap_or(0) as u32;
        let g = px.get(1).copied().unwrap_or(0) as u32;
        let b = px.get(2).copied().unwrap_or(0) as u32;
        let a = px.get(3).copied().unwrap_or(0) as u32;
        words.push(r | (g << 8) | (b << 16) | (a << 24));
    }
    (rle_encode_u32(&words), ghost_pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cel_tlv::TlvCanvas;

    #[test]
    fn storyboard_sheet_and_cel_onion_skin_work() {
        let mut proj = Project::new("Story", 32, 24, 24.0);
        let mut c1 = TlvCanvas::new(32, 24);
        let _ = c1.set_ink(10, 10, 1, 255);
        proj.canvases.insert("paint_1".into(), c1);

        let (_rle, ghosts) = build_cel_onion_skin_rle(&proj, 2, 1, 1, 32, 24);
        assert!(ghosts >= 1);

        let png = std::env::temp_dir().join(format!("celcraft-story-{}.png", std::process::id()));
        let (count, w, h) =
            export_storyboard_sheet(&proj, 1, 4, 1, 2, 64, 36, &png.to_string_lossy())
                .unwrap_or((0, 0, 0));
        assert_eq!(count, 4);
        assert_eq!(w, 2 * 64 + 3 * 8);
        assert_eq!(h, 2 * 36 + 3 * 8);
        let _ = std::fs::remove_file(png);
    }
}
