//! ToonOut ONNX runner (BiRefNet fine-tune, Muratori and Seytre).
//!
//! The published graph is `birefnet-toonout-fp16.onnx`: a 1024 square, RGB
//! stretched to that square, ImageNet-normalized, sigmoid mask. Weights stay
//! outside the repo. This module does not download them.
//!
//! DirectML is tried first. If that session does not load, ONNX Runtime's CPU
//! provider is used. The device name is kept for the command result.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use ndarray::Array4;
use ort::session::Session;
use ort::value::TensorRef;

/// Name recorded on the project when this runner built the mask.
pub const TOONOUT_RUNNER: &str = "toonout-onnx";

const NET: usize = 1024;
const THRESHOLD: f32 = 0.5;
const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const STD: [f32; 3] = [0.229, 0.224, 0.225];

struct Cache {
    path: PathBuf,
    device: String,
    session: Session,
}

thread_local! {
    static CACHE: RefCell<Option<Cache>> = const { RefCell::new(None) };
    static LAST_DEVICE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Device used by the most recent [`toonout_mask`] on this thread.
/// Empty when that call was not ToonOut.
pub fn last_toonout_device() -> String {
    LAST_DEVICE.with(|slot| slot.borrow().clone())
}

pub fn clear_toonout_device() {
    LAST_DEVICE.with(|slot| slot.borrow_mut().clear());
}

/// Where a one-time download of `birefnet-toonout-fp16.onnx` is read from.
///
/// `CELCRAFT_TOONOUT_ONNX` wins. Otherwise the file is
/// `%LOCALAPPDATA%\CelCraft\models\birefnet-toonout-fp16.onnx`.
pub fn toonout_weights_path() -> PathBuf {
    if let Some(explicit) = std::env::var_os("CELCRAFT_TOONOUT_ONNX") {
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
    path.push("birefnet-toonout-fp16.onnx");
    path
}

/// Run ToonOut. `rgba` is tightly packed RGBA8. The mask matches `width` x `height`.
pub fn toonout_mask(rgba: &[u8], width: u32, height: u32, model: &Path) -> Result<Vec<u8>, String> {
    let width = width.max(1);
    let height = height.max(1);
    let count = (width as usize).saturating_mul(height as usize);
    if rgba.len() < count.saturating_mul(4) {
        return Err("rgba buffer is shorter than width * height".into());
    }
    if !model.is_file() {
        return Err(format!("ToonOut weights not found at {}", model.display()));
    }
    let packed = stretch_imagenet(rgba, width, height);
    let input = Array4::from_shape_vec((1, 3, NET, NET), packed).map_err(|err| err.to_string())?;
    let square = with_session(model, &input)?;
    let mask = resize_mask(&square, width, height);
    let peak = mask.iter().copied().fold(0.0f32, f32::max);
    if peak < THRESHOLD {
        return Err(format!(
            "ToonOut returned an empty figure (mask peak {peak:.3})"
        ));
    }
    Ok(mask
        .into_iter()
        .map(|value| if value >= THRESHOLD { 255 } else { 0 })
        .collect())
}

fn with_session(model: &Path, input: &Array4<f32>) -> Result<Vec<f32>, String> {
    CACHE.with(|slot| {
        let mut slot = slot.borrow_mut();
        let reusable = slot.as_ref().is_some_and(|cached| cached.path == model);
        if !reusable {
            let (session, device) = load_session(model)?;
            *slot = Some(Cache {
                path: model.to_path_buf(),
                device,
                session,
            });
        }
        let cache = slot
            .as_mut()
            .ok_or_else(|| "ToonOut session was not loaded".to_string())?;
        LAST_DEVICE.with(|device| *device.borrow_mut() = cache.device.clone());
        run_session(&mut cache.session, input)
    })
}

fn load_session(model: &Path) -> Result<(Session, String), String> {
    let env = ort::init()
        .with_name("celcraft-toonout")
        .with_telemetry(false)
        .build()
        .map_err(|err| format!("ONNX Runtime did not start: {err}"))?;
    #[cfg(windows)]
    {
        let directml = (|| {
            let mut builder = Session::builder(&env)?
                .with_execution_providers([ort::ep::DirectML::default().build()])?;
            builder.commit_from_file(model)
        })();
        if let Ok(session) = directml {
            return Ok((session, "directml".into()));
        }
    }
    let mut builder =
        Session::builder(&env).map_err(|err| format!("ToonOut ONNX did not load: {err}"))?;
    let session = builder
        .commit_from_file(model)
        .map_err(|err| format!("ToonOut ONNX did not load: {err}"))?;
    Ok((session, "cpu".into()))
}

fn run_session(session: &mut Session, input: &Array4<f32>) -> Result<Vec<f32>, String> {
    let tensor = TensorRef::from_array_view(input).map_err(|err| err.to_string())?;
    let outputs = session
        .run(ort::inputs!["image" => tensor])
        .map_err(|err| format!("ToonOut inference failed: {err}"))?;
    let output = if outputs.contains_key("mask") {
        outputs.get("mask")
    } else if outputs.len() > 0 {
        Some(&outputs[0])
    } else {
        None
    }
    .ok_or_else(|| "ToonOut returned no outputs".to_string())?;
    let (_shape, data) = output
        .try_extract_tensor::<f32>()
        .map_err(|err| format!("ToonOut mask was not f32: {err}"))?;
    if data.len() != NET * NET {
        return Err(format!(
            "ToonOut mask length {} was not {}",
            data.len(),
            NET * NET
        ));
    }
    Ok(data.to_vec())
}

fn stretch_imagenet(rgba: &[u8], width: u32, height: u32) -> Vec<f32> {
    let mut nchw = vec![0f32; 3 * NET * NET];
    for y in 0..NET {
        for x in 0..NET {
            let sx = (x as f32 + 0.5) * width as f32 / NET as f32 - 0.5;
            let sy = (y as f32 + 0.5) * height as f32 / NET as f32 - 0.5;
            let rgb = sample_rgb(rgba, width, height, sx, sy);
            let at = y * NET + x;
            if let Some(slot) = nchw.get_mut(at) {
                *slot = (rgb[0] / 255.0 - MEAN[0]) / STD[0];
            }
            if let Some(slot) = nchw.get_mut(NET * NET + at) {
                *slot = (rgb[1] / 255.0 - MEAN[1]) / STD[1];
            }
            if let Some(slot) = nchw.get_mut(2 * NET * NET + at) {
                *slot = (rgb[2] / 255.0 - MEAN[2]) / STD[2];
            }
        }
    }
    nchw
}

fn resize_mask(mask: &[f32], width: u32, height: u32) -> Vec<f32> {
    let mut out = vec![0f32; (width as usize).saturating_mul(height as usize)];
    for y in 0..height as usize {
        for x in 0..width as usize {
            let sx = (x as f32 + 0.5) * NET as f32 / width as f32 - 0.5;
            let sy = (y as f32 + 0.5) * NET as f32 / height as f32 - 0.5;
            if let Some(slot) = out.get_mut(y * width as usize + x) {
                *slot = sample_mask(mask, sx, sy);
            }
        }
    }
    out
}

fn sample_rgb(rgba: &[u8], width: u32, height: u32, x: f32, y: f32) -> [f32; 3] {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let tx = x - x0 as f32;
    let ty = y - y0 as f32;
    let c00 = pixel(rgba, width, height, x0, y0);
    let c10 = pixel(rgba, width, height, x0 + 1, y0);
    let c01 = pixel(rgba, width, height, x0, y0 + 1);
    let c11 = pixel(rgba, width, height, x0 + 1, y0 + 1);
    let mut rgb = [0.0; 3];
    for channel in 0..3 {
        let top = c00[channel] * (1.0 - tx) + c10[channel] * tx;
        let bottom = c01[channel] * (1.0 - tx) + c11[channel] * tx;
        rgb[channel] = top * (1.0 - ty) + bottom * ty;
    }
    rgb
}

fn pixel(rgba: &[u8], width: u32, height: u32, x: i32, y: i32) -> [f32; 3] {
    if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
        return [0.0, 0.0, 0.0];
    }
    let offset = ((y as usize) * (width as usize) + x as usize).saturating_mul(4);
    [
        rgba.get(offset).copied().unwrap_or(0) as f32,
        rgba.get(offset + 1).copied().unwrap_or(0) as f32,
        rgba.get(offset + 2).copied().unwrap_or(0) as f32,
    ]
}

fn sample_mask(mask: &[f32], x: f32, y: f32) -> f32 {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let tx = x - x0 as f32;
    let ty = y - y0 as f32;
    let at = |px: i32, py: i32| -> f32 {
        if px < 0 || py < 0 || px >= NET as i32 || py >= NET as i32 {
            return 0.0;
        }
        mask.get(py as usize * NET + px as usize)
            .copied()
            .unwrap_or(0.0)
    };
    let top = at(x0, y0) * (1.0 - tx) + at(x0 + 1, y0) * tx;
    let bottom = at(x0, y0 + 1) * (1.0 - tx) + at(x0 + 1, y0 + 1) * tx;
    top * (1.0 - ty) + bottom * ty
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn missing_weights_are_an_error() {
        let rgba = vec![0u8; 8 * 8 * 4];
        let err = toonout_mask(&rgba, 8, 8, Path::new("missing-toonout.onnx"))
            .expect_err("missing weights");
        assert!(err.contains("not found"), "{err}");
    }

    #[test]
    fn default_path_names_the_published_file() {
        let path = toonout_weights_path();
        assert_eq!(
            path.file_name().and_then(|name| name.to_str()),
            Some("birefnet-toonout-fp16.onnx")
        );
    }
}
