//! Deterministic anime-style animation frame renderer.
//!
//! This module is the honest counterpart to the old metadata-only `RenderFrame`:
//! it draws real pixels into a `TlvCanvas` per frame (dual-channel ink + paint),
//! then composites them to RGBA so the L2 layer can write PNG frames.
//!
//! The composition is a hand-drawn-looking Ghibli-ish meadow: banded sky,
//! two rolling hills with ink outlines, drifting clouds, a bobbing sun and a
//! classic bouncing ball with squash/stretch and a contact shadow.
#![forbid(unsafe_code)]

use crate::palette::Palette;
use cel_tlv::{ColorRgba, TlvCanvas};

/// Palette indices used by the composition.
const INK: u16 = 1;
const SKY_TOP: u16 = 2;
const SKY_MID: u16 = 3;
const SKY_LOW: u16 = 4;
const HILL_FAR: u16 = 5;
const HILL_NEAR: u16 = 6;
const SUN: u16 = 7;
const SUN_CORE: u16 = 8;
const CLOUD: u16 = 9;
const BALL: u16 = 10;
const BALL_HI: u16 = 11;
const SHADOW: u16 = 12;

/// Build the 12-swatch palette the composition draws with.
pub fn composition_palette() -> Palette {
    let mut p = Palette::new("CelCraft Demo Palette");
    let _ = p.set_swatch(
        1,
        "Ink",
        ColorRgba::new(0.12, 0.10, 0.14, 1.0),
        Some("ink".into()),
    );
    let _ = p.set_swatch(
        2,
        "Sky_Top",
        ColorRgba::new(0.48, 0.66, 0.90, 1.0),
        Some("paint".into()),
    );
    let _ = p.set_swatch(
        3,
        "Sky_Mid",
        ColorRgba::new(0.66, 0.81, 0.96, 1.0),
        Some("paint".into()),
    );
    let _ = p.set_swatch(
        4,
        "Sky_Low",
        ColorRgba::new(0.86, 0.93, 0.99, 1.0),
        Some("paint".into()),
    );
    let _ = p.set_swatch(
        5,
        "Hill_Far",
        ColorRgba::new(0.56, 0.75, 0.46, 1.0),
        Some("paint".into()),
    );
    let _ = p.set_swatch(
        6,
        "Hill_Near",
        ColorRgba::new(0.38, 0.60, 0.30, 1.0),
        Some("paint".into()),
    );
    let _ = p.set_swatch(
        7,
        "Sun",
        ColorRgba::new(1.00, 0.86, 0.45, 1.0),
        Some("paint".into()),
    );
    let _ = p.set_swatch(
        8,
        "Sun_Core",
        ColorRgba::new(1.00, 0.97, 0.78, 1.0),
        Some("paint".into()),
    );
    let _ = p.set_swatch(
        9,
        "Cloud",
        ColorRgba::new(1.00, 1.00, 1.00, 1.0),
        Some("paint".into()),
    );
    let _ = p.set_swatch(
        10,
        "Ball",
        ColorRgba::new(0.94, 0.33, 0.25, 1.0),
        Some("paint".into()),
    );
    let _ = p.set_swatch(
        11,
        "Ball_Hi",
        ColorRgba::new(1.00, 0.63, 0.46, 1.0),
        Some("paint".into()),
    );
    let _ = p.set_swatch(
        12,
        "Shadow",
        ColorRgba::new(0.26, 0.33, 0.22, 1.0),
        Some("paint".into()),
    );
    p
}

fn fill_rect(c: &mut TlvCanvas, x0: i32, y0: i32, x1: i32, y1: i32, style: u16) {
    let w = c.width() as i32;
    let h = c.height() as i32;
    let xs = x0.max(0);
    let xe = x1.min(w);
    let ys = y0.max(0);
    let ye = y1.min(h);
    for y in ys..ye {
        for x in xs..xe {
            let _ = c.set_paint(x as u32, y as u32, style);
        }
    }
}

fn fill_ellipse(c: &mut TlvCanvas, cx: f32, cy: f32, rx: f32, ry: f32, style: u16) {
    if rx <= 0.0 || ry <= 0.0 {
        return;
    }
    let w = c.width() as i32;
    let h = c.height() as i32;
    let xs = ((cx - rx).floor() as i32).max(0);
    let xe = ((cx + rx).ceil() as i32).min(w);
    let ys = ((cy - ry).floor() as i32).max(0);
    let ye = ((cy + ry).ceil() as i32).min(h);
    for y in ys..ye {
        for x in xs..xe {
            let dx = (x as f32 + 0.5 - cx) / rx;
            let dy = (y as f32 + 0.5 - cy) / ry;
            if dx * dx + dy * dy <= 1.0 {
                let _ = c.set_paint(x as u32, y as u32, style);
            }
        }
    }
}

fn stroke_ellipse(c: &mut TlvCanvas, cx: f32, cy: f32, rx: f32, ry: f32, width: f32) {
    if rx <= 0.0 || ry <= 0.0 {
        return;
    }
    let w = c.width() as i32;
    let h = c.height() as i32;
    let xs = ((cx - rx - width).floor() as i32).max(0);
    let xe = ((cx + rx + width).ceil() as i32).min(w);
    let ys = ((cy - ry - width).floor() as i32).max(0);
    let ye = ((cy + ry + width).ceil() as i32).min(h);
    for y in ys..ye {
        for x in xs..xe {
            let dx = (x as f32 + 0.5 - cx) / rx;
            let dy = (y as f32 + 0.5 - cy) / ry;
            let d = (dx * dx + dy * dy).sqrt();
            let edge = width / rx.max(ry);
            if (d - 1.0).abs() <= edge {
                let _ = c.set_ink(x as u32, y as u32, INK, 255);
            }
        }
    }
}

fn hill_boundary(
    x: i32,
    width: i32,
    height: f32,
    base: f32,
    amp: f32,
    freq: f32,
    phase: f32,
) -> i32 {
    let t = if width > 1 {
        x as f32 / width as f32
    } else {
        0.0
    };
    let y = height * base + height * amp * (t * freq + phase).sin();
    y as i32
}

/// Draw one deterministic frame of the demo animation.
pub fn render_frame(
    frame: u32,
    total: u32,
    width: u32,
    height: u32,
    palette: &Palette,
) -> TlvCanvas {
    let _ = palette; // palette is applied at composite time
    let mut canvas = TlvCanvas::new(width, height);
    let w = width as i32;
    let h = height as f32;
    let total_f = total.max(1) as f32;
    let phase = (frame as f32 / total_f) * std::f32::consts::TAU;

    // Opaque base fill: guarantees every pixel is painted (no alpha holes).
    fill_rect(&mut canvas, 0, 0, w, height as i32, SKY_LOW);

    // Sky: three horizontal bands (hard edges read as anime background paint).
    let sky_h = (h * 0.46) as i32;
    fill_rect(&mut canvas, 0, 0, w, sky_h / 2, SKY_TOP);
    fill_rect(&mut canvas, 0, sky_h / 2, w, (h * 0.34) as i32, SKY_MID);
    fill_rect(&mut canvas, 0, (h * 0.34) as i32, w, sky_h, SKY_LOW);

    // Sun: bobs, with a bright core.
    let sun_x = h * 1.35;
    let sun_y = h * 0.17 + (phase.sin()) * h * 0.015;
    let sun_r = h * 0.065;
    fill_ellipse(&mut canvas, sun_x, sun_y, sun_r, sun_r, SUN);
    fill_ellipse(
        &mut canvas,
        sun_x,
        sun_y,
        sun_r * 0.55,
        sun_r * 0.55,
        SUN_CORE,
    );

    // Clouds: three soft blobs drifting right, wrapping around.
    let cloud_specs = [
        (0.10f32, 0.13f32, 1.0f32),
        (0.42, 0.22, 0.8),
        (0.72, 0.10, 1.2),
    ];
    for (i, (bx, by, scale)) in cloud_specs.iter().enumerate() {
        let cloud_w = h * 0.14 * scale;
        let drift = (frame as f32) * (1.2 + i as f32 * 0.4);
        let span = w as f32 + cloud_w * 2.0;
        let mut cx = (bx * w as f32 + drift) % span - cloud_w;
        if cx < -cloud_w * 2.0 {
            cx += span;
        }
        let cy = by * h;
        fill_ellipse(&mut canvas, cx, cy, cloud_w, cloud_w * 0.52, CLOUD);
        fill_ellipse(
            &mut canvas,
            cx + cloud_w * 0.75,
            cy + cloud_w * 0.12,
            cloud_w * 0.7,
            cloud_w * 0.42,
            CLOUD,
        );
        fill_ellipse(
            &mut canvas,
            cx - cloud_w * 0.75,
            cy + cloud_w * 0.16,
            cloud_w * 0.62,
            cloud_w * 0.36,
            CLOUD,
        );
    }

    // Hills: fill below the boundary, then ink the silhouette.
    let far_base = 0.52;
    let near_base = 0.64;
    for x in 0..w {
        let yf = hill_boundary(x, w, h, far_base, 0.045, 1.6, 0.4);
        let yn = hill_boundary(x, w, h, near_base, 0.05, 1.15, 2.1);
        let yf_c = yf.max(0);
        let yn_c = yn.max(yf_c + 1);
        for y in yf_c..(yn_c.min(height as i32)) {
            let _ = canvas.set_paint(x as u32, y as u32, HILL_FAR);
        }
        for y in yn_c..(height as i32) {
            let _ = canvas.set_paint(x as u32, y as u32, HILL_NEAR);
        }
        if (0..height as i32).contains(&yf_c) {
            let _ = canvas.set_ink(x as u32, yf_c as u32, INK, 255);
        }
        if (0..height as i32).contains(&yn_c) {
            let _ = canvas.set_ink(x as u32, yn_c as u32, INK, 255);
        }
    }

    // Bouncing ball: two arcs per loop, squash near the ground.
    let ground = h * 0.88;
    let bounce = ((phase * 2.0).sin()).abs();
    let ball_r = h * 0.055;
    let ball_x = w as f32 * 0.16 + (frame as f32 / total_f) * (w as f32 * 0.68);
    let ball_y = ground - bounce * h * 0.30;
    let squash = 1.0 + 0.32 * (1.0 - bounce);
    fill_ellipse(
        &mut canvas,
        ball_x,
        ball_y,
        ball_r * squash,
        ball_r / squash,
        BALL,
    );
    stroke_ellipse(
        &mut canvas,
        ball_x,
        ball_y,
        ball_r * squash,
        ball_r / squash,
        1.5,
    );
    fill_ellipse(
        &mut canvas,
        ball_x - ball_r * 0.3,
        ball_y - ball_r * 0.3,
        ball_r * 0.28,
        ball_r * 0.28,
        BALL_HI,
    );

    // Contact shadow shrinks as the ball rises.
    let shadow_rx = ball_r * 1.5 * (1.0 - 0.55 * bounce);
    fill_ellipse(
        &mut canvas,
        ball_x,
        ground + h * 0.01,
        shadow_rx,
        h * 0.012,
        SHADOW,
    );

    canvas
}

/// Composite a canvas to a tightly packed RGBA8 buffer (row-major).
pub fn composite_rgba(canvas: &TlvCanvas, palette: &Palette) -> Vec<u8> {
    let mut out = Vec::with_capacity(canvas.pixels().len() * 4);
    for px in canvas.pixels() {
        let ink = palette.get_color(px.ink_style());
        let paint = palette.get_color(px.paint_style());
        let c = px.composite(ink, paint);
        out.push((c.r.clamp(0.0, 1.0) * 255.0).round() as u8);
        out.push((c.g.clamp(0.0, 1.0) * 255.0).round() as u8);
        out.push((c.b.clamp(0.0, 1.0) * 255.0).round() as u8);
        out.push((c.a.clamp(0.0, 1.0) * 255.0).round() as u8);
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn frame_is_opaque_and_animated() {
        let pal = composition_palette();
        let a = render_frame(0, 12, 160, 90, &pal);
        let b = render_frame(6, 12, 160, 90, &pal);
        assert_eq!(a.pixels().len(), 160 * 90);
        // Sky covers every pixel, so alpha is fully opaque everywhere.
        let rgba = composite_rgba(&a, &pal);
        assert_eq!(rgba.len(), 160 * 90 * 4);
        assert!(rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        // Two different frames must not be byte-identical (it actually animates).
        assert_ne!(a.pixels(), b.pixels());
    }
}
