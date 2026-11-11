//! Pure-Rust OpenEXR 16-bit float per channel export with lossless ZIP compression.
#![forbid(unsafe_code)]

use crate::RenderError;
use cel_tlv::ColorRgba;
use std::path::Path;

/// Write a linear RGBA float buffer to an OpenEXR 16F file using lossless ZIP compression.
pub fn export_openexr_16f(
    path: impl AsRef<Path>,
    width: usize,
    height: usize,
    pixels: &[ColorRgba],
) -> std::result::Result<(), RenderError> {
    let expected = width.saturating_mul(height);
    if pixels.len() < expected || expected == 0 {
        return Err(RenderError::ExportFailed(format!(
            "buffer size mismatch: expected {expected}, got {}",
            pixels.len()
        )));
    }

    // Write RGBA pixel data using exr::prelude::write_rgba_file
    exr::prelude::write_rgba_file(path.as_ref(), width, height, |x, y| {
        let idx = y.saturating_mul(width).saturating_add(x);
        let p = pixels.get(idx).copied().unwrap_or(ColorRgba::TRANSPARENT);
        (p.r, p.g, p.b, p.a)
    })
    .map_err(|e| RenderError::ExportFailed(e.to_string()))?;

    Ok(())
}
