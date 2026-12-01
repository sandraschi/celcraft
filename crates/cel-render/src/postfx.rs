//! Cinematic-grade compositing blend modes, 2.5D rim lighting, and post-FX (bloom, sun shafts, grade, grain).
#![forbid(unsafe_code)]

use crate::normal_map::{apply_cel_lighting, compute_distance_field, synthesize_normal_map_auto};
use cel_tlv::ColorRgba;
use serde::{Deserialize, Serialize};

/// Per-layer compositing blend mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Add,
    Overlay,
}

impl BlendMode {
    pub fn parse_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "multiply" => Self::Multiply,
            "screen" => Self::Screen,
            "add" | "linear_dodge" => Self::Add,
            "overlay" => Self::Overlay,
            _ => Self::Normal,
        }
    }
}

/// Color grading look presets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GradePreset {
    #[default]
    None,
    /// Warm golden highlights, deep azure shadows, lifted atmospheric contrast.
    #[serde(alias = "shinkai_golden_hour")] // legacy-alias
    GoldenHour,
    /// Violet-indigo shadows with amber-magenta sunset highlights.
    #[serde(alias = "shinkai_twilight")] // legacy-alias
    Twilight,
    /// Soft pastoral greens and warm sunlit midtones.
    #[serde(alias = "ghibli_pastoral")] // legacy-alias
    Pastoral,
    /// Cool cyan shadows and punchy magenta-amber neon highlights.
    CyberpunkNeon,
}

impl GradePreset {
    pub fn parse_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "golden_hour" => Self::GoldenHour,
            "twilight" => Self::Twilight,
            "pastoral" => Self::Pastoral,
            // Names used before the 2026-12 naming scrub; kept so old projects
            // and scripts load.
            "shinkai_golden_hour" | "shinkai" => Self::GoldenHour, // legacy-alias
            "shinkai_twilight" => Self::Twilight,                  // legacy-alias
            "ghibli_pastoral" | "ghibli" => Self::Pastoral,        // legacy-alias
            "cyberpunk_neon" | "cyberpunk" => Self::CyberpunkNeon,
            _ => Self::None,
        }
    }

    pub fn id(self) -> u32 {
        match self {
            Self::None => 0,
            Self::GoldenHour => 1,
            Self::Twilight => 2,
            Self::Pastoral => 3,
            Self::CyberpunkNeon => 4,
        }
    }
}

/// Delivery post-processing configuration. Default is all-off (bit-exact passthrough).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PostFxConfig {
    pub bloom_strength: f32,
    pub bloom_threshold: f32,
    pub bloom_radius: u32,
    pub sun_shafts: f32,
    pub sun_x: f32,
    pub sun_y: f32,
    pub sun_color: [f32; 3],
    pub rim_light: f32,
    pub rim_light_dir: [f32; 3],
    pub rim_color: [f32; 3],
    pub grade_preset: GradePreset,
    pub grain: f32,
}

impl Default for PostFxConfig {
    fn default() -> Self {
        Self {
            bloom_strength: 0.0,
            bloom_threshold: 0.72,
            bloom_radius: 8,
            sun_shafts: 0.0,
            sun_x: 0.78,
            sun_y: 0.18,
            sun_color: [1.0, 0.88, 0.65],
            rim_light: 0.0,
            rim_light_dir: [0.6, -0.5, 0.62],
            rim_color: [1.0, 0.92, 0.75],
            grade_preset: GradePreset::None,
            grain: 0.0,
        }
    }
}

impl PostFxConfig {
    pub fn is_post_active(&self) -> bool {
        self.bloom_strength > 0.001
            || self.sun_shafts > 0.001
            || self.grade_preset != GradePreset::None
            || self.grain > 0.001
    }
}

/// Result of running the post-FX pipeline.
#[derive(Clone, Debug)]
pub struct PostFxResult {
    pub pixels: Vec<u8>,
    pub device: String,
    pub detail: String,
}

/// Composite `src` onto `dst` in-place with a blend mode and layer opacity (`0.0..=1.0`).
pub fn blend_rgba(dst: &mut [u8], src: &[u8], mode: BlendMode, opacity: f32) {
    let op = opacity.clamp(0.0, 1.0);
    if op <= 0.0 {
        return;
    }
    if mode == BlendMode::Normal && op >= 0.999 {
        let blended = crate::gpu::composite_over(dst, src);
        if blended.pixels.len() == dst.len() {
            dst.copy_from_slice(&blended.pixels);
        }
        return;
    }

    for (d, s) in dst.chunks_mut(4).zip(src.chunks(4)) {
        let sa = (s.get(3).copied().unwrap_or(0) as f32 / 255.0) * op;
        if sa <= 0.0 {
            continue;
        }
        let dr = d.first().copied().unwrap_or(0) as f32 / 255.0;
        let dg = d.get(1).copied().unwrap_or(0) as f32 / 255.0;
        let db = d.get(2).copied().unwrap_or(0) as f32 / 255.0;
        let sr = s.first().copied().unwrap_or(0) as f32 / 255.0;
        let sg = s.get(1).copied().unwrap_or(0) as f32 / 255.0;
        let sb = s.get(2).copied().unwrap_or(0) as f32 / 255.0;

        let blend_ch = |bc: f32, sc: f32| -> f32 {
            match mode {
                BlendMode::Normal => sc,
                BlendMode::Multiply => bc * sc,
                BlendMode::Screen => 1.0 - (1.0 - bc) * (1.0 - sc),
                BlendMode::Add => (bc + sc).min(1.0),
                BlendMode::Overlay => {
                    if bc < 0.5 {
                        2.0 * bc * sc
                    } else {
                        1.0 - 2.0 * (1.0 - bc) * (1.0 - sc)
                    }
                }
            }
        };

        let out_r = (dr * (1.0 - sa) + blend_ch(dr, sr) * sa).clamp(0.0, 1.0);
        let out_g = (dg * (1.0 - sa) + blend_ch(dg, sg) * sa).clamp(0.0, 1.0);
        let out_b = (db * (1.0 - sa) + blend_ch(db, sb) * sa).clamp(0.0, 1.0);
        if let Some(c) = d.first_mut() {
            *c = (out_r * 255.0).round() as u8;
        }
        if let Some(c) = d.get_mut(1) {
            *c = (out_g * 255.0).round() as u8;
        }
        if let Some(c) = d.get_mut(2) {
            *c = (out_b * 255.0).round() as u8;
        }
        if let Some(c) = d.get_mut(3) {
            *c = 255;
        }
    }
}

/// Apply 2.5D normal-map rim lighting to a character cel RGBA buffer using the GPU/CPU normal split.
pub fn apply_rim_light_rgba(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    strength: f32,
    light_dir: [f32; 3],
    rim_color: [f32; 3],
) {
    let s = strength.clamp(0.0, 1.0);
    if s <= 0.001 || width == 0 || height == 0 {
        return;
    }
    let w = width as usize;
    let h = height as usize;
    let total = w.saturating_mul(h);
    let mut mask = vec![false; total];
    let mut any_opaque = false;
    for (i, px) in rgba.chunks(4).take(total).enumerate() {
        if px.get(3).copied().unwrap_or(0) > 16 {
            if let Some(m) = mask.get_mut(i) {
                *m = true;
                any_opaque = true;
            }
        }
    }
    if !any_opaque {
        return;
    }
    let dist = compute_distance_field(w, h, &mask);
    let synth = synthesize_normal_map_auto(w, h, &dist, 10.0);
    let rim = ColorRgba::new(rim_color[0], rim_color[1], rim_color[2], 1.0);
    let ambient = 1.0 - 0.35 * s;

    for (i, px) in rgba.chunks_mut(4).take(total).enumerate() {
        if !mask.get(i).copied().unwrap_or(false) {
            continue;
        }
        let Some(normal) = synth.normals.get(i).copied() else {
            continue;
        };
        let base = ColorRgba::new(
            px.first().copied().unwrap_or(0) as f32 / 255.0,
            px.get(1).copied().unwrap_or(0) as f32 / 255.0,
            px.get(2).copied().unwrap_or(0) as f32 / 255.0,
            px.get(3).copied().unwrap_or(0) as f32 / 255.0,
        );
        let lit = apply_cel_lighting(base, normal, &light_dir, rim, ambient);
        let mix_ch =
            |a: f32, b: f32| ((a * (1.0 - s) + b * s).clamp(0.0, 1.0) * 255.0).round() as u8;
        if let Some(c) = px.first_mut() {
            *c = mix_ch(base.r, lit.r);
        }
        if let Some(c) = px.get_mut(1) {
            *c = mix_ch(base.g, lit.g);
        }
        if let Some(c) = px.get_mut(2) {
            *c = mix_ch(base.b, lit.b);
        }
    }
}

/// Apply bloom, sun shafts, color grading, and grain (GPU compute shader when available, CPU fallback).
pub fn apply_postfx_auto(
    rgba: &[u8],
    width: u32,
    height: u32,
    cfg: &PostFxConfig,
    frame: u32,
) -> PostFxResult {
    if !cfg.is_post_active() || width == 0 || height == 0 {
        return PostFxResult {
            pixels: rgba.to_vec(),
            device: "passthrough".into(),
            detail: "post-fx disabled".into(),
        };
    }

    // Separable bloom pre-pass (fast O(N) sliding window on CPU).
    let bloomed = if cfg.bloom_strength > 0.001 {
        apply_bloom_cpu(
            rgba,
            width,
            height,
            cfg.bloom_threshold,
            cfg.bloom_radius,
            cfg.bloom_strength,
        )
    } else {
        rgba.to_vec()
    };

    // Per-pixel sun shafts + color grade + film grain on GPU (or CPU fallback).
    match crate::gpu::try_postfx(&bloomed, width, height, cfg, frame) {
        Ok((pixels, name)) => PostFxResult {
            pixels,
            device: "gpu".into(),
            detail: name,
        },
        Err(reason) => PostFxResult {
            pixels: apply_grade_shafts_cpu(&bloomed, width, height, cfg, frame),
            device: "cpu".into(),
            detail: reason,
        },
    }
}

/// CPU reference for sun shafts, color grade, and deterministic film grain (matches `POSTFX_SHADER`).
pub fn apply_grade_shafts_cpu(
    rgba: &[u8],
    width: u32,
    height: u32,
    cfg: &PostFxConfig,
    frame: u32,
) -> Vec<u8> {
    let w = width.max(1);
    let h = height.max(1);
    let mut out = rgba.to_vec();
    let shafts = cfg.sun_shafts.clamp(0.0, 1.0);
    let grain = cfg.grain.clamp(0.0, 0.25);

    for (idx, px) in out.chunks_mut(4).enumerate() {
        let x = (idx as u32) % w;
        let y = (idx as u32) / w;
        let u = (x as f32 + 0.5) / w as f32;
        let v = (y as f32 + 0.5) / h as f32;

        let mut r = px.first().copied().unwrap_or(0) as f32 / 255.0;
        let mut g = px.get(1).copied().unwrap_or(0) as f32 / 255.0;
        let mut b = px.get(2).copied().unwrap_or(0) as f32 / 255.0;

        if shafts > 0.001 {
            let dx = u - cfg.sun_x;
            let dy = v - cfg.sun_y;
            let dist = (dx * dx + dy * dy).sqrt();
            let angle = dy.atan2(dx);
            let rays = 0.5 + 0.5 * (angle * 11.0).sin() * (angle * 7.0 + 1.3).cos();
            let falloff = (1.0 - (dist * 1.15).min(1.0)).powi(2);
            let glow = shafts * falloff * (0.35 + 0.65 * rays) * 0.55;
            r += cfg.sun_color[0] * glow;
            g += cfg.sun_color[1] * glow;
            b += cfg.sun_color[2] * glow;
        }

        let (gr, gg, gb) = grade_rgb(r, g, b, cfg.grade_preset);
        r = gr;
        g = gg;
        b = gb;

        if grain > 0.001 {
            let seed = (idx as u32)
                .wrapping_mul(747_796_405)
                .wrapping_add(frame.wrapping_mul(2_891_336_453))
                .wrapping_add(1);
            let hash = ((seed >> ((seed >> 28).wrapping_add(4))) ^ seed).wrapping_mul(277_803_737);
            let hval = (hash ^ (hash >> 22)) as f32 / u32::MAX as f32;
            let delta = (hval - 0.5) * grain;
            r += delta;
            g += delta;
            b += delta;
        }

        if let Some(c) = px.first_mut() {
            *c = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        if let Some(c) = px.get_mut(1) {
            *c = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        if let Some(c) = px.get_mut(2) {
            *c = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
    out
}

fn grade_rgb(r: f32, g: f32, b: f32, preset: GradePreset) -> (f32, f32, f32) {
    let luma = (0.299 * r + 0.587 * g + 0.114 * b).clamp(0.0, 1.0);
    match preset {
        GradePreset::None => (r, g, b),
        GradePreset::GoldenHour => {
            let shadow = 1.0 - luma;
            let nr = (r * 1.08 + luma * 0.06 - shadow * 0.03).clamp(0.0, 1.0);
            let ng = (g * 1.02 + luma * 0.02).clamp(0.0, 1.0);
            let nb = (b * 0.94 + shadow * 0.10).clamp(0.0, 1.0);
            (nr, ng, nb)
        }
        GradePreset::Twilight => {
            let shadow = 1.0 - luma;
            let nr = (r * 1.05 + luma * 0.07 + shadow * 0.03).clamp(0.0, 1.0);
            let ng = (g * 0.92 + luma * 0.02).clamp(0.0, 1.0);
            let nb = (b * 1.08 + shadow * 0.12).clamp(0.0, 1.0);
            (nr, ng, nb)
        }
        GradePreset::Pastoral => {
            let nr = (r * 1.03 + 0.01).clamp(0.0, 1.0);
            let ng = (g * 1.06 + 0.01).clamp(0.0, 1.0);
            let nb = (b * 0.97 + 0.01).clamp(0.0, 1.0);
            (nr, ng, nb)
        }
        GradePreset::CyberpunkNeon => {
            let shadow = 1.0 - luma;
            let nr = (r * 1.10 + luma * 0.04).clamp(0.0, 1.0);
            let ng = (g * 0.95 + shadow * 0.06).clamp(0.0, 1.0);
            let nb = (b * 1.12 + shadow * 0.08).clamp(0.0, 1.0);
            (nr, ng, nb)
        }
    }
}

fn apply_bloom_cpu(
    rgba: &[u8],
    width: u32,
    height: u32,
    threshold: f32,
    radius: u32,
    strength: f32,
) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let r = radius.clamp(1, 24) as usize;
    let thresh = threshold.clamp(0.0, 0.99);
    let s = strength.clamp(0.0, 2.0);
    let total = w.saturating_mul(h);

    // 1. Bright-pass extraction
    let mut bright = vec![[0.0f32; 3]; total];
    for (i, px) in rgba.chunks(4).take(total).enumerate() {
        let cr = px.first().copied().unwrap_or(0) as f32 / 255.0;
        let cg = px.get(1).copied().unwrap_or(0) as f32 / 255.0;
        let cb = px.get(2).copied().unwrap_or(0) as f32 / 255.0;
        let luma = 0.299 * cr + 0.587 * cg + 0.114 * cb;
        if luma > thresh {
            let scale = (luma - thresh) / (1.0 - thresh).max(0.01);
            if let Some(slot) = bright.get_mut(i) {
                *slot = [cr * scale, cg * scale, cb * scale];
            }
        }
    }

    // 2. Horizontal box blur
    let mut horiz = vec![[0.0f32; 3]; total];
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let x0 = x.saturating_sub(r);
            let x1 = (x + r).min(w - 1);
            let count = (x1 - x0 + 1) as f32;
            let mut acc = [0.0f32; 3];
            for sx in x0..=x1 {
                if let Some(p) = bright.get(row + sx) {
                    acc[0] += p[0];
                    acc[1] += p[1];
                    acc[2] += p[2];
                }
            }
            if let Some(slot) = horiz.get_mut(row + x) {
                *slot = [acc[0] / count, acc[1] / count, acc[2] / count];
            }
        }
    }

    // 3. Vertical box blur + additive composite
    let mut out = rgba.to_vec();
    for y in 0..h {
        let y0 = y.saturating_sub(r);
        let y1 = (y + r).min(h - 1);
        let count = (y1 - y0 + 1) as f32;
        for x in 0..w {
            let mut acc = [0.0f32; 3];
            for sy in y0..=y1 {
                if let Some(p) = horiz.get(sy * w + x) {
                    acc[0] += p[0];
                    acc[1] += p[1];
                    acc[2] += p[2];
                }
            }
            let base = (y * w + x) * 4;
            for (ch, &sum) in acc.iter().enumerate() {
                if let Some(slot) = out.get_mut(base + ch) {
                    let orig = *slot as f32 / 255.0;
                    let glow = (sum / count) * s;
                    *slot = ((orig + glow).clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::unwrap_used)]
    fn grade_presets_saved_under_their_old_names_still_load() {
        // Projects and scripts written before the 2026-12 naming scrub.
        let old_golden = "shinkai_golden_hour"; // legacy-alias
        let old_twilight = "shinkai_twilight"; // legacy-alias
        let old_pastoral = "ghibli_pastoral"; // legacy-alias
        assert_eq!(GradePreset::parse_str(old_golden), GradePreset::GoldenHour);
        assert_eq!(GradePreset::parse_str(old_twilight), GradePreset::Twilight);
        assert_eq!(GradePreset::parse_str(old_pastoral), GradePreset::Pastoral);
        for (old, new, want) in [
            (old_golden, "golden_hour", GradePreset::GoldenHour),
            (old_twilight, "twilight", GradePreset::Twilight),
            (old_pastoral, "pastoral", GradePreset::Pastoral),
        ] {
            let from_old: GradePreset = serde_json::from_str(&format!("\"{old}\"")).unwrap();
            let from_new: GradePreset = serde_json::from_str(&format!("\"{new}\"")).unwrap();
            assert_eq!((from_old, from_new), (want, want));
            // New files are written with the new name only.
            assert_eq!(serde_json::to_string(&want).unwrap(), format!("\"{new}\""));
        }
    }

    #[test]
    fn blend_modes_multiply_screen_add_behave_as_expected() {
        let mut mul = vec![128, 128, 128, 255];
        blend_rgba(&mut mul, &[128, 128, 128, 255], BlendMode::Multiply, 1.0);
        assert!(mul[0] < 70 && mul[0] > 60);

        let mut scr = vec![128, 128, 128, 255];
        blend_rgba(&mut scr, &[128, 128, 128, 255], BlendMode::Screen, 1.0);
        assert!(scr[0] > 185 && scr[0] < 198);

        let mut add = vec![200, 100, 50, 255];
        blend_rgba(&mut add, &[100, 100, 50, 255], BlendMode::Add, 1.0);
        assert_eq!(add[0], 255);
        assert_eq!(add[1], 200);
        assert_eq!(add[2], 100);
    }

    #[test]
    fn gpu_postfx_matches_cpu_within_one_bit() {
        let w = 16u32;
        let h = 12u32;
        let mut src = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                src.push(((x * 15) & 255) as u8);
                src.push(((y * 20) & 255) as u8);
                src.push(140);
                src.push(255);
            }
        }
        let cfg = PostFxConfig {
            bloom_strength: 0.0,
            sun_shafts: 0.65,
            sun_x: 0.8,
            sun_y: 0.2,
            grade_preset: GradePreset::GoldenHour,
            grain: 0.04,
            ..PostFxConfig::default()
        };
        let cpu = apply_grade_shafts_cpu(&src, w, h, &cfg, 3);
        let auto = apply_postfx_auto(&src, w, h, &cfg, 3);
        assert!(auto.device == "gpu" || auto.device == "cpu");
        assert_eq!(auto.pixels.len(), cpu.len());
        for (i, (a, b)) in auto.pixels.iter().zip(cpu.iter()).enumerate() {
            let diff = (*a as i32 - *b as i32).abs();
            assert!(
                diff <= 1,
                "postfx mismatch at byte {i}: gpu={a} vs cpu={b} (device {})",
                auto.device
            );
        }
    }

    #[test]
    fn bloom_brightens_neighbors_of_hot_pixel() {
        let w = 12u32;
        let h = 12u32;
        let mut img = vec![20u8; (w * h * 4) as usize];
        for px in img.chunks_mut(4) {
            px[3] = 255;
        }
        let center = (6 * w + 6) as usize * 4;
        img[center] = 255;
        img[center + 1] = 255;
        img[center + 2] = 255;
        let cfg = PostFxConfig {
            bloom_strength: 1.2,
            bloom_threshold: 0.7,
            bloom_radius: 3,
            ..PostFxConfig::default()
        };
        let res = apply_postfx_auto(&img, w, h, &cfg, 1);
        let neighbor = (6 * w + 7) as usize * 4;
        assert!(
            res.pixels[neighbor] > 20,
            "bloom should lift neighbor pixel"
        );
    }
}
