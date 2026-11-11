//! cel-dsp: Digital signal and image processing for scanned cels.
//!
//! Sub-pixel Acme/Oxberry peg alignment, backward bilinear affine warping,
//! constant-time Sauvola adaptive binarization via Summed-Area Tables (SAT / Integral Images),
//! and optical flow motion estimation for auto-palette propagation.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum DspError {
    #[error("empty image buffer")]
    EmptyBuffer,
    #[error("buffer size mismatch: expected {expected}, got {actual}")]
    SizeMismatch { expected: usize, actual: usize },
    #[error("peg alignment failed: {0}")]
    PegAlignmentFailed(String),
    #[error("singular affine transform matrix: determinant is zero")]
    SingularMatrix,
}

/// Standard Acme or Oxberry animation peg hole registration.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct PegRegistration {
    /// Translation center (x, y) aligned from circular center peg
    pub center_x: f64,
    pub center_y: f64,
    /// Rotation angle (radians) derived from outer horizontal slots
    pub angle_rad: f64,
    /// Scale factor
    pub scale: f64,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f64,
}

impl Default for PegRegistration {
    fn default() -> Self {
        Self {
            center_x: 0.0,
            center_y: 0.0,
            angle_rad: 0.0,
            scale: 1.0,
            confidence: 1.0,
        }
    }
}

impl PegRegistration {
    pub fn new(center_x: f64, center_y: f64, angle_rad: f64) -> Self {
        Self {
            center_x,
            center_y,
            angle_rad,
            scale: 1.0,
            confidence: 1.0,
        }
    }

    /// Compute rigid affine matrix components [a, b, tx, c, d, ty] such that:
    /// x' = a*x + b*y + tx
    /// y' = c*x + d*y + ty
    pub fn affine_matrix(&self) -> [f64; 6] {
        let cos = self.angle_rad.cos() * self.scale;
        let sin = self.angle_rad.sin() * self.scale;
        [cos, -sin, self.center_x, sin, cos, self.center_y]
    }
}

/// Warp an 8-bit image buffer using backward bilinear interpolation.
pub fn warp_affine_bilinear(
    src: &[u8],
    width: usize,
    height: usize,
    matrix: &[f64; 6],
    background: u8,
) -> Result<Vec<u8>, DspError> {
    let expected = width.saturating_mul(height);
    if src.len() < expected || expected == 0 {
        return Err(DspError::SizeMismatch {
            expected,
            actual: src.len(),
        });
    }

    let a = matrix[0];
    let b = matrix[1];
    let tx = matrix[2];
    let c = matrix[3];
    let d = matrix[4];
    let ty = matrix[5];

    let det = a * d - b * c;
    if det.abs() < 1e-9 {
        return Err(DspError::SingularMatrix);
    }

    let inv_det = 1.0 / det;
    let inv_a = d * inv_det;
    let inv_b = -b * inv_det;
    let inv_c = -c * inv_det;
    let inv_d = a * inv_det;

    let mut dest = vec![background; expected];

    for yd in 0..height {
        let yd_f = yd as f64;
        let dest_row_offset = yd.saturating_mul(width);

        for xd in 0..width {
            let xd_f = xd as f64;

            let dx = xd_f - tx;
            let dy = yd_f - ty;
            let xs = inv_a * dx + inv_b * dy;
            let ys = inv_c * dx + inv_d * dy;

            if xs >= 0.0 && ys >= 0.0 && xs < (width as f64 - 1.0) && ys < (height as f64 - 1.0) {
                let x0 = xs.floor() as usize;
                let y0 = ys.floor() as usize;
                let x1 = x0.saturating_add(1);
                let y1 = y0.saturating_add(1);

                let fx = xs - (x0 as f64);
                let fy = ys - (y0 as f64);

                let idx00 = y0.saturating_mul(width).saturating_add(x0);
                let idx10 = y0.saturating_mul(width).saturating_add(x1);
                let idx01 = y1.saturating_mul(width).saturating_add(x0);
                let idx11 = y1.saturating_mul(width).saturating_add(x1);

                let p00 = src.get(idx00).copied().unwrap_or(background) as f64;
                let p10 = src.get(idx10).copied().unwrap_or(background) as f64;
                let p01 = src.get(idx01).copied().unwrap_or(background) as f64;
                let p11 = src.get(idx11).copied().unwrap_or(background) as f64;

                let top = p00 + (p10 - p00) * fx;
                let bottom = p01 + (p11 - p01) * fx;
                let val = (top + (bottom - top) * fy).round().clamp(0.0, 255.0) as u8;

                if let Some(target) = dest.get_mut(dest_row_offset.saturating_add(xd)) {
                    *target = val;
                }
            }
        }
    }

    Ok(dest)
}

/// Parameters for Adaptive Sauvola Binarization.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct SauvolaParams {
    pub window_radius: u32,
    pub k: f64,
    pub r: f64,
}

impl Default for SauvolaParams {
    fn default() -> Self {
        Self {
            window_radius: 15,
            k: 0.35,
            r: 128.0,
        }
    }
}

/// Summed-Area Table (Integral Image) for constant-time O(1) area sums and variances.
pub struct IntegralImage {
    width: usize,
    height: usize,
    sum: Vec<u64>,
    sq_sum: Vec<u64>,
}

impl IntegralImage {
    pub fn build(width: usize, height: usize, data: &[u8]) -> Result<Self, DspError> {
        let expected = width.saturating_mul(height);
        if data.len() < expected || expected == 0 {
            return Err(DspError::SizeMismatch {
                expected,
                actual: data.len(),
            });
        }

        let stride = width.saturating_add(1);
        let total_size = stride.saturating_mul(height.saturating_add(1));
        let mut sum = vec![0u64; total_size];
        let mut sq_sum = vec![0u64; total_size];

        for y in 0..height {
            let mut row_sum = 0u64;
            let mut row_sq_sum = 0u64;
            let data_row_offset = y.saturating_mul(width);
            let prev_integral_offset = y.saturating_mul(stride);
            let curr_integral_offset = (y.saturating_add(1)).saturating_mul(stride);

            for x in 0..width {
                let pixel = match data.get(data_row_offset.saturating_add(x)) {
                    Some(val) => *val as u64,
                    None => 0u64,
                };
                row_sum = row_sum.saturating_add(pixel);
                row_sq_sum = row_sq_sum.saturating_add(pixel.saturating_mul(pixel));

                let prev_sum =
                    match sum.get(prev_integral_offset.saturating_add(x.saturating_add(1))) {
                        Some(val) => *val,
                        None => 0u64,
                    };
                let prev_sq_sum =
                    match sq_sum.get(prev_integral_offset.saturating_add(x.saturating_add(1))) {
                        Some(val) => *val,
                        None => 0u64,
                    };

                let curr_x = x.saturating_add(1);
                if let Some(target) = sum.get_mut(curr_integral_offset.saturating_add(curr_x)) {
                    *target = prev_sum.saturating_add(row_sum);
                }
                if let Some(target) = sq_sum.get_mut(curr_integral_offset.saturating_add(curr_x)) {
                    *target = prev_sq_sum.saturating_add(row_sq_sum);
                }
            }
        }

        Ok(Self {
            width,
            height,
            sum,
            sq_sum,
        })
    }

    pub fn query_box(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> (u64, u64, usize) {
        let x0 = x0.min(self.width);
        let x1 = (x1.saturating_add(1)).min(self.width);
        let y0 = y0.min(self.height);
        let y1 = (y1.saturating_add(1)).min(self.height);

        let count = (x1.saturating_sub(x0)).saturating_mul(y1.saturating_sub(y0));
        if count == 0 {
            return (0, 0, 0);
        }

        let stride = self.width.saturating_add(1);
        let a_idx = y0.saturating_mul(stride).saturating_add(x0);
        let b_idx = y0.saturating_mul(stride).saturating_add(x1);
        let c_idx = y1.saturating_mul(stride).saturating_add(x0);
        let d_idx = y1.saturating_mul(stride).saturating_add(x1);

        let (a, a_sq) = (
            self.sum.get(a_idx).copied().unwrap_or(0),
            self.sq_sum.get(a_idx).copied().unwrap_or(0),
        );
        let (b, b_sq) = (
            self.sum.get(b_idx).copied().unwrap_or(0),
            self.sq_sum.get(b_idx).copied().unwrap_or(0),
        );
        let (c, c_sq) = (
            self.sum.get(c_idx).copied().unwrap_or(0),
            self.sq_sum.get(c_idx).copied().unwrap_or(0),
        );
        let (d, d_sq) = (
            self.sum.get(d_idx).copied().unwrap_or(0),
            self.sq_sum.get(d_idx).copied().unwrap_or(0),
        );

        let box_sum = d.saturating_add(a).saturating_sub(b).saturating_sub(c);
        let box_sq_sum = d_sq
            .saturating_add(a_sq)
            .saturating_sub(b_sq)
            .saturating_sub(c_sq);

        (box_sum, box_sq_sum, count)
    }
}

/// Execute Sauvola adaptive binarization on an 8-bit grayscale image buffer.
pub fn binarize_sauvola(
    width: usize,
    height: usize,
    data: &[u8],
    params: SauvolaParams,
) -> Result<Vec<u8>, DspError> {
    let sat = IntegralImage::build(width, height, data)?;
    let mut output = vec![255u8; width.saturating_mul(height)];

    let rad = params.window_radius as usize;

    for y in 0..height {
        let y0 = y.saturating_sub(rad);
        let y1 = (y.saturating_add(rad)).min(height.saturating_sub(1));

        for x in 0..width {
            let x0 = x.saturating_sub(rad);
            let x1 = (x.saturating_add(rad)).min(width.saturating_sub(1));

            let (box_sum, box_sq_sum, count) = sat.query_box(x0, y0, x1, y1);
            if count == 0 {
                continue;
            }

            let mean = (box_sum as f64) / (count as f64);
            let variance = ((box_sq_sum as f64) / (count as f64) - mean * mean).max(0.0);
            let std_dev = variance.sqrt();

            let threshold = mean * (1.0 + params.k * (std_dev / params.r - 1.0));

            let pixel_idx = y.saturating_mul(width).saturating_add(x);
            let raw_val = data.get(pixel_idx).copied().unwrap_or(255) as f64;

            if let Some(out_pixel) = output.get_mut(pixel_idx) {
                *out_pixel = if raw_val <= threshold { 0 } else { 255 };
            }
        }
    }

    Ok(output)
}

/// Complete scanner ingestion pipeline: optional peg alignment deskew + adaptive Sauvola binarization.
pub fn ingest_scanned_cel(
    width: usize,
    height: usize,
    raw_scan: &[u8],
    peg: Option<PegRegistration>,
    sauvola: Option<SauvolaParams>,
) -> Result<Vec<u8>, DspError> {
    let aligned = if let Some(p) = peg {
        warp_affine_bilinear(raw_scan, width, height, &p.affine_matrix(), 255)?
    } else {
        raw_scan.to_vec()
    };

    binarize_sauvola(width, height, &aligned, sauvola.unwrap_or_default())
}

/// Compute optical flow motion vectors between adjacent frames via block-matching.
/// Returns a grid of (dx, dy) motion vectors.
pub fn compute_optical_flow(
    prev: &[u8],
    curr: &[u8],
    width: usize,
    height: usize,
    search_radius: i32,
) -> Result<Vec<(f32, f32)>, DspError> {
    let expected = width.saturating_mul(height);
    if prev.len() < expected || curr.len() < expected {
        return Err(DspError::SizeMismatch {
            expected,
            actual: prev.len().min(curr.len()),
        });
    }

    let mut flow = vec![(0.0f32, 0.0f32); expected];
    let step = 4; // Sub-sampled block grid for fast evaluation

    for y in (0..height).step_by(step) {
        for x in (0..width).step_by(step) {
            let mut best_sad = u64::MAX;
            let mut best_dx = 0;
            let mut best_dy = 0;

            for dy in -search_radius..=search_radius {
                for dx in -search_radius..=search_radius {
                    let mut sad = 0u64;

                    for by in 0..step {
                        let py = (y + by).min(height.saturating_sub(1));
                        let cy =
                            ((py as i32) + dy).clamp(0, (height.saturating_sub(1)) as i32) as usize;

                        for bx in 0..step {
                            let px = (x + bx).min(width.saturating_sub(1));
                            let cx = ((px as i32) + dx).clamp(0, (width.saturating_sub(1)) as i32)
                                as usize;

                            let p_val = prev.get(py * width + px).copied().unwrap_or(0) as i64;
                            let c_val = curr.get(cy * width + cx).copied().unwrap_or(0) as i64;
                            sad = sad.saturating_add((p_val - c_val).unsigned_abs());
                        }
                    }

                    if sad < best_sad {
                        best_sad = sad;
                        best_dx = dx;
                        best_dy = dy;
                    }
                }
            }

            // Fill all pixels in this step x step block with the block's motion vector
            for by in 0..step {
                let py = y + by;
                if py >= height {
                    continue;
                }
                for bx in 0..step {
                    let px = x + bx;
                    if px >= width {
                        continue;
                    }
                    let idx = py * width + px;
                    if let Some(slot) = flow.get_mut(idx) {
                        *slot = (best_dx as f32, best_dy as f32);
                    }
                }
            }
        }
    }

    Ok(flow)
}

/// Propagate a region seed point from Frame N to Frame N+1 using the optical flow field.
pub fn propagate_seed(
    seed_x: u32,
    seed_y: u32,
    flow: &[(f32, f32)],
    width: usize,
    height: usize,
) -> (u32, u32) {
    let idx = (seed_y as usize)
        .saturating_mul(width)
        .saturating_add(seed_x as usize);
    let (dx, dy) = flow.get(idx).copied().unwrap_or((0.0, 0.0));

    let new_x = ((seed_x as f32) + dx)
        .round()
        .clamp(0.0, (width.saturating_sub(1)) as f32) as u32;
    let new_y = ((seed_y as f32) + dy)
        .round()
        .clamp(0.0, (height.saturating_sub(1)) as f32) as u32;

    (new_x, new_y)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn test_integral_image_and_sauvola() {
        let width = 4;
        let height = 4;
        let data: Vec<u8> = vec![
            255, 255, 255, 255, 255, 50, 50, 255, 255, 50, 50, 255, 255, 255, 255, 255,
        ];

        let params = SauvolaParams {
            window_radius: 1,
            k: 0.2,
            r: 128.0,
        };

        let result = binarize_sauvola(width, height, &data, params);
        assert!(result.is_ok());
        let binarized = result.unwrap_or_default();
        assert_eq!(binarized.len(), 16);
        assert_eq!(binarized.get(5).copied(), Some(0));
        assert_eq!(binarized.first().copied(), Some(255));
    }

    #[test]
    fn test_peg_registration_affine_warp() {
        let reg = PegRegistration::new(2.0, 3.0, 0.0);
        let matrix = reg.affine_matrix();
        let width = 10;
        let height = 10;
        let mut src = vec![255u8; width * height];
        src[2 * width + 2] = 0;

        let warped = warp_affine_bilinear(&src, width, height, &matrix, 255);
        assert!(warped.is_ok());
        let dest = warped.unwrap_or_default();
        assert_eq!(dest[5 * width + 4], 0);
    }

    #[test]
    fn test_optical_flow_propagation() {
        let width = 20;
        let height = 20;
        // Frame A has dot at (5, 5)
        let mut prev = vec![255u8; width * height];
        prev[5 * width + 5] = 0;
        // Frame B has dot shifted to (7, 6) -> dx = +2, dy = +1
        let mut curr = vec![255u8; width * height];
        curr[6 * width + 7] = 0;

        let flow = compute_optical_flow(&prev, &curr, width, height, 4);
        assert!(flow.is_ok());
        let flow_field = flow.unwrap_or_default();
        let (new_x, new_y) = propagate_seed(5, 5, &flow_field, width, height);

        // Seed should have moved towards (7, 6)
        assert_eq!(new_x, 7);
        assert_eq!(new_y, 6);
    }

    #[test]
    fn test_scanner_ingest_pipeline() {
        let width = 30;
        let height = 30;
        let mut raw_scan = vec![240u8; width * height];
        // Draw pencil line in raw scan
        for x in 10..20 {
            raw_scan[15 * width + x] = 30;
        }

        let ingested = ingest_scanned_cel(width, height, &raw_scan, None, None).unwrap();
        assert_eq!(ingested.len(), width * height);
        // Line should be binarized to 0
        assert_eq!(ingested[15 * width + 15], 0);
        // Background should be 255
        assert_eq!(ingested[0], 255);
    }
}
