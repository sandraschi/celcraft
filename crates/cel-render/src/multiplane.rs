//! 3D Multiplane Camera Rig and synthetic Depth-of-Field (DoF) bokeh.
//!
//! Simulates classical multiplane glass-level camera stands (Acme / Disney / Pastoral)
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

/// Fixed-point units shared with the parallax compute shader.
pub const PARALLAX_Q: i32 = 64;

struct ParallaxFix {
    center_x_q: i32,
    center_y_q: i32,
    pos_x_q: i32,
    pos_y_q: i32,
    inv_q: i32,
}

fn quantize(value: f32) -> i32 {
    (value * PARALLAX_Q as f32).round() as i32
}

fn parallax_fix(camera: &MultiplaneCamera, layer_z: f32, width: u32, height: u32) -> ParallaxFix {
    // A layer is authored as the parked camera (pos 0,0,0) sees it. Resampling
    // is therefore relative to that rest pose:
    //   dolly: magnify by rest distance / current distance, so 1.0 when parked;
    //   pan:   slide by pos * focal / z on screen, so nearer layers move more.
    // Using the absolute focal/z scale here shrank a far plate to half size the
    // moment the camera moved one pixel.
    let rest_z = layer_z.max(10.0);
    let effective_z = (layer_z - camera.pos_z).max(10.0);
    let scale = (rest_z / effective_z).clamp(0.01, 10.0);
    let pan_gain = (camera.focal_distance / rest_z).clamp(0.01, 10.0);
    let scale_q = quantize(scale).max(1);
    ParallaxFix {
        center_x_q: ((width as i32).saturating_sub(1) * PARALLAX_Q) / 2,
        center_y_q: ((height as i32).saturating_sub(1) * PARALLAX_Q) / 2,
        pos_x_q: quantize(camera.pos_x * pan_gain),
        pos_y_q: quantize(camera.pos_y * pan_gain),
        inv_q: (PARALLAX_Q * PARALLAX_Q) / scale_q,
    }
}

fn sample_axis(screen: i32, center_q: i32, pos_q: i32, inv_q: i32) -> i32 {
    let delta = screen as i64 * PARALLAX_Q as i64 - center_q as i64;
    let src_q = center_q as i64 + pos_q as i64 + delta * inv_q as i64 / PARALLAX_Q as i64;
    if src_q < 0 {
        return -1;
    }
    ((src_q + (PARALLAX_Q as i64 / 2)) / PARALLAX_Q as i64) as i32
}

/// CPU nearest-neighbour parallax. This is the oracle the GPU shader matches.
pub fn cpu_parallax_rgba(
    src: &[u8],
    width: u32,
    height: u32,
    camera: &MultiplaneCamera,
    layer_z: f32,
) -> Vec<u8> {
    let pixels = (width as usize).saturating_mul(height as usize);
    let mut out = vec![0u8; pixels.saturating_mul(4)];
    if width == 0 || height == 0 {
        return out;
    }
    let fix = parallax_fix(camera, layer_z, width, height);
    for index in 0..pixels {
        let sx = (index % width as usize) as i32;
        let sy = (index / width as usize) as i32;
        let x = sample_axis(sx, fix.center_x_q, fix.pos_x_q, fix.inv_q);
        let y = sample_axis(sy, fix.center_y_q, fix.pos_y_q, fix.inv_q);
        if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
            continue;
        }
        let from = ((y as usize) * (width as usize) + x as usize).saturating_mul(4);
        let to = index.saturating_mul(4);
        for channel in 0..4 {
            if let (Some(dst), Some(sample)) = (out.get_mut(to + channel), src.get(from + channel))
            {
                *dst = *sample;
            }
        }
    }
    out
}

/// Parallax one RGBA layer. `device` is `gpu` or `cpu`.
pub fn parallax_rgba(
    src: &[u8],
    width: u32,
    height: u32,
    camera: &MultiplaneCamera,
    layer_z: f32,
) -> crate::Composite {
    let fix = parallax_fix(camera, layer_z, width, height);
    let cpu = cpu_parallax_rgba(src, width, height, camera, layer_z);
    let result = match crate::gpu::try_parallax(
        src,
        crate::gpu::ParallaxUniforms {
            width,
            height,
            center_x_q: fix.center_x_q,
            center_y_q: fix.center_y_q,
            pos_x_q: fix.pos_x_q,
            pos_y_q: fix.pos_y_q,
            inv_q: fix.inv_q,
        },
    ) {
        Ok((pixels, name)) => crate::Composite {
            pixels,
            device: "gpu".into(),
            detail: name,
        },
        Err(reason) => crate::Composite {
            pixels: cpu,
            device: "cpu".into(),
            detail: reason,
        },
    };
    crate::gpu::remember(&result.device, &result.detail);
    result
}

/// Back-to-front parallax, then the integer over-blend. `layers` is `(rgba, z)`.
pub fn parallax_over_stack(
    camera: &MultiplaneCamera,
    width: u32,
    height: u32,
    layers: &[(&[u8], f32)],
) -> crate::Composite {
    let pixels = (width as usize).saturating_mul(height as usize);
    let mut acc = vec![0u8; pixels.saturating_mul(4)];
    let mut device = "cpu".to_string();
    let mut detail = "no layers".to_string();
    for (rgba, layer_z) in layers {
        let layer = parallax_rgba(rgba, width, height, camera, *layer_z);
        device = layer.device;
        detail = layer.detail;
        acc = crate::composite_over(&acc, &layer.pixels).pixels;
    }
    crate::gpu::remember(&device, &detail);
    crate::Composite {
        pixels: acc,
        device,
        detail,
    }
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

    #[test]
    fn gpu_parallax_matches_the_cpu_and_foreground_shifts_more() {
        let camera = MultiplaneCamera {
            pos_x: 2.0,
            pos_y: 0.0,
            pos_z: 0.0,
            focal_distance: 1000.0,
            aperture: 8.0,
            fov_deg: 60.0,
        };
        let width = 16u32;
        let height = 4u32;
        let mut far = vec![0u8; 16 * 4 * 4];
        let mut near = vec![0u8; 16 * 4 * 4];
        for y in 0..height {
            for x in 0..width {
                paint(&mut far, width, x, y, [x as u8, 0, 255, 255]);
                paint(&mut near, width, x, y, [255, x as u8, 0, 255]);
            }
        }
        let got = parallax_over_stack(&camera, width, height, &[(&far, 2000.0), (&near, 500.0)]);
        let cpu_far = cpu_parallax_rgba(&far, width, height, &camera, 2000.0);
        let cpu_near = cpu_parallax_rgba(&near, width, height, &camera, 500.0);
        let cpu = crate::cpu_over(&cpu_far, &cpu_near);
        assert_eq!(got.pixels, cpu, "device {} ({})", got.device, got.detail);
        assert!(got.device == "gpu" || got.device == "cpu");
        assert!(!got.detail.is_empty());
        let parked = MultiplaneCamera {
            pos_x: 0.0,
            pos_y: 0.0,
            ..camera
        };
        let parked_far = cpu_parallax_rgba(&far, width, height, &parked, 2000.0);
        let parked_near = cpu_parallax_rgba(&near, width, height, &parked, 500.0);
        let far_shift = pan_shift(&parked_far, &cpu_far, 0);
        let near_shift = pan_shift(&parked_near, &cpu_near, 1);
        assert!(
            near_shift > far_shift,
            "foreground pan {near_shift} should exceed background pan {far_shift}"
        );

        let identity = parked;
        let still = parallax_rgba(&near, width, height, &identity, 1000.0);
        assert_eq!(still.pixels, near);
    }

    #[test]
    fn pan_and_dolly_are_relative_to_the_rest_pose() {
        // A layer is authored as the parked camera sees it, whatever its depth.
        // A one pixel pan must slide a far layer, not shrink it to focal/z of its size.
        let width = 64u32;
        let height = 8u32;
        let mut far = vec![0u8; (width * height * 4) as usize];
        for y in 0..height {
            for x in 0..width {
                paint(&mut far, width, x, y, [x as u8, 0, 255, 255]);
            }
        }
        let panned = MultiplaneCamera {
            pos_x: 1.0,
            pos_y: 0.0,
            pos_z: 0.0,
            focal_distance: 1000.0,
            aperture: 0.0,
            fov_deg: 60.0,
        };
        let out = cpu_parallax_rgba(&far, width, height, &panned, 2000.0);
        let opaque = out.chunks(4).filter(|px| px[3] == 255).count();
        let total = (width * height) as usize;
        assert!(
            opaque >= total - (height as usize) * 2,
            "a 1px pan left only {opaque} of {total} pixels covered"
        );

        // Dollying half way to the layer doubles it around the frame centre.
        let dolly = MultiplaneCamera {
            pos_x: 0.0,
            pos_z: 1000.0,
            ..panned
        };
        let out = cpu_parallax_rgba(&far, width, height, &dolly, 2000.0);
        assert!(out.chunks(4).all(|px| px[3] == 255));
        let sampled = out[48 * 4] as i32;
        assert!(
            (sampled - 40).abs() <= 1,
            "screen x=48 should read source x~40 at 2x, got {sampled}"
        );

        // The parked camera is the identity at every depth.
        let parked = MultiplaneCamera {
            pos_x: 0.0,
            ..panned
        };
        assert_eq!(cpu_parallax_rgba(&far, width, height, &parked, 2000.0), far);
        assert_eq!(cpu_parallax_rgba(&far, width, height, &parked, 400.0), far);
    }

    fn pan_shift(parked: &[u8], moved: &[u8], channel: usize) -> i32 {
        let mut best = 0i32;
        for source in 0..16u8 {
            let Some(before) = find_x(parked, channel, source) else {
                continue;
            };
            let Some(after) = find_x(moved, channel, source) else {
                continue;
            };
            best = best.max((before - after).abs());
        }
        best
    }

    fn find_x(rgba: &[u8], channel: usize, source: u8) -> Option<i32> {
        for (index, px) in rgba.chunks(4).enumerate() {
            if px.len() == 4 && px[channel] == source && px[3] == 255 {
                return Some((index % 16) as i32);
            }
        }
        None
    }

    fn paint(buf: &mut [u8], width: u32, x: u32, y: u32, rgba: [u8; 4]) {
        let index = ((y * width + x) as usize).saturating_mul(4);
        for (offset, channel) in rgba.iter().enumerate() {
            if let Some(slot) = buf.get_mut(index + offset) {
                *slot = *channel;
            }
        }
    }
}
