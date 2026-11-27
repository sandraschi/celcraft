//! Click-prompted interactive cutout refinement (zero external weights).
//!
//! Refines any existing figure mask (`foreground-v1`, `isnet-onnx`, `toonout-onnx`, or empty)
//! using positive (include) and negative (exclude) seed clicks with color-affinity BFS.
#![forbid(unsafe_code)]

use std::collections::VecDeque;

/// Refine a binary figure mask (`0` = background, `255` = figure) using positive and negative clicks.
///
/// - Each `positive` click `(x, y)` grows a connected color-similar region into the mask (`255`).
/// - Each `negative` click `(x, y)` carves a connected color-similar region out of the mask (`0`).
/// - `tolerance` is the Euclidean RGB distance threshold (clamped to `5.0..=180.0`, default `42.0`).
pub fn refine_mask_with_clicks(
    rgba: &[u8],
    width: u32,
    height: u32,
    initial_mask: &[u8],
    positive: &[(u32, u32)],
    negative: &[(u32, u32)],
    tolerance: f32,
) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let total = w.saturating_mul(h);
    let mut mask = if initial_mask.len() == total {
        initial_mask.to_vec()
    } else {
        vec![0u8; total]
    };
    if total == 0 || rgba.len() < total.saturating_mul(4) {
        return mask;
    }
    let tol = tolerance.clamp(5.0, 180.0);
    let tol_sq = tol * tol;

    for &(sx, sy) in positive {
        flood_region(rgba, w, h, &mut mask, sx as usize, sy as usize, tol_sq, 255);
    }
    for &(sx, sy) in negative {
        flood_region(rgba, w, h, &mut mask, sx as usize, sy as usize, tol_sq, 0);
    }
    mask
}

#[allow(clippy::too_many_arguments)]
fn flood_region(
    rgba: &[u8],
    w: usize,
    h: usize,
    mask: &mut [u8],
    sx: usize,
    sy: usize,
    tol_sq: f32,
    target_val: u8,
) {
    if sx >= w || sy >= h {
        return;
    }
    let seed_idx = sy * w + sx;
    let seed_rgb = pixel_rgb(rgba, seed_idx);
    let mut visited = vec![false; w * h];
    let mut queue = VecDeque::new();
    visited[seed_idx] = true;
    queue.push_back((sx, sy));

    while let Some((x, y)) = queue.pop_front() {
        let idx = y * w + x;
        if let Some(m) = mask.get_mut(idx) {
            *m = target_val;
        }
        let neighbors = [
            (x.wrapping_sub(1), y, x > 0),
            (x + 1, y, x + 1 < w),
            (x, y.wrapping_sub(1), y > 0),
            (x, y + 1, y + 1 < h),
        ];
        for (nx, ny, valid) in neighbors {
            if !valid {
                continue;
            }
            let nidx = ny * w + nx;
            if visited.get(nidx).copied().unwrap_or(true) {
                continue;
            }
            let rgb = pixel_rgb(rgba, nidx);
            let dr = rgb[0] - seed_rgb[0];
            let dg = rgb[1] - seed_rgb[1];
            let db = rgb[2] - seed_rgb[2];
            if dr * dr + dg * dg + db * db <= tol_sq {
                if let Some(v) = visited.get_mut(nidx) {
                    *v = true;
                }
                queue.push_back((nx, ny));
            }
        }
    }
}

fn pixel_rgb(rgba: &[u8], idx: usize) -> [f32; 3] {
    let base = idx.saturating_mul(4);
    [
        rgba.get(base).copied().unwrap_or(0) as f32,
        rgba.get(base + 1).copied().unwrap_or(0) as f32,
        rgba.get(base + 2).copied().unwrap_or(0) as f32,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_click_adds_island_and_negative_click_carves_background() {
        let w = 16u32;
        let h = 16u32;
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let idx = ((y * w + x) * 4) as usize;
                // Left half blue background, right half red figure
                if x < 8 {
                    rgba[idx] = 20;
                    rgba[idx + 1] = 40;
                    rgba[idx + 2] = 200;
                    rgba[idx + 3] = 255;
                } else {
                    rgba[idx] = 220;
                    rgba[idx + 1] = 30;
                    rgba[idx + 2] = 30;
                    rgba[idx + 3] = 255;
                }
            }
        }
        // Start with inverted/wrong mask (all 255 on left, 0 on right)
        let mut init = vec![0u8; (w * h) as usize];
        for y in 0..h {
            for x in 0..8 {
                init[(y * w + x) as usize] = 255;
            }
        }
        let refined = refine_mask_with_clicks(&rgba, w, h, &init, &[(12, 8)], &[(2, 8)], 35.0);
        assert_eq!(refined[(8 * w + 12) as usize], 255);
        assert_eq!(refined[(8 * w + 2) as usize], 0);
    }
}
