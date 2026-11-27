//! Cubic Bezier vector ink strokes with anime width tapering into `TlvCanvas`.
#![forbid(unsafe_code)]

use crate::{SoftBrush, TlvCanvas};

/// Tapered cubic Bezier ink stroke parameters.
#[derive(Clone, Copy, Debug)]
pub struct BezierInk {
    pub p0: (f32, f32),
    pub p1: (f32, f32),
    pub p2: (f32, f32),
    pub p3: (f32, f32),
    pub ink_style: u16,
    pub ink_tone: u8,
    pub start_radius: f32,
    pub end_radius: f32,
    pub hardness: f32,
}

fn eval_cubic(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    t: f32,
) -> (f32, f32) {
    let u = 1.0 - t;
    let uu = u * u;
    let uuu = uu * u;
    let tt = t * t;
    let ttt = tt * t;
    let x = uuu * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + ttt * p3.0;
    let y = uuu * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + ttt * p3.1;
    (x, y)
}

/// Rasterize a smooth cubic Bezier curve with linear width taper into `canvas`.
/// Returns the number of segments stamped.
pub fn draw_bezier_ink(canvas: &mut TlvCanvas, curve: BezierInk) -> usize {
    let dist = |a: (f32, f32), b: (f32, f32)| ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let approx_len = dist(curve.p0, curve.p1) + dist(curve.p1, curve.p2) + dist(curve.p2, curve.p3);
    let segments = (approx_len.ceil() as usize).clamp(8, 1024);

    let r0 = curve.start_radius.clamp(0.0, 64.0);
    let r1 = curve.end_radius.clamp(0.0, 64.0);
    let hardness = curve.hardness.clamp(0.0, 1.0);

    let mut prev = curve.p0;
    for i in 1..=segments {
        let t = i as f32 / segments as f32;
        let curr = eval_cubic(curve.p0, curve.p1, curve.p2, curve.p3, t);
        let radius = (r0 + (r1 - r0) * t).round() as u32;
        canvas.draw_soft_brush_line(
            prev.0.round() as i32,
            prev.1.round() as i32,
            curr.0.round() as i32,
            curr.1.round() as i32,
            SoftBrush {
                ink_style: curve.ink_style,
                tone: curve.ink_tone,
                radius,
                hardness,
                opacity: 1.0,
                spacing: 0.25,
            },
        );
        prev = curr;
    }
    segments
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PackedPixel;

    #[test]
    fn bezier_ink_draws_curved_tapered_stroke() {
        let mut canvas = TlvCanvas::new(64, 64);
        let segs = draw_bezier_ink(
            &mut canvas,
            BezierInk {
                p0: (8.0, 48.0),
                p1: (20.0, 8.0),
                p2: (44.0, 8.0),
                p3: (56.0, 48.0),
                ink_style: 1,
                ink_tone: 255,
                start_radius: 4.0,
                end_radius: 0.0,
                hardness: 0.8,
            },
        );
        assert!(segs >= 16);
        // Apex of the arch around (32, 18) should have ink, while straight chord midpoint (32, 48) stays empty.
        assert_eq!(
            canvas
                .get_pixel(32, 18)
                .unwrap_or(PackedPixel::EMPTY)
                .ink_style(),
            1
        );
        assert_eq!(
            canvas
                .get_pixel(32, 48)
                .unwrap_or(PackedPixel::EMPTY)
                .ink_style(),
            0
        );
    }
}
