//! Tier 8 scene composition: character cels, background plates, preview rebuild.
#![forbid(unsafe_code)]

use crate::animation;
use crate::project::{CharacterMatte, Plate, Project};
use cel_tlv::fill::flood_fill;
use cel_tlv::{rle_decode_u32, rle_encode_packed, rle_encode_u32, PackedPixel, TlvCanvas};

/// Longest edge used when a plate is stored in the project.
pub const PLATE_MAX_EDGE: u32 = 640;

/// Which canvas a timeline frame should show for the character level.
///
/// Holds follow the X-sheet: frame 5 exposed as level frame 2 reads `paint_2`.
pub fn cel_key(project: &Project, frame: u32) -> String {
    let column = project
        .shots
        .first()
        .map(|s| s.character_column.as_str())
        .unwrap_or("Col_A");
    let level_frame = project
        .xsheet
        .find_column(column)
        .and_then(|col| col.get_cell(frame))
        .map(|cell| cell.level_frame)
        .filter(|level| *level > 0)
        .unwrap_or(frame);
    let keyed = format!("paint_{level_frame}");
    if project.canvases.contains_key(&keyed) {
        keyed
    } else {
        format!("paint_{frame}")
    }
}

/// Downsample a cel. Each destination pixel keeps any ink in its source bin
/// so a one-pixel line does not vanish when the stage is smaller than the cel.
pub fn downsample_canvas(src: &TlvCanvas, dw: u32, dh: u32) -> TlvCanvas {
    let dw = dw.max(1);
    let dh = dh.max(1);
    let sw = src.width().max(1);
    let sh = src.height().max(1);
    let mut dst = TlvCanvas::new(dw, dh);
    for y in 0..dh {
        let y0 = ((y as u64).saturating_mul(sh as u64) / dh as u64) as u32;
        let y1 = (((y as u64 + 1).saturating_mul(sh as u64) / dh as u64) as u32)
            .max(y0.saturating_add(1))
            .min(sh);
        for x in 0..dw {
            let x0 = ((x as u64).saturating_mul(sw as u64) / dw as u64) as u32;
            let x1 = (((x as u64 + 1).saturating_mul(sw as u64) / dw as u64) as u32)
                .max(x0.saturating_add(1))
                .min(sw);
            let mut chosen = PackedPixel::EMPTY;
            let mut found_ink = false;
            for sy in y0..y1 {
                for sx in x0..x1 {
                    let Ok(px) = src.get_pixel(sx, sy) else {
                        continue;
                    };
                    if px.ink_style() > 0 {
                        chosen = px;
                        found_ink = true;
                    } else if !found_ink && px.paint_style() > 0 {
                        chosen = px;
                    }
                }
            }
            let _ = dst.set_pixel(x, y, chosen);
        }
    }
    dst
}

/// Paint-channel flood fill on `paint_{frame}` at project resolution.
pub fn paint_fill(
    project: &mut Project,
    frame: u32,
    x: u32,
    y: u32,
    paint_style: u16,
) -> Result<usize, String> {
    let key = format!("paint_{frame}");
    let (w, h) = (project.width.max(1), project.height.max(1));
    let canvas = project
        .canvases
        .entry(key)
        .or_insert_with(|| TlvCanvas::new(w, h));
    flood_fill(canvas, x, y, paint_style, None).map_err(|e| e.to_string())
}

/// Load a PNG (or any `image`-decodable file) and store it as a compact plate.
pub fn import_plate_file(path: &str) -> Result<Plate, String> {
    let reader = image::ImageReader::open(path).map_err(|e| e.to_string())?;
    let img = reader.decode().map_err(|e| e.to_string())?.to_rgba8();
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return Err("plate image has zero dimension".into());
    }
    let (nw, nh) = fit_edge(w, h, PLATE_MAX_EDGE);
    let rgba = if nw == w && nh == h {
        img
    } else {
        image::imageops::resize(&img, nw, nh, image::imageops::FilterType::Triangle)
    };
    Ok(Plate {
        name: path.to_string(),
        width: nw,
        height: nh,
        rle: rgba_to_rle(rgba.as_raw(), nw, nh)?,
    })
}

/// Decode a still, store it as the plate, and build a figure mask on the same grid.
pub fn cutout_still(path: &str, runner: &str) -> Result<(Plate, CharacterMatte, usize), String> {
    cel_cutout::clear_toonout_device();
    let plate = import_plate_file(path)?;
    let expected = (plate.width as usize).saturating_mul(plate.height as usize);
    let words = rle_decode_u32(&plate.rle, expected)?;
    let rgba = words_to_rgba(&words);
    let (mask, runner_name) = match runner {
        "toonout" | "toonout-onnx" => {
            let weights = cel_cutout::toonout_weights_path();
            if !weights.is_file() {
                return Err(format!(
                    "ToonOut weights not found at {}. Download sprited/birefnet-toonout-onnx birefnet-toonout-fp16.onnx to that path, or set CELCRAFT_TOONOUT_ONNX.",
                    weights.display()
                ));
            }
            let mask = cel_cutout::toonout_mask(&rgba, plate.width, plate.height, &weights)?;
            (mask, cel_cutout::TOONOUT_RUNNER.to_string())
        }
        "isnet" | "isnet-onnx" => {
            let weights = cel_cutout::isnet_weights_path();
            if !weights.is_file() {
                return Err(format!(
                    "ISNet weights not found at {}. Download skytnt/anime-seg isnetis.onnx to that path, or set CELCRAFT_ISNET_ONNX.",
                    weights.display()
                ));
            }
            let mask = cel_cutout::isnet_mask(&rgba, plate.width, plate.height, &weights)?;
            (mask, cel_cutout::ISNET_RUNNER.to_string())
        }
        "foreground" | "foreground-v1" | "" => {
            let mask = cel_cutout::foreground_mask(&rgba, plate.width, plate.height)?;
            (mask, cel_cutout::RUNNER.to_string())
        }
        other => return Err(format!("unknown cutout runner `{other}`")),
    };
    let figure_pixels = mask.iter().filter(|byte| **byte == 255).count();
    let mask_words: Vec<u32> = mask.iter().copied().map(u32::from).collect();
    let matte = CharacterMatte {
        width: plate.width,
        height: plate.height,
        rle: rle_encode_u32(&mask_words),
        runner: runner_name,
    };
    Ok((plate, matte, figure_pixels))
}

/// Write a 1-pixel ink outline of the figure onto the character cel for `frame`.
pub fn trace_contour(project: &mut Project, frame: u32) -> Result<(String, usize, String), String> {
    let matte = project
        .matte
        .clone()
        .ok_or_else(|| "no character matte; cut a still first".to_string())?;
    let sw = matte.width.max(1);
    let sh = matte.height.max(1);
    let expected = (sw as usize).saturating_mul(sh as usize);
    let words = rle_decode_u32(&matte.rle, expected)?;
    let key = cel_key(project, frame);
    let pw = project.width.max(1);
    let ph = project.height.max(1);
    let canvas = project
        .canvases
        .entry(key.clone())
        .or_insert_with(|| TlvCanvas::new(pw, ph));
    let mut inked = 0usize;
    for y in 0..sh {
        for x in 0..sw {
            let idx = (y as usize)
                .saturating_mul(sw as usize)
                .saturating_add(x as usize);
            if words.get(idx).copied().unwrap_or(0) < 128 || !mask_edge(&words, sw, sh, x, y) {
                continue;
            }
            let dx = ((x as u64).saturating_mul(pw as u64) / sw as u64)
                .min(pw.saturating_sub(1) as u64) as u32;
            let dy = ((y as u64).saturating_mul(ph as u64) / sh as u64)
                .min(ph.saturating_sub(1) as u64) as u32;
            if canvas.set_ink(dx, dy, 1, 255).is_ok() {
                inked = inked.saturating_add(1);
            }
        }
    }
    Ok((key, inked, matte.runner))
}

fn mask_edge(words: &[u32], width: u32, height: u32, x: u32, y: u32) -> bool {
    let w = width as usize;
    let neighbors = [
        if x > 0 { Some((x - 1, y)) } else { None },
        if x + 1 < width {
            Some((x + 1, y))
        } else {
            None
        },
        if y > 0 { Some((x, y - 1)) } else { None },
        if y + 1 < height {
            Some((x, y + 1))
        } else {
            None
        },
    ];
    for neighbor in neighbors {
        let Some((nx, ny)) = neighbor else {
            return true;
        };
        let idx = (ny as usize).saturating_mul(w).saturating_add(nx as usize);
        if words.get(idx).copied().unwrap_or(0) < 128 {
            return true;
        }
    }
    false
}

/// Preview payload the workstation uses to rebuild the stage after open.
pub struct StagePreview {
    pub cel_key: String,
    pub shot: String,
    pub paint_rle: String,
    pub plate_rle: Option<String>,
    pub has_plate: bool,
    pub matte_rle: Option<String>,
    pub has_matte: bool,
}

pub fn stage_preview(
    project: &Project,
    frame: u32,
    width: u32,
    height: u32,
) -> Result<StagePreview, String> {
    let width = width.max(1);
    let height = height.max(1);
    let key = cel_key(project, frame);
    let paint = match project.canvases.get(&key) {
        Some(canvas) => downsample_canvas(canvas, width, height),
        None => TlvCanvas::new(width, height),
    };
    let plate_rle = match &project.plate {
        Some(plate) => Some(scale_plate(plate, width, height)?),
        None => None,
    };
    let matte_rle = match &project.matte {
        Some(matte) => Some(scale_mask(matte, width, height)?),
        None => None,
    };
    let shot = project
        .shots
        .first()
        .map(|s| s.name.clone())
        .unwrap_or_else(|| "Shot 01".into());
    Ok(StagePreview {
        cel_key: key,
        shot,
        paint_rle: rle_encode_packed(paint.pixels()),
        plate_rle,
        has_plate: project.plate.is_some(),
        matte_rle,
        has_matte: project.matte.is_some(),
    })
}

/// Legacy files have no shot list. Give them the opening shot so save is stable.
pub fn ensure_shot(project: &mut Project) {
    if project.shots.is_empty() {
        project.shots.push(crate::project::Shot::opening());
    }
    project.file_format = 2;
}

fn fit_edge(w: u32, h: u32, max_edge: u32) -> (u32, u32) {
    let max_edge = max_edge.max(1);
    let long = w.max(h);
    if long <= max_edge {
        return (w.max(1), h.max(1));
    }
    if w >= h {
        let nh = ((h as u64).saturating_mul(max_edge as u64) / w.max(1) as u64).max(1) as u32;
        (max_edge, nh)
    } else {
        let nw = ((w as u64).saturating_mul(max_edge as u64) / h.max(1) as u64).max(1) as u32;
        (nw, max_edge)
    }
}

fn rgba_to_rle(raw: &[u8], width: u32, height: u32) -> Result<String, String> {
    let expected = (width as usize).saturating_mul(height as usize);
    if raw.len() < expected.saturating_mul(4) {
        return Err("rgba buffer is shorter than width * height".into());
    }
    let mut words = Vec::with_capacity(expected);
    for i in 0..expected {
        let o = i.saturating_mul(4);
        let r = raw.get(o).copied().unwrap_or(0) as u32;
        let g = raw.get(o + 1).copied().unwrap_or(0) as u32;
        let b = raw.get(o + 2).copied().unwrap_or(0) as u32;
        let a = raw.get(o + 3).copied().unwrap_or(0) as u32;
        words.push(r | (g << 8) | (b << 16) | (a << 24));
    }
    Ok(rle_encode_u32(&words))
}

fn scale_plate(plate: &Plate, dw: u32, dh: u32) -> Result<String, String> {
    let expected = (plate.width as usize).saturating_mul(plate.height as usize);
    let src = rle_decode_u32(&plate.rle, expected)?;
    let sw = plate.width.max(1);
    let sh = plate.height.max(1);
    let dw = dw.max(1);
    let dh = dh.max(1);
    let mut words = Vec::with_capacity((dw as usize).saturating_mul(dh as usize));
    for y in 0..dh {
        for x in 0..dw {
            let sx = ((x as u64).saturating_mul(sw as u64) / dw as u64) as u32;
            let sy = ((y as u64).saturating_mul(sh as u64) / dh as u64) as u32;
            let sx = sx.min(sw.saturating_sub(1));
            let sy = sy.min(sh.saturating_sub(1));
            let idx = (sy as usize)
                .saturating_mul(sw as usize)
                .saturating_add(sx as usize);
            words.push(src.get(idx).copied().unwrap_or(0));
        }
    }
    Ok(rle_encode_u32(&words))
}

/// Nearest bins, biased toward the figure so a small mask survives the preview.
fn scale_mask(matte: &CharacterMatte, dw: u32, dh: u32) -> Result<String, String> {
    let sw = matte.width.max(1);
    let sh = matte.height.max(1);
    let dw = dw.max(1);
    let dh = dh.max(1);
    let expected = (sw as usize).saturating_mul(sh as usize);
    let src = rle_decode_u32(&matte.rle, expected)?;
    let mut words = Vec::with_capacity((dw as usize).saturating_mul(dh as usize));
    for y in 0..dh {
        let y0 = ((y as u64).saturating_mul(sh as u64) / dh as u64) as u32;
        let y1 = (((y as u64 + 1).saturating_mul(sh as u64) / dh as u64) as u32)
            .max(y0.saturating_add(1))
            .min(sh);
        for x in 0..dw {
            let x0 = ((x as u64).saturating_mul(sw as u64) / dw as u64) as u32;
            let x1 = (((x as u64 + 1).saturating_mul(sw as u64) / dw as u64) as u32)
                .max(x0.saturating_add(1))
                .min(sw);
            let mut figure = 0u32;
            for sy in y0..y1 {
                for sx in x0..x1 {
                    let idx = (sy as usize)
                        .saturating_mul(sw as usize)
                        .saturating_add(sx as usize);
                    if src.get(idx).copied().unwrap_or(0) >= 128 {
                        figure = 255;
                    }
                }
            }
            words.push(figure);
        }
    }
    Ok(rle_encode_u32(&words))
}

/// What a delivery frame is built from. Empty projects stay on the meadow.
pub fn delivery_source(project: &Project, frame: u32) -> &'static str {
    let has_cel = project.canvases.contains_key(&cel_key(project, frame));
    match (project.plate.is_some(), has_cel) {
        (true, true) => "plate+cel",
        (true, false) => "plate",
        (false, true) => "cel",
        (false, false) => "meadow",
    }
}

/// RGBA8 frame for PNG, EXR, and ProRes.
///
/// Order matches the stage: procedural meadow, then the plate, then the
/// character cel for this X-sheet frame.
pub fn compose_delivery_rgba(project: &Project, frame: u32, width: u32, height: u32) -> Vec<u8> {
    let width = width.max(1);
    let height = height.max(1);
    let meadow_pal = animation::composition_palette();
    let total = project.xsheet.total_frames.max(frame).max(1);
    let meadow =
        animation::render_frame(frame.saturating_sub(1), total, width, height, &meadow_pal);
    let mut rgba = animation::composite_rgba(&meadow, &meadow_pal);
    if let Some(plate) = &project.plate {
        if let Ok(encoded) = scale_plate(plate, width, height) {
            let expected = (width as usize).saturating_mul(height as usize);
            if let Ok(words) = rle_decode_u32(&encoded, expected) {
                let plate_rgba = words_to_rgba(&words);
                blend_over(&mut rgba, &plate_rgba);
            }
        }
    }
    let key = cel_key(project, frame);
    if let Some(canvas) = project.canvases.get(&key) {
        let cel = downsample_canvas(canvas, width, height);
        let cel_rgba = animation::composite_rgba(&cel, &project.palette);
        blend_over(&mut rgba, &cel_rgba);
    }
    rgba
}

fn words_to_rgba(words: &[u32]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(words.len().saturating_mul(4));
    for word in words {
        rgba.push((word & 0xff) as u8);
        rgba.push(((word >> 8) & 0xff) as u8);
        rgba.push(((word >> 16) & 0xff) as u8);
        rgba.push(((word >> 24) & 0xff) as u8);
    }
    rgba
}

fn blend_over(dst: &mut [u8], src: &[u8]) {
    let blended = cel_render::composite_over(dst, src);
    if blended.pixels.len() == dst.len() {
        dst.copy_from_slice(&blended.pixels);
    }
}
