//! Tier 8 scene composition: character cels, background plates, preview rebuild.
#![forbid(unsafe_code)]

use crate::animation;
use crate::level::{FrameId, LevelId};
use crate::project::{CharacterMatte, Plate, Project};
use cel_tlv::fill::flood_fill;
use cel_tlv::{rle_decode_u32, rle_encode_packed, rle_encode_u32, PackedPixel, TlvCanvas};

/// Longest edge used when a plate is stored in the project.
///
/// 1280 keeps a 720p plate at full size and a 1080p render at 1.5x. The plate
/// travels inside every project JSON (save and undo snapshot), which is what
/// stops this from being the source resolution.
pub const PLATE_MAX_EDGE: u32 = 1280;

/// Resolve `(column, frame)` to `(LevelId, FrameId)` using the X-sheet exposure.
pub fn cel_ref_for_column(project: &Project, column: &str, frame: u32) -> (LevelId, FrameId) {
    let col = project.xsheet.find_column(column);
    let level_frame = col
        .and_then(|col| col.get_cell(frame))
        .map(|cell| cell.level_frame)
        .filter(|level| *level > 0)
        .unwrap_or(frame);
    let level_id = col
        .map(|col| col.level_id.as_str())
        .filter(|id| !id.is_empty())
        .unwrap_or("level_a")
        .to_string();
    (level_id, FrameId::new(level_frame))
}

/// Resolve `frame` on the active shot's character column to `(LevelId, FrameId)`.
pub fn cel_ref(project: &Project, frame: u32) -> (LevelId, FrameId) {
    let column = active_shot(project)
        .map(|shot| shot.character_column.as_str())
        .unwrap_or("Col_A");
    cel_ref_for_column(project, column, frame)
}

/// Which canvas a timeline frame should show for the given X-sheet column.
pub fn cel_key_for_column(project: &Project, column: &str, frame: u32) -> String {
    let col = project.xsheet.find_column(column);
    let level_frame = col
        .and_then(|col| col.get_cell(frame))
        .map(|cell| cell.level_frame)
        .filter(|level| *level > 0)
        .unwrap_or(frame);
    // A column whose level has drawings of its own (`<level_id>_<n>`) reads
    // only those. Every other column keeps the shared `paint_<n>` drawings that
    // projects saved before levels existed use.
    if let Some(level) = col
        .map(|col| col.level_id.as_str())
        .filter(|level| !level.is_empty() && has_own_drawings(project, level))
    {
        return format!("{level}_{level_frame}");
    }
    let keyed = format!("paint_{level_frame}");
    let has_in_level = col
        .map(|col| col.level_id.as_str())
        .filter(|id| !id.is_empty())
        .and_then(|id| project.level(id))
        .and_then(|lvl| lvl.cel(FrameId::new(level_frame)))
        .is_some();
    if has_in_level || project.canvases.contains_key(&keyed) {
        keyed
    } else {
        format!("paint_{frame}")
    }
}

fn has_own_drawings(project: &Project, level: &str) -> bool {
    let prefix = format!("{level}_");
    project.canvases.keys().any(|key| key.starts_with(&prefix))
}

/// Which canvas a timeline frame should show for the character level.
///
/// Holds follow the X-sheet: frame 5 exposed as level frame 2 reads `paint_2`.
pub fn cel_key(project: &Project, frame: u32) -> String {
    let column = active_shot(project)
        .map(|shot| shot.character_column.as_str())
        .unwrap_or("Col_A");
    cel_key_for_column(project, column, frame)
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

/// Paint-channel flood fill on a specific X-sheet column's cel at project resolution.
pub fn paint_fill_for_column(
    project: &mut Project,
    column: &str,
    frame: u32,
    x: u32,
    y: u32,
    paint_style: u16,
    use_autogap: bool,
) -> Result<usize, String> {
    let canvas = project
        .cel_for_column_mut(column, frame)
        .ok_or_else(|| format!("cel not available for column '{column}' frame {frame}"))?;
    if use_autogap {
        // Bridge open line ends on this cel first, then fill against the bridges.
        let mut mask = cel_tlv::BarrierMask::new(canvas.width(), canvas.height());
        let _ = cel_tlv::generate_autogap_barriers(
            canvas,
            &cel_tlv::AutogapConfig::default(),
            &mut mask,
        );
        return flood_fill(canvas, x, y, paint_style, Some(&mask)).map_err(|e| e.to_string());
    }
    flood_fill(canvas, x, y, paint_style, None).map_err(|e| e.to_string())
}

/// Paint-channel flood fill on the active character cel at project resolution.
pub fn paint_fill(
    project: &mut Project,
    frame: u32,
    x: u32,
    y: u32,
    paint_style: u16,
    use_autogap: bool,
) -> Result<usize, String> {
    let col = active_shot(project)
        .map(|s| s.character_column.clone())
        .unwrap_or_else(|| "Col_A".into());
    paint_fill_for_column(project, &col, frame, x, y, paint_style, use_autogap)
}

/// Binarize a scan onto a project-sized cel. Dark Sauvola pixels become ink.
///
/// Peg holes are not detected. The caller records that separately.
pub fn import_scan_cel(path: &str, width: u32, height: u32) -> Result<(TlvCanvas, usize), String> {
    if width == 0 || height == 0 {
        return Err("scan target has zero dimension".into());
    }
    let reader = image::ImageReader::open(path).map_err(|e| e.to_string())?;
    let gray = reader.decode().map_err(|e| e.to_string())?.to_luma8();
    let gray = if gray.width() == width && gray.height() == height {
        gray
    } else {
        image::imageops::resize(&gray, width, height, image::imageops::FilterType::Triangle)
    };
    let bin = cel_dsp::binarize_sauvola(
        width as usize,
        height as usize,
        gray.as_raw(),
        cel_dsp::SauvolaParams::default(),
    )
    .map_err(|e| e.to_string())?;
    let mut canvas = TlvCanvas::new(width, height);
    let mut ink = 0usize;
    for (index, value) in bin.iter().enumerate() {
        if *value == 0 {
            let x = (index as u32) % width;
            let y = (index as u32) / width;
            let _ = canvas.set_ink(x, y, 1, 255);
            ink += 1;
        }
    }
    Ok((canvas, ink))
}

/// Load a PNG (or any `image`-decodable file) and store it as a compact plate.
///
/// A `demo:<name>` path names a plate bundled in the binary instead of a file.
pub fn import_plate_file(path: &str) -> Result<Plate, String> {
    if let Some(name) = path.strip_prefix("demo:") {
        let bytes = crate::demos::bundled_plate(name)
            .ok_or_else(|| format!("no bundled plate named {name}"))?;
        return plate_from_bytes(path, bytes);
    }
    let reader = image::ImageReader::open(path).map_err(|e| e.to_string())?;
    let img = reader.decode().map_err(|e| e.to_string())?.to_rgba8();
    plate_from_image(path, img)
}

/// Decode an in-memory image (the bundled demo plates) into a compact plate.
pub fn plate_from_bytes(name: &str, bytes: &[u8]) -> Result<Plate, String> {
    let img = image::load_from_memory(bytes)
        .map_err(|e| e.to_string())?
        .to_rgba8();
    plate_from_image(name, img)
}

fn plate_from_image(name: &str, img: image::RgbaImage) -> Result<Plate, String> {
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
        name: name.to_string(),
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
        .cel_mut(frame)
        .ok_or_else(|| format!("cel not available for frame {frame}"))?;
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
    let paint = match project.cel(frame) {
        Some(canvas) => downsample_canvas(canvas, width, height),
        None => TlvCanvas::new(width, height),
    };
    let background = background_plate(project);
    let plate_rle = match background {
        Some(plate) => Some(scale_plate(plate, width, height)?),
        None => None,
    };
    let matte_rle = match &project.matte {
        Some(matte) => Some(scale_mask(matte, width, height)?),
        None => None,
    };
    let shot = active_shot(project)
        .map(|s| s.name.clone())
        .unwrap_or_else(|| "Shot 01".into());
    Ok(StagePreview {
        cel_key: key,
        shot,
        paint_rle: rle_encode_packed(paint.pixels()),
        plate_rle,
        has_plate: background.is_some(),
        matte_rle,
        has_matte: project.matte.is_some(),
    })
}

/// The plate the stage shows behind the cel: the shot plate, or failing that
/// the farthest plate layer of the Z-stack.
pub fn background_plate(project: &Project) -> Option<&Plate> {
    if let Some(plate) = &project.plate {
        return Some(plate);
    }
    let mut best: Option<(&Plate, f32)> = None;
    for layer in &project.layers {
        if let crate::project::LayerSource::Plate(plate) = &layer.source {
            if best.map(|(_, z)| layer.z_depth > z).unwrap_or(true) {
                best = Some((plate, layer.z_depth));
            }
        }
    }
    best.map(|(plate, _)| plate)
}

/// The shot the workstation is editing. Out-of-range indexes fall back to the first.
pub fn active_shot(project: &Project) -> Option<&crate::project::Shot> {
    project
        .shots
        .get(project.active_shot)
        .or_else(|| project.shots.first())
}

/// True when the camera leaves its rest pose on any frame of the timeline,
/// whether through the static rig or through keyframes.
pub fn camera_moves(project: &Project) -> bool {
    let last = project
        .camera_keyframes
        .iter()
        .map(|k| k.frame)
        .max()
        .unwrap_or(1)
        .max(1);
    (1..=last).any(|frame| camera_displaces(&project.camera_at(frame)))
}

/// True when pan or dolly should resample the plate and the cel.
pub fn camera_displaces(camera: &cel_render::MultiplaneCamera) -> bool {
    camera.pos_x.abs() > 0.01 || camera.pos_y.abs() > 0.01 || camera.pos_z.abs() > 0.01
}

/// Legacy files have no shot list or level cast. Populate defaults and migrate
/// flat `canvases` into `project.levels` so save and load are stable.
pub fn ensure_shot(project: &mut Project) {
    if project.shots.is_empty() {
        project.shots.push(crate::project::Shot::opening());
    }
    if project.active_shot >= project.shots.len() {
        project.active_shot = 0;
    }
    crate::level::migrate_legacy_canvases_to_levels(project);
    project.file_format = crate::level::CURRENT_FILE_FORMAT;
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
    if sw == dw && sh == dh {
        return Ok(plate.rle.clone());
    }
    // Bilinear, sampled at pixel centres. Nearest-neighbour made every
    // enlarged plate blocky and every reduced one shimmer.
    let texel = |x: u32, y: u32| -> [f32; 4] {
        let idx = (y as usize)
            .saturating_mul(sw as usize)
            .saturating_add(x as usize);
        let w = src.get(idx).copied().unwrap_or(0);
        [
            (w & 0xff) as f32,
            ((w >> 8) & 0xff) as f32,
            ((w >> 16) & 0xff) as f32,
            ((w >> 24) & 0xff) as f32,
        ]
    };
    let x_ratio = sw as f32 / dw as f32;
    let y_ratio = sh as f32 / dh as f32;
    let max_x = sw.saturating_sub(1);
    let max_y = sh.saturating_sub(1);
    let mut words = Vec::with_capacity((dw as usize).saturating_mul(dh as usize));
    for y in 0..dh {
        let fy = ((y as f32 + 0.5) * y_ratio - 0.5).clamp(0.0, max_y as f32);
        let y0 = fy.floor() as u32;
        let y1 = y0.saturating_add(1).min(max_y);
        let ty = fy - y0 as f32;
        for x in 0..dw {
            let fx = ((x as f32 + 0.5) * x_ratio - 0.5).clamp(0.0, max_x as f32);
            let x0 = fx.floor() as u32;
            let x1 = x0.saturating_add(1).min(max_x);
            let tx = fx - x0 as f32;
            let (a, b, c, d) = (texel(x0, y0), texel(x1, y0), texel(x0, y1), texel(x1, y1));
            let mut word = 0u32;
            for ch in 0..4 {
                let top = a[ch] + (b[ch] - a[ch]) * tx;
                let bottom = c[ch] + (d[ch] - c[ch]) * tx;
                let v = (top + (bottom - top) * ty).round().clamp(0.0, 255.0) as u32;
                word |= v << (8 * ch as u32);
            }
            words.push(word);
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

/// What a delivery frame is built from. Only a blank project is the placeholder meadow.
pub fn delivery_source(project: &Project, frame: u32) -> &'static str {
    let has_cel = project.cel(frame).is_some();
    if !project.layers.is_empty() {
        return "layers";
    }
    match (project.plate.is_some(), has_cel) {
        (true, true) => "plate+cel",
        (true, false) => "plate",
        (false, true) => "cel",
        (false, false) if is_blank(project) => "meadow",
        (false, false) => "paper",
    }
}

/// True when the project holds nothing a render could show: no plate, no
/// layers and no drawings on any frame.
pub fn is_blank(project: &Project) -> bool {
    project.plate.is_none() && project.layers.is_empty() && !project.has_any_drawings()
}

/// What sits under the layers of a delivery frame.
///
/// A blank project shows the placeholder meadow animation so a first render is
/// not an empty file. As soon as the project has content the placeholder is
/// gone for every frame: black under a plate, paper under bare drawings.
fn delivery_base(project: &Project, frame: u32, width: u32, height: u32) -> Vec<u8> {
    if is_blank(project) {
        let meadow_pal = animation::composition_palette();
        let total = project.xsheet.total_frames.max(frame).max(1);
        let meadow =
            animation::render_frame(frame.saturating_sub(1), total, width, height, &meadow_pal);
        return animation::composite_rgba(&meadow, &meadow_pal);
    }
    let has_plate = project.plate.is_some()
        || project
            .layers
            .iter()
            .any(|l| matches!(l.source, crate::project::LayerSource::Plate(_)));
    let px: [u8; 4] = if has_plate {
        [0, 0, 0, 255]
    } else {
        [246, 243, 236, 255]
    };
    let count = (width as usize).saturating_mul(height as usize);
    let mut out = Vec::with_capacity(count.saturating_mul(4));
    for _ in 0..count {
        out.extend_from_slice(&px);
    }
    out
}

/// RGBA8 frame for PNG, EXR, and ProRes.
///
/// When `project.layers` is populated, composites visible layers back-to-front by `z_depth`
/// using the interpolated camera at `frame`, per-layer parallax/bokeh, blend mode, and opacity.
/// Otherwise uses the legacy meadow -> plate -> active cel stack.
/// Applies 2.5D normal-map rim lighting on cels and post-FX when configured.
pub fn compose_delivery_rgba(project: &Project, frame: u32, width: u32, height: u32) -> Vec<u8> {
    let width = width.max(1);
    let height = height.max(1);
    // Camera pan is authored in project pixels; convert it to this render's
    // pixels so a move covers the same share of the frame at any output size.
    let mut cam = project.camera_at(frame);
    cam.pos_x *= width as f32 / project.width.max(1) as f32;
    cam.pos_y *= height as f32 / project.height.max(1) as f32;
    let mut rgba = delivery_base(project, frame, width, height);

    if !project.layers.is_empty() {
        let mut ordered: Vec<&crate::project::SceneLayer> =
            project.layers.iter().filter(|l| l.visible).collect();
        // Back-to-front: higher z_depth is farther away.
        ordered.sort_by(|a, b| {
            b.z_depth
                .partial_cmp(&a.z_depth)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for layer in ordered {
            let layer_rgba = match &layer.source {
                crate::project::LayerSource::Plate(plate) => {
                    let Ok(encoded) = scale_plate(plate, width, height) else {
                        continue;
                    };
                    let expected = (width as usize).saturating_mul(height as usize);
                    let Ok(words) = rle_decode_u32(&encoded, expected) else {
                        continue;
                    };
                    words_to_rgba(&words)
                }
                crate::project::LayerSource::CelColumn { column } => {
                    let Some(canvas) = project.cel_for_column(column, frame) else {
                        continue;
                    };
                    let cel = downsample_canvas(canvas, width, height);
                    let mut cel_rgba = animation::composite_rgba(&cel, &project.palette);
                    if project.post_fx.rim_light > 0.001 {
                        cel_render::apply_rim_light_rgba(
                            &mut cel_rgba,
                            width,
                            height,
                            project.post_fx.rim_light,
                            project.post_fx.rim_light_dir,
                            project.post_fx.rim_color,
                        );
                    }
                    cel_rgba
                }
            };
            let placed = place_layer(layer_rgba, &cam, layer.z_depth.max(10.0), width, height);
            cel_render::blend_rgba(&mut rgba, &placed, layer.blend, layer.opacity);
        }
    } else {
        if let Some(plate) = &project.plate {
            if let Ok(encoded) = scale_plate(plate, width, height) {
                let expected = (width as usize).saturating_mul(height as usize);
                if let Ok(words) = rle_decode_u32(&encoded, expected) {
                    let plate_rgba = words_to_rgba(&words);
                    let plate_z = cam.focal_distance.max(10.0) * 2.0;
                    let placed = place_layer(plate_rgba, &cam, plate_z, width, height);
                    blend_over(&mut rgba, &placed);
                }
            }
        }
        if let Some(canvas) = project.cel(frame) {
            let cel = downsample_canvas(canvas, width, height);
            let mut cel_rgba = animation::composite_rgba(&cel, &project.palette);
            if project.post_fx.rim_light > 0.001 {
                cel_render::apply_rim_light_rgba(
                    &mut cel_rgba,
                    width,
                    height,
                    project.post_fx.rim_light,
                    project.post_fx.rim_light_dir,
                    project.post_fx.rim_color,
                );
            }
            let cel_z = (cam.focal_distance / 2.0).max(10.0);
            let placed = place_layer(cel_rgba, &cam, cel_z, width, height);
            blend_over(&mut rgba, &placed);
        }
    }

    if project.particles.is_active() {
        cel_render::render_particles_over(
            &mut rgba,
            width,
            height,
            &project.particles,
            frame,
            project.fps,
        );
    }

    if project.post_fx.is_post_active() {
        let fx = cel_render::apply_postfx_auto(&rgba, width, height, &project.post_fx, frame);
        if fx.pixels.len() == rgba.len() {
            rgba = fx.pixels;
        }
    }
    rgba
}

fn place_layer(
    rgba: Vec<u8>,
    camera: &cel_render::MultiplaneCamera,
    layer_z: f32,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let shifted = if camera_displaces(camera) {
        cel_render::parallax_rgba(&rgba, width, height, camera, layer_z).pixels
    } else {
        rgba
    };
    if camera.aperture <= 0.5 {
        return shifted;
    }
    let (_, coc) = camera.evaluate_depth(layer_z);
    if coc < 0.5 {
        return shifted;
    }
    blur_u8(&shifted, width, height, coc.min(4.0))
}

fn blur_u8(rgba: &[u8], width: u32, height: u32, radius: f32) -> Vec<u8> {
    let colors: Vec<cel_tlv::ColorRgba> = rgba
        .chunks(4)
        .map(|px| {
            cel_tlv::ColorRgba::new(
                px.first().copied().unwrap_or(0) as f32 / 255.0,
                px.get(1).copied().unwrap_or(0) as f32 / 255.0,
                px.get(2).copied().unwrap_or(0) as f32 / 255.0,
                px.get(3).copied().unwrap_or(0) as f32 / 255.0,
            )
        })
        .collect();
    let blurred = cel_render::apply_bokeh_blur(&colors, width, height, radius);
    let mut out = Vec::with_capacity(blurred.len().saturating_mul(4));
    for color in blurred {
        out.push((color.r.clamp(0.0, 1.0) * 255.0).round() as u8);
        out.push((color.g.clamp(0.0, 1.0) * 255.0).round() as u8);
        out.push((color.b.clamp(0.0, 1.0) * 255.0).round() as u8);
        out.push((color.a.clamp(0.0, 1.0) * 255.0).round() as u8);
    }
    out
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
