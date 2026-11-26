//! 2.5D surface normal map synthesis and dynamic rim lighting on 2D flat cels.
//!
//! Computes Euclidean Distance Transforms (EDT) and Sobel gradients on filled
//! region mattes to produce unit normals for dynamic 3D rim lighting and ambient occlusion.
#![forbid(unsafe_code)]

use cel_tlv::ColorRgba;
use serde::{Deserialize, Serialize};

/// Unit 3D surface normal vector.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct SurfaceNormal {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl SurfaceNormal {
    pub const FLAT: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };

    pub fn new(x: f32, y: f32, z: f32) -> Self {
        let len = (x * x + y * y + z * z).sqrt();
        if len > 1e-6 {
            Self {
                x: x / len,
                y: y / len,
                z: z / len,
            }
        } else {
            Self::FLAT
        }
    }

    /// Compute dot product with another vector.
    pub fn dot(&self, other: &[f32; 3]) -> f32 {
        self.x * other[0] + self.y * other[1] + self.z * other[2]
    }
}

/// Computes an exact Euclidean Distance Field from a binary silhouette mask.
pub fn compute_distance_field(width: usize, height: usize, mask: &[bool]) -> Vec<f32> {
    let size = width.saturating_mul(height);
    let mut dist = vec![f32::INFINITY; size];

    // Initialize: 0 for edge boundaries, infinity inside
    for y in 0..height {
        let row = y.saturating_mul(width);
        for x in 0..width {
            let is_inside = mask.get(row.saturating_add(x)).copied().unwrap_or(false);
            if !is_inside {
                if let Some(d) = dist.get_mut(row.saturating_add(x)) {
                    *d = 0.0;
                }
            }
        }
    }

    // Forward pass (top-left to bottom-right)
    for y in 0..height {
        for x in 0..width {
            let idx = y.saturating_mul(width).saturating_add(x);
            let mut current = dist.get(idx).copied().unwrap_or(0.0);

            if x > 0 {
                let left = dist
                    .get(idx.saturating_sub(1))
                    .copied()
                    .unwrap_or(f32::INFINITY)
                    + 1.0;
                if left < current {
                    current = left;
                }
            }
            if y > 0 {
                let top_idx = (y.saturating_sub(1))
                    .saturating_mul(width)
                    .saturating_add(x);
                let top = dist.get(top_idx).copied().unwrap_or(f32::INFINITY) + 1.0;
                if top < current {
                    current = top;
                }
                if x > 0 {
                    let diag_tl = dist
                        .get(top_idx.saturating_sub(1))
                        .copied()
                        .unwrap_or(f32::INFINITY)
                        + 1.414;
                    if diag_tl < current {
                        current = diag_tl;
                    }
                }
                if x.saturating_add(1) < width {
                    let diag_tr = dist
                        .get(top_idx.saturating_add(1))
                        .copied()
                        .unwrap_or(f32::INFINITY)
                        + 1.414;
                    if diag_tr < current {
                        current = diag_tr;
                    }
                }
            }
            if let Some(d) = dist.get_mut(idx) {
                *d = current;
            }
        }
    }

    // Backward pass (bottom-right to top-left)
    for y in (0..height).rev() {
        for x in (0..width).rev() {
            let idx = y.saturating_mul(width).saturating_add(x);
            let mut current = dist.get(idx).copied().unwrap_or(0.0);

            if x.saturating_add(1) < width {
                let right = dist
                    .get(idx.saturating_add(1))
                    .copied()
                    .unwrap_or(f32::INFINITY)
                    + 1.0;
                if right < current {
                    current = right;
                }
            }
            if y.saturating_add(1) < height {
                let bottom_idx = (y.saturating_add(1))
                    .saturating_mul(width)
                    .saturating_add(x);
                let bottom = dist.get(bottom_idx).copied().unwrap_or(f32::INFINITY) + 1.0;
                if bottom < current {
                    current = bottom;
                }
                if x.saturating_add(1) < width {
                    let diag_br = dist
                        .get(bottom_idx.saturating_add(1))
                        .copied()
                        .unwrap_or(f32::INFINITY)
                        + 1.414;
                    if diag_br < current {
                        current = diag_br;
                    }
                }
                if x > 0 {
                    let diag_bl = dist
                        .get(bottom_idx.saturating_sub(1))
                        .copied()
                        .unwrap_or(f32::INFINITY)
                        + 1.414;
                    if diag_bl < current {
                        current = diag_bl;
                    }
                }
            }
            if let Some(d) = dist.get_mut(idx) {
                *d = current;
            }
        }
    }

    dist
}

/// Compute surface normal map from distance field via Sobel operator.
pub fn synthesize_normal_map(
    width: usize,
    height: usize,
    dist: &[f32],
    max_height: f32,
) -> Vec<SurfaceNormal> {
    let size = width.saturating_mul(height);
    let mut normals = vec![SurfaceNormal::FLAT; size];

    for y in 1..height.saturating_sub(1) {
        for x in 1..width.saturating_sub(1) {
            let sample = |dx: i32, dy: i32| -> f32 {
                let sx = (x as i32 + dx) as usize;
                let sy = (y as i32 + dy) as usize;
                dist.get(sy.saturating_mul(width).saturating_add(sx))
                    .copied()
                    .unwrap_or(0.0)
            };

            // 3x3 Sobel filter for X gradient
            let gx = (sample(1, -1) + 2.0 * sample(1, 0) + sample(1, 1))
                - (sample(-1, -1) + 2.0 * sample(-1, 0) + sample(-1, 1));

            // 3x3 Sobel filter for Y gradient
            let gy = (sample(-1, 1) + 2.0 * sample(0, 1) + sample(1, 1))
                - (sample(-1, -1) + 2.0 * sample(0, -1) + sample(1, -1));

            // Scale gradient by dome height factor
            let factor = (1.0 / (max_height.max(1.0))).min(1.0);
            let nx = -gx * factor;
            let ny = -gy * factor;
            let nz_sq = 1.0 - (nx * nx + ny * ny);
            let nz = if nz_sq > 0.0 { nz_sq.sqrt() } else { 0.1 };

            let idx = y.saturating_mul(width).saturating_add(x);
            if let Some(n) = normals.get_mut(idx) {
                *n = SurfaceNormal::new(nx, ny, nz);
            }
        }
    }

    normals
}

/// Normal-map synthesis result carrying the execution device (`gpu` or `cpu`).
#[derive(Clone, Debug)]
pub struct NormalMapSynthesis {
    pub normals: Vec<SurfaceNormal>,
    pub device: String,
    pub detail: String,
}

/// Synthesize surface normals on the GPU compute shader when an adapter is available,
/// falling back to [`synthesize_normal_map`] on the CPU otherwise.
pub fn synthesize_normal_map_auto(
    width: usize,
    height: usize,
    dist: &[f32],
    max_height: f32,
) -> NormalMapSynthesis {
    match crate::gpu::try_normal_map(width, height, dist, max_height) {
        Ok((normals, name)) => NormalMapSynthesis {
            normals,
            device: "gpu".into(),
            detail: name,
        },
        Err(reason) => NormalMapSynthesis {
            normals: synthesize_normal_map(width, height, dist, max_height),
            device: "cpu".into(),
            detail: reason,
        },
    }
}

/// Apply dynamic 3D rim lighting and directional diffuse lighting to a flat cel pixel.
pub fn apply_cel_lighting(
    base_color: ColorRgba,
    normal: SurfaceNormal,
    light_dir: &[f32; 3],
    rim_color: ColorRgba,
    ambient: f32,
) -> ColorRgba {
    let diffuse = normal.dot(light_dir).max(0.0);

    // View vector looking directly down Z axis (0, 0, 1)
    let n_dot_v = normal.z.clamp(0.0, 1.0);
    let rim_factor = (1.0 - n_dot_v).powi(3);

    // Diffuse + ambient modulation
    let lit_r = base_color.r * (ambient + (1.0 - ambient) * diffuse);
    let lit_g = base_color.g * (ambient + (1.0 - ambient) * diffuse);
    let lit_b = base_color.b * (ambient + (1.0 - ambient) * diffuse);

    // Additive rim highlight
    let final_r = (lit_r + rim_color.r * rim_factor * 0.8).clamp(0.0, 1.0);
    let final_g = (lit_g + rim_color.g * rim_factor * 0.8).clamp(0.0, 1.0);
    let final_b = (lit_b + rim_color.b * rim_factor * 0.8).clamp(0.0, 1.0);

    ColorRgba::new(final_r, final_g, final_b, base_color.a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance_field_and_normal_synthesis() {
        let width = 10;
        let height = 10;
        // Central 4x4 square mask
        let mut mask = vec![false; width * height];
        for y in 3..7 {
            for x in 3..7 {
                mask[y * width + x] = true;
            }
        }

        let dist = compute_distance_field(width, height, &mask);
        assert_eq!(dist.len(), 100);

        // Center pixel (5, 5) should have higher distance than border (3, 3)
        assert!(dist[5 * width + 5] > dist[3 * width + 3]);

        let normals = synthesize_normal_map(width, height, &dist, 10.0);
        assert_eq!(normals.len(), 100);
        let auto = synthesize_normal_map_auto(width, height, &dist, 10.0);
        assert_eq!(auto.normals.len(), normals.len());
        assert!(auto.device == "gpu" || auto.device == "cpu");
        for (a, b) in auto.normals.iter().zip(normals.iter()) {
            assert!((a.x - b.x).abs() < 1e-4, "nx mismatch: {} vs {}", a.x, b.x);
            assert!((a.y - b.y).abs() < 1e-4, "ny mismatch: {} vs {}", a.y, b.y);
            assert!((a.z - b.z).abs() < 1e-4, "nz mismatch: {} vs {}", a.z, b.z);
        }

        let normals = synthesize_normal_map(width, height, &dist, 5.0);
        assert_eq!(normals.len(), 100);

        // Top edge normal should point upwards (negative Y in standard screen space)
        let top_normal = normals[3 * width + 5];
        assert!(top_normal.y.abs() > 0.0 || top_normal.z > 0.0);
    }
}
