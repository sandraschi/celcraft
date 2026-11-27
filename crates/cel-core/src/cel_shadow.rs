//! Automatic anime cel-shading shadow pass on dual-channel `TlvCanvas`.
#![forbid(unsafe_code)]

use cel_tlv::{PackedPixel, TlvCanvas};

/// Generate an anime cel-shadow band inside regions painted with `source_paint_style`.
///
/// For each pixel whose `paint_style == source_paint_style`, samples the pixel shifted by
/// `(-offset_x, -offset_y)` (toward the light source). If that shifted sample lies outside the
/// `source_paint_style` region (or out of bounds), the pixel sits on the shadow side and is
/// recolored to `shadow_paint_style`, leaving ink lines intact.
///
/// Returns the number of pixels shaded.
pub fn apply_auto_cel_shadow(
    canvas: &mut TlvCanvas,
    source_paint_style: u16,
    shadow_paint_style: u16,
    offset_x: i32,
    offset_y: i32,
) -> usize {
    if source_paint_style == 0
        || shadow_paint_style == 0
        || source_paint_style == shadow_paint_style
    {
        return 0;
    }
    let w = canvas.width() as i32;
    let h = canvas.height() as i32;
    let snapshot: Vec<PackedPixel> = canvas.pixels().to_vec();
    let mut shaded = 0usize;

    for y in 0..h {
        for x in 0..w {
            let idx = (y as usize) * (w as usize) + (x as usize);
            let Some(&px) = snapshot.get(idx) else {
                continue;
            };
            if px.paint_style() != source_paint_style {
                continue;
            }
            let lx = x - offset_x;
            let ly = y - offset_y;
            let lit_inside = if lx >= 0 && ly >= 0 && lx < w && ly < h {
                let lidx = (ly as usize) * (w as usize) + (lx as usize);
                snapshot
                    .get(lidx)
                    .map(|p| p.paint_style() == source_paint_style)
                    .unwrap_or(false)
            } else {
                false
            };
            if !lit_inside {
                let _ = canvas.set_paint(x as u32, y as u32, shadow_paint_style);
                shaded = shaded.saturating_add(1);
            }
        }
    }
    shaded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_cel_shadow_shades_only_shadow_side_and_preserves_ink() {
        let mut canvas = TlvCanvas::new(20, 20);
        for y in 4..16 {
            for x in 4..16 {
                let _ = canvas.set_paint(x, y, 3);
            }
        }
        let _ = canvas.set_ink(5, 10, 1, 255);

        // Light from top-left -> shadow offset (+3, +3) shades left/top inner rim or right/bottom?
        // Sample at (x - 3, y - 3): for x=5 (lx=2, outside) -> shaded! For x=12,y=12 (lx=9,ly=9, inside) -> stays lit!
        let count = apply_auto_cel_shadow(&mut canvas, 3, 4, 3, 3);
        assert!(count > 0);
        let shaded_px = canvas.get_pixel(5, 10).unwrap_or(PackedPixel::EMPTY);
        assert_eq!(shaded_px.paint_style(), 4);
        assert_eq!(shaded_px.ink_style(), 1);
        let lit_px = canvas.get_pixel(12, 12).unwrap_or(PackedPixel::EMPTY);
        assert_eq!(lit_px.paint_style(), 3);
    }
}
