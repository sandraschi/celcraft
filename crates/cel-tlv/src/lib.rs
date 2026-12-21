//! cel-tlv: Dual-channel indexed raster canvas (.tlv engine).
//!
//! Stores line ink and area paint independently within packed 32-bit words.
//! Preserves line fidelity regardless of paint fill states and allows instant
//! palette LUT re-coloring across thousands of frames.
#![forbid(unsafe_code)]

pub mod autogap;
pub mod barrier;
pub mod fill;
pub mod legacy_tlv;
pub mod rle;
pub mod toonz_tlv;
pub mod vector_ink;
pub mod vector_tape;

pub use autogap::{generate_autogap_barriers, AutogapConfig, LineEndpoint};
pub use barrier::BarrierMask;
pub use fill::flood_fill;
pub use legacy_tlv::{decode_tlv, encode_tlv, LegacyTlvFile};
pub use rle::{canvas_from_rle, rle_decode_u32, rle_encode_packed, rle_encode_u32};
pub use toonz_tlv::{read_level, write_level, ToonzFrame, ToonzFrameId, ToonzLevel};
pub use vector_ink::{draw_bezier_ink, BezierInk};
pub use vector_tape::VectorTapeSegment;

use serde::de::Error as DeError;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum TlvError {
    #[error("coordinate out of bounds: ({x}, {y}) for canvas size {width}x{height}")]
    OutOfBounds {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    #[error("swatch index exceeds 12-bit maximum (4095): {0}")]
    InvalidSwatchIndex(u16),
    #[error("invalid binary TLV data: {0}")]
    InvalidBinaryData(String),
}

/// Linear 32-bit float RGBA color (0.0 to 1.0).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct ColorRgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl ColorRgba {
    pub const TRANSPARENT: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    pub const BLACK: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    pub const WHITE: Self = Self {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };

    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Linear interpolation between two colors: `a + (b - a) * t`
    pub fn lerp(from: Self, to: Self, t: f32) -> Self {
        let t_clamped = t.clamp(0.0, 1.0);
        Self {
            r: from.r + (to.r - from.r) * t_clamped,
            g: from.g + (to.g - from.g) * t_clamped,
            b: from.b + (to.b - from.b) * t_clamped,
            a: from.a + (to.a - from.a) * t_clamped,
        }
    }
}

/// Ink disc stamped by [`TlvCanvas::draw_brush_line`].
#[derive(Clone, Copy, Debug)]
pub struct BrushLine {
    pub ink_style: u16,
    pub tone: u8,
    pub radius: u32,
}

/// Soft round ink brush stamped by [`TlvCanvas::draw_soft_brush_line`].
///
/// - `radius`: disc radius in pixels (0 = single pixel, clamped to 64).
/// - `hardness`: 0.0 (full radial smoothstep falloff) to 1.0 (hard disc).
/// - `opacity`: 0.0..=1.0 multiplier on ink coverage.
/// - `spacing`: stamp step as a fraction of radius (clamped to 0.05..=4.0; default 0.25).
#[derive(Clone, Copy, Debug)]
pub struct SoftBrush {
    pub ink_style: u16,
    pub tone: u8,
    pub radius: u32,
    pub hardness: f32,
    pub opacity: f32,
    pub spacing: f32,
}

/// Packed 32-bit dual-channel pixel word.
///
/// Bit layout:
/// - Bits  0..12 (12 bits): ink_style swatch index (0 = no line, 1..4095)
/// - Bits 12..24 (12 bits): paint_style swatch index (0 = transparent, 1..4095)
/// - Bits 24..32 ( 8 bits): ink_tone (anti-aliasing edge coverage alpha: 0..255)
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub struct PackedPixel(pub u32);

impl PackedPixel {
    pub const INK_MASK: u32 = 0x0000_0FFF;
    pub const PAINT_MASK: u32 = 0x00FF_F000;
    pub const TONE_MASK: u32 = 0xFF00_0000;

    pub const EMPTY: Self = Self(0);

    /// Construct a new packed pixel.
    pub fn new(ink_style: u16, paint_style: u16, ink_tone: u8) -> Self {
        let ink = (ink_style as u32) & Self::INK_MASK;
        let paint = ((paint_style as u32) << 12) & Self::PAINT_MASK;
        let tone = ((ink_tone as u32) << 24) & Self::TONE_MASK;
        Self(ink | paint | tone)
    }

    /// Swatch index for line ink (0 = transparent / no stroke, 1..4095).
    #[inline]
    pub fn ink_style(&self) -> u16 {
        (self.0 & Self::INK_MASK) as u16
    }

    /// Swatch index for flood-filled paint (0 = transparent / unfilled, 1..4095).
    #[inline]
    pub fn paint_style(&self) -> u16 {
        ((self.0 & Self::PAINT_MASK) >> 12) as u16
    }

    /// Edge coverage alpha tone (0 = full paint bleed, 255 = solid ink core).
    #[inline]
    pub fn ink_tone(&self) -> u8 {
        ((self.0 & Self::TONE_MASK) >> 24) as u8
    }

    /// Update the ink style index.
    pub fn with_ink_style(&self, style: u16) -> Self {
        let clean = self.0 & !Self::INK_MASK;
        let ink = (style as u32) & Self::INK_MASK;
        Self(clean | ink)
    }

    /// Update the paint fill style index without altering line ink.
    pub fn with_paint_style(&self, style: u16) -> Self {
        let clean = self.0 & !Self::PAINT_MASK;
        let paint = ((style as u32) << 12) & Self::PAINT_MASK;
        Self(clean | paint)
    }

    /// Update edge coverage tone.
    pub fn with_ink_tone(&self, tone: u8) -> Self {
        let clean = self.0 & !Self::TONE_MASK;
        let tone_val = ((tone as u32) << 24) & Self::TONE_MASK;
        Self(clean | tone_val)
    }

    /// Convert to the underlying raw 32-bit word.
    #[inline]
    pub fn to_u32(&self) -> u32 {
        self.0
    }

    /// Construct a packed pixel directly from a raw 32-bit word.
    #[inline]
    pub fn from_u32(val: u32) -> Self {
        Self(val)
    }

    /// Composite final color using the Ink-Over-Paint equation:
    ///
    /// C_final = lerp(C_paint, C_ink, ink_tone / 255.0)
    pub fn composite(&self, ink_color: ColorRgba, paint_color: ColorRgba) -> ColorRgba {
        let has_ink = self.ink_style() > 0;
        let has_paint = self.paint_style() > 0;

        match (has_ink, has_paint) {
            (false, false) => ColorRgba::TRANSPARENT,
            (false, true) => paint_color,
            (true, false) => {
                let factor = (self.ink_tone() as f32) / 255.0;
                ColorRgba::new(ink_color.r, ink_color.g, ink_color.b, ink_color.a * factor)
            }
            (true, true) => {
                let factor = (self.ink_tone() as f32) / 255.0;
                ColorRgba::lerp(paint_color, ink_color, factor)
            }
        }
    }
}

/// Dual-channel raster canvas buffer.
#[derive(Clone, Debug)]
pub struct TlvCanvas {
    width: u32,
    height: u32,
    pixels: Vec<PackedPixel>,
}

impl TlvCanvas {
    /// Create a new empty canvas of given dimensions.
    pub fn new(width: u32, height: u32) -> Self {
        let total = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            pixels: vec![PackedPixel::EMPTY; total],
        }
    }

    /// Construct a canvas from existing dimensions and pixel buffer.
    pub fn from_raw(width: u32, height: u32, pixels: Vec<PackedPixel>) -> Self {
        Self {
            width,
            height,
            pixels,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn pixel_count(&self) -> usize {
        self.pixels.len()
    }

    pub fn pixels(&self) -> &[PackedPixel] {
        &self.pixels
    }

    pub fn pixels_mut(&mut self) -> &mut [PackedPixel] {
        &mut self.pixels
    }

    #[inline]
    fn index_of(&self, x: u32, y: u32) -> Option<usize> {
        if x < self.width && y < self.height {
            let idx = (y as usize)
                .saturating_mul(self.width as usize)
                .saturating_add(x as usize);
            if idx < self.pixels.len() {
                return Some(idx);
            }
        }
        None
    }

    /// Read a pixel with bounds checking.
    pub fn get_pixel(&self, x: u32, y: u32) -> Result<PackedPixel, TlvError> {
        let idx = self.index_of(x, y).ok_or(TlvError::OutOfBounds {
            x,
            y,
            width: self.width,
            height: self.height,
        })?;
        match self.pixels.get(idx) {
            Some(p) => Ok(*p),
            None => Err(TlvError::OutOfBounds {
                x,
                y,
                width: self.width,
                height: self.height,
            }),
        }
    }

    /// Write a pixel with bounds checking.
    pub fn set_pixel(&mut self, x: u32, y: u32, pixel: PackedPixel) -> Result<(), TlvError> {
        let idx = self.index_of(x, y).ok_or(TlvError::OutOfBounds {
            x,
            y,
            width: self.width,
            height: self.height,
        })?;
        if let Some(target) = self.pixels.get_mut(idx) {
            *target = pixel;
            Ok(())
        } else {
            Err(TlvError::OutOfBounds {
                x,
                y,
                width: self.width,
                height: self.height,
            })
        }
    }

    /// Repaint an area without altering line art.
    pub fn set_paint(&mut self, x: u32, y: u32, paint_style: u16) -> Result<(), TlvError> {
        let current = self.get_pixel(x, y)?;
        self.set_pixel(x, y, current.with_paint_style(paint_style))
    }

    /// Draw a line stroke without destroying underlying paint.
    pub fn set_ink(&mut self, x: u32, y: u32, ink_style: u16, tone: u8) -> Result<(), TlvError> {
        let current = self.get_pixel(x, y)?;
        self.set_pixel(x, y, current.with_ink_style(ink_style).with_ink_tone(tone))
    }

    /// Draw a straight line into the canvas with given ink style and tone.
    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, ink_style: u16, tone: u8) {
        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx - dy;

        let mut curr_x = x0;
        let mut curr_y = y0;

        loop {
            if curr_x >= 0
                && curr_y >= 0
                && (curr_x as u32) < self.width
                && (curr_y as u32) < self.height
            {
                let _ = self.set_ink(curr_x as u32, curr_y as u32, ink_style, tone);
            }

            if curr_x == x1 && curr_y == y1 {
                break;
            }

            let e2 = err.saturating_mul(2);
            if e2 > -dy {
                err = err.saturating_sub(dy);
                curr_x = curr_x.saturating_add(sx);
            }
            if e2 < dx {
                err = err.saturating_add(dx);
                curr_y = curr_y.saturating_add(sy);
            }
        }
    }

    /// Stamp a disc of ink along the segment. Radius 0 is one pixel.
    ///
    /// Radius is clamped to 64. Paint already on those pixels stays.
    pub fn draw_brush_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, brush: BrushLine) {
        let radius = brush.radius.min(64);
        for (x, y) in line_points(x0, y0, x1, y1) {
            self.stamp_disc(x, y, radius, Some((brush.ink_style, brush.tone)));
        }
    }

    /// Stamp a soft round brush along the segment with radial falloff, opacity, and spacing.
    ///
    /// Radius is clamped to 64. Paint already on those pixels stays.
    /// Returns the number of brush dabs stamped.
    pub fn draw_soft_brush_line(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        brush: SoftBrush,
    ) -> usize {
        let radius = brush.radius.min(64);
        let hardness = brush.hardness.clamp(0.0, 1.0);
        let opacity = brush.opacity.clamp(0.0, 1.0);
        let spacing = brush.spacing.clamp(0.05, 4.0);
        let base_alpha = (brush.tone as f32 / 255.0) * opacity;
        if base_alpha <= 0.0 {
            return 0;
        }

        let dx = (x1 - x0) as f32;
        let dy = (y1 - y0) as f32;
        let dist = (dx * dx + dy * dy).sqrt();
        let step = (radius.max(1) as f32 * spacing).max(1.0);
        let steps = if dist <= 0.0 {
            0usize
        } else {
            (dist / step).ceil() as usize
        };

        let mut dabs = 0usize;
        for i in 0..=steps {
            let t = if steps == 0 {
                0.0
            } else {
                i as f32 / steps as f32
            };
            let cx = (x0 as f32 + dx * t).round() as i32;
            let cy = (y0 as f32 + dy * t).round() as i32;
            self.stamp_soft_disc(cx, cy, radius, brush.ink_style, base_alpha, hardness);
            dabs = dabs.saturating_add(1);
        }
        dabs
    }

    fn stamp_soft_disc(
        &mut self,
        cx: i32,
        cy: i32,
        radius: u32,
        ink_style: u16,
        base_alpha: f32,
        hardness: f32,
    ) {
        if radius == 0 {
            if cx >= 0 && cy >= 0 && (cx as u32) < self.width && (cy as u32) < self.height {
                self.blend_soft_ink(cx as u32, cy as u32, ink_style, base_alpha);
            }
            return;
        }
        let r = radius as i32;
        let rf = radius as f32;
        for dy in -r..=r {
            for dx in -r..=r {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d > rf {
                    continue;
                }
                let Some(x) = cx.checked_add(dx) else {
                    continue;
                };
                let Some(y) = cy.checked_add(dy) else {
                    continue;
                };
                if x < 0 || y < 0 || (x as u32) >= self.width || (y as u32) >= self.height {
                    continue;
                }
                let t = d / rf;
                let falloff = if t <= hardness || hardness >= 1.0 {
                    1.0
                } else {
                    let u = ((t - hardness) / (1.0 - hardness)).clamp(0.0, 1.0);
                    1.0 - u * u * (3.0 - 2.0 * u)
                };
                let alpha = base_alpha * falloff;
                if alpha > 0.0 {
                    self.blend_soft_ink(x as u32, y as u32, ink_style, alpha);
                }
            }
        }
    }

    fn blend_soft_ink(&mut self, x: u32, y: u32, ink_style: u16, src_alpha: f32) {
        let Ok(prev) = self.get_pixel(x, y) else {
            return;
        };
        let prev_alpha = if prev.ink_style() == ink_style || prev.ink_tone() == 0 {
            prev.ink_tone() as f32 / 255.0
        } else {
            0.0
        };
        let combined = (prev_alpha + src_alpha * (1.0 - prev_alpha)).clamp(0.0, 1.0);
        let tone = (combined * 255.0).round() as u8;
        if tone > 0 {
            let _ = self.set_ink(x, y, ink_style, tone);
        }
    }

    /// Clear ink and paint inside a disc along the segment. Radius 0 is one pixel.
    pub fn erase_brush_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, radius: u32) {
        let radius = radius.min(64);
        for (x, y) in line_points(x0, y0, x1, y1) {
            self.stamp_disc(x, y, radius, None);
        }
    }

    /// Translate, scale, and rotate either the whole canvas or a rectangular selection `[x, y, w, h]`.
    ///
    /// Uses backward nearest-neighbor sampling to preserve crisp dual-channel indexed ink/paint words.
    /// Returns the number of non-empty pixels written.
    pub fn transform_region(
        &mut self,
        region: Option<[u32; 4]>,
        dx: f32,
        dy: f32,
        scale: f32,
        angle_deg: f32,
    ) -> usize {
        let scale = scale.clamp(0.05, 16.0);
        let (rx, ry, rw, rh) = match region {
            Some([x, y, w, h]) => (
                x.min(self.width),
                y.min(self.height),
                w.min(self.width.saturating_sub(x)),
                h.min(self.height.saturating_sub(y)),
            ),
            None => (0, 0, self.width, self.height),
        };
        if rw == 0 || rh == 0 {
            return 0;
        }
        let cx = rx as f32 + rw as f32 * 0.5;
        let cy = ry as f32 + rh as f32 * 0.5;
        let rad = angle_deg.to_radians();
        let cos_a = rad.cos();
        let sin_a = rad.sin();

        // Snapshot source region and clear it in-place so moving leaves transparency behind.
        let mut src = vec![PackedPixel::EMPTY; (rw as usize).saturating_mul(rh as usize)];
        for sy in 0..rh {
            for sx in 0..rw {
                if let Ok(px) = self.get_pixel(rx + sx, ry + sy) {
                    if let Some(slot) = src.get_mut((sy as usize) * (rw as usize) + (sx as usize)) {
                        *slot = px;
                    }
                }
                let _ = self.set_pixel(rx + sx, ry + sy, PackedPixel::EMPTY);
            }
        }

        let mut written = 0usize;
        for y in 0..self.height {
            for x in 0..self.width {
                let px_f = x as f32 + 0.5 - (cx + dx);
                let py_f = y as f32 + 0.5 - (cy + dy);
                // Inverse rotate & scale back into source region coordinates.
                let unrot_x = (px_f * cos_a + py_f * sin_a) / scale;
                let unrot_y = (-px_f * sin_a + py_f * cos_a) / scale;
                let src_x = (unrot_x + rw as f32 * 0.5).floor() as i32;
                let src_y = (unrot_y + rh as f32 * 0.5).floor() as i32;
                if src_x < 0 || src_y < 0 || src_x >= rw as i32 || src_y >= rh as i32 {
                    continue;
                }
                let idx = (src_y as usize) * (rw as usize) + (src_x as usize);
                if let Some(&pixel) = src.get(idx) {
                    if pixel != PackedPixel::EMPTY {
                        let _ = self.set_pixel(x, y, pixel);
                        written = written.saturating_add(1);
                    }
                }
            }
        }
        written
    }

    fn stamp_disc(&mut self, cx: i32, cy: i32, radius: u32, ink: Option<(u16, u8)>) {
        let r = radius as i32;
        let r2 = r.saturating_mul(r);
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy)) > r2 {
                    continue;
                }
                let Some(x) = cx.checked_add(dx) else {
                    continue;
                };
                let Some(y) = cy.checked_add(dy) else {
                    continue;
                };
                if x < 0 || y < 0 || (x as u32) >= self.width || (y as u32) >= self.height {
                    continue;
                }
                if let Some((ink_style, tone)) = ink {
                    let _ = self.set_ink(x as u32, y as u32, ink_style, tone);
                } else {
                    let _ = self.set_pixel(x as u32, y as u32, PackedPixel::EMPTY);
                }
            }
        }
    }
}

/// Bresenham points, including both endpoints.
fn line_points(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx - dy;
    let mut curr_x = x0;
    let mut curr_y = y0;
    let mut points = Vec::new();
    loop {
        points.push((curr_x, curr_y));
        if curr_x == x1 && curr_y == y1 {
            break;
        }
        let e2 = err.saturating_mul(2);
        if e2 > -dy {
            err = err.saturating_sub(dy);
            curr_x = curr_x.saturating_add(sx);
        }
        if e2 < dx {
            err = err.saturating_add(dx);
            curr_y = curr_y.saturating_add(sy);
        }
    }
    points
}

impl Serialize for TlvCanvas {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("TlvCanvas", 3)?;
        state.serialize_field("width", &self.width)?;
        state.serialize_field("height", &self.height)?;
        state.serialize_field("rle", &rle_encode_packed(&self.pixels))?;
        state.end()
    }
}

#[derive(Deserialize)]
struct CanvasFile {
    width: u32,
    height: u32,
    #[serde(default)]
    pixels: Vec<u32>,
    #[serde(default)]
    rle: String,
}

impl<'de> Deserialize<'de> for TlvCanvas {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = CanvasFile::deserialize(deserializer)?;
        let expected = (raw.width as usize).saturating_mul(raw.height as usize);
        let words = if !raw.rle.is_empty() {
            rle_decode_u32(&raw.rle, expected).map_err(DeError::custom)?
        } else if raw.pixels.len() == expected {
            raw.pixels
        } else if expected == 0 {
            Vec::new()
        } else {
            return Err(DeError::custom(
                "canvas pixel count does not match width * height",
            ));
        };
        Ok(TlvCanvas {
            width: raw.width,
            height: raw.height,
            pixels: words.into_iter().map(PackedPixel).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pixel_pack_unpack() {
        let pixel = PackedPixel::new(42, 108, 200);
        assert_eq!(pixel.ink_style(), 42);
        assert_eq!(pixel.paint_style(), 108);
        assert_eq!(pixel.ink_tone(), 200);

        let max_pixel = PackedPixel::new(4095, 4095, 255);
        assert_eq!(max_pixel.ink_style(), 4095);
        assert_eq!(max_pixel.paint_style(), 4095);
        assert_eq!(max_pixel.ink_tone(), 255);
    }

    #[test]
    fn test_pixel_recolor_independence() {
        let original = PackedPixel::new(1, 2, 255);
        let repainted = original.with_paint_style(3);
        assert_eq!(repainted.ink_style(), 1);
        assert_eq!(repainted.paint_style(), 3);
        assert_eq!(repainted.ink_tone(), 255);
    }

    #[test]
    fn test_ink_over_paint_compositing() {
        let ink = ColorRgba::new(0.0, 0.0, 0.0, 1.0); // Black ink
        let paint = ColorRgba::new(1.0, 0.0, 0.0, 1.0); // Red paint

        // Solid ink core (tone = 255) -> pure ink
        let core_pixel = PackedPixel::new(1, 2, 255);
        let comp_core = core_pixel.composite(ink, paint);
        assert_eq!(comp_core, ink);

        // Solid paint only (tone = 0) -> pure paint
        let paint_pixel = PackedPixel::new(1, 2, 0);
        let comp_paint = paint_pixel.composite(ink, paint);
        assert_eq!(comp_paint, paint);

        // 50% anti-aliased edge -> 50% lerp
        let edge_pixel = PackedPixel::new(1, 2, 128);
        let comp_edge = edge_pixel.composite(ink, paint);
        let expected = ColorRgba::lerp(paint, ink, 128.0 / 255.0);
        assert!((comp_edge.r - expected.r).abs() < 1e-4);
        assert!((comp_edge.g - expected.g).abs() < 1e-4);
        assert!((comp_edge.b - expected.b).abs() < 1e-4);
    }

    #[test]
    fn test_canvas_bounds_safety() {
        let mut canvas = TlvCanvas::new(10, 10);
        assert!(canvas.get_pixel(0, 0).is_ok());
        assert!(canvas.get_pixel(9, 9).is_ok());
        assert!(canvas.get_pixel(10, 10).is_err());
        assert!(canvas.get_pixel(100, 100).is_err());

        let p = PackedPixel::new(5, 10, 180);
        assert!(canvas.set_pixel(2, 3, p).is_ok());
        let read = canvas.get_pixel(2, 3).unwrap_or(PackedPixel::EMPTY);
        assert_eq!(read, p);
    }

    #[test]
    fn test_flood_fill_with_autogap_and_vector_tape() {
        let mut canvas = TlvCanvas::new(30, 30);

        // Draw a square box with a 4-pixel gap on the top edge:
        // Top edge: (5, 5) to (12, 5)  and (17, 5) to (25, 5) -> gap from x=13 to x=16 (4 px)
        canvas.draw_line(5, 5, 12, 5, 1, 255);
        canvas.draw_line(17, 5, 25, 5, 1, 255);
        // Right edge
        canvas.draw_line(25, 5, 25, 25, 1, 255);
        // Bottom edge
        canvas.draw_line(5, 25, 25, 25, 1, 255);
        // Left edge
        canvas.draw_line(5, 5, 5, 25, 1, 255);

        // Without autogap or barrier, flood fill inside the box at (15, 15) would leak outside!
        let mut mask = BarrierMask::new(30, 30);
        let config = AutogapConfig {
            max_gap_distance: 10.0,
            cone_angle_deg: 60.0,
            align_angle_deg: 60.0,
            backtrack_k: 3,
        };

        let bridges = generate_autogap_barriers(&canvas, &config, &mut mask);
        assert!(bridges >= 1, "autogap should bridge the 4px gap");

        // Now flood fill inside the box with paint_style = 2
        let filled = flood_fill(&mut canvas, 15, 15, 2, Some(&mask));
        assert!(filled.is_ok());
        let count = filled.unwrap_or(0);
        assert!(count > 0);

        // Inside pixel should be painted
        let inside = canvas.get_pixel(15, 15).unwrap_or(PackedPixel::EMPTY);
        assert_eq!(inside.paint_style(), 2);

        // Outside pixel (e.g. at 2, 2) must remain unpainted (paint_style == 0) due to autogap containment!
        let outside = canvas.get_pixel(2, 2).unwrap_or(PackedPixel::EMPTY);
        assert_eq!(
            outside.paint_style(),
            0,
            "fill must NOT leak outside the autogap barrier"
        );
    }

    #[test]
    fn test_vector_tape_barrier() {
        let mut canvas = TlvCanvas::new(20, 20);
        let mut mask = BarrierMask::new(20, 20);

        // Place a diagonal vector tape barrier from (0, 10) to (19, 10)
        let tape = VectorTapeSegment::new((0.0, 10.0), (10.0, 10.0), (19.0, 10.0));
        tape.rasterize_into(&mut mask, 20);

        // Flood fill on top half (5, 5) with paint_style = 4
        let _ = flood_fill(&mut canvas, 5, 5, 4, Some(&mask));

        // Top half pixel should be filled
        assert_eq!(
            canvas
                .get_pixel(5, 5)
                .unwrap_or(PackedPixel::EMPTY)
                .paint_style(),
            4
        );
        // Bottom half pixel (5, 15) must be blocked by the vector tape
        assert_eq!(
            canvas
                .get_pixel(5, 15)
                .unwrap_or(PackedPixel::EMPTY)
                .paint_style(),
            0
        );
    }

    #[test]
    fn canvas_serializes_as_rle_and_reads_legacy_pixels() {
        let mut canvas = TlvCanvas::new(4, 2);
        canvas.draw_line(0, 0, 3, 0, 1, 255);
        let text = serde_json::to_string(&canvas).unwrap_or_default();
        assert!(text.contains("\"rle\""));
        assert!(!text.contains("\"pixels\""));
        let back =
            serde_json::from_str::<TlvCanvas>(&text).unwrap_or_else(|_| TlvCanvas::new(0, 0));
        assert_eq!(back.width(), 4);
        assert_eq!(
            back.get_pixel(0, 0)
                .unwrap_or(PackedPixel::EMPTY)
                .ink_style(),
            1
        );

        let legacy = r#"{"width":2,"height":1,"pixels":[0,1]}"#;
        let old =
            serde_json::from_str::<TlvCanvas>(legacy).unwrap_or_else(|_| TlvCanvas::new(0, 0));
        assert_eq!(old.width(), 2);
        assert_eq!(
            old.get_pixel(1, 0).unwrap_or(PackedPixel::EMPTY).to_u32(),
            1
        );
    }

    #[test]
    fn brush_disc_covers_the_radius_and_erase_clears_it() {
        let mut canvas = TlvCanvas::new(20, 20);
        canvas.set_paint(8, 8, 3).unwrap_or(());
        canvas.draw_brush_line(
            8,
            8,
            8,
            8,
            BrushLine {
                ink_style: 4,
                tone: 255,
                radius: 2,
            },
        );
        assert_eq!(
            canvas
                .get_pixel(8, 8)
                .unwrap_or(PackedPixel::EMPTY)
                .ink_style(),
            4
        );
        assert_eq!(
            canvas
                .get_pixel(8, 8)
                .unwrap_or(PackedPixel::EMPTY)
                .paint_style(),
            3
        );
        assert_eq!(
            canvas
                .get_pixel(10, 8)
                .unwrap_or(PackedPixel::EMPTY)
                .ink_style(),
            4
        );
        assert_eq!(
            canvas
                .get_pixel(14, 8)
                .unwrap_or(PackedPixel::EMPTY)
                .ink_style(),
            0
        );
        canvas.erase_brush_line(8, 8, 8, 8, 2);
        assert_eq!(
            canvas
                .get_pixel(8, 8)
                .unwrap_or(PackedPixel::EMPTY)
                .to_u32(),
            0
        );
        assert_eq!(
            canvas
                .get_pixel(10, 8)
                .unwrap_or(PackedPixel::EMPTY)
                .to_u32(),
            0
        );
    }

    #[test]
    fn soft_brush_falls_off_radially_respects_spacing_and_keeps_paint() {
        let mut canvas = TlvCanvas::new(32, 32);
        canvas.set_paint(16, 16, 5).unwrap_or(());
        let dabs = canvas.draw_soft_brush_line(
            16,
            16,
            16,
            16,
            SoftBrush {
                ink_style: 2,
                tone: 255,
                radius: 6,
                hardness: 0.2,
                opacity: 0.8,
                spacing: 0.5,
            },
        );
        assert_eq!(dabs, 1);
        let center = canvas.get_pixel(16, 16).unwrap_or(PackedPixel::EMPTY);
        let mid = canvas.get_pixel(20, 16).unwrap_or(PackedPixel::EMPTY);
        let outside = canvas.get_pixel(24, 16).unwrap_or(PackedPixel::EMPTY);
        assert_eq!(center.ink_style(), 2);
        assert_eq!(center.paint_style(), 5);
        assert!(center.ink_tone() > mid.ink_tone());
        assert!(mid.ink_tone() > 0);
        assert_eq!(outside.ink_tone(), 0);

        // Wide spacing across a 20px segment with radius 4 (step = 8px -> ceil(20/8)+1 = 4 dabs)
        let line_dabs = canvas.draw_soft_brush_line(
            4,
            4,
            24,
            4,
            SoftBrush {
                ink_style: 1,
                tone: 255,
                radius: 4,
                hardness: 0.5,
                opacity: 1.0,
                spacing: 2.0,
            },
        );
        assert_eq!(line_dabs, 4);
    }

    #[test]
    fn transform_region_translates_and_preserves_pixel() {
        let mut canvas = TlvCanvas::new(32, 32);
        let px = PackedPixel::new(3, 2, 255);
        canvas.set_pixel(6, 6, px).unwrap_or(());
        let moved = canvas.transform_region(Some([4, 4, 5, 5]), 10.0, 4.0, 1.0, 0.0);
        assert_eq!(moved, 1);
        assert_eq!(
            canvas.get_pixel(6, 6).unwrap_or(PackedPixel::EMPTY),
            PackedPixel::EMPTY
        );
        assert_eq!(canvas.get_pixel(16, 10).unwrap_or(PackedPixel::EMPTY), px);
    }
}
