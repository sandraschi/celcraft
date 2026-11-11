//! cel-dsp: Digital signal and image processing for scanned cels.
//!
//! Sub-pixel Acme/Oxberry peg alignment, constant-time Sauvola adaptive binarization
//! using Summed-Area Tables (SAT / Integral Images), and optical flow estimation.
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
    /// Compute rigid affine matrix components [a, b, c, d, tx, ty].
    pub fn affine_matrix(&self) -> [f64; 6] {
        let cos = self.angle_rad.cos() * self.scale;
        let sin = self.angle_rad.sin() * self.scale;
        [cos, -sin, self.center_x, sin, cos, self.center_y]
    }
}

/// Parameters for Adaptive Sauvola Binarization.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct SauvolaParams {
    /// Local window radius (window width = 2 * radius + 1)
    pub window_radius: u32,
    /// Control factor k (typically 0.2 to 0.5)
    pub k: f64,
    /// Dynamic range of standard deviation (default 128 for 8-bit scans)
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
    /// Build integral images from an 8-bit grayscale buffer.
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

    /// Query window sum in O(1) time: [x0, y0] inclusive to [x1, y1] inclusive.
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
/// Returns 8-bit output: 0 for ink strokes, 255 for paper background.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_integral_image_and_sauvola() {
        let width = 4;
        let height = 4;
        // 4x4 image with a dark line in the middle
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

        // Center pixels should be detected as ink (0)
        assert_eq!(binarized.get(5).copied(), Some(0));
        assert_eq!(binarized.get(6).copied(), Some(0));
        assert_eq!(binarized.get(9).copied(), Some(0));
        assert_eq!(binarized.get(10).copied(), Some(0));

        // Corner pixels should be paper background (255)
        assert_eq!(binarized.first().copied(), Some(255));
        assert_eq!(binarized.get(15).copied(), Some(255));
    }
}
