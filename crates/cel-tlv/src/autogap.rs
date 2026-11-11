//! Directional autogap containment engine.
//!
//! Bridges gaps in unclosed line art without modifying raw ink raster data.
#![forbid(unsafe_code)]

use crate::barrier::BarrierMask;
use crate::TlvCanvas;
use serde::{Deserialize, Serialize};

/// Configuration parameters for directional autogap detection.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct AutogapConfig {
    /// Maximum gap distance in pixels to bridge
    pub max_gap_distance: f32,
    /// Forward cone angle tolerance in degrees
    pub cone_angle_deg: f32,
    /// Opposing tangent alignment angle tolerance in degrees
    pub align_angle_deg: f32,
    /// Number of pixels to backtrack along skeleton to compute tangent vector
    pub backtrack_k: usize,
}

impl Default for AutogapConfig {
    fn default() -> Self {
        Self {
            max_gap_distance: 25.0,
            cone_angle_deg: 45.0,
            align_angle_deg: 45.0,
            backtrack_k: 5,
        }
    }
}

/// An endpoint terminal on a line contour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineEndpoint {
    pub x: u32,
    pub y: u32,
    /// Normalized departure tangent vector (vx, vy) pointing away from line stroke
    pub departure_vec: (f32, f32),
}

/// 8-connected neighbor offsets.
const NEIGHBORS_8: [(i32, i32); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

impl LineEndpoint {
    /// Find endpoints and departure tangents on the given canvas.
    pub fn find_endpoints(canvas: &TlvCanvas, config: &AutogapConfig) -> Vec<Self> {
        let width = canvas.width();
        let height = canvas.height();
        let mut endpoints = Vec::new();

        for y in 0..height {
            for x in 0..width {
                let pixel = match canvas.get_pixel(x, y) {
                    Ok(p) => p,
                    Err(_) => continue,
                };

                // Solid ink pixel
                if pixel.ink_style() > 0 && pixel.ink_tone() >= 180 {
                    let mut neighbor_count = 0;
                    let mut first_neighbor = None;

                    for (dx, dy) in NEIGHBORS_8 {
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx >= 0 && ny >= 0 && (nx as u32) < width && (ny as u32) < height {
                            if let Ok(np) = canvas.get_pixel(nx as u32, ny as u32) {
                                if np.ink_style() > 0 && np.ink_tone() >= 180 {
                                    neighbor_count += 1;
                                    if first_neighbor.is_none() {
                                        first_neighbor = Some((nx as u32, ny as u32));
                                    }
                                }
                            }
                        }
                    }

                    // An endpoint in an 8-connected skeleton has exactly 1 connected neighbor
                    if neighbor_count == 1 {
                        if let Some((nx, ny)) = first_neighbor {
                            // Backtrack along line stroke up to k steps to calculate tangent
                            let mut curr_x = x;
                            let mut curr_y = y;
                            let mut prev_x = nx;
                            let mut prev_y = ny;

                            for _ in 1..config.backtrack_k {
                                let mut next_step = None;
                                for (dx, dy) in NEIGHBORS_8 {
                                    let candidate_x = prev_x as i32 + dx;
                                    let candidate_y = prev_y as i32 + dy;
                                    if candidate_x >= 0
                                        && candidate_y >= 0
                                        && (candidate_x as u32) < width
                                        && (candidate_y as u32) < height
                                    {
                                        let cx = candidate_x as u32;
                                        let cy = candidate_y as u32;
                                        if (cx != curr_x || cy != curr_y)
                                            && (cx != prev_x || cy != prev_y)
                                        {
                                            if let Ok(np) = canvas.get_pixel(cx, cy) {
                                                if np.ink_style() > 0 && np.ink_tone() >= 180 {
                                                    next_step = Some((cx, cy));
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                                if let Some((step_x, step_y)) = next_step {
                                    curr_x = prev_x;
                                    curr_y = prev_y;
                                    prev_x = step_x;
                                    prev_y = step_y;
                                } else {
                                    break;
                                }
                            }

                            // Vector from backtracked point to terminal endpoint
                            let vx = (x as f32) - (prev_x as f32);
                            let vy = (y as f32) - (prev_y as f32);
                            let len = (vx * vx + vy * vy).sqrt();
                            let norm_vec = if len > 1e-4 {
                                (vx / len, vy / len)
                            } else {
                                (0.0, 0.0)
                            };

                            endpoints.push(LineEndpoint {
                                x,
                                y,
                                departure_vec: norm_vec,
                            });
                        }
                    }
                }
            }
        }

        endpoints
    }
}

/// Compute autogap bridges and rasterize virtual barriers into the mask.
pub fn generate_autogap_barriers(
    canvas: &TlvCanvas,
    config: &AutogapConfig,
    mask: &mut BarrierMask,
) -> usize {
    let endpoints = LineEndpoint::find_endpoints(canvas, config);
    let mut bridges_created = 0;

    let cos_cone = (config.cone_angle_deg.to_radians()).cos();
    let cos_align = (config.align_angle_deg.to_radians()).cos();

    for i in 0..endpoints.len() {
        for j in (i + 1)..endpoints.len() {
            let p_a = match endpoints.get(i) {
                Some(p) => *p,
                None => continue,
            };
            let p_b = match endpoints.get(j) {
                Some(p) => *p,
                None => continue,
            };

            let dx = (p_b.x as f32) - (p_a.x as f32);
            let dy = (p_b.y as f32) - (p_a.y as f32);
            let dist = (dx * dx + dy * dy).sqrt();

            // 1. Distance constraint
            if dist > config.max_gap_distance || dist < 1.0 {
                continue;
            }

            let u_ab = (dx / dist, dy / dist);

            // 2. Forward cone projection from A towards B
            let dot_cone_a = u_ab.0 * p_a.departure_vec.0 + u_ab.1 * p_a.departure_vec.1;
            if dot_cone_a < cos_cone {
                continue;
            }

            // 3. Opposing arrival from B towards A
            let dot_align = p_a.departure_vec.0 * p_b.departure_vec.0
                + p_a.departure_vec.1 * p_b.departure_vec.1;
            if dot_align > -cos_align {
                continue;
            }

            // Valid collinear bridge candidate pair! Rasterize Bresenham barrier.
            mask.draw_line(p_a.x as i32, p_a.y as i32, p_b.x as i32, p_b.y as i32);
            bridges_created += 1;
        }
    }

    bridges_created
}
