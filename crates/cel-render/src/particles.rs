//! Procedural Shinkai atmospheric particles: rain streaks, snow, cherry blossoms, sunlit dust motes.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// Atmospheric particle system preset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleKind {
    #[default]
    None,
    /// Diagonal anime rain streaks with depth variation.
    Rain,
    /// Soft drifting winter snowflakes.
    Snow,
    /// Tumbling sakura cherry blossom petals.
    CherryBlossoms,
    /// Warm golden sunlit floating dust motes.
    DustMotes,
}

impl ParticleKind {
    pub fn parse_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "rain" => Self::Rain,
            "snow" => Self::Snow,
            "cherry_blossoms" | "sakura" | "petals" => Self::CherryBlossoms,
            "dust_motes" | "dust" | "motes" => Self::DustMotes,
            _ => Self::None,
        }
    }
}

/// Atmospheric particle configuration. Default is `None` (no-op).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParticleConfig {
    pub kind: ParticleKind,
    /// Number of particles (clamped to 0..=400).
    pub density: u32,
    /// Horizontal wind velocity in normalized screen-widths per second.
    pub wind_x: f32,
    /// Vertical fall velocity in normalized screen-heights per second.
    pub fall_speed: f32,
    /// Base particle size multiplier (0.25..=4.0).
    pub size: f32,
    /// Layer opacity (0.0..=1.0).
    pub opacity: f32,
    /// Optional RGB tint override; when `[0, 0, 0]` uses preset default color.
    pub color: [u8; 3],
}

impl Default for ParticleConfig {
    fn default() -> Self {
        Self {
            kind: ParticleKind::None,
            density: 90,
            wind_x: 0.18,
            fall_speed: 0.55,
            size: 1.0,
            opacity: 0.75,
            color: [0, 0, 0],
        }
    }
}

impl ParticleConfig {
    pub fn is_active(&self) -> bool {
        self.kind != ParticleKind::None && self.density > 0 && self.opacity > 0.001
    }

    fn effective_color(&self) -> [u8; 3] {
        if self.color != [0, 0, 0] {
            return self.color;
        }
        match self.kind {
            ParticleKind::None => [255, 255, 255],
            ParticleKind::Rain => [210, 230, 255],
            ParticleKind::Snow => [245, 250, 255],
            ParticleKind::CherryBlossoms => [255, 185, 208],
            ParticleKind::DustMotes => [255, 232, 168],
        }
    }
}

fn hash_f32(seed: u32) -> f32 {
    let x = seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((x >> ((x >> 28).wrapping_add(4))) ^ x).wrapping_mul(277_803_737);
    ((word ^ (word >> 22)) as f32) / (u32::MAX as f32)
}

fn blend_px(rgba: &mut [u8], w: u32, h: u32, x: i32, y: i32, rgb: [u8; 3], alpha: f32) {
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return;
    }
    let a = alpha.clamp(0.0, 1.0);
    if a <= 0.002 {
        return;
    }
    let idx = ((y as usize) * (w as usize) + (x as usize)) * 4;
    if idx + 3 >= rgba.len() {
        return;
    }
    let inv = 1.0 - a;
    rgba[idx] = (rgba[idx] as f32 * inv + rgb[0] as f32 * a).round() as u8;
    rgba[idx + 1] = (rgba[idx + 1] as f32 * inv + rgb[1] as f32 * a).round() as u8;
    rgba[idx + 2] = (rgba[idx + 2] as f32 * inv + rgb[2] as f32 * a).round() as u8;
    rgba[idx + 3] = 255;
}

/// Composite deterministic frame-coherent atmospheric particles over `rgba` in-place.
pub fn render_particles_over(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    cfg: &ParticleConfig,
    frame: u32,
    fps: f32,
) {
    if !cfg.is_active() || width == 0 || height == 0 {
        return;
    }
    let count = cfg.density.min(400);
    let t = (frame.saturating_sub(1) as f32) / fps.max(1.0);
    let base_rgb = cfg.effective_color();
    let size_mul = cfg.size.clamp(0.25, 4.0);
    let op = cfg.opacity.clamp(0.0, 1.0);
    let scale_ref = (width.max(height) as f32 / 640.0).max(0.5);

    for i in 0..count {
        let s0 = i.wrapping_mul(17).wrapping_add(11);
        let x0 = hash_f32(s0);
        let y0 = hash_f32(s0 + 1);
        let depth = 0.45 + 0.55 * hash_f32(s0 + 2);
        let phase = hash_f32(s0 + 3) * std::f32::consts::TAU;

        match cfg.kind {
            ParticleKind::None => {}
            ParticleKind::Rain => {
                let vx = cfg.wind_x * depth;
                let vy = cfg.fall_speed.max(0.2) * 2.2 * depth;
                let u = (x0 + vx * t).rem_euclid(1.0);
                let v = (y0 + vy * t).rem_euclid(1.0);
                let px = u * width as f32;
                let py = v * height as f32;
                let len = (14.0 * depth * size_mul * scale_ref).clamp(3.0, 64.0);
                let steps = len.ceil() as i32;
                let dir_len = (vx * vx + vy * vy).sqrt().max(0.01);
                let dx = vx / dir_len;
                let dy = vy / dir_len;
                for s in 0..=steps {
                    let frac = s as f32 / steps.max(1) as f32;
                    let sx = (px - dx * len * frac).round() as i32;
                    let sy = (py - dy * len * frac).round() as i32;
                    let a = op * depth * (1.0 - frac * 0.75);
                    blend_px(rgba, width, height, sx, sy, base_rgb, a);
                }
            }
            ParticleKind::Snow => {
                let sway = (t * 2.1 + phase).sin() * 0.03 * depth;
                let u = (x0 + cfg.wind_x * 0.4 * depth * t + sway).rem_euclid(1.0);
                let v = (y0 + cfg.fall_speed.max(0.05) * 0.35 * depth * t).rem_euclid(1.0);
                let cx = (u * width as f32).round() as i32;
                let cy = (v * height as f32).round() as i32;
                let r = (2.2 * depth * size_mul * scale_ref).clamp(1.0, 12.0);
                stamp_soft_circle(rgba, width, height, cx, cy, r, base_rgb, op * depth);
            }
            ParticleKind::CherryBlossoms => {
                let flutter = (t * 3.0 + phase).sin() * 0.045 * depth;
                let u = (x0 + (cfg.wind_x + 0.12) * depth * t + flutter).rem_euclid(1.0);
                let v = (y0 + cfg.fall_speed.max(0.05) * 0.45 * depth * t).rem_euclid(1.0);
                let cx = (u * width as f32).round() as i32;
                let cy = (v * height as f32).round() as i32;
                let rx = (3.4 * depth * size_mul * scale_ref).clamp(1.5, 14.0);
                let ry = (1.8 * depth * size_mul * scale_ref).clamp(1.0, 8.0);
                let angle = t * 2.4 + phase;
                stamp_petal(
                    rgba,
                    width,
                    height,
                    cx,
                    cy,
                    rx,
                    ry,
                    angle,
                    base_rgb,
                    op * depth,
                );
            }
            ParticleKind::DustMotes => {
                let drift_x = (t * 0.7 + phase).sin() * 0.04;
                let drift_y = (t * 0.5 + phase * 1.3).cos() * 0.03;
                let u = (x0 + cfg.wind_x * 0.1 * t + drift_x).rem_euclid(1.0);
                let v = (y0 - cfg.fall_speed * 0.08 * t + drift_y).rem_euclid(1.0);
                let cx = (u * width as f32).round() as i32;
                let cy = (v * height as f32).round() as i32;
                let pulse = 0.45 + 0.55 * (t * 2.0 + phase).sin().abs();
                let r = (2.8 * depth * size_mul * scale_ref).clamp(1.0, 14.0);
                stamp_soft_circle(
                    rgba,
                    width,
                    height,
                    cx,
                    cy,
                    r,
                    base_rgb,
                    op * depth * pulse * 0.8,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn stamp_soft_circle(
    rgba: &mut [u8],
    w: u32,
    h: u32,
    cx: i32,
    cy: i32,
    radius: f32,
    rgb: [u8; 3],
    alpha: f32,
) {
    let ri = radius.ceil() as i32;
    for dy in -ri..=ri {
        for dx in -ri..=ri {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d > radius {
                continue;
            }
            let falloff = 1.0 - (d / radius.max(0.01));
            blend_px(rgba, w, h, cx + dx, cy + dy, rgb, alpha * falloff * falloff);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn stamp_petal(
    rgba: &mut [u8],
    w: u32,
    h: u32,
    cx: i32,
    cy: i32,
    rx: f32,
    ry: f32,
    angle: f32,
    rgb: [u8; 3],
    alpha: f32,
) {
    let bound = rx.max(ry).ceil() as i32;
    let (s, c) = angle.sin_cos();
    for dy in -bound..=bound {
        for dx in -bound..=bound {
            let lx = dx as f32 * c + dy as f32 * s;
            let ly = -dx as f32 * s + dy as f32 * c;
            let norm = (lx / rx.max(0.1)).powi(2) + (ly / ry.max(0.1)).powi(2);
            if norm <= 1.0 {
                let falloff = (1.0 - norm).sqrt();
                blend_px(rgba, w, h, cx + dx, cy + dy, rgb, alpha * falloff);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn none_particles_leave_buffer_untouched() {
        let mut buf = vec![40u8; 32 * 24 * 4];
        let orig = buf.clone();
        render_particles_over(&mut buf, 32, 24, &ParticleConfig::default(), 1, 24.0);
        assert_eq!(buf, orig);
    }

    #[test]
    fn rain_and_cherry_blossoms_animate_across_frames() {
        let base = vec![20u8; 64 * 48 * 4];
        let mut f1 = base.clone();
        let mut f5 = base.clone();
        let rain = ParticleConfig {
            kind: ParticleKind::Rain,
            density: 60,
            ..ParticleConfig::default()
        };
        render_particles_over(&mut f1, 64, 48, &rain, 1, 24.0);
        render_particles_over(&mut f5, 64, 48, &rain, 5, 24.0);
        assert_ne!(f1, base);
        assert_ne!(f1, f5);

        let mut sakura = base.clone();
        let cfg = ParticleConfig {
            kind: ParticleKind::CherryBlossoms,
            density: 50,
            ..ParticleConfig::default()
        };
        render_particles_over(&mut sakura, 64, 48, &cfg, 3, 24.0);
        assert_ne!(sakura, base);
    }
}
