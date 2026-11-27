//! Figure mask for a still.
//!
//! The four corners estimate the background. Every pixel that differs from
//! that color is a candidate, and the largest connected candidate is the
//! figure. Anime cels on a flat field separate cleanly. A crowd, or a figure
//! that touches every corner, does not.
//!
//! The mask is `0` or `255`, one byte per pixel, row-major. `RUNNER` names
//! this algorithm. `ISNET_RUNNER` is the SkyTNT ONNX path in `isnet`.
//! `TOONOUT_RUNNER` is the BiRefNet ONNX path in `toonout`.

#![forbid(unsafe_code)]

mod isnet;
pub mod refine;
mod toonout;

pub use isnet::{isnet_mask, isnet_weights_path, ISNET_RUNNER};
pub use refine::refine_mask_with_clicks;
pub use toonout::{
    clear_toonout_device, last_toonout_device, toonout_mask, toonout_weights_path, TOONOUT_RUNNER,
};

/// Name recorded on the project when this runner built the mask.
pub const RUNNER: &str = "foreground-v1";

/// Chebyshev distance from the corner color, above which a pixel is a candidate.
const SEPARATION: i16 = 48;

/// Build a figure mask. `rgba` is tightly packed RGBA8.
pub fn foreground_mask(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let width = width.max(1);
    let height = height.max(1);
    let count = (width as usize).saturating_mul(height as usize);
    if rgba.len() < count.saturating_mul(4) {
        return Err("rgba buffer is shorter than width * height".into());
    }
    if width < 2 || height < 2 {
        return Err("still is too small to separate a figure from its corners".into());
    }
    let bg = corner_color(rgba, width, height);
    let mut candidate = vec![false; count];
    for (i, px) in rgba.chunks(4).enumerate().take(count) {
        let r = px.first().copied().unwrap_or(0);
        let g = px.get(1).copied().unwrap_or(0);
        let b = px.get(2).copied().unwrap_or(0);
        if let Some(slot) = candidate.get_mut(i) {
            *slot = chebyshev(r, g, b, bg) > SEPARATION;
        }
    }
    let figure = largest_component(&candidate, width, height);
    if figure.is_empty() {
        return Err("no figure separated from the corner color".into());
    }
    let mut mask = vec![0u8; count];
    for index in figure {
        if let Some(slot) = mask.get_mut(index) {
            *slot = 255;
        }
    }
    Ok(mask)
}

fn corner_color(rgba: &[u8], width: u32, height: u32) -> [u8; 3] {
    let corners = [
        0usize,
        width.saturating_sub(1) as usize,
        (height.saturating_sub(1) as usize).saturating_mul(width as usize),
        (height.saturating_sub(1) as usize)
            .saturating_mul(width as usize)
            .saturating_add(width.saturating_sub(1) as usize),
    ];
    let mut sum = [0u32; 3];
    for index in corners {
        let o = index.saturating_mul(4);
        sum[0] = sum[0].saturating_add(rgba.get(o).copied().unwrap_or(0) as u32);
        sum[1] = sum[1].saturating_add(rgba.get(o + 1).copied().unwrap_or(0) as u32);
        sum[2] = sum[2].saturating_add(rgba.get(o + 2).copied().unwrap_or(0) as u32);
    }
    [(sum[0] / 4) as u8, (sum[1] / 4) as u8, (sum[2] / 4) as u8]
}

fn chebyshev(r: u8, g: u8, b: u8, bg: [u8; 3]) -> i16 {
    let dr = (r as i16 - bg[0] as i16).abs();
    let dg = (g as i16 - bg[1] as i16).abs();
    let db = (b as i16 - bg[2] as i16).abs();
    dr.max(dg).max(db)
}

fn largest_component(candidate: &[bool], width: u32, height: u32) -> Vec<usize> {
    let w = width as usize;
    let h = height as usize;
    let mut seen = vec![false; candidate.len()];
    let mut best = Vec::new();
    let mut stack = Vec::new();
    for start in 0..candidate.len() {
        if !candidate.get(start).copied().unwrap_or(false)
            || seen.get(start).copied().unwrap_or(true)
        {
            continue;
        }
        stack.clear();
        stack.push(start);
        if let Some(flag) = seen.get_mut(start) {
            *flag = true;
        }
        let mut component = Vec::new();
        while let Some(index) = stack.pop() {
            component.push(index);
            let x = index % w;
            let y = index / w;
            let neighbors = [
                if x > 0 { Some(index - 1) } else { None },
                if x + 1 < w { Some(index + 1) } else { None },
                if y > 0 { Some(index - w) } else { None },
                if y + 1 < h { Some(index + w) } else { None },
            ];
            for next in neighbors.into_iter().flatten() {
                if candidate.get(next).copied().unwrap_or(false)
                    && !seen.get(next).copied().unwrap_or(true)
                {
                    if let Some(flag) = seen.get_mut(next) {
                        *flag = true;
                    }
                    stack.push(next);
                }
            }
        }
        if component.len() > best.len() {
            best = component;
        }
    }
    best
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn red_blob_on_blue_is_the_figure() {
        let (w, h) = (16u32, 12u32);
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        for px in rgba.chunks_mut(4) {
            px[2] = 200;
            px[3] = 255;
        }
        for y in 4..9 {
            for x in 5..12 {
                let o = ((y * w + x) * 4) as usize;
                rgba[o] = 220;
                rgba[o + 1] = 20;
                rgba[o + 2] = 20;
            }
        }
        let mask = foreground_mask(&rgba, w, h).expect("mask");
        assert_eq!(mask[0], 0, "corner stays background");
        let center = (6 * w + 8) as usize;
        assert_eq!(mask[center], 255, "blob center is the figure");
        assert!(mask.iter().filter(|v| **v == 255).count() < (w * h) as usize / 2);
    }

    #[test]
    fn a_flat_field_has_no_figure() {
        let rgba = vec![40u8; 8 * 8 * 4];
        let err = foreground_mask(&rgba, 8, 8).expect_err("flat");
        assert!(err.contains("no figure"));
    }
}
