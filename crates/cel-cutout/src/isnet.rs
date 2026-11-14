//! SkyTNT ISNet ONNX runner.
//!
//! The published `isnetis.onnx` is a fixed 1024 square. RGB is scaled to
//! 0..1, letterboxed onto that square, and the mask is cropped and scaled
//! back. Weights stay outside the repo. This module does not download them.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use tract_onnx::prelude::*;

/// Name recorded on the project when this runner built the mask.
pub const ISNET_RUNNER: &str = "isnet-onnx";

const NET: usize = 1024;
const THRESHOLD: f32 = 0.5;

type Plan = std::sync::Arc<TypedRunnableModel>;

struct Cache {
    path: PathBuf,
    plan: Plan,
}

thread_local! {
    static CACHE: RefCell<Option<Cache>> = const { RefCell::new(None) };
}

/// Where a one-time download of `isnetis.onnx` is read from.
///
/// `CELCRAFT_ISNET_ONNX` wins. Otherwise the file is
/// `%LOCALAPPDATA%\CelCraft\models\isnetis.onnx`.
pub fn isnet_weights_path() -> PathBuf {
    if let Some(explicit) = std::env::var_os("CELCRAFT_ISNET_ONNX") {
        return PathBuf::from(explicit);
    }
    let mut path = if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        PathBuf::from(local)
    } else if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home).join(".cache")
    } else {
        PathBuf::from(".")
    };
    path.push("CelCraft");
    path.push("models");
    path.push("isnetis.onnx");
    path
}

/// Run ISNet. `rgba` is tightly packed RGBA8. The mask matches `width` x `height`.
pub fn isnet_mask(rgba: &[u8], width: u32, height: u32, model: &Path) -> Result<Vec<u8>, String> {
    let width = width.max(1);
    let height = height.max(1);
    let count = (width as usize).saturating_mul(height as usize);
    if rgba.len() < count.saturating_mul(4) {
        return Err("rgba buffer is shorter than width * height".into());
    }
    if !model.is_file() {
        return Err(format!("ISNet weights not found at {}", model.display()));
    }
    let packed = letterbox(rgba, width, height);
    let input = tract_ndarray::Array4::from_shape_vec((1, 3, NET, NET), packed)
        .map_err(|err| err.to_string())?;
    let square = with_plan(model, input)?;
    unletterbox(&square, width, height)
}

fn with_plan(model: &Path, input: tract_ndarray::Array4<f32>) -> Result<Vec<f32>, String> {
    CACHE.with(|slot| {
        let mut slot = slot.borrow_mut();
        let reusable = slot.as_ref().is_some_and(|cached| cached.path == model);
        if !reusable {
            let plan = load_plan(model)?;
            *slot = Some(Cache {
                path: model.to_path_buf(),
                plan,
            });
        }
        let plan = &slot
            .as_ref()
            .ok_or_else(|| "ISNet plan was not loaded".to_string())?
            .plan;
        run_plan(plan, input)
    })
}

fn load_plan(model: &Path) -> Result<Plan, String> {
    let mut parsed = tract_onnx::onnx()
        .model_for_path(model)
        .map_err(|err| format!("ISNet ONNX did not load: {err}"))?;
    let fact = InferenceFact::dt_shape(f32::datum_type(), tvec!(1usize, 3, NET, NET));
    parsed
        .set_input_fact(0, fact)
        .map_err(|err| format!("ISNet input shape was rejected: {err}"))?;
    parsed
        .into_optimized()
        .and_then(|typed| typed.into_runnable())
        .map_err(|err| format!("ISNet graph did not compile: {err}"))
}

fn run_plan(plan: &Plan, input: tract_ndarray::Array4<f32>) -> Result<Vec<f32>, String> {
    let outputs = plan
        .run(tvec!(Tensor::from(input).into()))
        .map_err(|err| format!("ISNet inference failed: {err}"))?;
    let mut chosen: Option<Vec<f32>> = None;
    for tensor in &outputs {
        let Ok(view) = tensor.to_plain_array_view::<f32>() else {
            continue;
        };
        let Some(slice) = view.as_slice() else {
            continue;
        };
        if slice.len() == NET * NET {
            // ISNet's final mask is the last full-resolution output.
            chosen = Some(slice.to_vec());
        } else if chosen
            .as_ref()
            .is_none_or(|current| current.len() != NET * NET && slice.len() > current.len())
        {
            chosen = Some(slice.to_vec());
        }
    }
    chosen.ok_or_else(|| "ISNet returned no float mask".to_string())
}

/// Fit the still inside the 1024 square. Returns NCHW floats in 0..1.
fn letterbox(rgba: &[u8], width: u32, height: u32) -> Vec<f32> {
    let (cw, ch, pad_x, pad_y) = content_box(width, height);
    let mut nchw = vec![0f32; 3 * NET * NET];
    for y in 0..ch {
        for x in 0..cw {
            let sx = (x as f32 + 0.5) * width as f32 / cw as f32 - 0.5;
            let sy = (y as f32 + 0.5) * height as f32 / ch as f32 - 0.5;
            let rgb = sample_rgb(rgba, width, height, sx, sy);
            let dx = pad_x + x;
            let dy = pad_y + y;
            let at = dy * NET + dx;
            if let Some(slot) = nchw.get_mut(at) {
                *slot = rgb[0];
            }
            if let Some(slot) = nchw.get_mut(NET * NET + at) {
                *slot = rgb[1];
            }
            if let Some(slot) = nchw.get_mut(2 * NET * NET + at) {
                *slot = rgb[2];
            }
        }
    }
    nchw
}

fn content_box(width: u32, height: u32) -> (usize, usize, usize, usize) {
    let width = width.max(1) as usize;
    let height = height.max(1) as usize;
    let (cw, ch) = if height > width {
        let cw = (NET * width / height).clamp(1, NET);
        (cw, NET)
    } else {
        let ch = (NET * height / width).clamp(1, NET);
        (NET, ch)
    };
    let pad_x = (NET - cw) / 2;
    let pad_y = (NET - ch) / 2;
    (cw, ch, pad_x, pad_y)
}

fn sample_rgb(src: &[u8], width: u32, height: u32, x: f32, y: f32) -> [f32; 3] {
    let max_x = width.saturating_sub(1) as f32;
    let max_y = height.saturating_sub(1) as f32;
    let x = x.clamp(0.0, max_x);
    let y = y.clamp(0.0, max_y);
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = x0.saturating_add(1).min(width.saturating_sub(1));
    let y1 = y0.saturating_add(1).min(height.saturating_sub(1));
    let tx = x - x0 as f32;
    let ty = y - y0 as f32;
    let c00 = rgb_at(src, width, x0, y0);
    let c10 = rgb_at(src, width, x1, y0);
    let c01 = rgb_at(src, width, x0, y1);
    let c11 = rgb_at(src, width, x1, y1);
    let mut out = [0f32; 3];
    for channel in 0..3 {
        let top = c00[channel] * (1.0 - tx) + c10[channel] * tx;
        let bot = c01[channel] * (1.0 - tx) + c11[channel] * tx;
        out[channel] = (top * (1.0 - ty) + bot * ty) / 255.0;
    }
    out
}

fn rgb_at(src: &[u8], width: u32, x: u32, y: u32) -> [f32; 3] {
    let index = (y as usize)
        .saturating_mul(width as usize)
        .saturating_add(x as usize)
        .saturating_mul(4);
    [
        src.get(index).copied().unwrap_or(0) as f32,
        src.get(index + 1).copied().unwrap_or(0) as f32,
        src.get(index + 2).copied().unwrap_or(0) as f32,
    ]
}

fn unletterbox(square: &[f32], width: u32, height: u32) -> Result<Vec<u8>, String> {
    if square.len() < NET * NET {
        return Err(format!(
            "ISNet mask has {} values, expected {}",
            square.len(),
            NET * NET
        ));
    }
    let (cw, ch, pad_x, pad_y) = content_box(width, height);
    let dw = width.max(1);
    let dh = height.max(1);
    let mut mask = vec![0u8; (dw as usize).saturating_mul(dh as usize)];
    let peak = square
        .iter()
        .take(NET * NET)
        .copied()
        .fold(f32::MIN, f32::max);
    let mut figure = 0usize;
    for y in 0..dh {
        for x in 0..dw {
            let sx = (x as f32 + 0.5) * cw as f32 / dw as f32 - 0.5;
            let sy = (y as f32 + 0.5) * ch as f32 / dh as f32 - 0.5;
            let value = sample_gray(square, cw, ch, pad_x, pad_y, sx, sy);
            let byte = if value >= THRESHOLD { 255 } else { 0 };
            if byte == 255 {
                figure = figure.saturating_add(1);
            }
            let index = (y as usize)
                .saturating_mul(dw as usize)
                .saturating_add(x as usize);
            if let Some(slot) = mask.get_mut(index) {
                *slot = byte;
            }
        }
    }
    if figure == 0 {
        return Err(format!(
            "ISNet returned an empty figure (mask peak {peak:.4})"
        ));
    }
    Ok(mask)
}

fn sample_gray(
    square: &[f32],
    cw: usize,
    ch: usize,
    pad_x: usize,
    pad_y: usize,
    x: f32,
    y: f32,
) -> f32 {
    let max_x = cw.saturating_sub(1) as f32;
    let max_y = ch.saturating_sub(1) as f32;
    let x = x.clamp(0.0, max_x);
    let y = y.clamp(0.0, max_y);
    let x0 = x.floor() as usize;
    let y0 = y.floor() as usize;
    let x1 = x0.saturating_add(1).min(cw.saturating_sub(1));
    let y1 = y0.saturating_add(1).min(ch.saturating_sub(1));
    let tx = x - x0 as f32;
    let ty = y - y0 as f32;
    let at = |px: usize, py: usize| -> f32 {
        let index = (pad_y + py) * NET + pad_x + px;
        square.get(index).copied().unwrap_or(0.0)
    };
    let top = at(x0, y0) * (1.0 - tx) + at(x1, y0) * tx;
    let bot = at(x0, y1) * (1.0 - tx) + at(x1, y1) * tx;
    top * (1.0 - ty) + bot * ty
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn missing_weights_are_an_error() {
        let rgba = vec![0u8; 8 * 8 * 4];
        let err = isnet_mask(&rgba, 8, 8, Path::new("missing-isnet.onnx")).expect_err("missing");
        assert!(err.contains("not found"));
    }

    #[test]
    fn weights_path_ends_at_the_onnx_file() {
        let path = isnet_weights_path();
        assert_eq!(
            path.file_name().and_then(|name| name.to_str()),
            Some("isnetis.onnx")
        );
    }
}
