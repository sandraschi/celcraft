//! Pan/zoom/rotate stage viewport coordinate transforms and native-resolution sizing.
#![forbid(unsafe_code)]

/// Maximum interactive stage long edge (1080p renders 1:1 native; 4K uses 1920x1080).
pub const STAGE_MAX_EDGE: u32 = 1920;

/// Compute interactive stage pixel dimensions from project resolution.
/// Projects up to 1920px wide run 1:1 native; larger projects scale proportionally.
pub fn stage_dimensions(project_w: u32, project_h: u32) -> (u32, u32) {
    let pw = project_w.max(1);
    let ph = project_h.max(1);
    let long = pw.max(ph);
    if long <= STAGE_MAX_EDGE {
        return (pw, ph);
    }
    let scale = STAGE_MAX_EDGE as f32 / long as f32;
    (
        ((pw as f32 * scale).round() as u32).max(1),
        ((ph as f32 * scale).round() as u32).max(1),
    )
}

/// Convert a screen point into normalized canvas UV `(0..=1, 0..=1)` accounting for pan and rotation.
pub fn screen_to_uv(
    screen_x: f32,
    screen_y: f32,
    center_x: f32,
    center_y: f32,
    draw_w: f32,
    draw_h: f32,
    angle_deg: f32,
) -> Option<(f32, f32)> {
    if draw_w <= 1e-4 || draw_h <= 1e-4 {
        return None;
    }
    let dx = screen_x - center_x;
    let dy = screen_y - center_y;
    let rad = -angle_deg.to_radians();
    let (s, c) = rad.sin_cos();
    let local_x = dx * c - dy * s;
    let local_y = dx * s + dy * c;
    let u = local_x / draw_w + 0.5;
    let v = local_y / draw_h + 0.5;
    if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
        Some((u, v))
    } else {
        None
    }
}

/// Convert normalized canvas UV `(0..=1, 0..=1)` into screen coordinates accounting for pan and rotation.
pub fn uv_to_screen(
    u: f32,
    v: f32,
    center_x: f32,
    center_y: f32,
    draw_w: f32,
    draw_h: f32,
    angle_deg: f32,
) -> (f32, f32) {
    let local_x = (u - 0.5) * draw_w;
    let local_y = (v - 0.5) * draw_h;
    let rad = angle_deg.to_radians();
    let (s, c) = rad.sin_cos();
    let rx = local_x * c - local_y * s;
    let ry = local_x * s + local_y * c;
    (center_x + rx, center_y + ry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_dimensions_keeps_1080p_native_and_caps_4k() {
        assert_eq!(stage_dimensions(1920, 1080), (1920, 1080));
        assert_eq!(stage_dimensions(640, 360), (640, 360));
        assert_eq!(stage_dimensions(3840, 2160), (1920, 1080));
    }

    #[test]
    fn screen_uv_roundtrips_under_pan_zoom_and_rotation() {
        let cx = 420.0;
        let cy = 260.0;
        let dw = 800.0;
        let dh = 450.0;
        for &angle in &[0.0_f32, 30.0, -45.0, 90.0, 135.0] {
            let (u0, v0) = (0.25, 0.72);
            let (sx, sy) = uv_to_screen(u0, v0, cx, cy, dw, dh, angle);
            let (u1, v1) = screen_to_uv(sx, sy, cx, cy, dw, dh, angle).unwrap_or((-1.0, -1.0));
            assert!(
                (u1 - u0).abs() < 1e-4,
                "u mismatch at {angle}: {u1} vs {u0}"
            );
            assert!(
                (v1 - v0).abs() < 1e-4,
                "v mismatch at {angle}: {v1} vs {v0}"
            );
        }
    }
}
