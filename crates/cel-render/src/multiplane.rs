//! 3D Multiplane Camera Rig and synthetic Depth-of-Field (DoF) bokeh.
//!
//! Simulates classical multiplane glass-level camera stands (Acme / Disney / Ghibli)
//! with realistic parallax perspective, focal plane convergence, and optical bokeh.
#![forbid(unsafe_code)]

use cel_tlv::ColorRgba;
use serde::{Deserialize, Serialize};

/// 3D Multiplane Camera parameters.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct MultiplaneCamera {
    /// Camera horizontal pan (px)
    pub pos_x: f32,
    /// Camera vertical tilt/pedestal (px)
    pub pos_y: f32,
    /// Camera distance / dolly (px)
    pub pos_z: f32,
    /// Depth plane (z) in razor-sharp focus
    pub focal_distance: f32,
    /// Lens aperture diameter controlling bokeh circle of confusion
    pub aperture: f32,
    /// Field of view in degrees (default 60.0)
    pub fov_deg: f32,
}

impl Default for MultiplaneCamera {
    fn default() -> Self {
        Self {
            pos_x: 0.0,
            pos_y: 0.0,
            pos_z: 0.0,
            focal_distance: 1000.0,
            aperture: 8.0,
            fov_deg: 60.0,
        }
    }
}

impl MultiplaneCamera {
    /// Calculate parallax scale factor and blur radius for a layer at depth `z`.
    ///
    /// # Arguments
    /// * `layer_z` - Spatial depth along camera optical axis (px).
    ///
    /// # Returns
    /// `(parallax_scale, blur_radius_px)`
    pub fn evaluate_depth(&self, layer_z: f32) -> (f32, f32) {
        let effective_z = (layer_z - self.pos_z).max(10.0);
        let scale = (self.focal_distance / effective_z).clamp(0.01, 10.0);

        // Circle of confusion (CoC)
        let delta_focal = (layer_z - self.focal_distance).abs();
        let coc = (self.aperture * (delta_focal / effective_z)).clamp(0.0, 32.0);

        (scale, coc)
    }

    /// Project a layer coordinate `(x, y)` at depth `layer_z` to screen space.
    pub fn project_coords(
        &self,
        x: f32,
        y: f32,
        layer_z: f32,
        center_x: f32,
        center_y: f32,
    ) -> (f32, f32) {
        let (scale, _) = self.evaluate_depth(layer_z);
        let screen_x = center_x + (x - center_x - self.pos_x) * scale;
        let screen_y = center_y + (y - center_y - self.pos_y) * scale;
        (screen_x, screen_y)
    }
}

/// A spatial multiplane layer definition.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MultiplaneLayer {
    pub level_name: String,
    /// Spatial depth z (e.g. 500.0 = foreground, 1000.0 = focus plane, 2500.0 = background mountains)
    pub z_depth: f32,
    pub opacity: f32,
}

/// Applies a fast separable bokeh defocus blur simulating depth of field.
pub fn apply_bokeh_blur(
    pixels: &[ColorRgba],
    width: u32,
    height: u32,
    blur_radius: f32,
) -> Vec<ColorRgba> {
    let r = blur_radius.round() as i32;
    if r <= 0 || width == 0 || height == 0 {
        return pixels.to_vec();
    }

    let w = width as usize;
    let h = height as usize;
    let mut temp = vec![ColorRgba::TRANSPARENT; w * h];
    let mut out = vec![ColorRgba::TRANSPARENT; w * h];

    // Horizontal pass
    for y in 0..h {
        let row_offset = y * w;
        for x in 0..w {
            let mut accum_r = 0.0;
            let mut accum_g = 0.0;
            let mut accum_b = 0.0;
            let mut accum_a = 0.0;
            let mut count = 0.0;

            for dx in -r..=r {
                let sample_x = (x as i32 + dx).clamp(0, w as i32 - 1) as usize;
                let p = pixels[row_offset + sample_x];
                accum_r += p.r;
                accum_g += p.g;
                accum_b += p.b;
                accum_a += p.a;
                count += 1.0;
            }

            temp[row_offset + x] = ColorRgba {
                r: accum_r / count,
                g: accum_g / count,
                b: accum_b / count,
                a: accum_a / count,
            };
        }
    }

    // Vertical pass
    for y in 0..h {
        let row_offset = y * w;
        for x in 0..w {
            let mut accum_r = 0.0;
            let mut accum_g = 0.0;
            let mut accum_b = 0.0;
            let mut accum_a = 0.0;
            let mut count = 0.0;

            for dy in -r..=r {
                let sample_y = (y as i32 + dy).clamp(0, h as i32 - 1) as usize;
                let p = temp[sample_y * w + x];
                accum_r += p.r;
                accum_g += p.g;
                accum_b += p.b;
                accum_a += p.a;
                count += 1.0;
            }

            out[row_offset + x] = ColorRgba {
                r: accum_r / count,
                g: accum_g / count,
                b: accum_b / count,
                a: accum_a / count,
            };
        }
    }

    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn test_multiplane_camera_projection_and_focal_plane() {
        let camera = MultiplaneCamera {
            pos_x: 100.0,
            pos_y: 50.0,
            pos_z: 0.0,
            focal_distance: 1000.0,
            aperture: 10.0,
            fov_deg: 60.0,
        };

        // Focal plane (z = 1000): scale should be 1.0, blur radius should be 0.0
        let (scale_focal, blur_focal) = camera.evaluate_depth(1000.0);
        assert!((scale_focal - 1.0).abs() < 1e-4);
        assert!((blur_focal - 0.0).abs() < 1e-4);

        // Foreground plane (z = 500): scale > 1.0, blur > 0.0
        let (scale_fg, blur_fg) = camera.evaluate_depth(500.0);
        assert!(scale_fg > 1.0);
        assert!(blur_fg > 0.0);

        // Background plane (z = 2000): scale < 1.0, blur > 0.0
        let (scale_bg, blur_bg) = camera.evaluate_depth(2000.0);
        assert!(scale_bg < 1.0);
        assert!(blur_bg > 0.0);

        // Parallax verification: foreground shifts more than background for same camera pan
        let (proj_fg_x, _) = camera.project_coords(960.0, 540.0, 500.0, 960.0, 540.0);
        let (proj_bg_x, _) = camera.project_coords(960.0, 540.0, 2000.0, 960.0, 540.0);
        assert!((proj_fg_x - 960.0).abs() > (proj_bg_x - 960.0).abs());
    }

    #[test]
    fn test_bokeh_blur_preserves_sharp_on_zero_radius() {
        let pixels = vec![
            ColorRgba::new(1.0, 0.0, 0.0, 1.0),
            ColorRgba::new(0.0, 1.0, 0.0, 1.0),
            ColorRgba::new(0.0, 0.0, 1.0, 1.0),
            ColorRgba::new(1.0, 1.0, 1.0, 1.0),
        ];

        let blurred = apply_bokeh_blur(&pixels, 2, 2, 0.0);
        assert_eq!(blurred, pixels);

        let blurred_defocus = apply_bokeh_blur(&pixels, 2, 2, 2.0);
        assert_ne!(blurred_defocus, pixels);
        assert_eq!(blurred_defocus.len(), 4);
    }
}
